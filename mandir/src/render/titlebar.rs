//! Per-window titlebar geometry — the pure layout half of the
//! compositor-drawn titlebar.
//!
//! mandir forces server-side decorations (see
//! `state::handlers::xdg_decoration`), so the client draws no CSD header
//! of its own and the compositor paints one. This module is the part that
//! can be reasoned about without a GPU: given a window's geometry and a
//! strip height, it lays out the three sections the titlebar carries —
//! app icon far-left, window title in the middle, and the
//! minimize / maximize / close buttons far-right, justified space-between
//! across the strip — and hit-tests a pointer position back to the section
//! it landed on.
//!
//! Everything here is integer arithmetic over [`Rect`] in global-logical
//! coordinates (the same space as `client.geom`), mirroring
//! `render::group_tabs::chip_rects`. The render and input layers translate
//! to output-local / physical coords and draw the glyphs; neither recomputes
//! a rectangle, so the drawn strip and the clickable regions can never
//! drift apart.
//!
//! `client.geom` is the outer allocation. The strip occupies its top band;
//! the client surface is configured and mapped into [`content_rect`] below
//! it. Move/resize grabs keep using the outer allocation.

use crate::layout::Rect;

/// Resolve whether a client gets compositor chrome. GTK portal file choosers
/// are separate toplevels, so the compositor must recognize their app id and
/// request title instead of inheriting the requesting app's decoration.
pub fn effective_height(configured: i32, fullscreen: bool, app_id: &str, title: &str) -> i32 {
    if fullscreen || is_file_chooser(app_id, title) {
        return 0;
    }
    configured
}

fn is_file_chooser(app_id: &str, title: &str) -> bool {
    let app_id = app_id.to_ascii_lowercase();
    if app_id.contains("filechooser") || app_id.contains("file-chooser") {
        return true;
    }

    let gtk_portal = app_id.contains("portal") && app_id.contains("gtk");
    let title = title.trim().to_ascii_lowercase();
    gtk_portal
        && [
            "choose ",
            "select ",
            "open ",
            "save ",
            "import ",
            "export ",
            "add a search folder",
        ]
        .iter()
        .any(|prefix| title.starts_with(prefix))
}

/// The client surface begins below the titlebar, so its top corners are
/// square. The decoration frame keeps the configured top radii and the
/// titlebar supplies those outer rounded corners.
pub fn content_corner_shape(mut shape: [f32; 4], titlebar_height: i32) -> [f32; 4] {
    if titlebar_height > 0 {
        shape[0] = 0.0;
        shape[1] = 0.0;
    }
    shape
}

/// Which control button a laid-out [`TitlebarButton`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarButtonKind {
    Minimize,
    Maximize,
    Close,
}

/// One control button and the rect it occupies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlebarButton {
    pub kind: TitlebarButtonKind,
    pub rect: Rect,
}

/// The laid-out titlebar for one window: the full strip plus the icon,
/// title and the three buttons, all in global-logical coords.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlebarLayout {
    /// The whole strip — the window's top `height` pixels.
    pub strip: Rect,
    /// The app icon: a square at the far left, vertically centred.
    pub icon: Rect,
    /// The title text area: the section between the icon and the
    /// leftmost button. The renderer centres (and ellipsizes) the text
    /// inside it; a zero/negative width means the window is too narrow for
    /// a title and it is skipped.
    pub title: Rect,
    /// The three control buttons, far right, ordered minimize, maximize,
    /// close (close outermost).
    pub buttons: [TitlebarButton; 3],
}

/// What a pointer press at `(x, y)` landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarHit {
    /// A control button — the caller dispatches its action.
    Button(TitlebarButtonKind),
    /// Anywhere else on the strip (icon, title, empty space): press +
    /// hold drags the window, a double-click toggles maximize.
    Body,
}

/// Match the bar-pill surface: 12% at rest, 17% on hover, and 22% while
/// a pressed pointer remains over the control.
pub fn button_state_alpha(hovered: bool, pressed: bool) -> f32 {
    if hovered && pressed {
        0.22
    } else if hovered {
        0.17
    } else {
        0.12
    }
}

