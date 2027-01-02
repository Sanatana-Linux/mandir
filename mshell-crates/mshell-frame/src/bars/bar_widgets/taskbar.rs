//! Awesome-style taskbar: one button per workspace, its Mandir letter on
//! the left and the icons of that workspace's windows on THIS output after
//! it, centred in the bar. Tags are shared across outputs, windows are not:
//! a window on tag 1 of eDP-1 is not listed on HDMI's tag 1. Tucked-away
//! scratchpads are left out; they pop up over everything when toggled.
//!
//! Clicking the number dispatches `viewon <monitor> <mask>`; clicking a
//! window icon toggles between focus/restore and minimize, and right-clicking
//! it opens a client-window context menu.
//! That menu is parented to the taskbar root, not the icon: as a child of
//! the icon, the icon's own click gesture claimed the menu-item clicks (so
//! no item ever activated) and every rebuild destroyed the open menu.
//! Icons resolve like the dock's: per-app override, terminal icon for a
//! terminal with a synthetic class, else the configured `app_icon_theme`.

use crate::bars::bar::{BarInput, BarType};
use crate::bars::bar_widgets::mandir_dock_item::{
    add_app_actions_to_menu, add_close_focused_to_menu, add_launch_to_menu,
    add_move_focused_client_to_menu, add_quit_to_menu, add_window_details_to_menu,
    apply_override_icon, dock_icon_override,
};
use futures::StreamExt;
use gio_unix::DesktopAppInfo;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, IconsStoreFields, ThemeStoreFields};
use mshell_mandir_client::{Address, Client};
use mshell_services::mandir_service;
use mshell_utils::app_icon::app_icon::{set_icon, set_terminal_icon};
use mshell_utils::app_info::find_app_info;
use mshell_utils::strings::truncate_string;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::gio;
use relm4::{Component, ComponentParts, ComponentSender, gtk, gtk::prelude::*};

/// The six Mandir workspaces shown in the combined taskbar.
const TAGS: i64 = 6;
const TAG_LABELS: [&str; TAGS as usize] = ["M", "A", "N", "D", "I", "R"];
pub(crate) struct TaskbarModel {
    monitor: String,
    bar_type: BarType,
    bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
    /// Survives rebuilds; the client context menu is parented here.
    root: gtk::Box,
    row: gtk::Box,
}

#[derive(Debug)]
pub(crate) enum TaskbarInput {
    Rebuild,
}

#[derive(Debug)]
pub(crate) enum TaskbarOutput {}

pub(crate) struct TaskbarInit {
    pub(crate) monitor: String,
    pub(crate) bar_type: BarType,
    pub(crate) bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
}

