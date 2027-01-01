//! The mdash dashboard component (`MenuWidget::Dashboard`).
//!
//! One header, one status strip, a segmented tab switch and a `gtk::Stack`
//! of the tabs: the width is fixed, the height follows the active tab (its
//! natural height) and eases on a switch. Each page sits in its own
//! scroller (marked with `list_fit`) so a too-small screen or a configured
//! `maximum_height` scrolls inside the tab, never the header.
//!
//! The clock and status strip update while the menu is open. Today contains
//! only the calendar and weather; Tools contains menu launchers.

use super::card::GAP;
use super::header::{Header, HeaderEvent, datetime_line};
use super::strip::{Strip, StripState};
use super::tab_state::{self, TabRequest};
use super::today::TodayTab;
use super::tools::{ToolTarget, ToolsTab};
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::frame::MenuId;
use crate::menus::list_fit::mark_menu_list;
use crate::menus::menu_widgets::panel_header::greeting_text;
use chrono::{Local, NaiveDateTime};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, GeneralStoreFields};
use mshell_config::schema::dashboard::{DashboardConfig, DashboardTab};
use mshell_utils::session::run_session_action;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;

/// The tab switch: crossfade + height interpolation (`--motion-medium`).
const TAB_TRANSITION_MS: u32 = 200;

pub(crate) struct DashboardInit {
    pub(crate) config: DashboardConfig,
    /// Tests can construct the page without starting service watchers.
    pub(crate) live: bool,
}

#[derive(Debug)]
pub(crate) enum DashboardInput {
    ParentRevealChanged(bool),
    /// A segment / key picked tab `i` (index into the shown tabs).
    Select(usize),
    Key(tab_state::TabKey),
    /// `mshellctl menu mdash <tab>`; `was_open` = mdash was on screen.
    Request {
        tab: DashboardTab,
        was_open: bool,
    },
    /// The 1 s clock tick while open.
    Tick,
    Header(HeaderEvent),
    OpenMenu(MenuId),
}

#[derive(Debug)]
pub(crate) enum DashboardOutput {
    /// Close mdash and open this menu.
    OpenMenu(MenuId),
    /// Close mdash.
    CloseMenu,
}

#[derive(Debug)]
pub(crate) enum DashboardCommand {
    WeatherChanged,
}

pub(crate) struct DashboardModel {
    tabs: Vec<DashboardTab>,
    current: usize,
    revealed: bool,
    live: bool,
    stack: gtk::Stack,
    segmented: Segmented,
    header: Header,
    strip: Strip,
    strip_state: StripState,
    today: Option<TodayTab>,
    /// Kept alive with the page it built.
    _tools: Option<ToolsTab>,
    clock: Option<glib::SourceId>,
    ticks: u32,
}

impl DashboardModel {
    fn now(&self) -> NaiveDateTime {
        Local::now().naive_local()
    }

    fn current_tab(&self) -> DashboardTab {
        self.tabs[self.current]
    }

    fn select(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let changed = i != self.current;
        self.current = i;
        self.segmented.set_active(i);
        self.stack.set_visible_child_name(self.tabs[i].token());
        if changed && self.live {
            tab_state::remember(self.tabs[i]);
        }
    }

    fn refresh_header(&self) {
        let now = self.now();
        let h24 = if self.live {
            config_manager()
                .config()
                .general()
                .clock_format_24_h()
                .get_untracked()
        } else {
            true
        };
        self.header
            .set_time(&greeting_text(), &datetime_line(now, h24));
    }

    /// Update the calendar date and refresh current weather.
    fn refresh_today(&self) {
        let Some(today) = &self.today else {
            return;
        };
        today.calendar.follow_today(self.now().date());
        if !self.live {
            return;
        }
        apply_weather(today, self.now());
    }

    fn refresh_strip(&mut self) {
        if !self.live {
            self.strip.apply(&self.strip_state);
            return;
        }
        let s = &mut self.strip_state;
        let battery = mshell_services::battery_reading();
        s.battery = battery.present.then(|| {
            let charging = matches!(
                battery.state,
                wayle_battery::types::DeviceState::Charging
                    | wayle_battery::types::DeviceState::FullyCharged
            );
            (battery.percentage.round().clamp(0.0, 100.0) as u8, charging)
        });
        s.network = mshell_services::network_service().and_then(|n| {
            if let Some(ssid) = n.wifi.get().and_then(|w| w.ssid.get()) {
                return Some((ssid, "network-wireless-symbolic"));
            }
            matches!(
                n.wired.get().map(|w| w.connectivity.get()),
                Some(wayle_network::types::states::NetworkStatus::Connected)
            )
            .then(|| ("Wired".to_string(), "network-wired-symbolic"))
        });
        s.vpn = crate::menus::menu_widgets::control_center::tiles::tile_probes::read_vpn_state().1;
        s.volume = mshell_services::audio_service()
            .and_then(|a| a.default_output.get())
            .map(|d| {
                (
                    (d.volume.get().average() * 100.0).round().clamp(0.0, 150.0) as u8,
                    d.muted.get(),
                )
            });
        s.weather = mshell_services::weather_service()
            .weather
            .get()
            .map(|w| weather_chip(&w));
        s.unread = crate::notification_unread::unread();
        self.strip.apply(&self.strip_state);
    }

