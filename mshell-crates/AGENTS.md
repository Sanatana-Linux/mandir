<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mshell-crates

## Purpose
35+ helper crates for the GTK4/Relm4 shell.

## Key Files
- mshell-crates/mshell-frame, mshell-crates/mshell-config, mshell-crates/mshell-style, mshell-crates/mshell-core

## Subdirectories
- mshell-crates/mshell-frame/ — frame layer surfaces, strips, bars, bar widgets, menus
- mshell-crates/mshell-config/ — config schema, defaults, bar widget catalogue
- mshell-crates/mshell-style/ — SCSS tokens/components compiled by grass, matugen palette
- mshell-crates/mshell-core/ — shell app state, IPC handlers, per-monitor WindowGroup
- mshell-crates/mshell-services/ and wayle-* wrappers — audio/network/bluetooth/battery/media
- mshell-crates/mshell-plugin-host/, mshell-plugin-ui/, mshell-plugins/ — wasm plugin stack

## For AI Agents
- Bar frame invariants: `FrameSpacer` owns exclusive zone; `ReserveHeight { reserve, band, full }` drives band and reserve; hidden strips collapse to 1px so layer blur leaves no band; all-bar verbs act on every monitor frame.
- SCSS changes are compiled by `mshell-style/build.rs`; use tokens only (`scripts/design-lint.sh`).
- Respect `scripts/file-size-limits.txt`; split new code into owning submodule.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mshell-crates-specific notes below this line -->
