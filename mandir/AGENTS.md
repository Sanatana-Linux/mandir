<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mandir

## Purpose
Compositor binary and core runtime.

## Key Files
- mandir/src/state.rs, mandir/src/state/*.rs, mandir/src/main.rs

## Subdirectories
- mandir/src/backend/ — udev + winit backends
- mandir/src/protocols/ — hand-rolled Wayland protocols
- mandir/src/render/ — custom GLES render elements (blur, rounded borders, shadows, HDR)
- mandir/src/layout/ — layout integration + snapshot tests
- mandir/src/input_handler/ and mandir/src/input/ — keyboard/pointer/grabs
- mandir/src/ipc/ and mandir/src/dispatch/ — compositor IPC and action dispatch
- mandir/assets/, mandir/examples/ — example config and assets

## For AI Agents
- `MandirState` owns clients, monitors, tags/layouts, focus, grabs; split new subsystems into `state/*.rs`.
- Render/input changes need pure helper tests where possible; GLSL math has CPU reference implementations.
- Never let the compositor change the user wallpaper (`wallpaper_dir`); config parser defaults live in `mandir-config`.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mandir-specific notes below this line -->
