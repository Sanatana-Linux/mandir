<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# contrib

## Purpose
Completions, plugin examples and helper scripts.

## Key Files
- contrib/completions/generate.sh

## Subdirectories
- contrib/completions/ — generated shell completions + mdots man page (drift-gated)
- contrib/scripts/, contrib/plugins/, contrib/sessions/

## For AI Agents
- Completions/man pages are generated from CLI definitions; verify with `./contrib/completions/generate.sh --check` after flag changes.
- Keep executable helper scripts under `contrib/scripts/` or `scripts/`, not repo root.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add contrib-specific notes below this line -->