/// Edge padding (and the gap between sections) for a strip of `height`:
/// one eighth of the height, clamped so a short strip does not swallow
/// itself and a tall one does not look cramped. Shared by the layout and
/// its tests so the two can never disagree.
fn edge_margin(height: i32) -> i32 {
    (height / 8).clamp(2, 6)
}

/// Lay out the reserved titlebar band of the outer allocation `geom`.
///
/// `height` is the strip height; the icon and the buttons are squares that
/// fill it minus a small edge margin, so they scale with the strip. Returns
/// `None` for a degenerate window (no area) or a non-positive height — the
/// caller then draws no titlebar.
pub fn titlebar_layout(geom: Rect, height: i32) -> Option<TitlebarLayout> {
    if height <= 0 || geom.width <= 0 || geom.height <= 0 {
        return None;
    }

    let height = height.min(geom.height.saturating_sub(1));
    // Edge padding and the gap between sections scale with the strip so a
    // tall titlebar does not look cramped and a short one does not swallow
    // itself. `margin` doubles as the gap between the title and the buttons.
    let margin = edge_margin(height);
    let side = (height - 2 * margin).min((geom.width - 5 * margin) / 4);
    if side <= 0 {
        return None;
    }

    // The strip never grows past the window it sits on.
    let strip = Rect::new(geom.x, geom.y, geom.width, height);
    let strip_h = strip.height;

    // Icon: far left, vertically centred in the strip.
    let icon = Rect::new(strip.x + margin, strip.y + (strip_h - side) / 2, side, side);

    // Buttons: far right, close outermost, spaced by `margin`, vertically
    // centred. Laid out right-to-left so the close button pins to the edge.
    let btn_y = strip.y + (strip_h - side) / 2;
    let close_x = strip.x + strip.width - margin - side;
    let max_x = close_x - margin - side;
    let min_x = max_x - margin - side;
    let buttons = [
        TitlebarButton {
            kind: TitlebarButtonKind::Minimize,
            rect: Rect::new(min_x, btn_y, side, side),
        },
        TitlebarButton {
            kind: TitlebarButtonKind::Maximize,
            rect: Rect::new(max_x, btn_y, side, side),
        },
        TitlebarButton {
            kind: TitlebarButtonKind::Close,
            rect: Rect::new(close_x, btn_y, side, side),
        },
    ];

    // Title: the section between the icon and the leftmost button. Clamped
    // to zero width on a narrow window — the renderer skips a title whose
    // width is not positive rather than overlapping the icon or buttons.
    let title_x =
        (icon.x + icon.width + margin).max(strip.x + (strip.x + strip.width - (min_x - margin)));
    let title_right = min_x - margin;
    let title = Rect::new(
        title_x,
        strip.y + margin,
        (title_right - title_x).max(0),
        strip_h - 2 * margin,
    );

    Some(TitlebarLayout {
        strip,
        icon,
        title,
        buttons,
    })
}

/// The compositor draws a compact solid maximize square instead of relying on
/// a font's square character, which may be absent from the configured sans face.
pub fn maximize_glyph_rect(button: Rect) -> Option<Rect> {
    let available = button.width.min(button.height);
    if available <= 6 {
        return None;
    }

    let size = (available / 4).max(3);
    let x = button.x + (button.width - size) / 2;
    let y = button.y + (button.height - size) / 2;
    Some(Rect::new(x, y, size, size))
}

/// Client content below the reserved chrome; disabled/fullscreen callers
/// pass height zero and keep the allocation unchanged.
pub fn content_rect(outer: Rect, height: i32) -> Rect {
    let Some(layout) = titlebar_layout(outer, height) else {
        return outer;
    };
    Rect::new(
        outer.x,
        outer.y.saturating_add(layout.strip.height),
        outer.width,
        outer.height - layout.strip.height,
    )
}

