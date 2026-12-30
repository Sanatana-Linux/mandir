<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mshell-crates

## Purpose
35+ helper crates for the GTK4/Relm4 shell.

## Key Files
- mshell-crates/mshell-frame, mshell-crates/mshell-config, mstyle, mshell-crates/mshell-core

## Subdirectories
- mshell-crates/mshell-frame/ — frame layer surfaces, strips, bars, bar widgets, menus
- mshell-crates/mshell-config/ — config schema, defaults, bar widget catalogue
- mstyle/ — complete SCSS source, GTK provider/theme orchestration, and user CSS
- mshell-crates/mshell-core/ — shell app state, IPC handlers, per-monitor WindowGroup
- mshell-crates/mshell-services/ and wayle-* wrappers — audio/network/bluetooth/battery/media

## For AI Agents
- Bar frame invariants: `FrameSpacer` owns exclusive zone; `ReserveHeight { reserve, band, full }` drives band and reserve; hidden strips collapse to a thin edge band so layer blur leaves no visible band; all-bar verbs act on every monitor frame.
- SCSS changes are compiled by `mstyle/build.rs`; use tokens only (`scripts/design-lint.sh`).
- Respect `scripts/file-size-limits.txt`; split new code into owning submodule.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mshell-crates-specific notes below this line -->
