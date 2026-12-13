//! `wp-color-representation-v1` (staging) handler.
//!
//! The logic lives in `crate::protocols::color_representation`;
//! `MandirState` only exposes the manager state (surface-exists
//! bookkeeping).

use crate::{
    delegate_color_representation,
    protocols::color_representation::{ColorRepresentationHandler, ColorRepresentationState},
    state::MandirState,
};

impl ColorRepresentationHandler for MandirState {
    fn color_representation_state(&mut self) -> &mut ColorRepresentationState {
        &mut self.protocols.color_representation
    }
}
delegate_color_representation!(MandirState);
