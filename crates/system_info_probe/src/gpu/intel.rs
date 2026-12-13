use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use super::GpuReading;

/// Utilization from RC6 residency, the time the GPU spent power-saving:
/// `busy = 1 - rc6_delta / elapsed`.
pub struct IntelReader {
    rc6_path: Option<PathBuf>,
    previous: Option<(u64, Instant)>,
}

impl IntelReader {
    /// i915 keeps the residency next to the card (`cardN/gt/gt0`), xe below the device.
    pub fn new(device_path: &Path) -> Self {
        let card_path = device_path.parent().unwrap_or(device_path);
        let rc6_path = [
            card_path.join("gt/gt0/rc6_residency_ms"),
            card_path.join("power/rc6_residency_ms"),
            device_path.join("tile0/gt0/gtidle/idle_residency_ms"),
        ]
        .into_iter()
        .find(|path| path.exists());
        Self {
            rc6_path,
            previous: None,
        }
    }

    pub fn read(&mut self, now: Instant) -> GpuReading {
        let rc6_ms = self
            .rc6_path
            .as_ref()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|s| s.trim().parse::<u64>().ok());
        let utilization_percent = match (rc6_ms, self.previous) {
            (Some(rc6), Some((previous_rc6, previous_at))) => busy_percent(
                rc6.saturating_sub(previous_rc6),
                now.duration_since(previous_at).as_millis() as u64,
            ),
            _ => None,
        };
        self.previous = rc6_ms.map(|rc6| (rc6, now));
        GpuReading {
            utilization_percent,
            ..GpuReading::default()
        }
    }
}

fn busy_percent(rc6_delta_ms: u64, elapsed_ms: u64) -> Option<u32> {
    (elapsed_ms > 0).then(|| ((1.0 - rc6_delta_ms as f64 / elapsed_ms as f64) * 100.0).clamp(0.0, 100.0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_busy_share_from_rc6_residency() {
        assert_eq!(busy_percent(750, 1000), Some(25));
        assert_eq!(busy_percent(1010, 1000), Some(0));
        assert_eq!(busy_percent(0, 0), None);
    }
}
