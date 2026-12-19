<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# scripts

## Purpose
CI gates, build groups and smoke tests.

## Key Files
- scripts/build-groups.sh, scripts/design-lint.sh, scripts/panic-ratchet.sh, scripts/file-size-gate.sh

## Subdirectories
- scripts/lib/, scripts/test-*.sh, scripts/test-gate-regressions.py — gate self-tests
- scripts/smoke-winit.sh, scripts/post-install-smoke.sh — nested/live smoke checks
- scripts/docs-drift.py — docs claim drift check

## For AI Agents
- Run relevant gate after code changes; do not loosen a gate to go green — update the rule/exception in DESIGN.md/trailer convention instead.
- Build groups must list all workspace members in compositor/shell; run `./scripts/build-groups.sh --check` and `./scripts/test-build-groups.sh` when members/features change.
- A gate failure usually means a real regression; fix code or update baseline with required trailer (`PANIC-BASELINE-RAISE:`, `FILE-SIZE-RAISE:`).

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add scripts-specific notes below this line -->
