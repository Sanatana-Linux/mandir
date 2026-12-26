use crate::theme_settings::theme_card::{ThemeCardInput, ThemeCardModel, ThemeCardOutput};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    ConfigStoreFields, IconsStoreFields, Sizing, SizingStoreFields, ThemeAttributesStoreFields,
    ThemeStoreFields,
};
use mshell_config::schema::themes::{Themes, WindowOpacity};
use mshell_config::schema::wallpaper::{ContrastFilterStrength, ThemeFilterStrength};
use mshell_style::user_css::style_utils::list_available_styles;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, CastNone, ListModelExt, OrientableExt, WidgetExt};
use relm4::prelude::FactoryVecDeque;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct ThemeSettingsModel {
    available_shell_icon_themes: gtk::StringList,
    active_shell_theme: String,
    available_app_icon_themes: gtk::StringList,
    active_apps_theme: String,
    apply_theme_filter: bool,
    filter_strength: f64,
    contrast_strength: f64,
    monochrome_strength: f64,
    radius_widget: i32,
    radius_window: i32,
    border_width: i32,
    surface_opacity: i32,
    available_css: gtk::StringList,
    active_css: String,
    window_opacity: f64,
    theme_cards: Option<FactoryVecDeque<ThemeCardModel>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeSettingsInput {
    ShellIconThemeSelected(Option<String>),
    AppIconThemeSelected(Option<String>),
    ThemeFilterChanged(bool),
    FilterStrengthChanged(f64),
    ContrastStrengthChanged(f64),
    MonochromeStrengthChanged(f64),
    WindowOpacitySelected(f64),
    SurfaceOpacitySelected(i32),
    ThemeSelected(Themes),
    CssFileSelected(Option<String>),
    RadiusWidgetSelected(i32),
    RadiusWindowSelected(i32),
    BorderWidthSelected(i32),
    ResetSizing,

    ShellIconEffect(String),
    AppIconEffect(String),
    ThemeFilterEffect(bool),
    FilterStrengthEffect(f64),
    ContrastStrengthEffect(f64),
    MonochromeStrengthEffect(f64),
    CssFileEffect(String),
    WindowOpacityEffect(f64),
    ThemeEffect(Themes),
    RadiusWidgetEffect(i32),
    RadiusWindowEffect(i32),
    BorderWidthEffect(i32),
    SurfaceOpacityEffect(i32),
}

#[derive(Debug)]
pub(crate) enum ThemeSettingsOutput {}

pub(crate) struct ThemeSettingsInit {}

#[derive(Debug)]
pub(crate) enum ThemeSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for ThemeSettingsModel {
    type CommandOutput = ThemeSettingsCommandOutput;
    type Input = ThemeSettingsInput;
    type Output = ThemeSettingsOutput;
    type Init = ThemeSettingsInit;

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            gtk::Box {
                add_css_class: "settings-page",
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 16,

                gtk::Box {
                    add_css_class: "settings-hero",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Start,
                    set_spacing: 16,
                    gtk::Image {
                        add_css_class: "settings-hero-icon",
                        set_icon_name: Some("applications-graphics-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: "Theme",
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: "Built-in presets, custom palette generation, icon theme — drives matugen and the compositor border / focus colours.",
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Icon Theme",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/shell_icon_theme",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Shell",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "The icons used in MShell.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        #[name = "shell_icons_dropdown"]
                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&model.available_shell_icon_themes),
                            #[watch]
                            #[block_signal(shell_handler)]
                            set_selected: (0..model.available_shell_icon_themes.n_items())
                                .find(|&i| model.available_shell_icon_themes.string(i).as_deref() == Some(model.active_shell_theme.as_str()))
                                .unwrap_or(0),
                            connect_selected_notify[sender] => move |dd| {
                                let selected = dd.selected_item()
                                    .and_downcast::<gtk::StringObject>()
                                    .map(|s| s.string().to_string());
                                sender.input(ThemeSettingsInput::ShellIconThemeSelected(selected));
                            } @shell_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/app_icon_theme",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Apps",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "The icons used to represent apps.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        #[name = "app_icons_dropdown"]
                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&model.available_app_icon_themes),
                            #[watch]
                            #[block_signal(app_handler)]
                            set_selected: (0..model.available_app_icon_themes.n_items())
                                .find(|&i| model.available_app_icon_themes.string(i).as_deref() == Some(model.active_apps_theme.as_str()))
                                .unwrap_or(0),
                            connect_selected_notify[sender] => move |dd| {
                                let selected = dd.selected_item()
                                    .and_downcast::<gtk::StringObject>()
                                    .map(|s| s.string().to_string());
                                sender.input(ThemeSettingsInput::AppIconThemeSelected(selected));
                            } @app_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/apply_theme_filter",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Theme filter",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Apply a filter to app icons when a static theme is selected.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(apply_theme_filter_handler)]
                            set_active: model.apply_theme_filter,
                            connect_state_set[sender] => move |_, enabled| {
                                sender.input(ThemeSettingsInput::ThemeFilterChanged(enabled));
                                glib::Propagation::Proceed
                            } @apply_theme_filter_handler,
                        }
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/filter_strength",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Theme filter strength",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "A higher value will more aggressively apply theme colors.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 1.0),
                            set_increments: (0.1, 0.1),
                            set_digits: 2,
                            #[watch]
                            #[block_signal(filter_strength_handler)]
                            set_value: model.filter_strength,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::FilterStrengthChanged(s.value()));
                            } @filter_strength_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/monochrome_strength",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Monochrome filter strength",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "A higher value will more aggressively apply a monochrome filter.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 1.0),
                            set_increments: (0.1, 0.1),
                            set_digits: 2,
                            #[watch]
                            #[block_signal(monochrome_strength_handler)]
                            set_value: model.monochrome_strength,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::MonochromeStrengthChanged(s.value()));
                            } @monochrome_strength_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/icons/contrast_strength",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Contrast adjustment",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "A value > 1 will add more contrast. A value < 1 will reduce contrast.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 2.0),
                            set_increments: (0.1, 0.1),
                            set_digits: 2,
                            #[watch]
                            #[block_signal(contrast_strength_handler)]
                            set_value: model.contrast_strength,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::ContrastStrengthChanged(s.value()));
                            } @contrast_strength_handler,
                        },
                    },
                },

                gtk::Separator {},

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Shape & sizing",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/attributes/sizing/radius_widget",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Widget corner radius (px)",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Rounds the bar pills and the screen-frame chrome (token --radius-widget). Live — every bar widget updates as you change it. Default 12.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 1000.0),
                            set_increments: (1.0, 10.0),
                            #[watch]
                            #[block_signal(radius_small_handler)]
                            set_value: model.radius_widget as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::RadiusWidgetSelected(s.value() as i32));
                            } @radius_small_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/attributes/sizing/radius_window",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Window corner radius (px)",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Rounds menus, dialogs, OSDs and the Settings panel itself (token --radius-window). Live. Default 12.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 1000.0),
                            set_increments: (1.0, 10.0),
                            #[watch]
                            #[block_signal(radius_medium_handler)]
                            set_value: model.radius_window as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::RadiusWindowSelected(s.value() as i32));
                            } @radius_medium_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/attributes/sizing/border_width",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Border width (px)",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Thickness of window and popover borders (token --border-width). Default 2.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 20.0),
                            set_increments: (1.0, 10.0),
                            #[watch]
                            #[block_signal(border_width_handler)]
                            set_value: model.border_width as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::BorderWidthSelected(s.value() as i32));
                            } @border_width_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Reset to defaults",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Restore the house defaults: widget & window radius 12 px, border width 2 px, bar hover 14 %, Settings font scale 1.0.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Button {
                            add_css_class: "ok-button-surface",
                            set_valign: gtk::Align::Center,
                            set_label: "Reset to defaults",
                            connect_clicked[sender] => move |_| {
                                sender.input(ThemeSettingsInput::ResetSizing);
                            },
                        },
                    },
                },

                gtk::Separator {},

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Custom CSS",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/css_file",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "CSS file",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Custom styles sheets go in ~/.config/mandir/mshell/styles/",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&model.available_css),
                            #[watch]
                            #[block_signal(css_handler)]
                            set_selected: (0..model.available_css.n_items())
                                .find(|&i| model.available_css.string(i).as_deref() == Some(model.active_css.as_str()))
                                .unwrap_or(0),
                            connect_selected_notify[sender] => move |dd| {
                                let selected = dd.selected_item()
                                    .and_downcast::<gtk::StringObject>()
                                    .map(|s| s.string().to_string());
                                sender.input(ThemeSettingsInput::CssFileSelected(selected));
                            } @css_handler,
                        },
                    },
                },

                gtk::Separator {},

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Layers and Windows",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/attributes/window_opacity",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Opacity",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Value from 0.5 to 1 where 1 is fully opaque. Sent to Matugen as mshell.opacity",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.5, 1.0),
                            set_increments: (0.1, 0.1),
                            set_digits: 2,
                            #[watch]
                            #[block_signal(window_opacity_handler)]
                            set_value: model.window_opacity,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::WindowOpacitySelected(s.value()));
                            } @window_opacity_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/theme/attributes/sizing/surface_opacity",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Surface opacity",
                                set_hexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Frost the bar + menu/panel surfaces so the wallpaper shows through. 100 = fully opaque (60–100%).",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (60.0, 100.0),
                            set_increments: (5.0, 5.0),
                            set_digits: 0,
                            #[watch]
                            #[block_signal(surface_opacity_handler)]
                            set_value: model.surface_opacity as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemeSettingsInput::SurfaceOpacitySelected(s.value() as i32));
                            } @surface_opacity_handler,
                        },
                    },
                },

                gtk::Separator {},

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Color Scheme",
                    set_halign: gtk::Align::Start,
                },

                #[name = "flow_box"]
                gtk::FlowBox {
                    set_max_children_per_line: 2,
                    set_min_children_per_line: 2,
                    set_selection_mode: gtk::SelectionMode::None,
                }
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let app_icon_themes = available_app_icon_themes();
        let theme_refs: Vec<&str> = app_icon_themes.iter().map(|s| s.as_str()).collect();
        let available_app_icon_themes = gtk::StringList::new(&theme_refs);

        let shell_icon_themes = available_shell_icon_themes();
        let shell_theme_refs: Vec<&str> = shell_icon_themes.iter().map(|s| s.as_str()).collect();
        let available_shell_icon_themes = gtk::StringList::new(&shell_theme_refs);

        let mut style_sheets = list_available_styles();
        style_sheets.insert(0, "(none)".to_string());
        let style_refs: Vec<&str> = style_sheets.iter().map(|s| s.as_str()).collect();
        let available_css = gtk::StringList::new(&style_refs);

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let theme = config.theme().icons().shell_icon_theme().get();
            sender_clone.input(ThemeSettingsInput::ShellIconEffect(theme));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let theme = config.theme().icons().app_icon_theme().get();
            sender_clone.input(ThemeSettingsInput::AppIconEffect(theme));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get();
            sender_clone.input(ThemeSettingsInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::FilterStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::MonochromeStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::ContrastStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().css_file().get();
            sender_clone.input(ThemeSettingsInput::CssFileEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().window_opacity().get();
            sender_clone.input(ThemeSettingsInput::WindowOpacityEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().theme().get();
            sender_clone.input(ThemeSettingsInput::ThemeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().radius_widget().get();
            sender_clone.input(ThemeSettingsInput::RadiusWidgetEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().radius_window().get();
            sender_clone.input(ThemeSettingsInput::RadiusWindowEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().border_width().get();
            sender_clone.input(ThemeSettingsInput::BorderWidthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().surface_opacity().get();
            sender_clone.input(ThemeSettingsInput::SurfaceOpacityEffect(value));
        });

        let mut model = ThemeSettingsModel {
            available_shell_icon_themes,
            active_shell_theme: config_manager()
                .config()
                .theme()
                .icons()
                .shell_icon_theme()
                .get_untracked(),
            available_app_icon_themes,
            active_apps_theme: config_manager()
                .config()
                .theme()
                .icons()
                .app_icon_theme()
                .get_untracked(),
            apply_theme_filter: config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get_untracked(),
            filter_strength: config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get_untracked()
                .get(),
            contrast_strength: config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get_untracked()
                .get(),
            monochrome_strength: config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get_untracked()
                .get(),
            radius_widget: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_widget()
                .get_untracked(),
            radius_window: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_window()
                .get_untracked(),
            border_width: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .border_width()
                .get_untracked(),
            surface_opacity: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .surface_opacity()
                .get_untracked(),
            available_css,
            active_css: {
                let css = config_manager().config().theme().css_file().get_untracked();
                if css.is_empty() {
                    "(none)".to_string()
                } else {
                    css
                }
            },
            window_opacity: config_manager()
                .config()
                .theme()
                .attributes()
                .window_opacity()
                .get_untracked()
                .get(),
            theme_cards: None,
            _effects: effects,
        };

        let widgets = view_output!();

        let mut theme_cards = FactoryVecDeque::builder()
            .launch(widgets.flow_box.clone())
            .forward(sender.input_sender(), |msg| match msg {
                ThemeCardOutput::Selected(theme) => ThemeSettingsInput::ThemeSelected(theme),
            });

        {
            let mut guard = theme_cards.guard();
            for theme in Themes::all() {
                guard.push_back(*theme);
            }
        }

        model.theme_cards = Some(theme_cards);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ThemeSettingsInput::ShellIconThemeSelected(theme) => {
                if let Some(theme) = theme {
                    config_manager().update_config(|config| {
                        config.theme.icons.shell_icon_theme = theme;
                    });
                }
            }
            ThemeSettingsInput::AppIconThemeSelected(theme) => {
                if let Some(theme) = theme {
                    config_manager().update_config(|config| {
                        config.theme.icons.app_icon_theme = theme;
                    });
                }
            }
            ThemeSettingsInput::ThemeFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.theme.icons.apply_theme_filter = apply;
                })
            }
            ThemeSettingsInput::FilterStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.filter_strength = ThemeFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::MonochromeStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.monochrome_strength = ThemeFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::ContrastStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.contrast_strength = ContrastFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::WindowOpacitySelected(opacity) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.window_opacity = WindowOpacity::new(opacity);
                });
            }
            ThemeSettingsInput::SurfaceOpacitySelected(pct) => {
                config_manager().update_config(move |config| {
                    config.theme.attributes.sizing.surface_opacity = pct.clamp(0, 100);
                });
            }
            ThemeSettingsInput::ThemeSelected(theme) => {
                tracing::debug!(?theme, "theme_settings: ThemeSelected → update_config");
                config_manager().update_config(|config| {
                    config.theme.theme = theme;
                });

                if let Some(theme_cards) = &mut self.theme_cards {
                    let guard = theme_cards.guard();
                    for i in 0..guard.len() {
                        guard.send(i, ThemeCardInput::SelectionChanged(theme));
                    }
                }
            }
            ThemeSettingsInput::CssFileSelected(css_file) => {
                config_manager().update_config(|config| match css_file.as_deref() {
                    Some("(none)") | None => config.theme.css_file = String::new(),
                    Some(file) => config.theme.css_file = file.to_string(),
                });
            }
            ThemeSettingsInput::RadiusWidgetSelected(radius) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.radius_widget = radius;
                })
            }
            ThemeSettingsInput::RadiusWindowSelected(radius) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.radius_window = radius;
                })
            }
            ThemeSettingsInput::BorderWidthSelected(width) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.border_width = width;
                })
            }
            ThemeSettingsInput::ResetSizing => {
                // Restore every sizing knob to the house default in one
                // write. The radius / border spinners on this page refresh
                // via their reactive *Effect inputs; the bar-hover and
                // Settings-font-scale controls live on other pages and
                // pick the change up through the same reactive store.
                let defaults = Sizing::default();
                config_manager().update_config(move |config| {
                    config.theme.attributes.sizing.radius_widget = defaults.radius_widget;
                    config.theme.attributes.sizing.radius_window = defaults.radius_window;
                    config.theme.attributes.sizing.border_width = defaults.border_width;
                    config.theme.attributes.sizing.surface_opacity = defaults.surface_opacity;
                    config.theme.attributes.sizing.bar_hover_strength = defaults.bar_hover_strength;
                    config.theme.attributes.sizing.settings_font_scale =
                        defaults.settings_font_scale;
                })
            }

            ThemeSettingsInput::ShellIconEffect(theme) => {
                self.active_shell_theme = theme;
            }
            ThemeSettingsInput::AppIconEffect(theme) => {
                self.active_apps_theme = theme;
            }
            ThemeSettingsInput::ThemeFilterEffect(filter) => {
                self.apply_theme_filter = filter;
            }
            ThemeSettingsInput::FilterStrengthEffect(value) => {
                self.filter_strength = value;
            }
            ThemeSettingsInput::ContrastStrengthEffect(value) => {
                self.contrast_strength = value;
            }
            ThemeSettingsInput::MonochromeStrengthEffect(value) => {
                self.monochrome_strength = value;
            }
            ThemeSettingsInput::CssFileEffect(file) => {
                self.active_css = file;
            }
            ThemeSettingsInput::WindowOpacityEffect(opacity) => {
                self.window_opacity = opacity;
            }
            ThemeSettingsInput::ThemeEffect(theme) => {
                if let Some(theme_cards) = &mut self.theme_cards {
                    let guard = theme_cards.guard();
                    for i in 0..guard.len() {
                        guard.send(i, ThemeCardInput::SelectionChanged(theme));
                    }
                }
            }
            ThemeSettingsInput::RadiusWidgetEffect(radius) => {
                self.radius_widget = radius;
            }
            ThemeSettingsInput::RadiusWindowEffect(radius) => {
                self.radius_window = radius;
            }
            ThemeSettingsInput::BorderWidthEffect(radius) => {
                self.border_width = radius;
            }
            ThemeSettingsInput::SurfaceOpacityEffect(pct) => {
                self.surface_opacity = pct;
            }
        }

        self.update_view(widgets, sender);
    }
}