    fn start_clock(&mut self, sender: &ComponentSender<Self>) {
        if self.clock.is_none() {
            let s = sender.clone();
            self.clock = Some(glib::timeout_add_local(Duration::from_secs(1), move || {
                s.input(DashboardInput::Tick);
                glib::ControlFlow::Continue
            }));
        }
    }

    fn stop_clock(&mut self) {
        if let Some(id) = self.clock.take() {
            id.remove();
        }
    }
}

/// A widget that takes typed text (an entry's inner text, a text view):
/// Tab and digits belong to it.
fn is_text_entry(w: &gtk::Widget) -> bool {
    use gtk::prelude::Cast;
    w.downcast_ref::<gtk::Text>().is_some()
        || w.downcast_ref::<gtk::TextView>().is_some()
        || w.downcast_ref::<gtk::Entry>().is_some()
}

fn weather_chip(w: &wayle_weather::Weather) -> (String, &'static str) {
    let unit = wayle_weather::TemperatureUnit::from(
        config_manager()
            .config()
            .general()
            .temperature_unit()
            .get_untracked(),
    );
    (
        super::today::weather::degrees(&w.current.temperature, &unit),
        mshell_utils::weather::get_weather_icon_name(&w.current.condition, w.current.is_day),
    )
}

fn apply_weather(today: &TodayTab, now: NaiveDateTime) {
    let weather = mshell_services::weather_service()
        .weather
        .get()
        .map(|arc| (*arc).clone())
        .or_else(mshell_utils::weather::load_weather_cache);
    let config = config_manager().config();
    let unit = wayle_weather::TemperatureUnit::from(
        config.clone().general().temperature_unit().get_untracked(),
    );
    let h24 = config.general().clock_format_24_h().get_untracked();
    today.weather.apply(weather.as_ref(), &unit, h24, now);
}

/// Wrap a tab page in its own scroller: the page scrolls inside the tab
/// when the screen (or `maximum_height`) is too small.
fn page(child: &impl gtk::prelude::IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let sw = gtk::ScrolledWindow::new();
    sw.add_css_class("mdash-page");
    sw.set_hscrollbar_policy(gtk::PolicyType::Never);
    sw.set_vscrollbar_policy(gtk::PolicyType::Automatic);
    sw.set_propagate_natural_height(true);
    sw.set_child(Some(child));
    // No built-in cap: the page is as tall as its content until the
    // menu's height setting (or the screen) bounds it.
    mark_menu_list(&sw, 4000);
    sw
}

