<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# docs

## Purpose
mkdocs Material documentation site and design notes.

## Key Files
- mkdocs.yml, docs/index.md, docs/configuration.md, docs/config-reference.md

## Subdirectories
- docs/agents/ and docs/superpowers/ — working notes excluded from mkdocs
- docs/assets/ — site assets/icons

## For AI Agents
- `mkdocs build --strict` gates broken links/anchors/omitted files; add new docs pages to `nav` or `exclude_docs`.
- `scripts/docs-drift.py` checks docs claims; run after config/feature doc edits.
- Keep prose plain and concrete; link existing authoritative docs instead of duplicating.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add docs-specific notes below this line -->
