# Remote Builds and Cachix — mandir

## Build policy

- Do not run local `cargo build`, `cargo check`, `cargo test`, `cargo run`,
  `nix build`, or `nixos-rebuild` to compile Mandir or mshell. GitHub Actions
  owns compilation and the test suite; local builds waste the user's disk and
  hardware.
- Before pushing, run only non-compiling checks relevant to the change:
  `cargo fmt --all -- --check`, static repository gates such as
  `scripts/design-lint.sh`, `scripts/docs-drift.py`,
  `scripts/panic-ratchet.sh`, `scripts/file-size-gate.sh`, and
  `git diff --check`.
- Push the Mandir commit to `main` so `.github/workflows/ci.yml` runs the
  compile/test gates and `.github/workflows/cachix.yml` builds `.#mandir` and
  publishes the resulting Nix closure to the `sanatana` Cachix cache.
- Treat that Cachix closure as the Mandir build artifact. When a NixOS build
  consumes Mandir, use the pushed revision and let Nix substitute the artifact
  from Cachix; do not fall back to compiling Mandir locally. If the cache
  artifact is unavailable, report that and wait for the remote build/cache.
- Never switch or restart the user's running system as part of these checks.
