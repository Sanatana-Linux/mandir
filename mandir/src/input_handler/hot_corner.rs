//! Hot corners: arm when the pointer reaches a configured corner, fire
//! the bound action after the dwell delay unless something blocks it.

use crate::state::MandirState;

pub(crate) fn update_hot_corner(state: &mut MandirState) {
    if hot_corner_blocked(state) {
        // Bail before even checking the corners; a re-entry restarts
        // the dwell cleanly once the guard lifts.
        set_hot_corner(state, None);
        return;
    }
    let corner = hot_corner_at(state, state.input_pointer.x, state.input_pointer.y);
    if state.input_timers.hot_corner_dwelling != corner {
        set_hot_corner(state, corner);
        return;
    }
    fire_hot_corner_if_due(state);
}

/// States that own the screen, where a corner trigger misbehaved:
///   * `session_locked` → `toggle_overview` while the lock surface owns
///     focus pushed the cursor through to the login prompt.
///   * a pointer or keyboard grab held by a popup → the trigger would
///     smash through the grab and dismiss the popup.
///   * a fullscreen focused window, when `hot_corner_disable_on_fullscreen`.
fn hot_corner_blocked(state: &MandirState) -> bool {
    if state.session_locked {
        return true;
    }
    if state.config.hot_corner_disable_on_fullscreen
        && state
            .focused_client_idx()
            .is_some_and(|idx| state.clients[idx].is_fullscreen)
    {
        return true;
    }
    state.seat.get_pointer().is_some_and(|p| p.is_grabbed())
        || state.seat.get_keyboard().is_some_and(|k| k.is_grabbed())
}

/// Left, top, right, bottom of a rect in logical px.
type Edges = (i32, i32, i32, i32);

/// Whether `corner` of the output spanning `out` is a corner of the whole
/// desktop spanning `all`. A corner that sits on a seam between two outputs
/// is not one: the pointer crosses it on its way to the neighbour, so a
/// trigger there fired every time the cursor changed monitors.
fn is_outer_corner(corner: crate::state::HotCorner, out: Edges, all: Edges) -> bool {
    use crate::state::HotCorner;
    let on_x = match corner {
        HotCorner::TopLeft | HotCorner::BottomLeft => out.0 == all.0,
        HotCorner::TopRight | HotCorner::BottomRight => out.2 == all.2,
    };
    let on_y = match corner {
        HotCorner::TopLeft | HotCorner::TopRight => out.1 == all.1,
        HotCorner::BottomLeft | HotCorner::BottomRight => out.3 == all.3,
    };
    on_x && on_y
}

/// The corner `(x, y)` sits in: a 1×1 logical-pixel rect at one of the
/// four corners of the desktop's bounding box (niri's
/// `Rectangle::new(corner, (1, 1))`), never at a seam between outputs.
fn hot_corner_at(state: &MandirState, x: f64, y: f64) -> Option<crate::state::HotCorner> {
    use crate::state::HotCorner;
    let edges: Vec<Edges> = state
        .space
        .outputs()
        .filter_map(|output| state.space.output_geometry(output))
        .map(|g| (g.loc.x, g.loc.y, g.loc.x + g.size.w, g.loc.y + g.size.h))
        .collect();
    let all = edges
        .iter()
        .fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |a, e| {
            (a.0.min(e.0), a.1.min(e.1), a.2.max(e.2), a.3.max(e.3))
        });
    edges.iter().find_map(|&out| {
        let x0 = out.0 as f64;
        let y0 = out.1 as f64;
        let x1 = out.2 as f64;
        let y1 = out.3 as f64;
        [
            HotCorner::TopLeft,
            HotCorner::TopRight,
            HotCorner::BottomLeft,
            HotCorner::BottomRight,
        ]
        .into_iter()
        .filter(|corner| is_outer_corner(*corner, out, all))
        .find(|corner| {
            let zone = corner.zone_size(&state.config);
            let horizontal = match corner {
                HotCorner::TopLeft | HotCorner::BottomLeft => x >= x0 && x < x0 + zone,
                HotCorner::TopRight | HotCorner::BottomRight => x < x1 && x >= x1 - zone,
            };
            let vertical = match corner {
                HotCorner::TopLeft | HotCorner::TopRight => y >= y0 && y < y0 + zone,
                HotCorner::BottomLeft | HotCorner::BottomRight => y < y1 && y >= y1 - zone,
            };
            horizontal && vertical
        })
    })
}

/// Enter / leave a corner. Entering arms the dwell and a one-shot timer
/// for it, so a cursor parked in the corner fires without further
/// motion; leaving disarms both.
fn set_hot_corner(state: &mut MandirState, corner: Option<crate::state::HotCorner>) {
    if state.input_timers.hot_corner_dwelling == corner {
        return;
    }
    if let Some(token) = state.input_timers.hot_corner_timer.take() {
        state.loop_handle.remove(token);
    }
    state.input_timers.hot_corner_dwelling = corner;
    state.input_timers.hot_corner_armed_at = corner.map(|_| std::time::Instant::now());
    if corner.is_none() {
        return;
    }
    let dwell = std::time::Duration::from_millis(state.config.hot_corner_dwell_ms as u64);
    let timer = calloop::timer::Timer::from_duration(dwell);
    match state
        .loop_handle
        .insert_source(timer, |_, _, state: &mut MandirState| {
            // Clear before anything else: the source is dropped on return,
            // and `remove` on a stale token could hit a reused slot.
            state.input_timers.hot_corner_timer = None;
            if hot_corner_blocked(state) {
                set_hot_corner(state, None);
            } else {
                fire_hot_corner_if_due(state);
            }
            calloop::timer::TimeoutAction::Drop
        }) {
        Ok(token) => state.input_timers.hot_corner_timer = Some(token),
        Err(e) => tracing::warn!("hot corner dwell timer: {e}"),
    }
}

/// Fire the dwelt-in corner's action once the dwell has elapsed, then
/// disarm so it doesn't re-fire while the cursor stays put — the user
/// has to leave and re-enter.
fn fire_hot_corner_if_due(state: &mut MandirState) {
    let (Some(corner), Some(armed)) = (
        state.input_timers.hot_corner_dwelling,
        state.input_timers.hot_corner_armed_at,
    ) else {
        return;
    };
    let dwell = std::time::Duration::from_millis(state.config.hot_corner_dwell_ms as u64);
    if armed.elapsed() < dwell {
        return;
    }
    state.input_timers.hot_corner_armed_at = None;
    if let Some(token) = state.input_timers.hot_corner_timer.take() {
        state.loop_handle.remove(token);
    }
    let action = corner.action_str(&state.config).trim().to_string();
    if action.is_empty() {
        return;
    }
    tracing::info!(target: "hot_corner", corner = ?corner, action = %action, "fired");
    let arg = mandir_config::Arg::default();
    crate::dispatch::dispatch_action(state, &action, &arg);
}

#[path = "hot_corner_tests.rs"]
#[cfg(test)]
mod hot_corner_tests;