impl Component for DashboardModel {
    type CommandOutput = DashboardCommand;
    type Input = DashboardInput;
    type Output = DashboardOutput;
    type Init = DashboardInit;
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, GAP);
        root.add_css_class("mdash-dashboard");
        root
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let live = params.live;
        let shown = params.config.visible_tabs();
        let tabs: Vec<DashboardTab> = shown.iter().map(|t| t.tab).collect();
        let remembered = if live {
            tab_state::read_remembered(&tab_state::state_path())
        } else {
            None
        };
        let current = tab_state::initial_index(&tabs, remembered);

        let s = sender.clone();
        let header = Header::new(move |e| s.input(DashboardInput::Header(e)));
        root.append(&header.root);
        let s = sender.clone();
        let strip = Strip::new(move |id| s.input(DashboardInput::OpenMenu(id)));
        root.append(&strip.root);

        let labels: Vec<&str> = tabs.iter().map(|t| t.label()).collect();
        let s = sender.clone();
        let segmented = Segmented::new(&labels, current, SegmentedStyle::Capsule, move |i| {
            s.input(DashboardInput::Select(i))
        });
        segmented.root().add_css_class("mdash-tabs");
        for (b, tab) in segmented.buttons().iter().zip(&tabs) {
            b.set_tooltip_text(Some(&format!(
                "{} ({})",
                tab.label(),
                tabs.iter().position(|t| t == tab).map_or(0, |i| i + 1)
            )));
        }
        segmented.root().set_visible(tabs.len() > 1);
        root.append(segmented.root());

        // Width is shared; height follows the active tab (each tab at its
        // natural height — nothing stretched to match a taller one), and
        // the switch eases the panel to the new height under a short
        // crossfade.
        let stack = gtk::Stack::new();
        stack.add_css_class("mdash-stack");
        stack.set_hhomogeneous(true);
        stack.set_vhomogeneous(false);
        stack.set_interpolate_size(true);
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        stack.set_transition_duration(TAB_TRANSITION_MS);

        let open = {
            let s = sender.clone();
            move |id: MenuId| s.input(DashboardInput::OpenMenu(id))
        };
        let (mut today, mut tools) = (None, None);
        if live {
            mshell_utils::weather::spawn_weather_watcher(&sender, || {
                DashboardCommand::WeatherChanged
            });
        }
        for cfg in &shown {
            let widget: gtk::Widget = match cfg.tab {
                DashboardTab::Today => {
                    let t = TodayTab::new(cfg);
                    let w = t.root.clone().into();
                    today = Some(t);
                    w
                }
                DashboardTab::Controls | DashboardTab::System => continue,
                DashboardTab::Tools => {
                    let s = sender.clone();
                    let t = ToolsTab::new(move |target| match target {
                        ToolTarget::Menu(id) => s.input(DashboardInput::OpenMenu(id)),
                        ToolTarget::Settings => mshell_settings::open_settings(),
                    });
                    let w = t.root.clone().into();
                    tools = Some(t);
                    w
                }
            };
            stack.add_named(&page(&widget), Some(cfg.tab.token()));
        }
        stack.set_visible_child_name(tabs[current].token());
        root.append(&stack);

        // Tab / Shift+Tab, 1–9, Ctrl+Tab / Ctrl+Shift+Tab. Capture phase,
        // so a focused button or tile can't swallow Tab; a focused text
        // entry keeps Tab and its digits (see `tab_state::key_action`).
        let keys = gtk::EventControllerKey::new();
        gtk::prelude::EventControllerExt::set_propagation_phase(
            &keys,
            gtk::PropagationPhase::Capture,
        );
        let s = sender.clone();
        let dash = root.clone();
        let has_multiple_tabs = tabs.len() > 1;
        keys.connect_key_pressed(move |_, key, _, state| {
            if !has_multiple_tabs {
                return glib::Propagation::Proceed;
            }
            let Some(window) = dash.root() else {
                return glib::Propagation::Proceed;
            };
            let focus = gtk::prelude::RootExt::focus(&window);
            let in_text = focus.as_ref().is_some_and(is_text_entry);
            match tab_state::key_action(key, state, in_text) {
                tab_state::KeyAction::Tab(k) => {
                    s.input(DashboardInput::Key(k));
                    glib::Propagation::Stop
                }
                tab_state::KeyAction::LeaveEntry => {
                    // Focus the dashboard's first control (the header):
                    // keys reach this controller again, Tab cycles tabs.
                    gtk::prelude::RootExt::set_focus(&window, None::<&gtk::Widget>);
                    dash.child_focus(gtk::DirectionType::TabForward);
                    glib::Propagation::Stop
                }
                tab_state::KeyAction::Pass => glib::Propagation::Proceed,
            }
        });
        root.add_controller(keys);

        let model = DashboardModel {
            tabs,
            current,
            revealed: false,
            live,
            stack,
            segmented,
            header,
            strip,
            strip_state: StripState::default(),
            today,
            _tools: tools,
            clock: None,
            ticks: 0,
        };
        model.refresh_header();
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            DashboardInput::ParentRevealChanged(open) => {
                self.revealed = open;
                if open {
                    self.start_clock(&sender);
                    self.refresh_header();
                    self.refresh_strip();
                    if self.current_tab() == DashboardTab::Today {
                        self.refresh_today();
                    }
                } else {
                    self.stop_clock();
                }
            }
            DashboardInput::Select(i) => self.select(i),
            DashboardInput::Key(k) => {
                if let Some(i) = tab_state::apply_key(k, self.tabs.len(), self.current) {
                    self.select(i);
                }
            }
            DashboardInput::Request { tab, was_open } => {
                match tab_state::request(&self.tabs, self.current, tab, was_open) {
                    TabRequest::Show(i) => self.select(i),
                    TabRequest::Close => {
                        let _ = sender.output(DashboardOutput::CloseMenu);
                    }
                    TabRequest::Ignore => {}
                }
            }
            DashboardInput::Tick => {
                self.ticks = self.ticks.wrapping_add(1);
                self.refresh_header();
                if self.current_tab() == DashboardTab::Today {
                    if let Some(today) = &self.today {
                        today.calendar.follow_today(self.now().date());
                    }
                }
                if self.ticks.is_multiple_of(5) {
                    self.refresh_strip();
                }
            }
            DashboardInput::Header(HeaderEvent::Settings) => mshell_settings::open_settings(),
            DashboardInput::Header(HeaderEvent::Session(action)) => {
                // Close first so a lock screen / logout isn't drawn over
                // an open dashboard.
                let _ = sender.output(DashboardOutput::CloseMenu);
                if self.live {
                    glib::idle_add_local_once(move || run_session_action(action));
                }
            }
            DashboardInput::OpenMenu(id) => {
                let _ = sender.output(DashboardOutput::OpenMenu(id));
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            DashboardCommand::WeatherChanged => {
                if let Some(today) = &self.today
                    && self.revealed
                {
                    apply_weather(today, self.now());
                }
            }
        }
    }
}

impl Drop for DashboardModel {
    fn drop(&mut self) {
        self.stop_clock();
    }
}

impl std::fmt::Debug for DashboardModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DashboardModel")
            .field("tabs", &self.tabs)
            .field("current", &self.current)
            .finish()
    }
}
