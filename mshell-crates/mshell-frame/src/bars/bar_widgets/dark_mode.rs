//! Dark-mode toggle bar pill.
//!
//! The shell palette has one scheme (Sanatana Linux, a dark one), so this
//! pill flips GTK's application dark preference instead of a palette mode:
//! that is what visibly changes GTK apps. The icon previews the mode you
//! would switch *to* (sun while dark, moon while light).

use relm4::gtk::Orientation;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct DarkModeModel {
    dark: bool,
    _orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum DarkModeInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum DarkModeOutput {}

pub(crate) struct DarkModeInit {
    pub(crate) orientation: Orientation,
}

/// GTK's current dark preference (dark when there is no settings object,
/// matching the shell's own dark scheme).
// `gtk-application-prefer-dark-theme` is deprecated in GTK 4.20 without a
// replacement for plain GTK apps; it is the only switch they read.
#[allow(deprecated)]
fn prefer_dark() -> bool {
    gtk::Settings::default()
        .map(|s| s.is_gtk_application_prefer_dark_theme())
        .unwrap_or(true)
}

#[relm4::component(pub)]
impl Component for DarkModeModel {
    type CommandOutput = ();
    type Input = DarkModeInput;
    type Output = DarkModeOutput;
    type Init = DarkModeInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "dark-mode-bar-widget",
            set_hexpand: model._orientation == Orientation::Vertical,
            set_vexpand: model._orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(DarkModeInput::Clicked);
                },

                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_icon_name: Some(if model.dark {
                        "weather-clear-symbolic"
                    } else {
                        "weather-clear-night-symbolic"
                    }),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = DarkModeModel {
            dark: prefer_dark(),
            _orientation: params.orientation,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            DarkModeInput::Clicked => {
                self.dark = !self.dark;
                #[allow(deprecated)]
                if let Some(settings) = gtk::Settings::default() {
                    settings.set_gtk_application_prefer_dark_theme(self.dark);
                }
            }
        }
    }
}
