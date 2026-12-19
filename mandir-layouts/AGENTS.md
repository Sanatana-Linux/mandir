<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mandir-layouts

## Purpose
Pure tiling layout algorithms.

## Key Files
- mandir-layouts/src/lib.rs, mandir-layouts/src/*.rs

## Subdirectories
- mandir-layouts/tests/ — layout test suites
- mandir-layouts/benches/ — benchmarks

## For AI Agents
- Keep layout code pure and deterministic; no GTK/Wayland dependencies.
- Geometry snapshots live with compositor layout tests (`mandir/src/layout/snapshot_tests.rs` / snapshots); update intentionally with `cargo insta review`.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mandir-layouts-specific notes below this line -->
