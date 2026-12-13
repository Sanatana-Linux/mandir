# install.sh — design notes

`install.sh` is mandir's generic source installer: the distro-agnostic
fallback for systems that build from the local tree instead of using the
Nix flake. It has one job — build the same three cargo groups the flake
builds, install to `/usr`, and record every installed path in a manifest
(`/usr/local/share/mandir/install-manifest.txt`) so `uninstall` removes
exactly what was added. There is no distro-specific packaging path: no
PKGBUILD, no pacman, no AUR. On NixOS, use the flake (see
[Install](install.md)).

## What it does

1. **Dependencies (apt systems only).** With `apt-get` present it installs
   the build dependencies (toolchain, wayland/drm/seat stack, GTK 4.20+
   stack, gstreamer, runtime tools) and builds `gtk4-layer-shell` from
   source when the distro doesn't package it. Without apt it assumes the
   dependencies are already present (e.g. inside `nix develop`) and only
   verifies `gtk4-layer-shell-0` resolves via pkg-config.
2. **GTK gate.** Fails fast with a clear message when `gtk4` is older than
   4.19 (mandir's gtk4-rs needs 4.20+) instead of dying deep in a
   long compile. Older LTS releases shipping GTK 4.14 cannot build the
   shell; use a current release or the Nix dev shell.
3. **Rust toolchain.** Ensures the toolchain `rust-toolchain.toml` pins is
   installed via rustup (bootstrapping rustup with no default toolchain
   when needed) and never changes the user's global rustup default.
4. **Build.** Three feature-isolated cargo invocations (compositor group,
   shell group with `--features mshell/wasm-plugins` under thin LTO,
   mtune alone) with `--locked` and the `dist` profile — the same groups
   `scripts/build-groups.sh` defines and CI checks. Splitting matters:
   one invocation would unify the shell's tokio/zbus features into the
   compositor's shared deps.
5. **Install.** Every binary to `/usr/bin` (portal and the privileged
   helper under `/usr/lib`, polkit policy under
   `/usr/share/polkit-1/actions`), man pages, the UWSM wayland-session
   entry and wrappers, icons, the portal files, systemd user units,
   completions, licenses, and the `contrib/sessions` reference tree.
   Each installed path is appended to the manifest.
6. **Uninstall.** Removes exactly the manifested paths (or the known
   fixed paths when no manifest exists), prunes the mandir-owned
   directories, and reloads systemd units.

## Usage

```bash
./install.sh [install]   # deps (apt) + Rust + build + install
./install.sh deps        # build dependencies only (apt systems)
./install.sh uninstall   # remove mandir (reads the manifest)
./install.sh --help
```

The compositor build groups are kept honest by
`scripts/build-groups.sh --check`, which compares the script's `-p`
lists against `install.sh`'s build invocations (see `just check`).
