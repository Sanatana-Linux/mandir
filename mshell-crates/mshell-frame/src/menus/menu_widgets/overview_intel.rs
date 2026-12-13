//! Dashboard "Overview Intelligence" tile — top-of-left-column
//! summary that reads what's happening right now and surfaces
//! the few things worth knowing without making the user open
//! anything else.
//!
//! The widget pulls from data sources mshell already wires:
//!   - unread notifications — what arrived since the centre was last
//!     opened (`crate::notification_unread`), not the stored history
//!   - battery_service().device — % + state
//!   - local OffsetDateTime — today's weekday + month-day
//!
//! Each piece of intel surfaces as a single line in a vertical
//! stack. When there's nothing urgent the widget collapses to a
//! quiet "Nothing urgent" message + the date header so the card
//! still has visual weight at the top of the column.
//!
//! Severity colouring matches the cpu-dashboard / system-status
//! tiles: warn (primary tint) for moderate signals, danger (error
//! red) for the actionable ones.

// relm4's `view!` binds `model` by value in these property closures,
// so the `&model` passed to the `has_any_alert` / `quiet_summary`
// helpers is required — clippy's needless_borrow fires as a false
// positive here (dropping the `&` fails to compile).
#![allow(clippy::needless_borrow)]

use mshell_common::scoped_effects::EffectScope;
use mshell_utils::battery::spawn_battery_watcher;
use mshell_utils::notifications::spawn_notifications_watcher;
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};


// Severity thresholds — kept high so the panel reads calm by
// default and only fires the alert ladder when something is
// genuinely worth a look.
const BATTERY_LOW_PERCENT: i32 = 25;
const BATTERY_CRITICAL_PERCENT: i32 = 10;

pub(crate) struct OverviewIntelModel {
    notification_count: usize,
    battery_percent: i32,
    battery_charging: bool,
    has_battery: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum OverviewIntelInput {
    Refresh,
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum OverviewIntelOutput {}

pub(crate) struct OverviewIntelInit {}

#[derive(Debug)]
pub(crate) enum OverviewIntelCommandOutput {
    NotificationsChanged,
    BatteryChanged,
}

#[relm4::component(pub)]
impl Component for OverviewIntelModel {
    type CommandOutput = OverviewIntelCommandOutput;
    type Input = OverviewIntelInput;
    type Output = OverviewIntelOutput;
    type Init = OverviewIntelInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "overview-intel-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
            set_spacing: 4,

            // Card title — a quiet tonal caption gives the tile an
            // identity at the top of the column. (The *date* header
            // was dropped earlier to avoid duplicating the Clock
            // hero above; a label header is a different thing and
            // anchors the card.)
            gtk::Label {
                add_css_class: "overview-intel-header",
                set_label: "At a glance",
                set_halign: gtk::Align::Start,
            },

            // ── Notifications line ──────────────────────────────
            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,
                set_halign: gtk::Align::Start,
                #[watch]
                set_visible: model.notification_count > 0,

                gtk::Label {
                    #[watch]
                    set_css_classes: &[
                        "overview-intel-dot",
                        if model.notification_count > 0 { "warn" } else { "calm" },
                    ],
                    set_label: "●",
                },
                gtk::Label {
                    #[watch]
                    set_css_classes: &[
                        "overview-intel-line",
                        if model.notification_count > 0 { "warn" } else { "calm" },
                    ],
                    #[watch]
                    set_label: &notification_line(model.notification_count),
                    set_halign: gtk::Align::Start,
                },
            },

            // ── Battery line ────────────────────────────────────
            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,
                set_halign: gtk::Align::Start,
                #[watch]
                set_visible: model.has_battery
                    && !model.battery_charging
                    && model.battery_percent <= BATTERY_LOW_PERCENT,

                gtk::Label {
                    #[watch]
                    set_css_classes: &[
                        "overview-intel-dot",
                        battery_severity(model.battery_percent, model.battery_charging),
                    ],
                    set_label: "●",
                },
                gtk::Label {
                    #[watch]
                    set_css_classes: &[
                        "overview-intel-line",
                        battery_severity(model.battery_percent, model.battery_charging),
                    ],
                    #[watch]
                    set_label: &format!(
                        "Battery {}% — {}",
                        model.battery_percent,
                        if model.battery_percent <= BATTERY_CRITICAL_PERCENT {
                            "plug in soon"
                        } else {
                            "running low"
                        }
                    ),
                    set_halign: gtk::Align::Start,
                },
            },