fn available_shell_icon_themes() -> Vec<String> {
    let mut themes = std::collections::HashSet::new();

    let search_paths = [dirs::home_dir().map(|h| h.join(".config/mandir/mshell/icons"))];

    for path in search_paths.iter().flatten() {
        let Ok(entries) = std::fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("index.theme").exists()
                && let Some(name) = entry.file_name().to_str()
            {
                themes.insert(name.to_string());
            }
        }
    }

    themes.insert("MandirMaterial".to_string());
    themes.insert("OkPhosphor".to_string());

    let mut themes: Vec<_> = themes.into_iter().collect();
    themes.sort();
    themes
}

fn available_app_icon_themes() -> Vec<String> {
    let mut themes = std::collections::HashSet::new();

    let mut search_paths = vec![mandir_fs::xdg::data_home().join("icons")];
    if let Some(home) = mandir_fs::xdg::home() {
        search_paths.push(home.join(".icons"));
    }
    search_paths.extend(
        mandir_fs::xdg::system_data_dirs()
            .into_iter()
            .map(|d| d.join("icons")),
    );

    for path in &search_paths {
        let Ok(entries) = std::fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("index.theme").exists()
                && let Some(name) = entry.file_name().to_str()
            {
                themes.insert(name.to_string());
            }
        }
    }

    themes.remove("OkPhosphor");
    themes.remove("MandirMaterial");

    let mut themes: Vec<_> = themes.into_iter().collect();
    themes.sort();
    themes
}
