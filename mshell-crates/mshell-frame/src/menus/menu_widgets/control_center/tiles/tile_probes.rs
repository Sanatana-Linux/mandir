//! Service-state probes for the control-center tiles: the pure/async helpers
//! that read live system state (battery, disk, Wi-Fi,
//! Bluetooth, audio, VPN, airplane) into the `(subtitle, is_active)`
//! shape the tile widgets render. Kept separate from the widget wiring so these I/O helpers are
//! independently reviewable; their tests live here too.

use mshell_services::{
    audio_service, battery_service, bluetooth_service, line_power_service, network_service,
};
use std::time::Duration;
use wayle_battery::types::DeviceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct DiskUsage {
    pub(super) used_bytes: u64,
    pub(super) total_bytes: u64,
}

impl DiskUsage {
    pub(super) fn format(&self) -> String {
        let used = bytes_to_gib(self.used_bytes);
        let total = bytes_to_gib(self.total_bytes);
        let pct = if self.total_bytes > 0 {
            (self.used_bytes as f64 / self.total_bytes as f64 * 100.0).round() as u64
        } else {
            0
        };
        // The percentage first: a narrow tile ellipsizes the sizes, never it.
        format!("{pct}% · {used:.0} / {total:.0} GiB")
    }
}

#[cfg(test)]
mod disk_tests {
    use super::DiskUsage;

    #[test]
    fn disk_subtitle_leads_with_the_percentage() {
        let d = DiskUsage {
            used_bytes: 182 << 30,
            total_bytes: 476 << 30,
        };
        assert_eq!(d.format(), "38% · 182 / 476 GiB");
        assert_eq!(DiskUsage::default().format(), "0% · 0 / 0 GiB");
    }
}

#[derive(Debug, Clone)]
pub(super) struct BatterySnapshot {
    pub(super) present: bool,
    pub(super) percent: u8,
    pub(super) state: DeviceState,
    pub(super) on_ac: bool,
}

impl Default for BatterySnapshot {
    fn default() -> Self {
        Self {
            present: false,
            percent: 0,
            state: DeviceState::Unknown,
            on_ac: false,
        }
    }
}

pub(super) fn read_battery() -> BatterySnapshot {
    let Some(service) = battery_service() else {
        return BatterySnapshot::default();
    };
    let dev = &service.device;
    let present = dev.is_present.get();
    if !present {
        return BatterySnapshot::default();
    }
    let percent = dev.percentage.get().round().clamp(0.0, 100.0) as u8;
    let state = dev.state.get();
    let on_ac = line_power_service()
        .map(|s| s.device.online.get())
        .unwrap_or(false);
    BatterySnapshot {
        present,
        percent,
        state,
        on_ac,
    }
}

pub(super) fn read_disk_usage() -> DiskUsage {
    use std::ffi::CString;
    use std::mem::MaybeUninit;

    let path = CString::new("/").unwrap();
    let mut stat: MaybeUninit<libc::statvfs64> = MaybeUninit::uninit();
    let rc = unsafe { libc::statvfs64(path.as_ptr(), stat.as_mut_ptr()) };
    if rc != 0 {
        return DiskUsage::default();
    }
    let s = unsafe { stat.assume_init() };
    let block = s.f_frsize;
    let total = s.f_blocks * block;
    let avail = s.f_bavail * block;
    let used = total.saturating_sub(avail);
    DiskUsage {
        used_bytes: used,
        total_bytes: total,
    }
}

pub(super) fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

// ── Mirror helpers ─────────────────────────────────────────────────────────

/// The Mirror tile's `(subtitle, is_active)`: the running `source → target`
/// pair, else why mandir refused the last request, else "Off".
pub(super) fn mirror_tile_state(s: &mshell_mandir_client::ctl::MirrorStatus) -> (String, bool) {
    if !s.supported {
        return ("Unavailable".to_string(), false);
    }
    if let Some((source, target)) = &s.active {
        return (format!("{source} \u{2192} {target}"), true);
    }
    match s.error.as_deref() {
        Some("mirroring needs two enabled outputs") => {
            ("Needs a second display".to_string(), false)
        }
        Some(_) => ("Couldn't mirror".to_string(), false),
        None => ("Off".to_string(), false),
    }
}

pub(super) async fn read_mirror_tile_state() -> (String, bool) {
    let status = tokio::task::spawn_blocking(mshell_mandir_client::ctl::mirror_status)
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    mirror_tile_state(&status)
}

