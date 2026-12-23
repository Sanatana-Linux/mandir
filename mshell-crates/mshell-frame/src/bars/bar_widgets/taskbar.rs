//! Awesome-style taskbar: one workspace tab per tag, then one button per
//! window on the current tag, centred in the bar.
//!
//! Clicking a tag dispatches `viewon <monitor> <mask>` (each output keeps its
//! own tagset); clicking a window dispatches `focuswindowid <id>`, the same
//! race-free path the dock uses. Window buttons carry the app icon and an
//! elided title, the active one highlighted.

use futures::StreamExt;
use mshell_mandir_client::Client;
use mshell_services::mandir_service;
use mshell_utils::app_info::find_app_info;
use relm4::{Component, ComponentParts, ComponentSender, gtk, gtk::prelude::*};

/// Tags drawn as workspace tabs (mandir's tag count).
const TAGS: i64 = 9;
/// Longest window title shown on a task button.
const MAX_TITLE: usize = 24;

pub(crate) struct TaskbarModel {
    monitor: String,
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
        // One row per workspace: the tag button ("1") with its windows right
        // beside it, like awesome's taglist with clients attached.
        let clients = mandir_service().clients.get();
        for id in 1..=TAGS {
            let bit = 1u32 << (id - 1) as u32;
            let group = gtk::Box::new(gtk::Orientation::Horizontal, 2);
            group.add_css_class("taskbar-group");
            if masks.active_mask & bit != 0 {
                group.add_css_class("taskbar-group-active");
            }

            let b = gtk::Button::with_label(&id.to_string());
            b.add_css_class("taskbar-tag");
            if masks.active_mask & bit != 0 {
                b.add_css_class("taskbar-tag-active");
            } else if masks.occupied_mask & bit != 0 {
                b.add_css_class("taskbar-tag-occupied");
            }
            if masks.urgent_mask & bit != 0 {
                b.add_css_class("taskbar-tag-urgent");
            }
            let monitor = self.monitor.clone();
            b.connect_clicked(move |_| {
                let mask = bit.to_string();
                if monitor.trim().is_empty() {
                    mshell_mandir_client::ctl::dispatch_detached("view", &[&mask]);
                } else {
                    mshell_mandir_client::ctl::dispatch_detached("viewon", &[&monitor, &mask]);
                }
            });
            group.append(&b);

            // This workspace's windows, in client order. A click goes through
            // `focuswindowid`, which switches to the window's workspace,
            // restores it from minimize, activates its tab in a group and
            // raises it.
            for c in clients.iter().filter(|c| c.workspace.get().id == id) {
                group.append(&task_button(c));
            }
            self.row.append(&group);
        }
    }
}

/// One window button: app icon + elided title, highlighted when focused.
fn task_button(client: &Client) -> gtk::Button {
    let b = gtk::Button::new();
    b.add_css_class("taskbar-task");
    if client.hidden.get() {
        b.add_css_class("taskbar-task-hidden");
    }
    let hb = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let class = client.class.get();
    let icon = match find_app_info(&class).and_then(|app| app.icon()) {
        Some(gicon) => gtk::Image::from_gicon(&gicon),
        None => gtk::Image::from_icon_name(if class.trim().is_empty() {
            "application-x-executable-symbolic"
        } else {
            &class
        }),
    };
    icon.set_pixel_size(16);
    hb.append(&icon);
    let title = client.title.get();
    let label = gtk::Label::new(Some(&elide(&title, MAX_TITLE)));
    hb.append(&label);
    b.set_child(Some(&hb));
    b.set_tooltip_text(Some(&title));

    let id = client.address.get().mandir_id();
    b.connect_clicked(move |_| {
        if let Some(id) = id {
            let id = id.to_string();
            mshell_mandir_client::ctl::dispatch_detached("focuswindowid", &[&id]);
        }
    });
    b
}

/// Shorten to `max` characters with a single trailing ellipsis.
fn elide(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elide_keeps_short_titles_and_truncates_long_ones() {
        assert_eq!(elide("vim", 24), "vim");
        let long = "a very long window title that will not fit";
        let short = elide(long, 12);
        assert_eq!(short.chars().count(), 12);
        assert!(short.ends_with('…'));
    }
}
