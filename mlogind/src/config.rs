//! mlogind configuration.
//!
//! The baked defaults are `extra/config.toml`, compiled into the binary. A
//! `/etc/mlogind/config.toml` only needs the keys it overrides: it parses as
//! the `Partial*` mirror of each struct and merges over the default.

use serde::{Deserialize, Serialize};
use std::process;

/// Put one merged field back in place. Plain fields are replaced; nested
/// structs merge their own partial recursively.
macro_rules! merge_field {
    ($this:ident, $field:ident, $value:ident) => {
        $this.$field = $value
    };
    ($this:ident, $field:ident, $value:ident, $par:ty) => {
        $this.$field.merge_in_partial($value)
    };
}

/// `$field_type` is the full struct's field type; an optional second argument
/// names the partial type for a nested config struct.
macro_rules! partial_field_type {
    ($field_type:ty) => {
        $field_type
    };
    ($field_type:ty, $par_field_type:ty) => {
        $par_field_type
    };
}

macro_rules! toml_config_struct {
    ($struct_name:ident, $partial_struct_name:ident, $($field_name:ident => $field_type:ty $([$par_field_type:ty])?),+ $(,)?) => {
        #[derive(Debug, Clone, Deserialize, Serialize)]
        pub struct $struct_name {
            $(pub $field_name: $field_type,)+
        }

        #[derive(Debug, Clone, Deserialize)]
        pub struct $partial_struct_name {
            $(pub $field_name: Option<partial_field_type!($field_type $(, $par_field_type)?)>,)+
        }

        impl $struct_name {
            pub fn merge_in_partial(&mut self, partial: $partial_struct_name) {
                $(
                    if let Some($field_name) = partial.$field_name {
                        merge_field!(self, $field_name, $field_name $(, $par_field_type)?);
                    }
                )+
            }
        }
    };
}

toml_config_struct! { Config, PartialConfig,
    tty => u8,

    main_log_path => String,
    client_log_path => String,
    cache_path => String,

    do_log => bool,

    pam_service => String,

    // The unprivileged system user the greeter (mandir + mgreet) runs as. Its
    // logind session is created either way; only the setuid is conditional.
    // Empty string -> the greeter stays root. A user named here but absent
    // from /etc/passwd logs an error and refuses to start the greeter host,
    // so the GTK stack never runs as root by accident.
    greeter_user => String,
    // PAM stack used to open the greeter's logind session. Authenticates
    // nothing (pam_permit); pam_systemd in its session phase is the point.
    greeter_pam_service => String,

    system_shell => String,
    initial_path => String,

    shell_login_flag => ShellLoginFlag,

    power_controls => PowerControlConfig [PartialPowerControlConfig],

    x11 => X11Config [PartialX11Config],
    wayland => WaylandConfig [PartialWaylandConfig],

    display => DisplayConfig [PartialDisplayConfig],

    autologin => AutologinConfig [PartialAutologinConfig],
}

