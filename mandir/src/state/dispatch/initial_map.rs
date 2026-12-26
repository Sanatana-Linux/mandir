//! The deferred initial map of a new toplevel: window rules, placement
//! and focus policy once its first commit arrives (or the lock ends).

use smithay::{desktop::WindowSurface, wayland::seat::WaylandFocus};

use crate::state::{
    FocusTarget, MandirState, WindowRuleReason, read_toplevel_identity, read_toplevel_size_hints,
};

// ── Deferred initial map (out-of-trait helper) ───────────────────────────────

impl MandirState {
    /// Finalize the deferred initial map of a client created in
    /// `new_toplevel` but held back from `space.map_element` until its
    /// app_id had a chance to arrive. Called from the commit handler
    /// the first time a buffer is attached to the toplevel's surface.
    /// At this point Qt clients have invariably set `app_id`, so
    /// window rules can be applied with their full intended effect
    /// (`isfloating`, custom geom, tag pinning, …) BEFORE the window
    /// is ever placed in the smithay space — no rule-jump flicker.
    pub(crate) fn finalize_initial_map(&mut self, idx: usize) {
        self.finalize_initial_map_with_policy(idx, true, true);
    }

    fn finalize_initial_map_with_policy(
        &mut self,
        idx: usize,
        allow_focus: bool,
        allow_animation: bool,
    ) {
        // Sync the latest app_id / title from the surface before
        // running window rules — by this point Qt has had its chance.
        if idx >= self.clients.len() {
            return;
        }
        if let WindowSurface::Wayland(toplevel) = self.clients[idx].window.underlying_surface() {
            let (app_id, title) = read_toplevel_identity(toplevel);
            // Baseline size hints from the app's own xdg_toplevel request
            // (e.g. a chat client's "don't go narrower than 300px"). A
            // window_rules.conf rule with a nonzero value overrides this
            // right below, in `reapply_rules` -> `apply_matched_window_rules`.
            let (min_w, min_h, max_w, max_h) = read_toplevel_size_hints(toplevel);
            self.clients[idx].app_id = app_id;
            self.clients[idx].title = title;
            self.clients[idx].min_width = min_w;
            self.clients[idx].min_height = min_h;
            self.clients[idx].max_width = max_w;
            self.clients[idx].max_height = max_h;
        }

        // Now run rules with the live app_id/title.
        let _changed = self.reapply_rules(idx, WindowRuleReason::InitialMap);

        // Tag-home redirect: if rules picked tag N but didn't pin a
        // monitor, route to the tag's home output.
        let no_explicit_monitor = !self
            .matching_rules_for(&self.clients[idx])
            .iter()
            .any(|(_, r)| r.monitor.is_some());
        if no_explicit_monitor {
            if let Some(home) = self.tag_home_monitor(self.clients[idx].tags) {
                self.clients[idx].monitor = home;
            }
        }
        // A window a session restore relaunched goes to its saved place,
        // over the window rules (the workspace-restore plugin's exec rule).
        let app_id = self.clients[idx].app_id.clone();
        if let Some((mon, tags)) = self.session_take_placement(&app_id) {
            self.clients[idx].monitor = mon;
            self.clients[idx].tags = tags;
        }

        let target_mon = self.clients[idx].monitor;
        // A dialog / utility toplevel (one with a parent) floats over that
        // parent instead of joining the tiling container.
        self.float_transient_dialog(idx, target_mon);
        let focus_new = allow_focus
            && !self.clients[idx].no_focus
            && !self.clients[idx].open_silent
            && !self.focus_is_held(Some(idx));
        let window = self.clients[idx].window.clone();

        let map_loc = self
            .monitors
            .get(target_mon)
            .map(|m| (m.monitor_area.x, m.monitor_area.y))
            .unwrap_or((0, 0));
        self.space.map_element(window.clone(), map_loc, true);

        if focus_new {
            if target_mon < self.monitors.len() {
                self.monitors[target_mon].prev_selected = self.monitors[target_mon].selected;
                self.monitors[target_mon].selected = Some(idx);
            }
            self.focus_surface(Some(FocusTarget::Window(window)));
        }

        // Mark the client mapped BEFORE arrange so the layout pass
        // sees it as a real participant.
        self.clients[idx].is_initial_map_pending = false;
        // Stamp the map time so `send_frame_callbacks` can keep nudging this
        // window for `warmup_hidden_ms` even on a hidden tag (lets Electron /
        // CEF apps launched at login finish initialising without visiting
        // their tag).
        self.clients[idx].mapped_at = Some(std::time::Instant::now());

        // Auto-group by `group:1` windowrule (no-op unless a rule
        // matched). Runs before the arrange below so the collapse to a
        // single slot lands in the same map pass.
        self.maybe_auto_group(idx);
        self.session_window_mapped(idx);

        // Promote initial size-state rules to protocol states as well.
        if self.clients[idx].is_fullscreen
            && self.clients[idx].fullscreen_mode == crate::state::FullscreenMode::Off
            && target_mon < self.monitors.len()
        {
            self.set_client_fullscreen_mode(idx, crate::state::FullscreenMode::WorkArea);
        } else if self.clients[idx].is_maximized_screen && target_mon < self.monitors.len() {
            self.set_client_maximized(idx, true);
        } else if !self.monitors.is_empty() {
            self.arrange_monitor(target_mon);
        }

        // Named scratchpad bootstrap. If the windowrule flagged this
        // client as a named scratchpad (mango's `isnamedscratchpad:1`
        // pattern), promote it to a *visible* scratchpad on first
        // map: `is_in_scratchpad = true`, `is_scratchpad_show = true`,
        // float_geom from the rule, focus retained. The user-side
        // mental model is "press the bind → my scratchpad appears
        // here", so the very first press of the toggle key (which
        // spawned the app in the first place because nothing was
        // running) MUST land a visible window. Subsequent presses
        // toggle hide / show via the regular `switch_scratchpad_state`
        // path.
        //
        // Earlier this branch tucked the freshly-spawned client away
        // (unmap + is_minimized) on the theory that the spawn-cmd
        // and the visibility toggle were two separate steps. They
        // aren't on the user side — pressing the bind once should
        // result in a visible scratchpad; pressing again should
        // hide it. Only the second-and-later cycles go through
        // toggle_named_scratchpad's switch_scratchpad_state branch.
        if self.clients[idx].is_named_scratchpad && !self.clients[idx].is_in_scratchpad {
            self.clients[idx].is_in_scratchpad = true;
            self.clients[idx].is_scratchpad_show = true;
            self.clients[idx].is_floating = true;
            // A freshly launched (or relaunched-after-close) scratchpad gets
            // the same default as a toggle: 70 % × 70 % of the work area, top
            // centre (unless a window rule pins its size, or it opened
            // maximized/fullscreen). The earlier float_geom was whatever the
            // default float placement chose, not the scratchpad geometry.
            let maximized = self.clients[idx].fullscreen_mode != crate::state::FullscreenMode::Off
                || self.clients[idx].is_maximized_screen;
            if !maximized
                && target_mon < self.monitors.len()
                && let Some(geom) = self.scratchpad_default_geom(idx, target_mon)
            {
                self.clients[idx].float_geom = geom;
                self.clients[idx].geom = geom;
                let window = self.clients[idx].window.clone();
                self.space.map_element(window, (geom.x, geom.y), true);
                self.arrange_monitor(target_mon);
            }
            tracing::info!(
                "named_scratchpad bootstrap: app_id={} visible from first map",
                self.clients[idx].app_id,
            );
        }

        // Note: clients that mapped onto a non-active tag intentionally
        // get NO bootstrap configure here. An earlier version of this
        // code seeded `c.geom` with the monitor's work area and sent a
        // matching configure so the client could commit at "some size"
        // during launch. That actively hurt: XWayland clients (Spotify
        // is the canonical case) commit at the bootstrap size, cache
        // it as their natural extent, and then resist the smaller
        // configure the eventual tag-switch arrange tries to send —
        // the surface stays stuck at the larger bootstrap size and the
        // `clipped_surface` shader ends up cropping the right / bottom
        // of the visible content. Leaving `c.geom` at the default zero
        // rect lets `view_tag`'s "skip tag-in staging when c.geom is
        // degenerate" branch fall through to `arrange_monitor`'s
        // direct-snap path, which sends a *first* configure at the
        // real slot size. Native Wayland clients always honour that
        // first configure; XWayland clients honour it far more
        // reliably than a subsequent shrink.

        // Kick off the open animation if globally enabled, this client
        // didn't opt out (window-rule `no_animation` / `open_silent`),
        // and the user configured a non-zero open duration. The
        // renderer captures the surface into a `GlesTexture` on the
        // very next frame (driven by `opening_capture_pending`) and
        // from then on the live `wl_surface` is hidden — we only draw
        // the snapshot through `OpenCloseRenderElement` until the
        // curve settles. This eliminates the "instant pop at the new
        // geom for one frame, then the animation kicks in" flash that
        // pure wrap-the-live-surface approaches produce.
        if allow_animation
            && self.config.animations
            && self.config.animation_duration_open > 0
            && !self.clients[idx].no_animation
            && !self.clients[idx].open_silent
        {
            // Per-client override (set by window-rule
            // `animation_type_open=…`) wins over the global config.
            let kind_str = self.clients[idx]
                .animation_type_open
                .clone()
                .unwrap_or_else(|| self.config.animation_type_open.clone());
            let kind = crate::render::open_close::OpenCloseKind::parse(&kind_str);
            let now = crate::utils::now_ms();
            self.clients[idx].opening_animation = Some(crate::animation::OpenCloseClientAnim {
                kind,
                time_started: now,
                duration: self.config.animation_duration_open,
                progress: 0.0,
                extreme_scale: self.config.zoom_initial_ratio.clamp(0.05, 1.0),
            });
            self.clients[idx].opening_capture_pending = true;
            self.request_repaint();
        }

        tracing::info!(
            "finalize_initial_map: app_id={} idx={idx} monitor={target_mon} \
             floating={} tags={:#x} open_anim={}",
            self.clients[idx].app_id,
            self.clients[idx].is_floating,
            self.clients[idx].tags,
            self.clients[idx].opening_animation.is_some(),
        );

        // Phase 3 scripting: invoke `on_window_open` handlers now
        // that app_id / title / window-rules have all settled. A
        // handler that calls `focused_appid()` sees the just-mapped
        // window's identity, and dispatches like `tagview` /
        // `togglefloating` apply to it because focus has already
        // been pushed to it earlier in this function.
        crate::scripting::fire_window_open(self);

        // Notify xdp-gnome's window picker so a live screencast
        // share dialog refreshes its list while open.
        self.emit_windows_changed();
    }

