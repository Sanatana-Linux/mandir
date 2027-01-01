use mshell_services::{battery_service, line_power_service, power_profile_service};
use reactive_graph::traits::Get;
use wayle_battery::types::DeviceState;
use wayle_power_profiles::types::profile::PowerProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Profile {
    PowerSaver,
    Balanced,
    Performance,
    Unknown,
}

impl Profile {
    pub(crate) fn from_wayle(p: &PowerProfile) -> Self {
        match p {
            PowerProfile::PowerSaver => Profile::PowerSaver,
            PowerProfile::Balanced => Profile::Balanced,
            PowerProfile::Performance => Profile::Performance,
            PowerProfile::Unknown => Profile::Unknown,
        }
    }

    /// The wayle `PowerProfile` this maps to — used to drive
    /// `PowerProfilesService::set_active_profile`.
    pub(crate) fn to_wayle(self) -> PowerProfile {
        match self {
            Profile::PowerSaver => PowerProfile::PowerSaver,
            Profile::Balanced => PowerProfile::Balanced,
            Profile::Performance => PowerProfile::Performance,
            Profile::Unknown => PowerProfile::Balanced,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Profile::PowerSaver => "Power Saver",
            Profile::Balanced => "Balanced",
            Profile::Performance => "Performance",
            Profile::Unknown => "Unknown",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Profile::PowerSaver => "power-profile-power-saver-symbolic",
            Profile::Balanced => "power-profile-balanced-symbolic",
            Profile::Performance => "power-profile-performance-symbolic",
            Profile::Unknown => "power-profile-balanced-symbolic",
        }
    }

    /// CSS state class on the bar pill / menu button:
    /// performance → red, power-saver → green, balanced → neutral.
    pub(crate) fn css_class(self) -> &'static str {
        match self {
            Profile::PowerSaver => "profile-saver",
            Profile::Balanced => "profile-balanced",
            Profile::Performance => "profile-performance",
            Profile::Unknown => "profile-unknown",
        }
    }
}

// No `Eq`: the new f64 detail fields (power draw / capacity Wh) aren't `Eq`.
// `PartialEq` is all the change-detection (`self.state != state`) needs.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PowerState {
    pub(crate) profile: Option<Profile>,
    /// "ac" / "battery" / "unknown".
    pub(crate) power_source: String,
    pub(crate) battery_available: bool,
    /// 0..=100, or None when no battery.
    pub(crate) battery_percent: Option<u8>,
    /// "Charging" / "Discharging" / "Full" / "Not charging" …
    pub(crate) battery_status: String,
    /// Battery health (UPower `capacity`, full charge vs design), 0..=100.
    pub(crate) battery_health: Option<u8>,
    /// Seconds until empty (discharging) or full (charging); `None`/0 hidden.
    pub(crate) time_remaining_secs: Option<i64>,
    /// `true` when `time_remaining_secs` counts up to full (charging).
    pub(crate) time_to_full: bool,
    /// Instantaneous power draw / charge rate in watts (UPower `energy_rate`).
    pub(crate) power_draw_w: Option<f64>,
    /// Present full-charge capacity in watt-hours (UPower `energy_full`).
    pub(crate) energy_full_wh: Option<f64>,
    /// Charge cycle count, when the firmware reports it.
    pub(crate) charge_cycles: Option<i32>,
    /// Battery charge limit (end threshold, %) via the kernel
    /// `charge_control_end_threshold` sysfs (thinkpad_acpi / generic).
    /// `None` = the platform doesn't expose one.
    pub(crate) charge_limit: Option<u8>,
    pub(crate) error: Option<String>,
}

