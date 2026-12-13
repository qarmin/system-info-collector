use std::path::{Path, PathBuf};

use super::{Gpu, GpuKind, GpuReading};
use crate::backend::read_text_into;

pub fn discover(gpus: &mut Vec<Gpu>, device_path: PathBuf, card_name: &str) {
    if !device_path.join("gpu_busy_percent").exists() {
        log::debug!("AMD card {card_name}: gpu_busy_percent not available, skipping");
        return;
    }
    gpus.push(Gpu {
        name: crate::pci::device_name(&device_path).unwrap_or_else(|| format!("AMD GPU ({card_name})")),
        vram_total_bytes: read_u64(&device_path.join("mem_info_vram_total"), &mut String::new()),
        driver_version: super::kernel_driver_version(&device_path),
        kind: GpuKind::Amd { device_path },
    });
}

/// `gpu_busy_percent`, `mem_info_vram_*` and the hwmon temperature, with every path resolved once.
pub struct AmdReader {
    busy_percent: PathBuf,
    vram_used: PathBuf,
    vram_total: PathBuf,
    temperature: Option<PathBuf>,
    buffer: String,
}

impl AmdReader {
    pub fn new(device_path: &Path) -> Self {
        Self {
            busy_percent: device_path.join("gpu_busy_percent"),
            vram_used: device_path.join("mem_info_vram_used"),
            vram_total: device_path.join("mem_info_vram_total"),
            temperature: temperature_input(device_path),
            buffer: String::new(),
        }
    }

    pub fn read(&mut self) -> GpuReading {
        let buffer = &mut self.buffer;
        GpuReading {
            utilization_percent: read_u64(&self.busy_percent, buffer).map(|p| p as u32),
            memory_used_bytes: read_u64(&self.vram_used, buffer),
            memory_total_bytes: read_u64(&self.vram_total, buffer),
            temperature_celsius: self
                .temperature
                .as_ref()
                .and_then(|path| read_u64(path, buffer))
                .map(|millidegrees| (millidegrees / 1000) as u32),
        }
    }
}

/// The "edge" sensor (die edge, present on every AMD GPU) of the first hwmon, else its first sensor.
fn temperature_input(device_path: &Path) -> Option<PathBuf> {
    let mut hwmons: Vec<PathBuf> = std::fs::read_dir(device_path.join("hwmon"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    hwmons.sort();
    let hwmon = hwmons.into_iter().next()?;
    let mut buffer = String::new();
    let mut sensor = 1;
    for i in 1.. {
        if read_text_into(hwmon.join(format!("temp{i}_label")), &mut buffer).is_err() {
            break;
        }
        if buffer.trim() == "edge" {
            sensor = i;
            break;
        }
    }
    let input = hwmon.join(format!("temp{sensor}_input"));
    input.exists().then_some(input)
}

fn read_u64(path: &Path, buffer: &mut String) -> Option<u64> {
    read_text_into(path, buffer).ok()?;
    buffer.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_busy_vram_and_edge_temperature() {
        let device = std::env::temp_dir().join(format!("probe-amd-fixture-{}", std::process::id()));
        let hwmon = device.join("hwmon/hwmon3");
        std::fs::create_dir_all(&hwmon).expect("fixture dir");
        for (file, content) in [
            (device.join("gpu_busy_percent"), "42\n"),
            (device.join("mem_info_vram_used"), "1048576\n"),
            (device.join("mem_info_vram_total"), "8589934592\n"),
            (hwmon.join("temp1_label"), "junction\n"),
            (hwmon.join("temp1_input"), "71000\n"),
            (hwmon.join("temp2_label"), "edge\n"),
            (hwmon.join("temp2_input"), "54000\n"),
        ] {
            std::fs::write(file, content).expect("fixture file");
        }
        let reading = AmdReader::new(&device).read();
        std::fs::remove_dir_all(&device).expect("fixture cleanup");
        assert_eq!(
            reading,
            GpuReading {
                utilization_percent: Some(42),
                memory_used_bytes: Some(1_048_576),
                memory_total_bytes: Some(8_589_934_592),
                temperature_celsius: Some(54),
            }
        );
    }
}
