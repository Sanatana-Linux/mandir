//! Focused-window control buttons for the top bar: minimize, maximize, close.
//!
//! Each button dispatches the matching mandir compositor action
//! (`minimize`, `togglefullscreen`, `killclient`) through the shared
//! in-process IPC client so the shell never forks `mctl` per click.

use mshell_mandir_client::ctl::dispatch_detached;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{ComponentParts, ComponentSender, SimpleComponent, gtk};

pub(crate) struct WindowControlsModel;

#[derive(Debug)]
pub(crate) enum WindowControlsInput {}

#[derive(Debug)]
pub(crate) enum WindowControlsOutput {}

pub(crate) struct WindowControlsInit;

#[relm4::component(pub)]
impl SimpleComponent for WindowControlsModel {
    type Input = WindowControlsInput;
    type Output = WindowControlsOutput;
    type Init = WindowControlsInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "window-controls-bar-widget",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 2,
            set_valign: gtk::Align::Center,
            set_halign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget", "window-control-button", "window-control-minimize"],
                set_tooltip_text: Some("Minimize"),
                connect_clicked => move |_| {
                    dispatch_detached("minimize", &[]);
                },
                gtk::Image {
                    set_icon_name: Some("window-minimize-symbolic"),
                },
            },

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget", "window-control-button", "window-control-maximize"],
                set_tooltip_text: Some("Maximize / restore"),
                connect_clicked => move |_| {
                    dispatch_detached("togglefullscreen", &[]);
                },
                gtk::Image {
                    set_icon_name: Some("window-maximize-symbolic"),
                },
            },

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget", "window-control-button", "window-control-close"],
                set_tooltip_text: Some("Close"),
                connect_clicked => move |_| {
                    dispatch_detached("killclient", &[]);
                },
                gtk::Image {
                    set_icon_name: Some("window-close-symbolic"),
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widgets = view_output!();
        ComponentParts {
            model: WindowControlsModel,
            widgets,
        }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {}
    }
}