    /// The client index of `idx`'s parent toplevel, Wayland (`xdg_toplevel`
    /// parent) or X11 (`WM_TRANSIENT_FOR`).
    fn transient_parent_idx(&self, idx: usize) -> Option<usize> {
        let window = &self.clients.get(idx)?.window;
        match window.underlying_surface() {
            WindowSurface::Wayland(toplevel) => {
                let parent = toplevel.parent()?;
                self.clients
                    .iter()
                    .position(|c| c.window.wl_surface().as_deref() == Some(&parent))
            }
            WindowSurface::X11(surface) => {
                let parent = surface.is_transient_for()?;
                self.clients.iter().position(|c| {
                    matches!(
                        c.window.underlying_surface(),
                        WindowSurface::X11(w) if w.window_id() == parent
                    )
                })
            }
        }
    }

    /// Float a transient dialog over its parent, at the size it asked for
    /// (its own committed size, clamped to its min/max hints and the work
    /// area), so menus / tool windows from apps like GIMP or Inkscape sit on
    /// top of the window that opened them instead of joining the tile stack
    /// below it. A window rule that set `isfloating` explicitly wins.
    fn float_transient_dialog(&mut self, idx: usize, target_mon: usize) {
        if idx >= self.clients.len() || self.clients[idx].rule_floating.is_some() {
            return;
        }
        let Some(parent_idx) = self.transient_parent_idx(idx) else {
            return;
        };
        let area = self
            .monitors
            .get(target_mon)
            .map(|m| m.work_area)
            .unwrap_or(crate::layout::Rect::new(0, 0, 1280, 720));
        let client = &self.clients[idx];
        let geom = transient_float_rect(
            area,
            self.clients[parent_idx].geom,
            (
                client.window.geometry().size.w,
                client.window.geometry().size.h,
            ),
            (client.min_width, client.min_height),
            (client.max_width, client.max_height),
        );

        let client = &mut self.clients[idx];
        client.is_floating = true;
        client.float_geom = geom;
        tracing::info!(
            "transient dialog floats over its parent: app_id={} parent={} geom={:?}",
            client.app_id,
            parent_idx,
            geom,
        );
    }

