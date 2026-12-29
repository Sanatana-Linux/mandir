//! Network bar pill — port of the noctalia `network` plugin's bar half.
//!
//! Render-only icon pill: a single connection glyph that says what kind of
//! link is up — the Wi-Fi signal-strength ladder when associated to Wi-Fi,
//! `network-wired-symbolic` when wired, and the disabled/offline glyphs when
//! there is no link. Click emits `NetworkOutput::Clicked`; the frame toggles
//! `MenuType::Network`, where the Wi-Fi list + connect / disconnect / rescan /
//! radio-toggle actions (and the live throughput graphs) live.
//!
//! Reactive: link state / Wi-Fi / scanned APs come from `network_service()`
//! (NetworkManager over D-Bus) — no `nmcli` polling and no per-pill
//! `/proc/net/dev` loop.

use mshell_common::WatcherToken;
use mshell_services::network_service;
use mshell_utils::network::{spawn_network_watcher, spawn_wifi_watcher, spawn_wired_watcher};
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_network::core::access_point::SecurityType;
use wayle_network::types::connectivity::ConnectionType;
use wayle_network::types::states::NetworkStatus;

/// One throughput sample — bytes/s down + up, shared with the network menu's
/// traffic graph. The pill itself only draws the connection icon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SpeedSample {
    pub(crate) down_bps: u64,
    pub(crate) up_bps: u64,
}

