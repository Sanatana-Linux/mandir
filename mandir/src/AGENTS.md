<!-- Parent: ../AGENTS.md -->

# Compositor source

`main.rs` wires the compositor modules; `state.rs` and `state/` own runtime state. Keep subsystem code in its owning directory rather than growing central state files.

## Map and boundaries
- `backend/`: udev and winit device/output lifecycle.
- `protocols/`: compositor-side Wayland protocol implementations. Protocol XML sources live in the repository-level `protocols/`.
- `render/`: custom GLES elements and rendering helpers; `backend/udev/render_elements*` assembles the device frame.
- `input_handler/`: event policy and dispatch; `input/`: Smithay input state, grabs, and touch integration.
- `ipc/`: server-side compositor IPC; `dispatch/`: action execution.
- `layout/`: compositor integration and snapshots; layout algorithms are owned by `mandir-layouts/`.

## Checks
- Prefer pure helper tests and CPU references for GPU math. Layout snapshot tests are in `layout/snapshot_tests.rs`.
- Live-render/input changes need runtime verification; never restart the user's compositor.
- Do not compile or run Mandir/mshell locally. Use static checks only (`cargo fmt --all -- --check`, relevant scripts, and `git diff --check`); CI and Cachix provide remote builds.