#[relm4::component(pub)]
impl Component for TaskbarModel {
    type CommandOutput = ();
    type Input = TaskbarInput;
    type Output = TaskbarOutput;
    type Init = TaskbarInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "taskbar-bar-widget",
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[name = "row"]
            gtk::Box {
                set_spacing: 4,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widgets = view_output!();
        let mut model = TaskbarModel {
            monitor: params.monitor,
            bar_type: params.bar_type,
            bar_sender: params.bar_sender,
            root: root.clone(),
            row: widgets.row.clone(),
        };
        model.rebuild();

        let service = mandir_service();
        let mut clients = service.clients.watch();
        let mut tags = service.monitor_tags.watch();
        // Showing / tucking a scratchpad changes no Client field the taskbar
        // reads (hidden stays true either way), so watch the chips too.
        let mut scratchpads = service.scratchpads.watch();
        let sender = sender.clone();
        relm4::spawn_local(async move {
            loop {
                tokio::select! {
                    c = clients.next() => if c.is_none() { break },
                    t = tags.next() => if t.is_none() { break },
                    s = scratchpads.next() => if s.is_none() { break },
                }
                let _ = sender.input_sender().send(TaskbarInput::Rebuild);
            }
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            TaskbarInput::Rebuild => self.rebuild(),
        }
    }
}

impl TaskbarModel {
    fn rebuild(&mut self) {
        while let Some(child) = self.row.first_child() {
            self.row.remove(&child);
        }

        let masks = crate::bars::bar_widgets::workspace_switcher::monitor_tag_state(&self.monitor);
        // One button per workspace: the workspace number, then the icons of
        // its clients on this output (awesome's taglist with clients).
        let clients = mandir_service().clients.get();
        let monitor_key = (!self.monitor.trim().is_empty())
            .then(|| mshell_mandir_client::state_json::monitor_id(&self.monitor));
        let tucked: Vec<u64> = mandir_service()
            .scratchpads
            .get()
            .iter()
            .filter(|s| !s.shown)
            .map(|s| s.id)
            .collect();
        for id in 1..=TAGS {
            let bit = 1u32 << (id - 1) as u32;
            let b = gtk::Button::new();
            b.add_css_class("taskbar-tag");
            if masks.active_mask & bit != 0 {
                b.add_css_class("taskbar-tag-active");
            } else if masks.occupied_mask & bit != 0 {
                b.add_css_class("taskbar-tag-occupied");
            }
            if masks.urgent_mask & bit != 0 {
                b.add_css_class("taskbar-tag-urgent");
            }
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 2);
            let label = gtk::Label::new(Some(TAG_LABELS[(id - 1) as usize]));
            content.append(&label);
            label.add_css_class("taskbar-workspace-label");
            for c in clients.iter().filter(|c| {
                listed_on_tag(
                    c.workspace.get().id,
                    c.monitor.get(),
                    c.address.get().mandir_id(),
                    id,
                    monitor_key,
                    &tucked,
                )
            }) {
                content.append(&client_icon(
                    c,
                    self.bar_type,
                    self.bar_sender.clone(),
                    &self.root,
                ));
            }
            b.set_child(Some(&content));

            let monitor = self.monitor.clone();
            let already_active = !workspace_click_dispatches(masks.active_mask, bit);
            b.connect_clicked(move |_| {
                if already_active {
                    return;
                }
                let mask = bit.to_string();
                if monitor.trim().is_empty() {
                    mshell_mandir_client::ctl::dispatch_detached("workspace_view", &[&mask]);
                } else {
                    mshell_mandir_client::ctl::dispatch_detached(
                        "workspace_view_on",
                        &[&monitor, &mask],
                    );
                }
            });
            self.row.append(&b);
        }
    }
}

/// One client inside its workspace button: just its app icon. A click
/// focuses/restores it or minimizes it if already focused, and is claimed so
/// the workspace button underneath does not also fire; right-click opens the
/// dock's client context menu.
fn client_icon(
    client: &Client,
    bar_type: BarType,
    bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
    root: &gtk::Box,
) -> gtk::Image {
    let class = client.class.get();
    let image = gtk::Image::new();
    apply_client_icon(&image, &class, client.is_term.get());
    image.add_css_class("taskbar-task");
    if client.hidden.get() {
        image.add_css_class("taskbar-task-hidden");
    }
    let title = client.title.get();
    image.set_tooltip_text(Some(&title));

    let id = client.address.get().mandir_id();
    let mapped = client.mapped.clone();
    let address = client.address.get();
    let left = gtk::GestureClick::new();
    left.set_button(gtk::gdk::BUTTON_PRIMARY);
    left.connect_pressed(|g, _, _, _| {
        // Claim before the containing workspace button receives the release;
        // the icon action must activate the client, not also switch the tag
        // button's workspace underneath it.
        g.set_state(gtk::EventSequenceState::Claimed);
    });
    left.connect_released(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        if let Some(id) = id {
            let focused = mandir_service()
                .focused_client
                .get()
                .is_some_and(|focused| focused.address.get() == address);
            let id = id.to_string();
            match taskbar_client_click_action(mapped.get(), focused) {
                TaskbarClientClick::Activate => {
                    mshell_mandir_client::ctl::dispatch_detached("focuswindowid", &[&id]);
                }
                TaskbarClientClick::Minimize => {
                    mshell_mandir_client::ctl::dispatch_detached("minimize", &[&id]);
                }
            }
        }
    });
    image.add_controller(left);

    let address = client.address.get();
    let right = gtk::GestureClick::new();
    right.set_button(gtk::gdk::BUTTON_SECONDARY);
    let weak = image.downgrade();
    let weak_root = root.downgrade();
    right.connect_released(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        if let (Some(image), Some(root)) = (weak.upgrade(), weak_root.upgrade()) {
            show_client_menu(
                &image,
                &root,
                &class,
                &address,
                bar_type,
                bar_sender.clone(),
            );
        }
    });
    image.add_controller(right);
    image
}