    /// Complete only the toplevels that actually attached a buffer while the
    /// desktop was locked. Stable ids survive smart-insert/plugin mutations of
    /// the client Vec; each id is resolved immediately before use. These maps
    /// are intentionally silent: unlocking restores the previous selection
    /// instead of letting the last background launch steal focus or animate.
    pub(crate) fn finish_lock_deferred_maps(&mut self) {
        use smithay::backend::renderer::utils::with_renderer_surface_state;

        let ids: Vec<u64> = self
            .clients
            .iter()
            .filter(|client| {
                client.is_initial_map_pending
                    && client.window.wl_surface().is_some_and(|surface| {
                        with_renderer_surface_state(&surface, |state| state.buffer().is_some())
                            .unwrap_or(false)
                    })
            })
            .map(|client| client.id)
            .collect();
        for id in ids {
            if let Some(idx) = self
                .clients
                .iter()
                .position(|client| client.id == id && client.is_initial_map_pending)
            {
                self.finalize_initial_map_with_policy(idx, false, false);
            }
        }
    }
}

/// Where a transient dialog lands: the size it asked for (`actual`),
/// clamped to its min/max hints and the work area, centred on its parent
/// (`anchor`) and kept inside `area`.
fn transient_float_rect(
    area: crate::layout::Rect,
    anchor: crate::layout::Rect,
    actual: (i32, i32),
    min: (i32, i32),
    max: (i32, i32),
) -> crate::layout::Rect {
    let mut w = if actual.0 >= 100 {
        actual.0
    } else {
        (area.width as f64 * 0.6) as i32
    };
    let mut h = if actual.1 >= 100 {
        actual.1
    } else {
        (area.height as f64 * 0.6) as i32
    };
    if max.0 > 0 {
        w = w.min(max.0);
    }
    if max.1 > 0 {
        h = h.min(max.1);
    }
    if min.0 > 0 {
        w = w.max(min.0);
    }
    if min.1 > 0 {
        h = h.max(min.1);
    }
    w = w.clamp(1, area.width.max(1));
    h = h.clamp(1, area.height.max(1));

    let x =
        (anchor.x + (anchor.width - w) / 2).clamp(area.x, (area.x + area.width - w).max(area.x));
    let y =
        (anchor.y + (anchor.height - h) / 2).clamp(area.y, (area.y + area.height - h).max(area.y));
    crate::layout::Rect::new(x, y, w, h)
}

