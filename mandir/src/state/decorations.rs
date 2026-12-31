//! Stable render-element ids for compositor-painted surface decorations.

use super::MandirState;
use smithay::{desktop::Window, reexports::wayland_server::Resource, wayland::seat::WaylandFocus};

impl MandirState {
    /// The stable element id of one self-drawn decoration. Reusing the same
    /// id across frames lets Smithay's damage tracker skip unchanged surfaces.
    pub fn decoration_element_id(
        &self,
        surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
        kind: DecorationKind,
    ) -> smithay::backend::renderer::element::Id {
        let mut ids = self.decoration_ids.borrow_mut();
        let ids = ids.entry(surface.id()).or_insert_with(DecorationIds::new);
        match kind {
            DecorationKind::Shadow => ids.shadow.clone(),
            DecorationKind::Blur => ids.blur.clone(),
            DecorationKind::Dim => ids.dim.clone(),
            DecorationKind::GroupChip => ids.group_chip.clone(),
            DecorationKind::GroupTabIcon => ids.group_tab_icon.clone(),
            DecorationKind::TitlebarGlass => ids.titlebar_glass.clone(),
            DecorationKind::TitlebarBlur => ids.titlebar_blur.clone(),
            DecorationKind::TitlebarIcon => ids.titlebar_icon.clone(),
            DecorationKind::TitlebarButtonMin => ids.titlebar_button_min.clone(),
            DecorationKind::TitlebarButtonMax => ids.titlebar_button_max.clone(),
            DecorationKind::TitlebarButtonClose => ids.titlebar_button_close.clone(),
            DecorationKind::TitlebarButtonMinShadow => ids.titlebar_button_min_shadow.clone(),
            DecorationKind::TitlebarButtonMaxShadow => ids.titlebar_button_max_shadow.clone(),
            DecorationKind::TitlebarButtonCloseShadow => ids.titlebar_button_close_shadow.clone(),
            DecorationKind::TitlebarButtonMinRim => ids.titlebar_button_min_rim.clone(),
            DecorationKind::TitlebarButtonMaxRim => ids.titlebar_button_max_rim.clone(),
            DecorationKind::TitlebarButtonCloseRim => ids.titlebar_button_close_rim.clone(),
            DecorationKind::TitlebarGlyphMax => ids.titlebar_glyph_max.clone(),
        }
    }

    /// Use a fresh id for an X11 window without an associated Wayland surface.
    pub fn window_decoration_id(
        &self,
        window: &Window,
        kind: DecorationKind,
    ) -> smithay::backend::renderer::element::Id {
        match window.wl_surface() {
            Some(surface) => self.decoration_element_id(&surface, kind),
            None => smithay::backend::renderer::element::Id::new(),
        }
    }

    /// Drop a destroyed surface's decoration ids.
    pub fn forget_decoration_ids(
        &self,
        surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
    ) {
        self.decoration_ids.borrow_mut().remove(&surface.id());
    }
}

/// Which stable decoration id `MandirState` should return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorationKind {
    Shadow,
    Blur,
    Dim,
    /// The surface's own chip in its group's tab strip.
    GroupChip,
    /// The app icon drawn inside that chip.
    GroupTabIcon,
    /// The Solid Glass strip of the per-window titlebar.
    TitlebarGlass,
    TitlebarBlur,
    /// The app icon at the titlebar's left edge.
    TitlebarIcon,
    /// The minimize control-button background.
    TitlebarButtonMin,
    /// The maximize control-button background.
    TitlebarButtonMax,
    /// The close control-button background.
    TitlebarButtonClose,
    /// Contact shadows and light rims for the titlebar controls.
    TitlebarButtonMinShadow,
    TitlebarButtonMaxShadow,
    TitlebarButtonCloseShadow,
    TitlebarButtonMinRim,
    TitlebarButtonMaxRim,
    TitlebarButtonCloseRim,
    /// The maximize glyph's solid square.
    TitlebarGlyphMax,
}

/// Stable render-element ids owned by one surface.
pub struct DecorationIds {
    pub shadow: smithay::backend::renderer::element::Id,
    pub blur: smithay::backend::renderer::element::Id,
    pub dim: smithay::backend::renderer::element::Id,
    /// The surface's own chip in its group's tab strip.
    pub group_chip: smithay::backend::renderer::element::Id,
    /// The app icon drawn inside that chip.
    pub group_tab_icon: smithay::backend::renderer::element::Id,
    /// The Solid Glass titlebar strip.
    pub titlebar_glass: smithay::backend::renderer::element::Id,
    pub titlebar_blur: smithay::backend::renderer::element::Id,
    /// The titlebar's app icon.
    pub titlebar_icon: smithay::backend::renderer::element::Id,
    /// The minimize button background.
    pub titlebar_button_min: smithay::backend::renderer::element::Id,
    /// The maximize button background.
    pub titlebar_button_max: smithay::backend::renderer::element::Id,
    /// The close button background.
    pub titlebar_button_close: smithay::backend::renderer::element::Id,
    pub titlebar_button_min_shadow: smithay::backend::renderer::element::Id,
    pub titlebar_button_max_shadow: smithay::backend::renderer::element::Id,
    pub titlebar_button_close_shadow: smithay::backend::renderer::element::Id,
    pub titlebar_button_min_rim: smithay::backend::renderer::element::Id,
    pub titlebar_button_max_rim: smithay::backend::renderer::element::Id,
    pub titlebar_button_close_rim: smithay::backend::renderer::element::Id,
    /// The maximize glyph's solid square.
    pub titlebar_glyph_max: smithay::backend::renderer::element::Id,
}

impl DecorationIds {
    fn new() -> Self {
        use smithay::backend::renderer::element::Id;
        Self {
            shadow: Id::new(),
            blur: Id::new(),
            dim: Id::new(),
            group_chip: Id::new(),
            group_tab_icon: Id::new(),
            titlebar_glass: Id::new(),
            titlebar_blur: Id::new(),
            titlebar_icon: Id::new(),
            titlebar_button_min: Id::new(),
            titlebar_button_max: Id::new(),
            titlebar_button_close: Id::new(),
            titlebar_button_min_shadow: Id::new(),
            titlebar_button_max_shadow: Id::new(),
            titlebar_button_close_shadow: Id::new(),
            titlebar_button_min_rim: Id::new(),
            titlebar_button_max_rim: Id::new(),
            titlebar_button_close_rim: Id::new(),
            titlebar_glyph_max: Id::new(),
        }
    }
}