/// Whether a client belongs on workspace button `tag` of this bar: same
/// tag, same output (when the bar knows its output), and not a tucked-away
/// scratchpad. Pure so the rule is testable without GTK.
fn listed_on_tag(
    client_tag: i64,
    client_monitor: i64,
    client_id: Option<u64>,
    tag: i64,
    monitor_key: Option<i64>,
    tucked: &[u64],
) -> bool {
    client_tag == tag
        && monitor_key.is_none_or(|m| m == client_monitor)
        && !client_id.is_some_and(|id| tucked.contains(&id))
}

fn workspace_click_dispatches(active_mask: u32, bit: u32) -> bool {
    active_mask & bit == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskbarClientClick {
    Activate,
    Minimize,
}

fn taskbar_client_click_action(mapped: bool, focused: bool) -> TaskbarClientClick {
    if mapped && focused {
        TaskbarClientClick::Minimize
    } else {
        TaskbarClientClick::Activate
    }
}

/// Resolve a client's icon the way the dock does, through the configured
/// `app_icon_theme` index. The old `Image::from_gicon` went through GTK's
/// default theme, which lacks `kitty`, so terminals fell back to the
/// generic glyph.
fn apply_client_icon(image: &gtk::Image, class: &str, is_term: bool) {
    let theme = config_manager()
        .config()
        .theme()
        .icons()
        .app_icon_theme()
        .get_untracked();
    if let Some(icon) = dock_icon_override(class) {
        apply_override_icon(image, &icon, &theme);
        return;
    }
    let color_theme = config_manager().config().theme().theme().get_untracked();
    let filter = config_manager()
        .config()
        .theme()
        .icons()
        .apply_theme_filter()
        .get_untracked();
    let filter_strength = config_manager()
        .config()
        .theme()
        .icons()
        .filter_strength()
        .get_untracked()
        .get();
    let mono = config_manager()
        .config()
        .theme()
        .icons()
        .monochrome_strength()
        .get_untracked()
        .get();
    let contrast = config_manager()
        .config()
        .theme()
        .icons()
        .contrast_strength()
        .get_untracked()
        .get();
    let app_info = find_app_info(class);
    let terminal = is_term || class.to_ascii_lowercase().contains("terminal");
    if app_info.is_none() && terminal {
        set_terminal_icon(
            image,
            theme,
            &color_theme,
            filter,
            filter_strength,
            mono,
            contrast,
        );
    } else {
        set_icon(
            &app_info,
            &Some(class.to_string()),
            image,
            theme,
            &color_theme,
            filter,
            filter_strength,
            mono,
            contrast,
        );
    }
}

/// Pop up window controls for this client, with app actions kept separate
/// from dock pinning because the taskbar item represents a window, not an app.
pub(crate) fn show_client_menu(
    anchor: &gtk::Image,
    root: &gtk::Box,
    class: &str,
    address: &Address,
    bar_type: BarType,
    bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
) {
    let app_info: Option<DesktopAppInfo> = find_app_info(class);
    let action_group = gio::SimpleActionGroup::new();
    let menu = gio::Menu::new();
    let menu_title = app_info
        .as_ref()
        .map(|app| truncate_string(&app.name(), 25));

    let details = gio::Menu::new();
    add_window_details_to_menu(&details, &action_group, class);
    menu.append_section(menu_title.as_deref(), &details);

    let clients = mandir_service().clients.get();
    if let Some(client) = clients
        .iter()
        .find(|c| c.class.get() == class && c.address.get() == *address)
    {
        let window_section = gio::Menu::new();
        let id = client.address.get().mandir_id().map(|id| id.to_string());
        if let Some(id) = id {
            add_client_window_action(&window_section, &action_group, "Minimize", "minimize", &id);
            add_client_window_action(
                &window_section,
                &action_group,
                "Fullscreen / Restore",
                "togglefullscreen",
                &id,
            );
            add_client_window_action(
                &window_section,
                &action_group,
                "Sticky / Unsticky",
                "sticky_window",
                &id,
            );
            add_client_window_action(&window_section, &action_group, "Raise", "raise_window", &id);
        }
        add_move_focused_client_to_menu(&window_section, &action_group, client);
        add_close_focused_to_menu(&window_section, &action_group, client);
        menu.append_section(None, &window_section);
    }

    if let Some(app) = &app_info {
        let section = gio::Menu::new();
        add_app_actions_to_menu(&section, &action_group, app);
        menu.append_section(None, &section);
    }

    let general = gio::Menu::new();
    if let Some(app) = &app_info {
        add_launch_to_menu(&general, &action_group, app);
    }
    add_quit_to_menu(&general, &action_group, class);
    menu.append_section(None, &general);

    let popover = gtk::PopoverMenu::from_model(Some(&menu));
    popover.set_has_arrow(false);
    popover.set_position(match bar_type {
        BarType::Top => gtk::PositionType::Bottom,
        BarType::Bottom => gtk::PositionType::Top,
    });
    popover.insert_action_group("main", Some(&action_group));
    // Parent to the taskbar root (survives rebuilds, outside the icon's
    // click gesture) and point at the clicked icon.
    popover.set_parent(root);
    if let Some(b) = anchor.compute_bounds(root) {
        popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(
            b.x() as i32,
            b.y() as i32,
            b.width() as i32,
            b.height() as i32,
        )));
    }
    if let Some(bar) = bar_sender {
        bar.input(BarInput::SetPopupHeld(true));
        popover.connect_closed(move |p| {
            p.unparent();
            bar.input(BarInput::SetPopupHeld(false));
        });
    } else {
        popover.connect_closed(gtk::PopoverMenu::unparent);
    }
    popover.popup();
}

