<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mshell

## Purpose
GTK4 + Relm4 desktop shell binary.

## Key Files
- mshell/src/main.rs, mshell/Cargo.toml

## Subdirectories
- mshell/examples/profiles/ — default and mandir example YAML profiles (must match compiled bar/widget defaults)

## For AI Agents
- Shell behavior lives in `mshell-crates/*`; this crate is the composition root.
- Example profile defaults (`default.yaml`, `mandir.yaml`) must stay in sync with `mshell-config` schema defaults; golden fixtures re-bless with `MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`.
- Requires GTK >= 4.20 / gtk4-layer-shell 0.8; use `nix develop`.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mshell-specific notes below this line -->