pub(crate) fn read_power_state() -> PowerState {
    let mut state = PowerState::default();

    if let Some(svc) = power_profile_service() {
        let profile = svc.power_profiles.active_profile.get();
        state.profile = Some(Profile::from_wayle(&profile));
    }

    let dev_state = mshell_services::battery_reading().state;
    // No UPower: no battery section.
    if let Some(battery) = battery_service().map(|b| b.device.clone())
        && battery.is_present.get()
    {
        state.battery_available = true;
        state.battery_percent = Some(battery.percentage.get().round().clamp(0.0, 100.0) as u8);
        state.battery_status = match dev_state {
            DeviceState::Charging => "Charging",
            DeviceState::Discharging => "Discharging",
            DeviceState::FullyCharged => "Full",
            DeviceState::Empty => "Empty",
            DeviceState::PendingCharge => "Not charging",
            DeviceState::PendingDischarge => "Not charging",
            DeviceState::Unknown => "",
        }
        .to_string();

        // Detail stats (shown in the power menu). Each is hidden when the
        // firmware reports nothing useful (0 / unknown).
        let health = battery.capacity.get();
        if health > 0.0 {
            state.battery_health = Some(health.round().clamp(0.0, 100.0) as u8);
        }
        let rate = battery.energy_rate.get();
        if rate > 0.01 {
            state.power_draw_w = Some(rate);
        }
        let full = battery.energy_full.get();
        if full > 0.0 {
            state.energy_full_wh = Some(full);
        }
        let cycles = battery.charge_cycles.get();
        if cycles > 0 {
            state.charge_cycles = Some(cycles);
        }
        match dev_state {
            DeviceState::Charging => {
                let t = battery.time_to_full.get();
                if t > 0 {
                    state.time_remaining_secs = Some(t);
                    state.time_to_full = true;
                }
            }
            DeviceState::Discharging => {
                let t = battery.time_to_empty.get();
                if t > 0 {
                    state.time_remaining_secs = Some(t);
                }
            }
            _ => {}
        }
    }

    // The line-power adapter is the direct "plugged in" signal;
    // fall back to the UPower device state when there's no
    // line-power device.
    let on_ac = line_power_service()
        .map(|s| s.device.online.get())
        .unwrap_or(dev_state == DeviceState::Charging || dev_state == DeviceState::FullyCharged);
    state.power_source = if on_ac {
        "ac".to_string()
    } else if state.battery_available {
        "battery".to_string()
    } else {
        "unknown".to_string()
    };

    state.charge_limit = read_charge_limit();

    state
}

/// Path to the battery's charge-limit (end threshold) sysfs file, if the
/// platform exposes one (`thinkpad_acpi` and the generic power-supply driver
/// both publish `charge_control_end_threshold`). World-readable; writing it
/// needs root.
pub(crate) fn charge_limit_end_path() -> Option<std::path::PathBuf> {
    let dir = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in dir.flatten() {
        let p = entry.path().join("charge_control_end_threshold");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Current charge limit (end threshold %), or `None` when unsupported.
pub(crate) fn read_charge_limit() -> Option<u8> {
    let p = charge_limit_end_path()?;
    std::fs::read_to_string(p).ok()?.trim().parse::<u8>().ok()
}

/// The `pkexec` argv setting the charge limit: the helper's fixed
/// `charge-limit` verb, which finds the batteries' sysfs thresholds
/// itself (end = the limit, start 5 below it, in the order ThinkPad's
/// EC accepts). Clamped to the menu's 20–100 range.
pub(crate) fn charge_limit_argv(limit: u8) -> Vec<String> {
    let limit = limit.clamp(20, 100);
    mshell_privileged::lossy(&mshell_privileged::Request::ChargeLimit { limit }.argv())
}

/// Set the charge limit as root through `pkexec mshell-privileged
/// charge-limit` (the sysfs files are root-owned, so the polkit agent
/// prompts). `Err` carries the user-facing reason.
pub(crate) async fn set_charge_limit(limit: u8) -> Result<(), String> {
    if !mshell_privileged::installed() {
        return Err(mshell_privileged::MISSING.to_string());
    }
    let out = tokio::process::Command::new("pkexec")
        .args(charge_limit_argv(limit))
        .output()
        .await
        .map_err(|e| format!("pkexec unavailable: {e}"))?;
    crate::menus::menu_widgets::cpu_dashboard::pkexec_outcome(
        out.status.code(),
        &String::from_utf8_lossy(&out.stderr),
    )
}

#[cfg(test)]
mod tests {
    use super::charge_limit_argv;

    #[test]
    fn the_charge_limit_goes_through_the_helper_with_a_fixed_argv() {
        let argv = charge_limit_argv(80);
        assert_eq!(argv, [mshell_privileged::HELPER, "charge-limit", "80"]);
        assert!(!argv.iter().any(|a| a == "sh" || a == "-c"), "no shell");
        // The menu's floor and ceiling.
        assert_eq!(charge_limit_argv(5)[2], "20");
        assert_eq!(charge_limit_argv(250)[2], "100");
    }
}
