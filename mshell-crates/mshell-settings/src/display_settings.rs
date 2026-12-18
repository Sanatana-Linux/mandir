//! Display settings page — Layout, Monitors, and Screen sub-pages.

use crate::layout_settings::{LayoutSettingsInit, LayoutSettingsModel};
use crate::monitors_settings::{MonitorsInit, MonitorsModel};
use crate::screen_settings::{ScreenSettingsInit, ScreenSettingsModel};
use relm4::gtk::prelude::{BoxExt, OrientableExt, ToggleButtonExt, WidgetExt};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct DisplaySettingsModel {
    layout_controller: Controller<LayoutSettingsModel>,
    monitors_controller: Controller<MonitorsModel>,
    screen_controller: Controller<ScreenSettingsModel>,
}

#[derive(Debug)]
pub(crate) enum DisplaySettingsInput {}

#[derive(Debug)]
pub(crate) enum DisplaySettingsOutput {}

pub(crate) struct DisplaySettingsInit {}

#[derive(Debug)]
pub(crate) enum DisplaySettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for DisplaySettingsModel {
    type CommandOutput = DisplaySettingsCommandOutput;
    type Input = DisplaySettingsInput;
    type Output = DisplaySettingsOutput;
    type Init = DisplaySettingsInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Horizontal,
            set_hexpand: true,
            set_vexpand: true,

            gtk::Box {
                add_css_class: "settings-subsidebar",
                set_orientation: gtk::Orientation::Vertical,
                set_width_request: 140,
                set_spacing: 4,
                set_hexpand: false,

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_margin_start: 8,
                    set_margin_top: 12,
                    set_margin_bottom: 6,
                    set_margin_end: 8,
                    set_label: "Display",
                    set_halign: gtk::Align::Start,
                },

                gtk::Separator {},

                #[name = "layout_btn"]
                gtk::ToggleButton {
                    add_css_class: "sidebar-button",
                    set_active: true,
                    connect_toggled[sub_stack] => move |b| {
                        if b.is_active() { sub_stack.set_visible_child_name("layout"); }
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Image { set_icon_name: Some("video-display-symbolic") },
                        gtk::Label {
                            add_css_class: "label-medium",
                            set_label: "Layout",
                            set_halign: gtk::Align::Start,
                            set_hexpand: true,
                        },
                    },
                },

                gtk::ToggleButton {
                    add_css_class: "sidebar-button",
                    set_group: Some(&layout_btn),
                    connect_toggled[sub_stack] => move |b| {
                        if b.is_active() { sub_stack.set_visible_child_name("monitors"); }
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Image { set_icon_name: Some("video-joined-displays-symbolic") },
                        gtk::Label {
                            add_css_class: "label-medium",
                            set_label: "Monitors",
                            set_halign: gtk::Align::Start,
                            set_hexpand: true,
                        },
                    },
                },

                gtk::ToggleButton {
                    add_css_class: "sidebar-button",
                    set_group: Some(&layout_btn),
                    connect_toggled[sub_stack] => move |b| {
                        if b.is_active() { sub_stack.set_visible_child_name("screen"); }
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Image { set_icon_name: Some("preferences-desktop-display-symbolic") },
                        gtk::Label {
                            add_css_class: "label-medium",
                            set_label: "Screen",
                            set_halign: gtk::Align::Start,
                            set_hexpand: true,
                        },
                    },
                },
            },

            #[name = "sub_stack"]
            gtk::Stack {
                set_transition_type: gtk::StackTransitionType::Crossfade,
                set_transition_duration: 50,
                set_hexpand: true,
                set_vexpand: true,

                add_named[Some("layout")] = model.layout_controller.widget(),
                add_named[Some("monitors")] = model.monitors_controller.widget(),
                add_named[Some("screen")] = model.screen_controller.widget(),
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let layout_controller = LayoutSettingsModel::builder()
            .launch(LayoutSettingsInit {})
            .detach();
        let monitors_controller = MonitorsModel::builder().launch(MonitorsInit {}).detach();
        let screen_controller = ScreenSettingsModel::builder()
            .launch(ScreenSettingsInit {})
            .detach();

        let model = DisplaySettingsModel {
            layout_controller,
            monitors_controller,
            screen_controller,
        };

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {}
    }
}