toml_config_struct! { PowerControlConfig, PartialPowerControlConfig,
    // Run power actions even while another user is logged in or a `block`
    // inhibitor covers them. Off: the greeter refuses, like logind does for an
    // unprivileged caller (see runner::power_guard).
    ignore_inhibitors => bool,
    base_entries => Vec<PowerControl>,
    entries => Vec<PowerControl>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PowerControl {
    pub hint: String,
    pub key: String,
    pub cmd: String,
}

toml_config_struct! { X11Config, PartialX11Config,
    x11_display => String,
    xserver_timeout_secs => u16,
    xserver_log_path => String,
    xserver_path => String,
    xauth_path => String,
    scripts_path => String,
    xsetup_path => String,
    xsessions_path => String,
}

toml_config_struct! { WaylandConfig, PartialWaylandConfig,
    scripts_path => String,
    wayland_sessions_path => String,
}

// The GUI greeter (`mgreet`) runs under a throwaway mandir compositor so a
// login card lands on every connected monitor at its own native mode.
toml_config_struct! { DisplayConfig, PartialDisplayConfig,
    // Seconds of no keyboard or pointer activity before the greeter paints
    // itself black and forgets anything typed into the password field. Any
    // key, click or movement brings it back. `0` disables it.
    blank_timeout => u16,
    // Ask the kernel for the first free VT at startup (`VT_OPENQRY`) instead
    // of taking the top-level `tty` number as-is. `tty` stays the fallback
    // when the query fails, and an explicit `--tty N` always wins. Off by
    // default: a fixed VT is the right call on a machine whose gettys are
    // laid out around it.
    dynamic_vt => bool,
    // A directory of images the greeter draws one of at random, per greeter
    // start. The runner picks the file, so the compositor wallpaper and
    // mgreet's backdrop always agree. Empty, unreadable, or holding nothing
    // decodable -> the baked blurred copy of the last user's wallpaper.
    background_dir => String,
    // Absolute path to a CSS file layered over the greeter's palette (baked
    // default, then matugen, then this). Typical content:
    // `:root { --primary: #ff5555; }` token overrides. Empty -> off.
    greeter_css => String,
    // Float the mkeys on-screen keyboard over the greeter for touch login.
    // Needs `mkeys` installed; silently skipped when it is not.
    osk => bool,
}

// Log in one user automatically, once per boot, before any greeter appears.
// Both `user` and `session` non-empty -> enabled. The session phase of
// `pam_service` must be a real login stack (logind session, loginuid); its
// auth phase is `pam_permit`, because nobody is at the keyboard to answer.
// When the autologin session ends — or fails to start — the normal greeter
// takes over, so logging out re-greets rather than looping straight back in.
toml_config_struct! { AutologinConfig, PartialAutologinConfig,
    user => String,
    session => String,
    pam_service => String,
}

impl AutologinConfig {
    /// Autologin is opt-in twice over: a user AND a session must be named.
    pub fn enabled(&self) -> bool {
        !self.user.is_empty() && !self.session.is_empty()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ShellLoginFlag {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "short")]
    Short,
    #[serde(rename = "long")]
    Long,
}

impl Default for Config {
    fn default() -> Config {
        let mut config: Config = toml::from_str(include_str!("../extra/config.toml"))
            .unwrap_or_else(|e| {
                eprintln!("Default configuration file cannot be properly parsed: {e}");
                process::exit(1);
            });
        if std::path::Path::new("/etc/NIXOS").exists() {
            config.initial_path =
                "/run/wrappers/bin:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin"
                    .into();
            config.x11.xserver_path = "/run/current-system/sw/bin/X".into();
            config.x11.xauth_path = "/run/current-system/sw/bin/xauth".into();
            config.x11.xsessions_path = "/run/current-system/sw/share/xsessions".into();
            config.wayland.wayland_sessions_path =
                "/run/current-system/sw/share/wayland-sessions".into();
        }
        config
    }
}

impl PartialConfig {
    /// Parse a config override file. Only the keys it names are filled in;
    /// [`Config::merge_in_partial`] applies them over the baked default.
    pub fn from_toml(contents: &str) -> Result<PartialConfig, toml::de::Error> {
        toml::from_str(contents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baked_config_parses_with_its_defaults() {
        let config = Config::default();
        assert_eq!(config.tty, 2);
        assert_eq!(config.greeter_user, "mlogind-greeter");
        assert_eq!(config.greeter_pam_service, "mlogind-greeter");
        assert_eq!(config.autologin.pam_service, "mlogind-autologin");
        assert_eq!(config.power_controls.base_entries.len(), 3);
        assert!(!config.power_controls.ignore_inhibitors);
        assert!(!config.display.dynamic_vt);
    }

    #[test]
    fn a_partial_config_overrides_only_the_keys_it_sets() {
        let mut config = Config::default();
        let partial = PartialConfig::from_toml(
            "pam_service = \"site-login\"\ntty = 3\n[display]\nblank_timeout = 10\n",
        )
        .expect("override parses");
        config.merge_in_partial(partial);
        assert_eq!(config.pam_service, "site-login");
        assert_eq!(config.tty, 3);
        assert_eq!(config.display.blank_timeout, 10);
        // Untouched keys keep their baked defaults.
        assert_eq!(
            config.display.dynamic_vt,
            Config::default().display.dynamic_vt
        );
        assert_eq!(config.greeter_user, "mlogind-greeter");
    }

    #[test]
    fn a_partial_power_controls_section_replaces_the_lists() {
        let mut config = Config::default();
        let partial = PartialConfig::from_toml(
            "[power_controls]\nignore_inhibitors = true\nentries = [{ hint = \"Lock\", key = \"F5\", cmd = \"loginctl lock-session\" }]\n",
        )
        .expect("override parses");
        config.merge_in_partial(partial);
        assert!(config.power_controls.ignore_inhibitors);
        assert_eq!(config.power_controls.entries.len(), 1);
        assert_eq!(config.power_controls.entries[0].hint, "Lock");
        // The base entries were not mentioned, so they survive.
        assert_eq!(config.power_controls.base_entries.len(), 3);
    }

    #[test]
    fn a_config_that_is_not_toml_is_an_error() {
        assert!(PartialConfig::from_toml("tty = = 2").is_err());
    }
}
