---
name: mandir-live-verify
description: Verify compositor and mshell UI changes in the running Wayland session without losing the user's desktop. Use for bars, borders, dock, layer blur, input, geometry, and any visual change in mandir/mshell.
tags: [mandir, mshell, wayland, gtk, ui, verification]
---

# mandir Live Verification

Verify visual/input changes against the real session or a nested/debug instance, with minimal disruption.

## Hard Safety Rules

- Never kill or restart the user's compositor/session (`mandir`, `start-mandir`, `uwsm`, logout) without explicit confirmation. A compositor change only takes effect on a new session; a switch/relog ends up throwing the user out.
- Restarting `mshell.service` is short (bars blink for a few seconds) but still interrupts the user: tell them, and restore the stock service in the same shell command that stops it.
- Do NOT leave the bars pinned: `mshellctl bar reveal-all` sets `SetRevealed(true)` and keeps bars visible/reserved until `mshellctl bar hide-all`. Always finish with `hide-all`.
- Never write `wallpaper_dir` or change the wallpaper. A wallpaper change disturbs the user and breaks visual comparisons.
- A second `mshell` instance quits immediately (D-Bus name `com.mshell.Shell`, session bus already owned). Stop the service and kill any stray process first.

## Reading the Live Session (read-only)

```bash
# What shell layers/spacers exist, per monitor
mctl get layers
# Client geometry/state (x/y/width/height, focused, scratchpad, minimized)
mctl get clients
mctl get monitors
mctl get state
# Preview (Wayland): grim to a file; crop/probe pixels without a viewer
grim /tmp/opencode/shot.png
magick /tmp/opencode/shot.png -crop 1920x40+0+0 +repage -format '%[pixel:p{960,10}]\n' info:
```

- Screenshots cannot always be viewed in the model context; rely on `magick` pixel probes and geometry from `mctl`, and compare against the actual wallpaper file when the wallpaper's textured edges look like a band.
- Layer blur gotcha: with `blur_layer = 1` the compositor blurs under every non-opaque layer surface every frame. A hidden bar strip must collapse to its 1px edge hover box (`strips.rs::apply_sizes`); a full-height transparent strip produces a smoothed band even with transparent CSS.
- A hidden bar reserves zero space (`mshell-spacer` absent, tiled windows at y=8 / full height). Only `revealed` bars add spacers and push windows.

## Testing a Shell Change Before Deploy

1. Build the debug binary: `nix develop --command cargo build -p mshell --offline` (or omit `--offline` if deps needed).
2. Stop the service, kill any stray, launch debug with logs, probe, then restore:
   ```bash
   systemctl --user stop mshell.service; pkill -x mshell; sleep 0.5
   nohup ./target/debug/mshell > /tmp/opencode/dbg.log 2>&1 & sleep 3
   # probe via mctl/mshellctl/grim here
   pkill -x mshell; sleep 0.5; systemctl --user start mshell.service
   ```
3. If testing hidden vs revealed states, use `mshellctl bar hide-all` / `reveal-all` and restore `hide-all` before exiting.
4. For a committed change, run `cargo fmt --all` and at least the affected crate tests before committing; deploy through `/etc/nixos` as described in `.opencode/rules/nix-build.md`.

## Common Failure Checks

- Bars missing on one monitor: check `mctl get layers` for `mshell-frame` on both monitors; `bar reveal-all/hide-all/toggle-all` must act on every monitor's frame.
- Windows jumping on hover: an auto-hidden bar is still reserving work area (`ReserveHeight` reserve should be 0 unless `revealed`); a spacer layer on the output confirms reserve > 0.
- Black/gray band at screen edge while bars hidden: check `mshell-frame` strip height (should be 1px hidden), `blur_layer` in config, and window CSS background (`window.frame-window` in `mshell-style/scss/06-windows/_frame.scss`). Probe pixels against the wallpaper file to tell texture from a band.
- Bottom bar or dock popup closes/stuck: popup hold (`BarInput::SetPopupHeld`) keeps the bar open while the context menu is active; ensure the popup close path releases it.
- Input region on collapsed strips: hover target is unioned after owned-rect clipping in `surface_input_region` (`frame_draw_widget.rs`); a collapsed strip is 1px at the screen edge.
