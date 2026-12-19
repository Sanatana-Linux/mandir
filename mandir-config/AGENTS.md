<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mandir-config

## Purpose
`.conf` parser, validator, action catalogue and stock defaults.

## Key Files
- mandir-config/src/lib.rs, mandir-config/src/parser.rs, mandir-config/src/validator.rs

## Subdirectories
- mandir-config/src/parser/ — key parsing, rules.rs (windowrule/layerrule/etc.)
- mandir-config/src/validator/ — diagnostics (Wxxx) and validation passes
- mandir-config/src/stock-settings.conf, stock-binds.conf — compiled defaults
- mandir-config/benches/, mandir-config/examples/, mandir-config/tests/

## For AI Agents
- `stock-*.conf` are the source of compiled defaults; regenerate the fully commented mirrors in `mandir/assets/default-*.conf` after edits.
- New options need key list registration in parser/validator, diagnostics tests, and `mandir/src/config.example.conf` still passing `mctl check-config --strict`.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add mandir-config-specific notes below this line -->