            // ── Quiet fallback ─────────────────────────────────
            //
            // Shown only when every alert is hidden — keeps the card
            // from collapsing to an empty rectangle on a quiet system.
            gtk::Label {
                add_css_class: "overview-intel-quiet",
                #[watch]
                set_visible: !has_any_alert(&model),
                #[watch]
                set_label: &quiet_summary(&model),
                set_halign: gtk::Align::Start,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_notifications_watcher(&sender, || OverviewIntelCommandOutput::NotificationsChanged);
        // …and when the centre is opened (the read line moves).
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let mut rx = crate::notification_unread::changes();
                    while rx.changed().await.is_ok() {
                        if out
                            .send(OverviewIntelCommandOutput::NotificationsChanged)
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });
        spawn_battery_watcher(&sender, || OverviewIntelCommandOutput::BatteryChanged);

        let battery = mshell_services::battery_reading();
        let has_battery = battery.present;
        let battery_percent = battery.percentage.round().clamp(0.0, 100.0) as i32;
        let battery_charging = current_battery_charging();
        let notification_count = crate::notification_unread::unread();

        let model = OverviewIntelModel {
            notification_count,
            battery_percent,
            battery_charging,
            has_battery,
            _effects: EffectScope::new(),
        };

        let widgets = view_output!();

        let _ = root;
        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            OverviewIntelCommandOutput::NotificationsChanged
            | OverviewIntelCommandOutput::BatteryChanged => {
                sender.input(OverviewIntelInput::Refresh);
            }
        }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            OverviewIntelInput::Refresh => {
                let battery = mshell_services::battery_reading();
                self.has_battery = battery.present;
                self.battery_percent = battery.percentage.round().clamp(0.0, 100.0) as i32;
                self.battery_charging = current_battery_charging();
                self.notification_count = crate::notification_unread::unread();
            }
            OverviewIntelInput::ParentRevealChanged(_visible) => {}
        }
    }
}

// ── View helpers ────────────────────────────────────────────────

fn notification_line(count: usize) -> String {
    match count {
        0 => "No new notifications".to_string(),
        1 => "1 new notification".to_string(),
        n => format!("{n} new notifications"),
    }
}

fn battery_severity(percent: i32, charging: bool) -> &'static str {
    if charging {
        "calm"
    } else if percent <= BATTERY_CRITICAL_PERCENT {
        "danger"
    } else if percent <= BATTERY_LOW_PERCENT {
        "warn"
    } else {
        "calm"
    }
}

fn has_any_alert(model: &OverviewIntelModel) -> bool {
    model.notification_count > 0
        || (model.has_battery
            && !model.battery_charging
            && model.battery_percent <= BATTERY_LOW_PERCENT)
}

fn quiet_summary(model: &OverviewIntelModel) -> String {
    let mut parts: Vec<String> = vec!["Quiet — nothing urgent".to_string()];
    if model.has_battery {
        let charge_word = if model.battery_charging {
            "charging"
        } else {
            "battery"
        };
        parts.push(format!("{}% {}", model.battery_percent, charge_word));
    }
    parts.join(" · ")
}

// ── Battery state helpers ──────────────────────────────────────
//
// Inlined rather than taking the Arc<BatteryDevice> type because
// wayle's surface exposes the device fields directly but not the
// named struct — keeping the call sites short with a fresh read.

fn current_battery_charging() -> bool {
    use mshell_services::line_power_service;
    use wayle_battery::types::DeviceState;
    let state = mshell_services::battery_reading().state;
    line_power_service()
        .map(|s| s.device.online.get())
        .unwrap_or(state == DeviceState::Charging || state == DeviceState::FullyCharged)
}
