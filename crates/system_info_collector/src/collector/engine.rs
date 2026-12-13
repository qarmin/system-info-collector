use std::sync::{Arc, RwLock, atomic::AtomicBool};

use anyhow::Error;
use log::{info, warn};
use system_info_probe::system::MachineInfo;
use tokio::task::JoinSet;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::collector::workers::ping_worker;
use crate::collector::{
    discovery::{RuntimeDiscovery, discover_disks, discover_gpus, discover_interfaces},
    settings::CollectSettings,
    shared_state::SharedState,
    workers::{disk_io_worker, file_writer, gpu_worker, network_worker, system_worker},
};

/// The central collection engine.
///
/// Create with [`CollectorEngine::new`], obtain a shutdown handle via
/// [`CollectorEngine::shutdown_handle`] (pass it to the Ctrl-C handler), then
/// call [`CollectorEngine::run`] from your `#[tokio::main]`.
pub struct CollectorEngine {
    settings: Arc<CollectSettings>,
    state: Arc<RwLock<SharedState>>,
    shutdown: Arc<AtomicBool>,
    discovery: Arc<RuntimeDiscovery>,
}

impl CollectorEngine {
    /// Create the engine and run hardware discovery once.
    /// Discovery results are stored and exposed via [`CollectorEngine::discovery`].
    ///
    /// Must be called inside a Tokio runtime - the ICMP socket for ping metrics is opened here.
    pub fn new(settings: Arc<CollectSettings>) -> Self {
        // Hardware discovery always runs, independent of which `-m` metrics were
        // requested, so startup logging / CSV header metadata (detected GPU model,
        // available network interfaces, ...) is accurate even when e.g. no GPU
        // metric is being collected. `discover_interfaces`/`discover_disks` already
        // self-gate on the --network/--all-networks/--disk/--all-disks CLI flags.
        let gpus = discover_gpus();
        let interfaces = discover_interfaces(
            &settings.network_interfaces,
            settings.all_networks,
            &settings.excluded_networks,
        );
        let disks = discover_disks(
            &settings.disk_mount_points,
            settings.all_disks,
            &settings.excluded_disks,
        );

        let mut warnings = Vec::new();
        #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), expect(unused_mut))]
        let mut ping_targets = Vec::new();
        if settings.collection_mode.iter().any(|m| m.is_ping()) {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            match ping_worker::check_permission() {
                Ok(()) => {
                    ping_targets = settings
                        .ping_targets
                        .iter()
                        .enumerate()
                        .map(|(ping_index, host)| crate::collector::discovery::DiscoveredPingTarget {
                            ping_index,
                            host: host.clone(),
                        })
                        .collect();
                }
                Err(e) => warnings.push(e),
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            warnings.push("Ping metrics are only supported on Linux and macOS and were disabled.".to_string());
        }
        for warning in &warnings {
            warn!("{warning}");
        }

        let state = SharedState {
            latest_processes: vec![None; settings.process_cmd_to_search.len()],
            latest_gpus: vec![None; gpus.len()],
            latest_networks: vec![None; interfaces.len()],
            latest_disk_io: vec![None; disks.len()],
            ping_windows: vec![Default::default(); ping_targets.len()],
            ..SharedState::default()
        };

        let discovery = Arc::new(RuntimeDiscovery {
            gpus,
            interfaces,
            disks,
            ping_targets,
            warnings,
        });

        Self {
            settings,
            state: Arc::new(RwLock::new(state)),
            shutdown: Arc::new(AtomicBool::new(false)),
            discovery,
        }
    }

    /// Returns a reference to the hardware discovery results.
    pub fn discovery(&self) -> &RuntimeDiscovery {
        &self.discovery
    }

    /// Returns a clone of the shutdown flag.  Set it to `true` to request a
    /// graceful stop of all workers.
    pub fn shutdown_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shutdown)
    }

    /// Run the collection engine until the shutdown flag is set.
    ///
    /// `app_version` should be `env!("CARGO_PKG_VERSION")` from the calling
    /// binary crate (so the version in the CSV header belongs to the binary).
    ///
    /// `on_row` is called with the raw CSV column values after each successful
    /// write.  The CLI uses this to push data into the HTTP server buffer.
    pub async fn run<F>(self, app_version: &str, on_row: F) -> Result<(), Error>
    where
        F: Fn(Vec<String>) + Send + Sync + 'static,
    {
        let needs_gpu = self.settings.collection_mode.iter().any(|m| m.is_gpu());
        let needs_network = self.settings.collection_mode.iter().any(|m| m.is_network());
        let needs_disk_io = self.settings.collection_mode.iter().any(|m| m.is_disk_io());

        let discovery = Arc::clone(&self.discovery);

        // Rotate old backups and open the data file.
        file_writer::backup_old_file(&self.settings)?;
        let mut data_file = file_writer::open_data_file(&self.settings)?;
        let csv_header = file_writer::write_csv_header(
            &mut data_file,
            &MachineInfo::read(),
            &self.settings,
            &discovery,
            app_version,
        )?;

        let on_row = Arc::new(on_row);

        let mut join_set: JoinSet<()> = JoinSet::new();

        // system worker - always runs (CPU / memory / processes)
        join_set.spawn(system_worker::run(
            Arc::clone(&self.settings),
            Arc::clone(&self.state),
            Arc::clone(&self.shutdown),
        ));

        // network worker - only when network modes are selected and interfaces found
        if needs_network && !discovery.interfaces.is_empty() {
            join_set.spawn(network_worker::run(
                Arc::clone(&self.settings),
                Arc::clone(&self.state),
                Arc::clone(&self.shutdown),
                Arc::clone(&discovery),
            ));
        }

        // disk I/O worker - only when a disk I/O metric is selected and disks were found
        if needs_disk_io && !discovery.disks.is_empty() {
            join_set.spawn(disk_io_worker::run(
                Arc::clone(&self.settings),
                Arc::clone(&self.state),
                Arc::clone(&self.shutdown),
                Arc::clone(&discovery),
            ));
        }

        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if !discovery.ping_targets.is_empty() {
            join_set.spawn(ping_worker::run(
                Arc::clone(&self.settings),
                Arc::clone(&self.state),
                Arc::clone(&self.shutdown),
                Arc::clone(&discovery),
            ));
        }

        if needs_gpu && !discovery.gpus.is_empty() {
            join_set.spawn(gpu_worker::run(
                Arc::clone(&self.settings),
                Arc::clone(&self.state),
                Arc::clone(&self.shutdown),
                Arc::clone(&discovery),
            ));
        }

        // file_writer - the "coordinator" that aggregates snapshots into CSV rows
        join_set.spawn(file_writer::run(
            Arc::clone(&self.settings),
            Arc::clone(&self.state),
            Arc::clone(&self.shutdown),
            data_file,
            on_row,
            Arc::clone(&discovery),
            csv_header,
        ));

        info!("All workers started, collecting data…");

        // Wait for all workers to finish (they exit when shutdown flag is set).
        while join_set.join_next().await.is_some() {}

        info!("CollectorEngine stopped");
        Ok(())
    }
}
