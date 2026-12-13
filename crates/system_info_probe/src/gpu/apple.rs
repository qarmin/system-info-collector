//! Apple GPUs through sysinfo, which reads IOAccelerator's `PerformanceStatistics`.  Only
//! utilization is there: memory is unified with the system's and there is no temperature sensor.

use super::{Gpu, GpuKind, GpuReading};

pub fn discover(gpus: &mut Vec<Gpu>) {
    let Ok(found) = sysinfo::Gpus::new_with_refreshed_list() else {
        return;
    };
    for (index, gpu) in found.iter().enumerate() {
        gpus.push(Gpu {
            name: gpu
                .model()
                .map_or_else(|| format!("Apple GPU {index}"), ToString::to_string),
            kind: GpuKind::Apple { index },
            vram_total_bytes: None,
            driver_version: sysinfo::System::os_version()
                .ok()
                .map(|version| format!("macOS {version}")),
        });
    }
}

/// One refresh of every accelerator per reading; a Mac has one, rarely two.
pub struct AppleReader {
    index: usize,
    gpus: Option<sysinfo::Gpus>,
}

impl AppleReader {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            gpus: sysinfo::Gpus::new().ok(),
        }
    }

    pub fn read(&mut self) -> GpuReading {
        let gpus = self.gpus.as_mut();
        let utilization_percent = gpus.and_then(|gpus| {
            gpus.refresh(false);
            gpus.get(self.index)?.usage()
        });
        GpuReading {
            utilization_percent: utilization_percent.map(|usage| usage.round().clamp(0.0, 100.0) as u32),
            ..GpuReading::default()
        }
    }
}
