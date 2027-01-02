//! App icons of the active workspace's windows, shown after its pills when
//! `bars.widgets.workspace_switcher.window_icons` is on (port of the
//! niri-workspace-stack plugin's window icons onto mandir tags).
//!
//! One icon button per visible window on the focused output's active workspace,
//! in mandir's client order; the keyboard-focused one carries a quiet
//! selection tint (the active workspace pill keeps the accent). Click focuses
//! that window (`focuswindowid`). Source:
//! `mandir_service().active_tag_windows`, change-only, so a title edit on
//! another tag does not rebuild the icons.

use crate::bars::bar::BarType;
use futures::StreamExt;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields, IconsStoreFields, ThemeStoreFields,
    WorkspaceSwitcherConfigStoreFields,
};
use mshell_mandir_client::indicators::TagWindow;
use mshell_services::mandir_service;
use mshell_utils::app_icon::app_icon::set_icon;
use mshell_utils::app_info::find_app_info;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct WorkspacePillWindowsModel {
    windows: Vec<TagWindow>,
    enabled: bool,
    orientation: Orientation,
    bar_type: BarType,
    _effects: mshell_common::scoped_effects::EffectScope,
}

#[derive(Debug)]
pub(crate) enum WorkspacePillWindowsInput {
    /// `bars.widgets.workspace_switcher.window_icons` changed.
    Enabled(bool),
}

#[derive(Debug)]
pub(crate) enum WorkspacePillWindowsOutput {}

pub(crate) struct WorkspacePillWindowsInit {
    pub(crate) orientation: Orientation,
    pub(crate) bar_type: BarType,
    /// Connector name of the output this bar lives on; the icon row follows
    /// that output's own active workspace.
    pub(crate) monitor: String,
}

#[derive(Debug)]
pub(crate) enum WorkspacePillWindowsCommandOutput {
    Windows(Vec<TagWindow>),
}

#[relm4::component(pub)]
impl Component for WorkspacePillWindowsModel {
    type CommandOutput = WorkspacePillWindowsCommandOutput;
    type Input = WorkspacePillWindowsInput;
    type Output = WorkspacePillWindowsOutput;
    type Init = WorkspacePillWindowsInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "workspace-pill-windows",
            set_orientation: model.orientation,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let monitor = params.monitor.clone();
        let watch_monitor = monitor.clone();
        sender.command(move |out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = mandir_service().monitor_tags.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(map) => {
                            let w = map
                                .get(&watch_monitor)
                                .map(|m| m.active_windows.clone())
                                .unwrap_or_default();
                            let _ = out.send(WorkspacePillWindowsCommandOutput::Windows(w));
                        }
                        None => break,
                    },
                }
            }
        });

        // The toggle is live: flipping it in Settings shows / hides the
        // icons without rebuilding the bar.
        let mut effects = mshell_common::scoped_effects::EffectScope::new();
        {
            let s = sender.clone();
            effects.push(move |_| {
                let on = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .workspace_switcher()
                    .window_icons()
                    .get();
                s.input(WorkspacePillWindowsInput::Enabled(on));
            });
        }

        let windows = super::workspace_switcher::monitor_tag_state(&monitor).active_windows;
        let model = WorkspacePillWindowsModel {
            windows,
            enabled: config_manager()
                .config()
                .bars()
                .widgets()
                .workspace_switcher()
                .window_icons()
                .get_untracked(),
            orientation: params.orientation,
            bar_type: params.bar_type,
            _effects: effects,
        };
        let widgets = view_output!();
        render(&widgets.root, &model);
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WorkspacePillWindowsInput::Enabled(on) => {
                if on != self.enabled {
                    self.enabled = on;
                    render(&widgets.root, self);
                }
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WorkspacePillWindowsCommandOutput::Windows(w) => {
                if w != self.windows {
                    self.windows = w;
                    if self.enabled {
                        render(&widgets.root, self);
                    }
                }
            }
        }
    }
}

/// Rebuild the icon row (a tag holds a handful of windows).
fn render(root: &gtk::Box, model: &WorkspacePillWindowsModel) {
    while let Some(child) = root.first_child() {
        root.remove(&child);
    }
    let show = model.enabled && !model.windows.is_empty();
    root.set_visible(show);
    if !show {
        return;
    }
    // Icon look follows the dock's theme / recolour settings.
    let icons = || config_manager().config().theme().icons();
    let icon_theme = icons().app_icon_theme().get_untracked();
    let color_theme = config_manager().config().theme().theme().get_untracked();
    let apply_filter = icons().apply_theme_filter().get_untracked();
    let filter_strength = icons().filter_strength().get_untracked().get();
    let monochrome_strength = icons().monochrome_strength().get_untracked().get();
    let contrast_strength = icons().contrast_strength().get_untracked().get();
    let bar_type = model.bar_type;
    for w in &model.windows {
        let image = gtk::Image::new();
        image.add_css_class("workspace-pill-window-icon");
        set_icon(
            &find_app_info(&w.app_id),
            &Some(w.app_id.clone()),
            &image,
            icon_theme.clone(),
            &color_theme,
            apply_filter,
            filter_strength,
            monochrome_strength,
            contrast_strength,
        );
        let mut classes = vec!["workspace-pill", "workspace-pill-window"];
        if w.focused {
            classes.push("focused");
        }
        let button = gtk::Button::new();
        button.set_css_classes(&classes);
        button.set_child(Some(&image));
        let title = if w.title.trim().is_empty() {
            w.app_id.as_str()
        } else {
            w.title.trim()
        };
        button.set_tooltip_text(Some(&format!("{}  ·  {title}\n\nClick: focus", w.app_id)));
        mshell_common::a11y::name(&button, &format!("Focus {title}"));
        let id = w.id.to_string();
        button.connect_clicked(move |_| {
            mshell_mandir_client::ctl::dispatch_detached("focuswindowid", &[&id]);
        });
        let window_id = w.id;
        let weak_image = image.downgrade();
        let weak_root = root.downgrade();
        let right = gtk::GestureClick::new();
        right.set_button(gtk::gdk::BUTTON_SECONDARY);
        right.connect_released(move |gesture, _, _, _| {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            let (Some(image), Some(root)) = (weak_image.upgrade(), weak_root.upgrade()) else {
                return;
            };
            let clients = mandir_service().clients.get();
            let Some(client) = clients
                .iter()
                .find(|client| client.address.get().mandir_id() == Some(window_id))
            else {
                return;
            };
            super::taskbar::show_client_menu(
                &image,
                &root,
                &client.class.get(),
                &client.address.get(),
                bar_type,
                None,
            );
        });
        button.add_controller(right);
        root.append(&button);
    }
}
