<!-- Parent: ../AGENTS.md -->

# mctl

Owns the compositor IPC client, command-line interface, action catalogue, config checking, and related generated user-facing references.

## Invariants
- Keep CLI dispatch and action definitions aligned with compositor IPC behavior.
- Action documentation, man pages, and shell completions are generated/checked artifacts; update through the documented source workflow, not by hand-editing copies.
- Preserve strict config validation behavior and keep example config valid.

## Checks
- Do not run local Cargo compilation/tests. Use formatting, completion drift checks, docs/static gates, and `git diff --check`; CI runs builds/tests remotely.
