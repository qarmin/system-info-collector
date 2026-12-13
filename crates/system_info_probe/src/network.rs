//! Network interface traffic.

use std::time::Instant;

/// Name prefixes of virtual and container interfaces.
pub const VIRTUAL_PREFIXES: &[&str] = &["docker", "veth", "br-", "virbr", "tun", "tap", "dummy", "lo"];

pub fn is_virtual_name(name: &str) -> bool {
    VIRTUAL_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InterfaceKind {
    Wifi,
    Ethernet,
    Virtual,
    Unknown,
}

impl InterfaceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wifi => "WiFi",
            Self::Ethernet => "Ethernet",
            Self::Virtual => "Virtual",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Interface {
    pub name: String,
    pub kind: InterfaceKind,
    /// Adapter model from the PCI database, or the kernel driver name.
    pub model: Option<String>,
    /// Negotiated link speed, when the driver reports one (it does not while the link is down).
    pub speed_mbps: Option<u64>,
}

impl Interface {
    /// Kind, model and speed are best effort and only known on Linux and macOS.
    pub fn describe(name: &str) -> Self {
        #[cfg(target_os = "macos")]
        {
            macos::describe(name, &macos::hardware_ports())
        }
        #[cfg(target_os = "linux")]
        {
            let sys_path = std::path::Path::new("/sys/class/net").join(name);
            let device_path = sys_path.join("device");
            // Wireless cards are ARPHRD_ETHER like wired ones; the wireless directories tell them apart.
            let kind = if sys_path.join("wireless").exists() || sys_path.join("phy80211").exists() {
                InterfaceKind::Wifi
            } else if device_path.exists() {
                InterfaceKind::Ethernet
            } else {
                InterfaceKind::Virtual
            };
            let speed_mbps = std::fs::read_to_string(sys_path.join("speed"))
                .ok()
                .and_then(|s| s.trim().parse::<i64>().ok())
                .and_then(|speed| u64::try_from(speed).ok())
                .filter(|&speed| speed > 0);
            Self {
                name: name.to_string(),
                kind,
                model: crate::pci::device_name(&device_path).or_else(|| crate::pci::driver_name(&device_path)),
                speed_mbps,
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            Self {
                name: name.to_string(),
                kind: InterfaceKind::Unknown,
                model: None,
                speed_mbps: None,
            }
        }
    }
}

/// Names of every interface, sorted.
pub fn interface_names() -> Vec<String> {
    #[cfg(target_os = "linux")]
    let mut names: Vec<String> = std::fs::read_dir("/sys/class/net")
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    #[cfg(not(target_os = "linux"))]
    let mut names: Vec<String> = sysinfo::Networks::new_with_refreshed_list()
        .map(|networks| {
            networks
                .keys()
                .map(|name| name.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort_unstable();
    names
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterfaceQuery {
    /// Every non-virtual interface except the excluded names.
    All {
        excluded: Vec<String>,
    },
    Requested(Vec<String>),
}

/// Chosen interfaces, sorted by name, and the requested names that do not exist.
pub fn select(query: &InterfaceQuery) -> (Vec<Interface>, Vec<String>) {
    #[cfg(target_os = "macos")]
    let ports = macos::hardware_ports();
    #[cfg(target_os = "macos")]
    let (is_virtual, describe) = (
        |name: &str| macos::is_virtual(name, &ports),
        |name: &str| macos::describe(name, &ports),
    );
    #[cfg(not(target_os = "macos"))]
    let (is_virtual, describe) = (is_virtual_name, Interface::describe);

    let real: Vec<String> = interface_names().into_iter().filter(|n| !is_virtual(n)).collect();
    let (mut names, missing) = match query {
        InterfaceQuery::All { excluded } => (
            real.into_iter().filter(|n| !excluded.contains(n)).collect::<Vec<_>>(),
            Vec::new(),
        ),
        InterfaceQuery::Requested(requested) => {
            let (found, missing): (Vec<String>, Vec<String>) =
                requested.iter().cloned().partition(|r| real.contains(r));
            (found, missing)
        }
    };
    names.sort_unstable();
    (names.iter().map(|n| describe(n)).collect(), missing)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NetworkCounters {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NetworkRates {
    pub rx_bytes_per_sec: f64,
    pub tx_bytes_per_sec: f64,
}

impl NetworkRates {
    pub fn between(earlier: NetworkCounters, later: NetworkCounters, elapsed_secs: f64) -> Option<Self> {
        (elapsed_secs > 0.0).then(|| Self {
            rx_bytes_per_sec: later.rx_bytes.saturating_sub(earlier.rx_bytes) as f64 / elapsed_secs,
            tx_bytes_per_sec: later.tx_bytes.saturating_sub(earlier.tx_bytes) as f64 / elapsed_secs,
        })
    }
}

/// Counters of the tracked interfaces, aligned with [`NetworkSampler::interfaces`]; `None` for an
/// interface that disappeared.
#[derive(Clone, Debug)]
pub struct NetworkSample {
    pub taken_at: Instant,
    pub counters: Vec<Option<NetworkCounters>>,
}

impl NetworkSample {
    pub fn rates_since(&self, earlier: &Self) -> Vec<Option<NetworkRates>> {
        let elapsed = self.taken_at.saturating_duration_since(earlier.taken_at).as_secs_f64();
        self.counters
            .iter()
            .zip(&earlier.counters)
            .map(|(now, before)| NetworkRates::between((*before)?, (*now)?, elapsed))
            .collect()
    }
}

pub struct NetworkSampler {
    interfaces: Vec<Interface>,
    #[cfg(target_os = "linux")]
    scratch: (String, String),
    #[cfg(not(target_os = "linux"))]
    networks: Option<sysinfo::Networks>,
}

impl NetworkSampler {
    pub fn new(interfaces: Vec<Interface>) -> Self {
        Self {
            interfaces,
            #[cfg(target_os = "linux")]
            scratch: (String::new(), String::new()),
            #[cfg(not(target_os = "linux"))]
            networks: sysinfo::Networks::new_with_refreshed_list().ok(),
        }
    }

    pub fn interfaces(&self) -> &[Interface] {
        &self.interfaces
    }

    /// Two small sysfs reads per tracked interface, nothing for the others.
    #[cfg(target_os = "linux")]
    pub fn sample(&mut self) -> NetworkSample {
        use std::fmt::Write as _;
        let taken_at = Instant::now();
        let (path, text) = &mut self.scratch;
        let mut read = |iface: &str, file: &str| -> Option<u64> {
            path.clear();
            let _ = write!(path, "/sys/class/net/{iface}/statistics/{file}");
            crate::backend::read_text_into(&*path, text).ok()?;
            text.trim().parse().ok()
        };
        let counters = self
            .interfaces
            .iter()
            .map(|iface| {
                Some(NetworkCounters {
                    rx_bytes: read(&iface.name, "rx_bytes")?,
                    tx_bytes: read(&iface.name, "tx_bytes")?,
                })
            })
            .collect();
        NetworkSample { taken_at, counters }
    }

    #[cfg(not(target_os = "linux"))]
    pub fn sample(&mut self) -> NetworkSample {
        let taken_at = Instant::now();
        if let Some(networks) = &mut self.networks {
            networks.refresh(true);
        }
        let networks = self.networks.as_ref();
        let counters = self
            .interfaces
            .iter()
            .map(|iface| {
                networks?
                    .get(std::ffi::OsStr::new(&iface.name))
                    .map(|n| NetworkCounters {
                        rx_bytes: n.total_received(),
                        tx_bytes: n.total_transmitted(),
                    })
            })
            .collect();
        NetworkSample { taken_at, counters }
    }
}

/// One `Hardware Port` block of `networksetup -listallhardwareports`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwarePort {
    pub port: String,
    pub device: String,
    pub mac: Option<String>,
}

pub fn parse_hardware_ports(output: &str) -> Vec<HardwarePort> {
    let mut ports = Vec::new();
    let mut port: Option<String> = None;
    for line in output.lines() {
        if let Some(name) = line.strip_prefix("Hardware Port:") {
            port = Some(name.trim().to_string());
        } else if let Some(device) = line.strip_prefix("Device:")
            && let Some(port) = port.take()
        {
            ports.push(HardwarePort {
                port,
                device: device.trim().to_string(),
                mac: None,
            });
        } else if let Some(mac) = line.strip_prefix("Ethernet Address:")
            && let Some(last) = ports.last_mut()
            && last.mac.is_none()
        {
            last.mac = Some(mac.trim().to_string()).filter(|mac| mac != "N/A");
        }
    }
    ports
}

/// The U/L bit of the first octet.  macOS gives Thunderbolt ports, their bridge and its own virtual
/// adapters made-up addresses, while real network cards carry the vendor's.
pub fn is_locally_administered(mac: &str) -> bool {
    mac.split(':')
        .next()
        .and_then(|octet| u8::from_str_radix(octet, 16).ok())
        .is_some_and(|octet| octet & 0x02 != 0)
}

#[cfg(target_os = "macos")]
mod macos {
    use super::{
        HardwarePort, Interface, InterfaceKind, is_locally_administered, is_virtual_name, parse_hardware_ports,
    };

    pub fn hardware_ports() -> Vec<HardwarePort> {
        std::process::Command::new("/usr/sbin/networksetup")
            .arg("-listallhardwareports")
            .output()
            .map(|output| parse_hardware_ports(&String::from_utf8_lossy(&output.stdout)))
            .unwrap_or_default()
    }

    /// Anything that is not a hardware port with a vendor address: utun, awdl, llw, anpi, bridges,
    /// Thunderbolt ports.  Falls back to the name prefixes when `networksetup` gave nothing.
    pub fn is_virtual(name: &str, ports: &[HardwarePort]) -> bool {
        if ports.is_empty() {
            return is_virtual_name(name);
        }
        ports
            .iter()
            .find(|p| p.device == name)
            .is_none_or(|p| p.mac.as_deref().is_none_or(is_locally_administered))
    }

    pub fn describe(name: &str, ports: &[HardwarePort]) -> Interface {
        let port = ports.iter().find(|p| p.device == name);
        let kind = match port {
            Some(p) if p.port.contains("Wi-Fi") || p.port.contains("AirPort") => InterfaceKind::Wifi,
            Some(_) if !is_virtual(name, ports) => InterfaceKind::Ethernet,
            _ => InterfaceKind::Virtual,
        };
        let says_more_than_kind = |p: &&HardwarePort| !p.port.replace('-', "").eq_ignore_ascii_case(kind.label());
        Interface {
            name: name.to_string(),
            kind,
            model: port.filter(says_more_than_kind).map(|p| p.port.clone()),
            speed_mbps: link_speed_mbps(name),
        }
    }

    /// `ifi_baudrate` of the interface's link-layer entry; 0 while the link is down.
    fn link_speed_mbps(name: &str) -> Option<u64> {
        let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
        // SAFETY: getifaddrs fills `list` with a linked list freed below.
        if unsafe { libc::getifaddrs(&raw mut list) } != 0 {
            return None;
        }
        let mut speed = None;
        let mut cursor = list;
        while !cursor.is_null() {
            // SAFETY: every node of the list stays valid until freeifaddrs.
            let entry = unsafe { &*cursor };
            cursor = entry.ifa_next;
            // SAFETY: ifa_name is a NUL-terminated string and ifa_addr, when set, a valid sockaddr.
            let is_link =
                !entry.ifa_addr.is_null() && i32::from(unsafe { (*entry.ifa_addr).sa_family }) == libc::AF_LINK;
            if !is_link
                || entry.ifa_data.is_null()
                || unsafe { std::ffi::CStr::from_ptr(entry.ifa_name) }.to_bytes() != name.as_bytes()
            {
                continue;
            }
            // SAFETY: for AF_LINK entries ifa_data points at the interface's if_data.
            let baudrate = unsafe { (*entry.ifa_data.cast::<libc::if_data>()).ifi_baudrate };
            speed = Some(u64::from(baudrate) / 1_000_000).filter(|&mbps| mbps > 0);
            break;
        }
        // SAFETY: `list` came from getifaddrs and is not used afterwards.
        unsafe { libc::freeifaddrs(list) };
        speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_container_and_loopback_interfaces() {
        for name in [
            "lo", "docker0", "veth12ab", "br-1234", "virbr0", "tun0", "tap1", "dummy0",
        ] {
            assert!(is_virtual_name(name), "{name}");
        }
        for name in ["eth0", "wlan0", "enp3s0", "wlp2s0"] {
            assert!(!is_virtual_name(name), "{name}");
        }
    }

    #[test]
    fn keeps_only_vendor_addressed_macos_ports() {
        let output = "\
Hardware Port: Ethernet
Device: en0
Ethernet Address: a4:fc:14:2f:b4:f8

Hardware Port: Ethernet Adapter (en6)
Device: en6
Ethernet Address: 9a:e9:c7:da:64:6d

Hardware Port: Thunderbolt Bridge
Device: bridge0
Ethernet Address: 36:50:8e:52:62:80

Hardware Port: Wi-Fi
Device: en1
Ethernet Address: a4:fc:14:20:c0:a8

VLAN Configurations
===================
";
        let ports = parse_hardware_ports(output);
        assert_eq!(ports.len(), 4);
        assert_eq!(ports[3].port, "Wi-Fi");
        assert_eq!(ports[3].device, "en1");
        let vendor: Vec<&str> = ports
            .iter()
            .filter(|p| !p.mac.as_deref().is_none_or(is_locally_administered))
            .map(|p| p.device.as_str())
            .collect();
        assert_eq!(vendor, ["en0", "en1"]);
    }

    #[test]
    fn computes_rates_and_tolerates_counter_resets() {
        let earlier = NetworkCounters {
            rx_bytes: 1000,
            tx_bytes: 500,
        };
        let later = NetworkCounters {
            rx_bytes: 3000,
            tx_bytes: 100,
        };
        let rates = NetworkRates::between(earlier, later, 2.0).expect("positive window");
        assert!((rates.rx_bytes_per_sec - 1000.0).abs() < 1e-9);
        assert!(rates.tx_bytes_per_sec.abs() < 1e-9);
        assert!(NetworkRates::between(earlier, later, 0.0).is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_loopback_counters() {
        let mut sampler = NetworkSampler::new(vec![
            Interface::describe("lo"),
            Interface::describe("definitely-missing0"),
        ]);
        let sample = sampler.sample();
        assert!(sample.counters[0].is_some());
        assert!(sample.counters[1].is_none());
    }
}
