use relm4::gtk::Orientation;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{ComponentParts, ComponentSender, SimpleComponent, gtk};

#[derive(Debug, Clone)]
pub(crate) struct PowerMenuModel {
    orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum PowerMenuInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum PowerMenuOutput {
    Clicked,
}

pub(crate) struct PowerMenuInit {
    pub(crate) orientation: Orientation,
}

#[relm4::component(pub)]
impl SimpleComponent for PowerMenuModel {
    type Input = PowerMenuInput;
    type Output = PowerMenuOutput;
    type Init = PowerMenuInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "power-menu-bar-widget",
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                set_tooltip_text: Some("Power menu"),
                connect_clicked[sender] => move |_| {
                    sender.input(PowerMenuInput::Clicked);
                },

                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("system-shutdown-symbolic"),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = PowerMenuModel {
            orientation: params.orientation,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            PowerMenuInput::Clicked => {
                let _ = sender.output(PowerMenuOutput::Clicked);
            }
        }
    }
}
