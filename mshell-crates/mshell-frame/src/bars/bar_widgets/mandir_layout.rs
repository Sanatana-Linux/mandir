//! Mandir layout switcher bar pill.
//!
//! Pure trigger button — clicking emits `MandirLayoutOutput::Clicked`
//! which the bar forwards through `BarOutput::MandirLayoutClicked` →
//! `FrameInput::ToggleMenu(MenuId::MandirLayout)`, opening the new in-frame
//! Mandir Layout menu (see
//! `menus/menu_widgets/mandir_layout/mandir_layout_menu_widget.rs`).
//!
//! Replaces the legacy `gtk::PopoverMenu` implementation that
//! spawned an `xdg_popup` window detached from the bar. The new
//! menu lives in the frame's regular menu stack so it slides out
//! contiguous with every other menu surface.
//!
//! The icon reflects whichever layout is currently active on the
//! focused output (pushed by mandir's `watch state` stream through
//! `mandir_service().active_layout`) so the pill is glanceable:
//! at-a-cursor you can read the layout without opening the menu.

use futures::StreamExt;
use mshell_mandir_client::ActiveLayout;
use mshell_services::mandir_service;
use relm4::{Component, ComponentParts, ComponentSender, gtk, gtk::Orientation, gtk::prelude::*};

pub(crate) struct MandirLayoutModel {
    /// Last-seen active layout. Skips GTK calls when nothing changed.
    last_active: Option<ActiveLayout>,
}

#[derive(Debug)]
pub(crate) enum MandirLayoutCommandOutput {
    /// The focused output's layout changed.
    LayoutChanged(Option<ActiveLayout>),
}

#[derive(Debug)]
pub(crate) enum MandirLayoutInput {
    /// User clicked the pill — propagate via output to the bar +
    /// frame, which opens / closes the layout menu.
    Clicked,
}

#[derive(Debug)]
pub(crate) enum MandirLayoutOutput {
    /// Bar listens for this and emits
    /// `BarOutput::MandirLayoutClicked`. Frame then toggles the
    /// in-stack `MANDIR_LAYOUT_MENU` surface.
    Clicked,
}

pub(crate) struct MandirLayoutInit {
    /// Connector name of the output whose bar owns this pill.
    pub(crate) monitor: String,
    /// Kept on the init for bar-side API parity (every bar widget
    /// receives the bar's orientation). The pill itself is a
    /// single icon button so orientation doesn't affect layout
    /// here.
    pub(crate) orientation: Orientation,
}

/// This output's current layout, falling back to the focused output's
/// layout for an empty monitor identity (standalone use).
fn layout_for(monitor: &str) -> Option<ActiveLayout> {
    let service = mandir_service();
    let map = service.monitor_layouts.get();
    if let Some(layout) = map.get(monitor) {
        return Some(layout.clone());
    }
    if monitor.trim().is_empty() {
        return service.active_layout.get();
    }
    None
}

#[relm4::component(pub(crate))]
impl Component for MandirLayoutModel {
    type CommandOutput = MandirLayoutCommandOutput;
    type Input = MandirLayoutInput;
    type Output = MandirLayoutOutput;
    type Init = MandirLayoutInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "mandir-layout-bar-widget",
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[name = "button"]
            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                set_icon_name: "view-list-symbolic",
                connect_clicked[sender] => move |_| {
                    sender.input(MandirLayoutInput::Clicked);
                },
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widgets = view_output!();

        // Seed the icon from the service's current snapshot so the pill
        // never flashes the generic placeholder when the layout is known.
        let initial = layout_for(&params.monitor);
        if let Some(layout) = &initial {
            widgets.button.set_icon_name(icon_for_layout(&layout.name));
        }

        // Event-driven: follow this output's layout map, not the focused
        // output's layout. Ends with the component (relm4 shutdown).
        let watch_monitor = params.monitor.clone();
        sender.command(move |out, shutdown| async move {
            let mut stream = mandir_service().monitor_layouts.watch();
            let _ = out.send(MandirLayoutCommandOutput::LayoutChanged(layout_for(
                &watch_monitor,
            )));
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(_) => {
                            let _ = out.send(MandirLayoutCommandOutput::LayoutChanged(
                                layout_for(&watch_monitor),
                            ));
                        }
                        None => break,
                    },
                }
            }
        });

        // `params.orientation` is part of the bar-widget init
        // ABI but isn't used here — the pill is a single icon.
        let _ = params.orientation;
        let model = MandirLayoutModel {
            last_active: initial,
        };

        let _ = root;
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            MandirLayoutInput::Clicked => {
                let _ = sender.output(MandirLayoutOutput::Clicked);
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
            MandirLayoutCommandOutput::LayoutChanged(next) => {
                // `None` is transient (mid-reload): keep the last icon.
                if next.is_some() && self.last_active != next {
                    if let Some(layout) = &next {
                        widgets.button.set_icon_name(icon_for_layout(&layout.name));
                    }
                    self.last_active = next;
                }
            }
        }
    }
}

fn icon_for_layout(id: &str) -> &'static str {
    match id {
        "tile" => "layout-tile-symbolic",
        "scroller" => "layout-scrolling-symbolic",
        "grid" => "layout-grid-symbolic",
        "monocle" => "layout-monocle-symbolic",
        "deck" => "layout-deck-symbolic",
        "center_tile" => "layout-center-symbolic",
        "right_tile" => "layout-right-symbolic",
        "tgmix" => "layout-mix-symbolic",
        "dwindle" => "layout-dwindle-symbolic",
        // No dedicated icon packaged for "floating" or "mosaic" yet —
        // same generic fallback both already relied on.
        _ => "view-list-symbolic",
    }
}