/// Toggle mirroring (laptop panel onto the external display), settle
/// briefly, then re-probe.
pub(super) async fn toggle_mirror_and_probe() -> (String, bool) {
    if let Err(e) =
        mshell_mandir_client::ctl::dispatch_async("toggle_mirror".into(), Vec::new()).await
    {
        tracing::warn!(error = %e, "mirror toggle failed");
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
    read_mirror_tile_state().await
}

// ── Expandable-tile subtitle / state helpers ─────────────────────────────────

/// Returns (subtitle, is_connected). Connected = has an SSID.
pub(super) fn read_wifi_state() -> (String, bool) {
    let Some(network) = network_service() else {
        return (String::new(), false);
    };
    if let Some(wifi) = network.wifi.get() {
        if let Some(ssid) = wifi.ssid.get() {
            return (ssid, true);
        }
        if wifi.enabled.get() {
            return ("Not connected".to_string(), false);
        }
        return ("Off".to_string(), false);
    }
    ("Unavailable".to_string(), false)
}

/// Returns (subtitle, is_connected). Connected = at least one device connected.
pub(super) fn read_bt_state() -> (String, bool) {
    let Some(bt) = bluetooth_service() else {
        return ("Unavailable".to_string(), false);
    };
    if !bt.available.get() {
        return ("Unavailable".to_string(), false);
    }
    if !bt.enabled.get() {
        return ("Off".to_string(), false);
    }
    let devices = bt.devices.get();
    let connected: Vec<_> = devices.iter().filter(|d| d.connected.get()).collect();
    match connected.len() {
        0 => ("On · no devices".to_string(), false),
        1 => (connected[0].alias.get(), true),
        n => (format!("{n} connected"), true),
    }
}

pub(super) fn read_audio_out_subtitle() -> String {
    if let Some(dev) = audio_service().and_then(|a| a.default_output.get()) {
        return dev.description.get();
    }
    "No device".to_string()
}

pub(super) fn read_mic_subtitle() -> String {
    if let Some(dev) = audio_service().and_then(|a| a.default_input.get()) {
        return dev.description.get();
    }
    "No device".to_string()
}

/// Returns (subtitle, is_connected). Connected = a VPN tunnel interface is up.
/// Vendor-neutral: detects OpenVPN (`tun*`), WireGuard (`wg*`, incl. Mullvad's
/// `wg*-mullvad`), NetworkManager VPNs, and PPP-based VPNs by scanning
/// `/sys/class/net` — no VPN-specific CLI. Cheap (a directory read).
pub(crate) fn read_vpn_state() -> (String, bool) {
    match vpn_interface() {
        Some(iface) => (format!("Connected · {iface}"), true),
        None => ("Off".to_string(), false),
    }
}

/// Name of the first VPN tunnel interface present, if any.
fn vpn_interface() -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir("/sys/class/net")
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            n.starts_with("tun")
                || n.starts_with("wg")
                || n.starts_with("wireguard")
                || n.starts_with("ppp")
        })
        .collect();
    names.sort();
    names.into_iter().next()
}

pub(super) fn read_airplane_state() -> (bool, bool) {
    // Airplane mode = Wi-Fi is disabled. Returns (is_airplane_on, is_wifi_available).
    if let Some(wifi) = network_service().and_then(|n| n.wifi.get()) {
        let enabled = wifi.enabled.get();
        // Airplane mode is "on" when Wi-Fi is disabled
        (!enabled, true)
    } else {
        (false, false)
    }
}

#[cfg(test)]
mod tests {
    use super::mirror_tile_state;
    #[test]
    fn mirror_tile_shows_the_pair_the_refusal_or_off() {
        use mshell_mandir_client::ctl::MirrorStatus;
        let on = MirrorStatus {
            active: Some(("eDP-1".into(), "DP-3".into())),
            error: None,
            supported: true,
        };
        assert_eq!(
            mirror_tile_state(&on),
            ("eDP-1 \u{2192} DP-3".to_string(), true)
        );
        let refused = MirrorStatus {
            active: None,
            error: Some("mirroring needs two enabled outputs".into()),
            supported: true,
        };
        assert_eq!(
            mirror_tile_state(&refused),
            ("Needs a second display".to_string(), false)
        );
        let idle = MirrorStatus {
            supported: true,
            ..Default::default()
        };
        assert_eq!(mirror_tile_state(&idle), ("Off".to_string(), false));
        assert_eq!(
            mirror_tile_state(&MirrorStatus::default()),
            ("Unavailable".to_string(), false)
        );
    }
}
