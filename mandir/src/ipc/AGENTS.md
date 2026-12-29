<!-- Parent: ../AGENTS.md -->

# Compositor IPC server

Server-side IPC protocol and lifecycle live here: `server.rs`, `protocol.rs`, topic definitions, and watch/subscription handling. The `mctl/` crate owns the client, CLI, and action catalogue.

## Invariants
- Keep server wire/dispatch compatibility aligned with `mctl`; do not duplicate client-side action documentation here.
- Topic/watch changes must preserve subscription and event ordering semantics.
- Generated action docs, man pages, and completions are owned by the action catalogue workflow documented at the repository root.

## Checks
- Do not build or test locally. Use `cargo fmt --all -- --check`, applicable static gates, and `git diff --check`; CI builds/tests remotely.
