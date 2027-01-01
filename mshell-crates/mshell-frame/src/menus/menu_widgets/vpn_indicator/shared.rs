// The gather logic lives here once and is re-used by the menu widget
// (`menu_widgets/vpn_indicator/`) so the pill and its detail panel
// always agree on which tunnels are up. Everything below reads only
// local sources — `/sys/class/net` + `getifaddrs(3)` — never the
// network.

/// The kind of tunnel a generic VPN interface carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VpnKind {
    WireGuard,
    OpenVpn,
}

impl VpnKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            VpnKind::WireGuard => "WireGuard",
            VpnKind::OpenVpn => "OpenVPN",
        }
    }
}

/// One active generic VPN tunnel interface — everything the menu
/// needs, all from local sysfs / `getifaddrs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VpnInterface {
    pub(crate) name: String,
    pub(crate) kind: VpnKind,
    /// Local tunnel IPv4 address(es) assigned to the interface.
    pub(crate) ipv4: Vec<String>,
    /// Local tunnel IPv6 address(es) (link-local `fe80::` excluded).
    pub(crate) ipv6: Vec<String>,
    /// Cumulative received bytes (`statistics/rx_bytes`). The menu
    /// turns successive samples into a throughput rate.
    pub(crate) rx_bytes: u64,
    /// Cumulative transmitted bytes (`statistics/tx_bytes`).
    pub(crate) tx_bytes: u64,
}

/// Enumerate `/sys/class/net` for up generic VPN tunnel interfaces.
///
/// Matches OpenVPN (`tun*`) and WireGuard (`wg*`) interfaces, which
/// wg-quick / OpenVPN / NetworkManager create only while connected.
/// `tap*` is intentionally *not* matched — it's used by VM bridges,
/// not typical VPNs. Mullvad's `wg0-mullvad` is excluded so this
/// stays complementary to the dedicated Mullvad `Vpn` pill. An
/// interface whose `operstate` is `down` counts as inactive
/// (WireGuard's `unknown` still counts as up).
///
/// Returns one [`VpnInterface`] per surviving tunnel, sorted by name.
/// Local details only — no network call.
pub(crate) fn gather_interfaces() -> Vec<VpnInterface> {
    let dir = PathBuf::from("/sys/class/net");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let ip_map = interface_ips();
    let mut out: Vec<VpnInterface> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(n) = name.to_str() else { continue };
        let is_tunnel = n.starts_with("tun") || n.starts_with("wg");
        if !is_tunnel {
            continue;
        }
        // Mullvad is surfaced by the dedicated `Vpn` pill.
        if n.to_ascii_lowercase().contains("mullvad") {
            continue;
        }
        let path = entry.path();
        if let Ok(state) = std::fs::read_to_string(path.join("operstate"))
            && state.trim() == "down"
        {
            continue;
        }

        // WireGuard if the name says so OR the driver reports it in
        // `uevent` (covers a NetworkManager `wg`-typed interface with
        // a non-`wg*` name); everything else generic is OpenVPN.
        let uevent = std::fs::read_to_string(path.join("uevent")).unwrap_or_default();
        let kind = if n.starts_with("wg") || uevent.contains("DEVTYPE=wireguard") {
            VpnKind::WireGuard
        } else {
            VpnKind::OpenVpn
        };

        let (rx_bytes, tx_bytes) = mshell_utils::netstat::iface_counters(n).unwrap_or_default();
        let (ipv4, ipv6) = ip_map.get(n).cloned().unwrap_or_default();

        out.push(VpnInterface {
            name: n.to_string(),
            kind,
            ipv4,
            ipv6,
            rx_bytes,
            tx_bytes,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Map interface name → (IPv4 addrs, IPv6 addrs) via `getifaddrs(3)`.
///
/// `libc` is already a workspace dependency, so this avoids shelling
/// out. Link-local IPv6 (`fe80::/10`) is dropped — it isn't the
/// tunnel's routable address and only adds noise to the detail panel.
fn interface_ips() -> HashMap<String, (Vec<String>, Vec<String>)> {
    let mut map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    // SAFETY: standard `getifaddrs`/`freeifaddrs` pairing. We only read
    // through the linked list while it is live and free it once at the end.
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) != 0 {
            return map;
        }
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            cur = ifa.ifa_next;
            if ifa.ifa_addr.is_null() || ifa.ifa_name.is_null() {
                continue;
            }
            let name = std::ffi::CStr::from_ptr(ifa.ifa_name)
                .to_string_lossy()
                .into_owned();
            let family = i32::from((*ifa.ifa_addr).sa_family);
            match family {
                libc::AF_INET => {
                    let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
                    let ip = std::net::Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
                    map.entry(name).or_default().0.push(ip.to_string());
                }
                libc::AF_INET6 => {
                    let sin6 = &*(ifa.ifa_addr as *const libc::sockaddr_in6);
                    let ip = std::net::Ipv6Addr::from(sin6.sin6_addr.s6_addr);
                    // Skip link-local `fe80::/10` — not the tunnel IP.
                    if (ip.segments()[0] & 0xffc0) == 0xfe80 {
                        continue;
                    }
                    map.entry(name).or_default().1.push(ip.to_string());
                }
                _ => {}
            }
        }
        libc::freeifaddrs(ifap);
    }
    map
}
use std::collections::HashMap;
use std::path::PathBuf;