/// One scanned Wi-Fi network row from the NetworkManager AP list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WifiNetwork {
    pub(crate) ssid: String,
    /// 0..=100 signal percentage.
    pub(crate) signal: u8,
    /// True when the AP advertises any security (WPA/WEP/etc).
    pub(crate) secured: bool,
    /// True when this is the currently-connected network.
    pub(crate) in_use: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkKind {
    Wifi,
    Wired,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NetworkState {
    /// A NetworkManager device (wifi or wired) is present.
    pub(crate) available: bool,
    /// Wi-Fi radio on/off.
    pub(crate) wifi_enabled: bool,
    /// "full" / "limited" / "none" / "unknown".
    pub(crate) connectivity: String,
    /// Type of the active primary connection.
    pub(crate) active_kind: LinkKind,
    /// Active connection name (SSID for wifi, "Wired" for wired).
    pub(crate) active_name: String,
    /// Signal % of the active wifi link (0 when wired / down).
    pub(crate) active_signal: u8,
    /// Scanned networks (only meaningful when wifi_enabled).
    pub(crate) networks: Vec<WifiNetwork>,
    pub(crate) error: Option<String>,
}

impl Default for NetworkState {
    fn default() -> Self {
        Self {
            available: false,
            wifi_enabled: false,
            connectivity: "unknown".to_string(),
            active_kind: LinkKind::None,
            active_name: String::new(),
            active_signal: 0,
            networks: Vec::new(),
            error: None,
        }
    }
}

#[derive(Debug)]
pub(crate) struct NetworkModel {
    state: NetworkState,
    wifi_watcher_token: WatcherToken,
    wired_watcher_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum NetworkInput {
    /// Left-click — open the menu.
    Clicked,
}

#[derive(Debug)]
pub(crate) enum NetworkOutput {
    Clicked,
}

pub(crate) struct NetworkInit {}

#[derive(Debug)]
pub(crate) enum NetworkCommandOutput {
    /// Link / Wi-Fi / AP state changed (a D-Bus watcher fired).
    NetworkChanged,
    /// The Wi-Fi device was (un)plugged — re-arm its sub-watcher.
    WifiChanged,
    /// The wired device was (un)plugged — re-arm its sub-watcher.
    WiredChanged,
}

#[relm4::component(pub)]
impl Component for NetworkModel {
    type CommandOutput = NetworkCommandOutput;
    type Input = NetworkInput;
    type Output = NetworkOutput;
    type Init = NetworkInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["ok-button-surface", "ok-bar-widget", "network-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,
            set_has_tooltip: true,

            #[name="button"]
            gtk::Button {
                set_css_classes: &["ok-button-flat"],
                set_hexpand: true,
                set_vexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(NetworkInput::Clicked);
                },

                // One glyph: Wi-Fi signal-strength ladder while associated
                // over wireless, the wired glyph on Ethernet, and the
                // offline/disabled states otherwise. No throughput text.
                #[name="image"]
                gtk::Image {
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                },
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // Reactive link / Wi-Fi state — NetworkManager over D-Bus,
        // no polling.
        spawn_network_watcher(
            &sender,
            || NetworkCommandOutput::NetworkChanged,
            || NetworkCommandOutput::WifiChanged,
            || NetworkCommandOutput::WiredChanged,
        );

        let mut model = NetworkModel {
            state: read_network_state(),
            wifi_watcher_token: WatcherToken::new(),
            wired_watcher_token: WatcherToken::new(),
        };
        // Arm the per-device sub-watchers for whatever's already
        // present (the top-level watcher only re-fires on
        // hot-plug).
        let wifi_token = model.wifi_watcher_token.reset();
        spawn_wifi_watcher(&sender, wifi_token, || NetworkCommandOutput::NetworkChanged);
        let wired_token = model.wired_watcher_token.reset();
        spawn_wired_watcher(&sender, wired_token, || {
            NetworkCommandOutput::NetworkChanged
        });

        let widgets = view_output!();
        apply_visual(&widgets.image, &root, &model.state);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            NetworkInput::Clicked => {
                let _ = sender.output(NetworkOutput::Clicked);
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            NetworkCommandOutput::NetworkChanged => {
                self.state = read_network_state();
            }
            NetworkCommandOutput::WifiChanged => {
                let token = self.wifi_watcher_token.reset();
                spawn_wifi_watcher(&sender, token, || NetworkCommandOutput::NetworkChanged);
                self.state = read_network_state();
            }
            NetworkCommandOutput::WiredChanged => {
                let token = self.wired_watcher_token.reset();
                spawn_wired_watcher(&sender, token, || NetworkCommandOutput::NetworkChanged);
                self.state = read_network_state();
            }
        }
        apply_visual(&widgets.image, root, &self.state);
    }
}

/// Map a signal % to one of the 5 `network-wireless-signal-*`
/// glyphs that ship in the bundled MandirMaterial set.
pub(crate) fn wifi_signal_icon(signal: u8) -> &'static str {
    match signal {
        0 => "network-wireless-signal-none-symbolic",
        1..=25 => "network-wireless-signal-weak-symbolic",
        26..=50 => "network-wireless-signal-ok-symbolic",
        51..=75 => "network-wireless-signal-good-symbolic",
        _ => "network-wireless-signal-excellent-symbolic",
    }
}

/// Snapshot the network state from the D-Bus-backed
/// `network_service()`. Exposed `pub(crate)` so the menu widget
/// reuses it.
pub(crate) fn read_network_state() -> NetworkState {
    // No NetworkManager: `available` stays false and the pill hides.
    let Some(net) = network_service() else {
        return NetworkState::default();
    };
    let mut state = NetworkState::default();

    let wifi = net.wifi.get();
    let wired = net.wired.get();
    state.available = wifi.is_some() || wired.is_some();

    if let Some(w) = &wifi {
        state.wifi_enabled = w.enabled.get();
    }

    let conn_str = |s: NetworkStatus| match s {
        NetworkStatus::Connected => "full",
        NetworkStatus::Connecting => "limited",
        NetworkStatus::Disconnected => "none",
    };

    let wired_connected = wired
        .as_ref()
        .map(|w| w.connectivity.get() == NetworkStatus::Connected)
        .unwrap_or(false);
    let wifi_connected = wifi
        .as_ref()
        .map(|w| w.connectivity.get() == NetworkStatus::Connected)
        .unwrap_or(false);

    state.active_kind = active_link_kind(net.primary.get(), wifi_connected, wired_connected);

    match state.active_kind {
        LinkKind::Wifi => {
            if let Some(w) = &wifi {
                state.active_name = w.ssid.get().unwrap_or_default();
                state.active_signal = w.strength.get().unwrap_or(0);
                state.connectivity = conn_str(w.connectivity.get()).to_string();
            }
        }
        LinkKind::Wired => {
            state.active_name = "Wired".to_string();
            if let Some(w) = &wired {
                state.connectivity = conn_str(w.connectivity.get()).to_string();
            }
        }
        LinkKind::None => {
            state.connectivity = "none".to_string();
        }
    }

    // Scanned APs — dedup by SSID, strongest first.
    if let Some(w) = &wifi {
        let current = w.ssid.get();
        let mut seen: Vec<String> = Vec::new();
        for ap in w.access_points.get() {
            let ssid = ap.ssid.get().to_string_lossy();
            if ssid.is_empty() || seen.contains(&ssid) {
                continue;
            }
            seen.push(ssid.clone());
            state.networks.push(WifiNetwork {
                in_use: current.as_deref() == Some(ssid.as_str()),
                ssid,
                signal: ap.strength.get(),
                secured: !matches!(ap.security.get(), SecurityType::None),
            });
        }
        state.networks.sort_by_key(|n| std::cmp::Reverse(n.signal));
    }

    state
}

fn active_link_kind(
    primary: ConnectionType,
    wifi_connected: bool,
    wired_connected: bool,
) -> LinkKind {
    // The applet represents the available Wi-Fi link when both radios are
    // connected; NetworkManager's primary route may be Ethernet in that case.
    if wifi_connected {
        LinkKind::Wifi
    } else if wired_connected {
        LinkKind::Wired
    } else {
        match primary {
            ConnectionType::Wired => LinkKind::Wired,
            ConnectionType::Wifi => LinkKind::Wifi,
            _ => LinkKind::None,
        }
    }
}

fn apply_visual(image: &gtk::Image, root: &gtk::Box, s: &NetworkState) {
    let icon = if !s.available {
        "network-wired-disconnected-symbolic"
    } else {
        match s.active_kind {
            LinkKind::Wired => "network-wired-symbolic",
            LinkKind::Wifi => wifi_signal_icon(s.active_signal),
            LinkKind::None => {
                if s.wifi_enabled {
                    "network-wireless-offline-symbolic"
                } else {
                    "network-wireless-disabled-symbolic"
                }
            }
        }
    };
    image.set_icon_name(Some(icon));

    let tooltip = if let Some(err) = &s.error {
        format!("Network: {err}")
    } else {
        let mut lines = Vec::with_capacity(3);
        match s.active_kind {
            LinkKind::Wifi => lines.push(format!(
                "Wi-Fi: {} ({}%)",
                if s.active_name.is_empty() {
                    "connected"
                } else {
                    &s.active_name
                },
                s.active_signal
            )),
            LinkKind::Wired => lines.push(format!(
                "Wired: {}",
                if s.active_name.is_empty() {
                    "connected"
                } else {
                    &s.active_name
                }
            )),
            LinkKind::None => lines.push(if s.wifi_enabled {
                "Network: not connected".to_string()
            } else {
                "Wi-Fi: off".to_string()
            }),
        }
        lines.push(format!("Connectivity: {}", s.connectivity));
        lines.join("\n")
    };
    root.set_tooltip_text(Some(&tooltip));

    root.remove_css_class("online");
    root.remove_css_class("offline");
    match s.active_kind {
        LinkKind::Wifi | LinkKind::Wired => root.add_css_class("online"),
        LinkKind::None => root.add_css_class("offline"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_icon_wins_when_wifi_and_wired_are_both_connected() {
        assert_eq!(
            active_link_kind(ConnectionType::Wired, true, true),
            LinkKind::Wifi
        );
    }

    #[test]
    fn connected_link_wins_over_a_stale_primary_route() {
        assert_eq!(
            active_link_kind(ConnectionType::Wired, true, false),
            LinkKind::Wifi
        );
        assert_eq!(
            active_link_kind(ConnectionType::Wifi, false, true),
            LinkKind::Wired
        );
    }

    #[test]
    fn signal_icon_buckets() {
        assert_eq!(wifi_signal_icon(0), "network-wireless-signal-none-symbolic");
        assert_eq!(
            wifi_signal_icon(10),
            "network-wireless-signal-weak-symbolic"
        );
        assert_eq!(wifi_signal_icon(40), "network-wireless-signal-ok-symbolic");
        assert_eq!(
            wifi_signal_icon(60),
            "network-wireless-signal-good-symbolic"
        );
        assert_eq!(
            wifi_signal_icon(90),
            "network-wireless-signal-excellent-symbolic"
        );
    }
}
