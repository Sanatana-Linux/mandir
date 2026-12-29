<!-- Parent: ../AGENTS.md -->

# Wayland protocol definitions

Repository-level XML files here are protocol definition sources consumed by compositor-side implementations in `mandir/src/protocols/`.

## Invariants
- Keep wire definitions and their implementation/bindings synchronized.
- Treat generated Rust bindings as generated; follow the repository's generation process rather than editing generated output in isolation.
- Avoid unrelated XML formatting or protocol changes.

## Checks
- Do not run local Cargo builds/tests. Validate the diff and run only applicable static checks; CI performs compilation and protocol-related tests remotely.