#[cfg(test)]
mod transient_tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> crate::layout::Rect {
        crate::layout::Rect::new(x, y, w, h)
    }

    #[test]
    fn a_dialog_takes_its_own_size_and_centres_on_the_parent() {
        let g = transient_float_rect(
            r(0, 0, 1920, 1080),
            r(600, 400, 800, 600),
            (320, 200),
            (0, 0),
            (0, 0),
        );
        assert_eq!(g, r(840, 600, 320, 200));
    }

    #[test]
    fn hints_and_the_work_area_bound_it() {
        // Too small for its minimum, too big for its maximum and the area.
        let g = transient_float_rect(
            r(0, 0, 800, 600),
            r(0, 0, 800, 600),
            (50, 5000),
            (200, 120),
            (700, 400),
        );
        assert_eq!(g, r(160, 100, 480, 400));
        let g = transient_float_rect(
            r(0, 0, 800, 600),
            r(700, 500, 100, 100),
            (300, 300),
            (0, 0),
            (0, 0),
        );
        assert_eq!(g, r(500, 300, 300, 300));
    }

    #[test]
    fn an_unset_size_falls_back_to_sixty_percent() {
        let g = transient_float_rect(
            r(0, 0, 1000, 500),
            r(0, 0, 1000, 500),
            (1, 1),
            (0, 0),
            (0, 0),
        );
        assert_eq!(g, r(200, 100, 600, 300));
    }
}
