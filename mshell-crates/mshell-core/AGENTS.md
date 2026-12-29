<!-- Parent: ../AGENTS.md -->

# mshell-core

Owns shell application coordination and shared runtime state, including monitor/window-group management and shell IPC. UI components are primarily in `mshell-frame`; configuration storage/schema is in `mshell-config`.

## Invariants
- Keep blocking I/O and polling off the GTK main thread.
- Keep IPC transport/command handling in `ipc/`; UI presentation belongs to frame/components, and configuration semantics belong to `mshell-config`.
- Isolate decisions in plain helpers so they can be tested without GTK, sockets, or a live compositor.

## Checks
- Do not compile/test locally or restart mshell. Use formatting, relevant static gates, and `git diff --check`; visual changes require live verification without disrupting the user's session. CI builds/tests remotely.
