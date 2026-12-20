//! Pure tests for the seam rule in `hot_corner_at`: a corner counts only when
//! it is a corner of the whole desktop, never a point where two outputs meet.
//! No compositor or display needed.

use super::{Edges, is_outer_corner};
use crate::state::HotCorner;

// HDMI-A-1 (1920x1080) at the origin, eDP-1 (2560x1600) to its right, the
// layout of the user's desktop.
const HDMI: Edges = (0, 0, 1920, 1080);
const EDP: Edges = (1920, 0, 4480, 1600);
const ALL: Edges = (0, 0, 4480, 1600);

#[test]
fn top_right_counts_only_on_the_rightmost_output() {
    assert!(is_outer_corner(HotCorner::TopRight, EDP, ALL));
    assert!(
        !is_outer_corner(HotCorner::TopRight, HDMI, ALL),
        "the HDMI top-right pixel is the seam with eDP-1, not a desktop corner"
    );
}

#[test]
fn top_left_counts_only_on_the_leftmost_output() {
    assert!(is_outer_corner(HotCorner::TopLeft, HDMI, ALL));
    assert!(
        !is_outer_corner(HotCorner::TopLeft, EDP, ALL),
        "the eDP-1 top-left pixel is the seam with HDMI-A-1"
    );
}

#[test]
fn bottom_corners_need_the_desktop_bottom_edge() {
    // eDP-1 is the taller output, so only it reaches the desktop's bottom.
    assert!(is_outer_corner(HotCorner::BottomRight, EDP, ALL));
    assert!(!is_outer_corner(HotCorner::BottomLeft, HDMI, ALL));
    assert!(!is_outer_corner(HotCorner::BottomRight, HDMI, ALL));
}

#[test]
fn a_single_output_keeps_all_four_corners() {
    for corner in [
        HotCorner::TopLeft,
        HotCorner::TopRight,
        HotCorner::BottomLeft,
        HotCorner::BottomRight,
    ] {
        assert!(is_outer_corner(corner, HDMI, HDMI));
    }
}
