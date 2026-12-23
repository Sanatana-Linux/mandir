//! Awesome-style taskbar: one button per workspace, each holding the icons
//! of that workspace's windows on the left and the workspace number after
//! them, centred in the bar.
//!
//! Clicking the number dispatches `viewon <monitor> <mask>` (each output
//! keeps its own tagset); clicking a window icon dispatches
//! `focuswindowid <id>`, the same race-free path the dock uses, and
//! right-clicking it opens the dock's client context menu.

use crate::bars::bar::{BarInput, BarType};
use crate::bars::bar_widgets::mandir_dock_item::{
    add_app_actions_to_menu, add_close_focused_to_menu, add_launch_to_menu,
    add_move_focused_client_to_menu, add_quit_to_menu, add_window_details_to_menu,
};
use futures::StreamExt;
use gio_unix::DesktopAppInfo;
use mshell_cache::pinned_apps::{PinnedApp, pin_app, pinned_apps_store, unpin_app};
use mshell_mandir_client::{Address, Client};
use mshell_services::mandir_service;
use mshell_utils::app_info::find_app_info;
use mshell_utils::strings::truncate_string;
use reactive_graph::traits::ReadUntracked;
use relm4::gtk::gio;
use relm4::{Component, ComponentParts, ComponentSender, gtk, gtk::prelude::*};

/// Tags drawn as workspace tabs (mandir's tag count).
const TAGS: i64 = 9;
pub(crate) struct TaskbarModel {
    monitor: String,
    bar_type: BarType,
    bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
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
            row: widgets.row.clone(),
        };
        model.rebuild();

        let service = mandir_service();
        let mut clients = service.clients.watch();
        let mut tags = service.monitor_tags.watch();
        let sender = sender.clone();
        relm4::spawn_local(async move {
            loop {
                tokio::select! {
                    c = clients.next() => if c.is_none() { break },
                    t = tags.next() => if t.is_none() { break },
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

        let masks = crate::bars::bar_widgets::mandir_tags::monitor_tag_state(&self.monitor);
        // One button per workspace: its clients' icons on the left, then the
        // workspace number (awesome's taglist with clients attached).
        let clients = mandir_service().clients.get();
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
            for c in clients.iter().filter(|c| c.workspace.get().id == id) {
                content.append(&client_icon(c, self.bar_type, self.bar_sender.clone()));
            }
            let number = gtk::Label::new(Some(&id.to_string()));
            content.append(&number);
            b.set_child(Some(&content));

            let monitor = self.monitor.clone();
            b.connect_clicked(move |_| {
                let mask = bit.to_string();
                if monitor.trim().is_empty() {
                    mshell_mandir_client::ctl::dispatch_detached("view", &[&mask]);
                } else {
                    mshell_mandir_client::ctl::dispatch_detached("viewon", &[&monitor, &mask]);
                }
            });
            self.row.append(&b);
        }
    }
}

/// One client inside its workspace button: just its app icon. A click
/// focuses that window (switching workspace / restoring it if needed) and is
/// claimed so the workspace button underneath does not also fire; a right
/// click opens the dock's client context menu.
fn client_icon(
    client: &Client,
    bar_type: BarType,
    bar_sender: Option<ComponentSender<crate::bars::bar::BarModel>>,
) -> gtk::Image {
    let class = client.class.get();
    let image = match find_app_info(&class).and_then(|app| app.icon()) {
        Some(gicon) => gtk::Image::from_gicon(&gicon),
        None => gtk::Image::from_icon_name(if class.trim().is_empty() {
            "application-x-executable-symbolic"
        } else {
            &class
        }),
    };
    image.add_css_class("taskbar-task");
    if client.hidden.get() {
        image.add_css_class("taskbar-task-hidden");
    }
    let title = client.title.get();
    image.set_tooltip_text(Some(&title));

    let id = client.address.get().mandir_id();
    let left = gtk::GestureClick::new();
    left.connect_released(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        if let Some(id) = id {
            let id = id.to_string();
            mshell_mandir_client::ctl::dispatch_detached("focuswindowid", &[&id]);
        }
    });
    image.add_controller(left);

    let address = client.address.get();
    let right = gtk::GestureClick::new();
    right.set_button(gtk::gdk::BUTTON_SECONDARY);
    let weak = image.downgrade();
    right.connect_released(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        if let Some(image) = weak.upgrade() {
            show_client_menu(&image, &class, &address, bar_type, bar_sender.clone());
        }
    });
    image.add_controller(right);
    image
}

/// Pop up the same context menu the dock item builds for an app class,
/// anchored to the clicked task icon.
fn show_client_menu(
    parent: &gtk::Image,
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
    if let Some(focused) = clients
        .iter()
        .find(|c| c.class.get() == class && c.address.get() == *address)
    {
        let focused_section = gio::Menu::new();
        add_move_focused_client_to_menu(&focused_section, &action_group, focused);
        add_close_focused_to_menu(&focused_section, &action_group, focused);
        menu.append_section(None, &focused_section);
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
    let desktop_id = app_info
        .as_ref()
        .and_then(|a| a.id())
        .map(|id| id.to_string())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| class.to_string());
    let pinned = pinned_apps_store()
        .read_untracked()
        .apps
        .iter()
        .any(|a| a.desktop_id == desktop_id);
    if pinned {
        let action = gio::SimpleAction::new("unpin", None);
        let key = desktop_id.clone();
        action.connect_activate(move |_, _| unpin_app(&key));
        action_group.add_action(&action);
        general.append(Some("Unpin"), Some("main.unpin"));
    } else {
        let action = gio::SimpleAction::new("pin", None);
        let (key, app_id) = (desktop_id.clone(), class.to_string());
        action.connect_activate(move |_, _| {
            pin_app(PinnedApp {
                desktop_id: key.clone(),
                app_id: app_id.clone(),
            });
        });
        action_group.add_action(&action);
        general.append(Some("Pin to dock"), Some("main.pin"));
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
    popover.set_parent(parent);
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
