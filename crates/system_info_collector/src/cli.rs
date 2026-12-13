use clap::{Parser, Subcommand};

use crate::{collector::enums::SimpleDataCollectionMode, session_store::DEFAULT_SESSION_DIR};

/// Plot-related settings shared between Collect and Convert commands.
#[derive(Debug, clap::Args, Clone)]
pub struct PlotArgs {
    #[arg(
        short,
        long,
        default_value = "system_data_plot.html",
        value_name = "HTML_PLOT_PATH",
        help = "Path where html file with plot will be saved."
    )]
    pub plot_path: String,

    #[arg(
        short = 'w',
        long,
        default_value = "1700",
        value_name = "WIDTH",
        help = "Width of generated plot."
    )]
    pub plot_width: u32,

    #[arg(
        short = 'r',
        long,
        default_value = "800",
        value_name = "HEIGHT",
        help = "Minimum height of generated plot (auto-scales with number of charts)."
    )]
    pub plot_height: u32,

    #[arg(
        short = 'z',
        long,
        default_value = "false",
        value_name = "WHITE_PLOT_MODE",
        help = "White plot mode."
    )]
    pub white_plot_mode: bool,

    #[arg(
        short,
        long,
        default_value = "false",
        value_name = "OPEN_PLOT_FILE",
        help = "Open generated plot file in default html viewer"
    )]
    pub open_plot_file: bool,
}

#[derive(Parser, Debug)]
#[command(name = "System Info Collector")]
#[command(author = "Rafał Mikrut")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "App to collect info about system", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
#[expect(clippy::large_enum_variant, reason = "parsed once at startup")]
pub enum Commands {
    Collect(CollectArgs),
    Convert(ConvertArgs),
    Session(SessionArgs),
}

/// Record every process for a short period, to find out what is loading the
/// machine right now.
#[derive(Parser, Debug, Clone)]
pub struct SessionArgs {
    #[arg(
        short,
        long,
        default_value = "60",
        value_name = "SECONDS",
        help = "How long to record. Ctrl-C stops early and keeps what was collected."
    )]
    pub duration: f64,

    #[arg(
        long,
        default_value = "4.0",
        value_name = "HZ",
        help = "Samples per second. 4 Hz is the maximum: per-process CPU is counted in 10 ms clock ticks, so a shorter sample can only resolve it in coarser steps."
    )]
    pub hz: f32,

    #[arg(
        long,
        default_value = DEFAULT_SESSION_DIR,
        value_name = "DIR",
        help = "Directory recordings are written to and listed from."
    )]
    pub session_dir: String,

    #[arg(
        short,
        long,
        value_name = "FILE",
        help = "Write the recording here instead of into --session-dir."
    )]
    pub output: Option<String>,

    #[arg(
        long,
        help = "Also write a self-contained HTML viewer next to the recording and open it - one file, no server needed."
    )]
    pub open: bool,
}