fn add_client_window_action(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    label: &str,
    dispatch: &'static str,
    client_id: &str,
) {
    let action = gio::SimpleAction::new(dispatch, None);
    let client_id = client_id.to_string();
    action.connect_activate(move |_, _| {
        if dispatch == "minimize" {
            mshell_mandir_client::ctl::dispatch_detached(dispatch, &[&client_id]);
        } else {
            dispatch_client_action(client_id.clone(), dispatch, Vec::new());
        }
    });
    action_group.add_action(&action);
    menu.append(Some(label), Some(&format!("main.{dispatch}")));
}

/// Focus and mutate one client in the same ordered IPC task. Separate
/// `dispatch_detached` calls race on independent threads, so the mutation
/// could run against whichever window happened to be focused already.
pub(crate) fn dispatch_client_action(client_id: String, action: &'static str, args: Vec<String>) {
    tokio::spawn(async move {
        let ctl = mshell_mandir_client::ctl::dispatch_async;
        if let Err(error) = ctl("focuswindowid".to_string(), vec![client_id]).await {
            tracing::warn!(%error, action, "could not focus client for context action");
            return;
        }
        if let Err(error) = ctl(action.to_string(), args).await {
            tracing::warn!(%error, action, "client context action failed");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{
        TAG_LABELS, TAGS, TaskbarClientClick, listed_on_tag, taskbar_client_click_action,
        workspace_click_dispatches,
    };

    #[test]
    fn workspace_tabs_are_six_lettered_slots_and_active_click_is_noop() {
        assert_eq!(TAGS, 6);
        assert_eq!(TAG_LABELS, ["M", "A", "N", "D", "I", "R"]);
        assert!(!workspace_click_dispatches(0b000001, 0b000001));
        assert!(workspace_click_dispatches(0b000001, 0b000010));
    }

    #[test]
    fn taskbar_click_restores_or_focuses_unfocused_windows_and_minimizes_focused_ones() {
        assert_eq!(
            taskbar_client_click_action(false, true),
            TaskbarClientClick::Activate,
            "a minimized window must restore even if focus state is stale"
        );
        assert_eq!(
            taskbar_client_click_action(true, false),
            TaskbarClientClick::Activate
        );
        assert_eq!(
            taskbar_client_click_action(true, true),
            TaskbarClientClick::Minimize
        );
    }

    #[test]
    fn clients_are_listed_per_output_and_tucked_scratchpads_are_not() {
        let (edp, hdmi) = (11, 22);
        // Same tag, this output.
        assert!(listed_on_tag(1, edp, Some(5), 1, Some(edp), &[]));
        // Same tag, other output: not listed on this bar.
        assert!(!listed_on_tag(1, edp, Some(5), 1, Some(hdmi), &[]));
        // Other tag.
        assert!(!listed_on_tag(2, edp, Some(5), 1, Some(edp), &[]));
        // Tucked-away scratchpad.
        assert!(!listed_on_tag(1, edp, Some(7), 1, Some(edp), &[7]));
        // A bar without a known output lists every output's windows.
        assert!(listed_on_tag(1, hdmi, Some(5), 1, None, &[]));
    }
}
