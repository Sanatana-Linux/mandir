//! Selection-family handlers — clipboard / primary selection / X11
//! mirror.
//!
//! Bundles the four protocols that together implement copy-paste:
//! `wl_data_device_manager` (drag / drop / clipboard from native
//! clients), `wp_primary_selection` (middle-click paste),
//! `wlr_data_control` (clipboard managers like CopyQ / cliphist /
//! clipse), and the bridging `SelectionHandler` that mirrors
//! Wayland selections into XWayland and back.

use std::os::unix::io::OwnedFd;

use smithay::{
    input::{Seat, dnd::DndGrabHandler},
    wayland::selection::{
        SelectionHandler, SelectionSource, SelectionTarget,
        data_device::{DataDeviceHandler, DataDeviceState, WaylandDndGrabHandler},
        ext_data_control::{
            DataControlHandler as ExtDataControlHandler, DataControlState as ExtDataControlState,
        },
        primary_selection::{PrimarySelectionHandler, PrimarySelectionState},
        wlr_data_control::{DataControlHandler, DataControlState},
    },
};

use crate::state::MandirState;

impl SelectionHandler for MandirState {
    type SelectionUserData = ();

    fn new_selection(
        &mut self,
        ty: SelectionTarget,
        source: Option<SelectionSource>,
        _seat: Seat<Self>,
    ) {
        if let Some(xwm) = self.xwm.as_mut() {
            if let Err(err) = xwm.new_selection(ty, source.map(|source| source.mime_types())) {
                tracing::warn!(?err, ?ty, "failed to mirror Wayland selection to XWayland");
            }
        }
    }

    fn send_selection(
        &mut self,
        ty: SelectionTarget,
        mime_type: String,
        fd: OwnedFd,
        _seat: Seat<Self>,
        _user_data: &(),
    ) {
        if let Some(xwm) = self.xwm.as_mut() {
            if let Err(err) = xwm.send_selection(ty, mime_type, fd) {
                tracing::warn!(?err, ?ty, "failed to send Wayland selection to XWayland");
            }
        }
    }
}

impl DataDeviceHandler for MandirState {
    fn data_device_state(&mut self) -> &mut DataDeviceState {
        &mut self.protocols.data_device
    }
}
impl WaylandDndGrabHandler for MandirState {
    /// Start the drag'n'drop grab. Smithay's default is to CANCEL the
    /// source, which silently kills every drag between apps; the grab is
    /// what routes motion to the hovered target, offers the mime types and
    /// performs the drop.
    fn dnd_requested<S: smithay::input::dnd::Source>(
        &mut self,
        source: S,
        icon: Option<smithay::reexports::wayland_server::protocol::wl_surface::WlSurface>,
        seat: Seat<Self>,
        serial: smithay::utils::Serial,
        type_: smithay::input::dnd::GrabType,
    ) {
        use smithay::input::dnd::{DnDGrab, GrabType};
        use smithay::input::pointer::Focus;

        self.dnd_icon = icon;

        match type_ {
            GrabType::Pointer => {
                let Some(pointer) = seat.get_pointer() else {
                    source.cancel();
                    return;
                };
                let Some(start_data) = pointer.grab_start_data() else {
                    source.cancel();
                    return;
                };
                let grab =
                    DnDGrab::new_pointer(&self.display_handle, start_data, source, seat.clone());
                pointer.set_grab(self, grab, serial, Focus::Keep);
            }
            GrabType::Touch => {
                let Some(touch) = seat.get_touch() else {
                    source.cancel();
                    return;
                };
                let Some(start_data) = touch.grab_start_data() else {
                    source.cancel();
                    return;
                };
                let grab =
                    DnDGrab::new_touch(&self.display_handle, start_data, source, seat.clone());
                touch.set_grab(self, grab, serial);
            }
        }
    }
}
impl DndGrabHandler for MandirState {
    /// The drop ended: the icon has no reason to stay on screen.
    fn dropped(
        &mut self,
        _target: Option<smithay::input::dnd::DndTarget<'_, Self>>,
        _validated: bool,
        _seat: Seat<Self>,
        _location: smithay::utils::Point<f64, smithay::utils::Logical>,
    ) {
        self.dnd_icon = None;
    }

    /// The grab was cancelled (source died, seat reset): same cleanup.
    fn cancelled(
        &mut self,
        _seat: Seat<Self>,
        _location: smithay::utils::Point<f64, smithay::utils::Logical>,
    ) {
        self.dnd_icon = None;
    }
}

impl PrimarySelectionHandler for MandirState {
    fn primary_selection_state(&mut self) -> &mut PrimarySelectionState {
        &mut self.protocols.primary_selection
    }
}

impl DataControlHandler for MandirState {
    fn data_control_state(&mut self) -> &mut DataControlState {
        &mut self.protocols.data_control
    }
}

impl ExtDataControlHandler for MandirState {
    fn data_control_state(&mut self) -> &mut ExtDataControlState {
        &mut self.protocols.ext_data_control
    }
}
