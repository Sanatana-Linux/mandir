<!-- Parent: ../AGENTS.md -->

# Backend

Owns compositor backend selection and output/device execution. `mod.rs` is the boundary; `winit.rs` provides the nested window backend, while `udev/` handles DRM devices.

## Invariants
- Keep backend-specific lifecycle and rendering in the owning backend; shared state policy belongs in compositor state modules.
- `udev/` separates session, hotplug, mode/lease, repaint/frame, capture, gamma, and render-element assembly. Preserve those ownership boundaries.
- Changes affecting display output, hotplug, or rendering require live verification; do not restart the user's compositor.

## Checks
- Do not run local Cargo builds or tests. Use `cargo fmt --all -- --check`, relevant static repository gates, and `git diff --check`; CI/Cachix builds remotely.
