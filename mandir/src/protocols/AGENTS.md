<!-- Parent: ../AGENTS.md -->

# Wayland protocol implementations

This directory implements compositor-side protocols. Protocol definitions are maintained separately in repository-level `protocols/`; generated bindings are in `generated.rs`.

## Invariants
- Keep protocol resource/state handling here and coordinate wire-definition changes with the corresponding XML source.
- Treat generated bindings as generated output; do not hand-edit them without confirming the generation workflow.
- Keep protocol-specific policy out of the generic IPC and render subsystems.

## Checks
- Do not run local Cargo builds or tests. Use formatting, applicable static gates, and `git diff --check`; rely on CI for compilation and tests.