#[derive(Parser, Debug, Clone)]
pub struct CollectArgs {
    #[arg(
        short,
        long,
        default_value = "1.0",
        value_name = "INTERVAL",
        help = "Main collection interval in seconds — how often a CSV row is written (minimum 0.1 s)."
    )]
    pub check_interval: f32,

    #[arg(
        short,
        long,
        default_value = "system_data.csv",
        value_name = "DATA_PATH",
        help = "Path to the output data file."
    )]
    pub data_path: String,

    #[command(flatten)]
    pub plot: PlotArgs,

    #[arg(
        short = 'm',
        long,
        num_args = 1..,
        default_values = &["cpu-usage-total", "memory-used"],
        value_name = "DATA_TYPE",
        help = "Metrics to collect."
    )]
    pub collection_mode: Vec<SimpleDataCollectionMode>,

    #[arg(
        short = 'i',
        long,
        default_value = "false",
        value_name = "INSTANT_FLUSHING",
        help = "Disable automatic file flushing after each write - may improve performance a little, but increases risk of data loss on crash."
    )]
    pub disable_instant_flushing: bool,

    #[arg(
        long,
        default_value = "false",
        help = "Disable compact CSV mode. By default, repeated values are omitted (written as empty) to reduce file size; the reader fills them back in automatically."
    )]
    pub no_compact: bool,

    #[arg(
        short,
        long,
        default_value = "5",
        value_name = "BACKUP_NUMBER",
        help = "Number of rotating backup files to keep."
    )]
    pub backup_number: u32,

    #[arg(
        short = 'k',
        long,
        default_value = "200.0",
        value_name = "MAXIMUM_FILE_SIZE_MB",
        help = "Maximum data-file size in MB. Once reached, the file is rotated aside and collection continues into a new one."
    )]
    pub maximum_data_file_size_mb: f32,

    #[arg(
        short = 'e',
        long,
        value_name = "NAME|SEARCH_TEXT",
        help = "Track a process whose command line contains SEARCH_TEXT, labelled NAME in the plot."
    )]
    pub process_cmd_to_search: Vec<String>,

    // ── Per-worker intervals ──────────────────────────────────────────────────
    #[arg(
        long,
        value_name = "SYSINFO_INTERVAL",
        help = "Interval (seconds) at which the sysinfo worker refreshes CPU / memory / processes. Defaults to --check-interval."
    )]
    pub sysinfo_interval: Option<f32>,

    #[arg(
        long,
        default_value = "1.0",
        value_name = "NETWORK_INTERVAL",
        help = "Interval (seconds) at which the network worker polls interface counters."
    )]
    pub network_interval: f32,

    #[arg(
        long,
        default_value = "1.0",
        value_name = "GPU_INTERVAL",
        help = "Interval (seconds) at which the NVIDIA GPU worker polls via NVML."
    )]
    pub gpu_interval: f32,

    #[arg(
        long,
        default_value = "5.0",
        value_name = "DISK_INTERVAL",
        help = "Interval (seconds) at which disk space stats are refreshed."
    )]
    pub disk_interval: f32,

    #[arg(
        long,
        default_value = "1.0",
        value_name = "DISK_IO_INTERVAL",
        help = "Interval (seconds) over which disk busy% and read/write throughput are averaged."
    )]
    pub disk_io_interval: f32,

    #[arg(
        long,
        default_value = "0.5",
        value_name = "PING_INTERVAL",
        help = "Interval (seconds) at which an ICMP echo request is sent to every --ping-target."
    )]
    pub ping_interval: f32,

    #[arg(
        long,
        default_value = "2.0",
        value_name = "PING_TIMEOUT",
        help = "Seconds to wait for an ICMP echo reply before counting the request as lost."
    )]
    pub ping_timeout: f32,

    #[arg(
        long,
        num_args = 1..,
        default_values = &["gateway", "1.1.1.1", "8.8.8.8"],
        value_name = "HOST",
        help = "Host or IP pinged by ping-latency / ping-loss. 'gateway' is the current default gateway, re-read every 10 s. Repeatable, replaces the defaults."
    )]
    pub ping_target: Vec<String>,

    // ── HTTP server ───────────────────────────────────────────────────────────
    #[arg(
        short = 's',
        long,
        default_value = "false",
        value_name = "SERVE",
        help = "Start HTTP server to serve real-time data."
    )]
    pub serve: bool,

    #[arg(
        short = 'P',
        long,
        default_value = "5998",
        value_name = "PORT",
        help = "Port for the HTTP server (requires --serve)."
    )]
    pub port: u16,

    #[arg(
        short = 'l',
        long,
        default_value = "86400",
        value_name = "SECONDS",
        help = "How much history the live web view keeps in memory, in seconds (default 86400 = 24 h). The sample count is derived from --check-interval. Exports are unaffected - they always read the whole CSV file."
    )]
    pub buffer_seconds: f32,

    #[arg(short = 'C', long, help = "Convert to HTML plot after collection finishes.")]
    pub convert_after: bool,

    #[arg(
        long,
        default_value = DEFAULT_SESSION_DIR,
        value_name = "DIR",
        help = "Directory for process recordings started from the web UI (requires --serve)."
    )]
    pub session_dir: String,

    // ── Disk monitoring ───────────────────────────────────────────────────────
    #[arg(
        long,
        value_name = "MOUNT_OR_DEVICE",
        help = "Track a disk by mount point (e.g. /) or device name (e.g. /dev/nvme0n1p2). Repeatable."
    )]
    pub disk: Vec<String>,

    #[arg(long, default_value = "false", help = "Track all available non-virtual disks.")]
    pub all_disks: bool,

    #[arg(long, default_value = "false", help = "List available disks and exit.")]
    pub list_disks: bool,

    #[arg(
        long = "exclude-disk",
        value_name = "MOUNT_OR_DEVICE",
        help = "Leave a disk out of --all-disks, by mount point (also covers anything mounted below it) or device name. Repeatable. Boot, EFI and recovery partitions are excluded already."
    )]
    pub disk_exclude: Vec<String>,

    // ── Network interface selection ───────────────────────────────────────────
    #[arg(
        long,
        value_name = "INTERFACE",
        help = "Track a specific network interface (e.g. enp8s0). Repeatable."
    )]
    pub network: Vec<String>,

    #[arg(
        long,
        default_value = "false",
        help = "Track all available non-virtual network interfaces."
    )]
    pub all_networks: bool,

    #[arg(long, default_value = "false", help = "List available network interfaces and exit.")]
    pub list_networks: bool,

    #[arg(
        long = "exclude-network",
        value_name = "INTERFACE",
        help = "Leave an interface out of --all-networks. Repeatable. Loopback and container/bridge interfaces are excluded already."
    )]
    pub network_exclude: Vec<String>,
}

#[derive(Parser, Debug, Clone)]
pub struct ConvertArgs {
    #[arg(short, long, default_value = "system_data.csv", value_name = "DATA_PATH")]
    pub data_path: String,

    #[command(flatten)]
    pub plot: PlotArgs,

    #[arg(
        long,
        default_value = "full",
        value_name = "SPLIT_MODE",
        help = "How to split the output: 'full' (single file), 'per-day' (one file per calendar day), 'per-week' (one file per ISO week)."
    )]
    pub split_mode: String,
}

pub(crate) fn parse_cli() -> Args {
    Args::parse()
}