impl TitlebarLayout {
    /// Which section of the titlebar `(x, y)` (global-logical) landed on,
    /// or `None` outside the strip. Buttons win over the body so a click on
    /// a button never starts a drag.
    pub fn hit_test(&self, x: i32, y: i32) -> Option<TitlebarHit> {
        if !contains(self.strip, x, y) {
            return None;
        }
        for b in &self.buttons {
            if contains(b.rect, x, y) {
                return Some(TitlebarHit::Button(b.kind));
            }
        }
        Some(TitlebarHit::Body)
    }
}

fn contains(r: Rect, x: i32, y: i32) -> bool {
    x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test strip height; the layout maths is height-agnostic. 32 matches
    /// the config default so the tests exercise the real default.
    const DEFAULT_HEIGHT: i32 = 32;

    fn layout(w: i32, h: i32) -> TitlebarLayout {
        titlebar_layout(Rect::new(0, 0, w, h), DEFAULT_HEIGHT).expect("valid layout")
    }

    #[test]
    fn maximize_glyph_is_a_centered_solid_square() {
        let button = Rect::new(10, 20, 24, 24);
        assert_eq!(maximize_glyph_rect(button), Some(Rect::new(19, 29, 6, 6)));
    }

    #[test]
    fn maximize_glyph_skips_buttons_too_small_for_a_visible_square() {
        assert!(maximize_glyph_rect(Rect::new(0, 0, 6, 6)).is_none());
    }

    #[test]
    fn titlebar_buttons_match_bar_rest_hover_and_pressed_fills() {
        assert_eq!(button_state_alpha(false, false), 0.12);
        assert_eq!(button_state_alpha(false, true), 0.12);
        assert_eq!(button_state_alpha(true, false), 0.17);
        assert_eq!(button_state_alpha(true, true), 0.22);
    }

    #[test]
    fn degenerate_inputs_produce_no_titlebar() {
        assert!(titlebar_layout(Rect::new(0, 0, 0, 100), 32).is_none());
        assert!(titlebar_layout(Rect::new(0, 0, 100, 0), 32).is_none());
        assert!(titlebar_layout(Rect::new(0, 0, 100, 100), 0).is_none());
        assert!(titlebar_layout(Rect::new(0, 0, 100, 100), -5).is_none());
    }

    #[test]
    fn portal_file_choosers_have_no_compositor_titlebar() {
        assert_eq!(
            effective_height(32, false, "org.gtk.portal.desktop", "Choose a picture"),
            0
        );
        assert_eq!(
            effective_height(
                32,
                false,
                "org.freedesktop.impl.portal.desktop.gtk",
                "Import VPN Profile"
            ),
            0
        );
        assert_eq!(
            effective_height(32, false, "org.gtk.FileChooser", "Files"),
            0
        );
        assert_eq!(
            effective_height(32, false, "org.gnome.Nautilus", "Files"),
            32
        );
        assert_eq!(effective_height(32, true, "org.gnome.Nautilus", "Files"), 0);
    }

    #[test]
    fn titlebar_owns_the_outer_top_corner_radii() {
        assert_eq!(
            content_corner_shape([1.0, 1.0, 0.75, 0.5], 32),
            [0.0, 0.0, 0.75, 0.5]
        );
        assert_eq!(
            content_corner_shape([1.0, 1.0, 0.75, 0.5], 0),
            [1.0, 1.0, 0.75, 0.5]
        );
    }

    #[test]
    fn strip_is_above_content_inside_the_outer_allocation() {
        let l = titlebar_layout(Rect::new(10, 20, 300, 200), 32).unwrap();
        assert_eq!(l.strip, Rect::new(10, 20, 300, 32));
        let content = content_rect(Rect::new(10, 20, 300, 200), 32);
        assert_eq!(content, Rect::new(10, 52, 300, 168));
        assert_eq!(l.strip.y + l.strip.height, content.y);
        assert_eq!(l.hit_test(content.x + 10, content.y), None);
    }

    #[test]
    fn strip_is_clamped_to_a_short_window() {
        let l = titlebar_layout(Rect::new(0, 0, 300, 20), 32).unwrap();
        assert_eq!(l.strip.height, 19);
        assert_eq!(content_rect(Rect::new(0, 0, 300, 20), 32).height, 1);
    }

    #[test]
    fn icon_is_far_left_and_vertically_centred() {
        let l = layout(400, 300);
        let m = edge_margin(DEFAULT_HEIGHT);
        // Far left: starts at the strip's left edge + margin.
        assert_eq!(l.icon.x, l.strip.x + m);
        // Square, and centred vertically inside the strip.
        assert_eq!(l.icon.width, l.icon.height);
        assert_eq!(l.icon.y + l.icon.height / 2, l.strip.y + l.strip.height / 2);
    }

    #[test]
    fn buttons_are_far_right_close_outermost_in_order() {
        let l = layout(400, 300);
        let m = edge_margin(DEFAULT_HEIGHT);
        let [min, max, close] = l.buttons;
        // Close pins to the right edge.
        assert_eq!(
            close.rect.x + close.rect.width,
            l.strip.x + l.strip.width - m
        );
        // Left-to-right order is minimize, maximize, close.
        assert!(min.rect.x < max.rect.x);
        assert!(max.rect.x < close.rect.x);
        // Evenly spaced and equal-sized squares.
        assert_eq!(max.rect.x - (min.rect.x + min.rect.width), m);
        assert_eq!(close.rect.x - (max.rect.x + max.rect.width), m);
        assert_eq!(min.rect.width, min.rect.height);
    }

    #[test]
    fn title_sits_between_icon_and_buttons() {
        let l = layout(400, 300);
        let [min, _, _] = l.buttons;
        assert!(l.title.x >= l.icon.x + l.icon.width);
        assert!(l.title.x + l.title.width <= min.rect.x);
        assert!(l.title.width > 0);
    }

    #[test]
    fn narrow_window_collapses_the_title_without_overlap() {
        // Just wide enough for icon + three buttons + margins, no title left.
        let l = layout(120, 300);
        assert_eq!(l.title.width, 0);
        // The buttons still pin to the right and stay inside the strip.
        let [_, _, close] = l.buttons;
        assert!(close.rect.x + close.rect.width <= l.strip.x + l.strip.width);
        // Icon and leftmost button do not overlap.
        let [min, _, _] = l.buttons;
        assert!(min.rect.x >= l.icon.x + l.icon.width);
    }

    #[test]
    fn hit_test_maps_points_to_sections() {
        let l = layout(400, 300);
        let [min, _, close] = l.buttons;

        // Outside the strip: nothing.
        assert_eq!(l.hit_test(0, 100), None); // below the strip
        assert_eq!(l.hit_test(200, -1), None); // above the strip
        assert_eq!(l.hit_test(-1, 10), None); // left of the strip

        // Button centres resolve to their kind.
        assert_eq!(
            l.hit_test(
                min.rect.x + min.rect.width / 2,
                min.rect.y + min.rect.height / 2
            ),
            Some(TitlebarHit::Button(TitlebarButtonKind::Minimize))
        );
        assert_eq!(
            l.hit_test(
                close.rect.x + close.rect.width / 2,
                close.rect.y + close.rect.height / 2
            ),
            Some(TitlebarHit::Button(TitlebarButtonKind::Close))
        );

        // The title area and empty strip space are the drag body.
        assert_eq!(
            l.hit_test(l.title.x + l.title.width / 2, l.title.y + 1),
            Some(TitlebarHit::Body)
        );
    }

    #[test]
    fn hit_test_button_wins_over_body_on_overlap() {
        let l = layout(400, 300);
        // A point inside a button is that button even though it is also
        // inside the strip (the body region).
        let c = l.buttons[2].rect;
        assert_eq!(
            l.hit_test(c.x, c.y),
            Some(TitlebarHit::Button(TitlebarButtonKind::Close))
        );
    }

    #[test]
    fn disabled_chrome_keeps_the_entire_content_rect() {
        let outer = Rect::new(10, 20, 300, 200);
        assert_eq!(content_rect(outer, 0), outer);
        assert_eq!(content_rect(Rect::new(0, 0, 300, 1), 32).height, 1);
    }
}
