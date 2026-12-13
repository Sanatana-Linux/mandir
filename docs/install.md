# Install

mandir is developed on NixOS and distributed through its flake: package
management happens with Nix in the terminal, and the desktop itself ships
no package manager. For non-Nix systems a generic source installer is
provided.

## Nix flake (preferred)

```bash
nix run github:Sanatana-Linux/mandir     # run the compositor
nix build github:Sanatana-Linux/mandir   # the whole stack in ./result
```

The package builds the same three cargo groups as `install.sh` (one
invocation would leak zbus's `tokio` feature into the compositor), with
`/usr` paths pointed at the Nix store.

**NixOS.** The module installs the package, offers the *Mandir (UWSM)*
session to the display manager (and enables `programs.uwsm`), registers
the `mandir` portal next to the gtk one, starts `mshell` with the session
(and `mpower` when power-profiles-daemon is enabled), and declares the
`mlock` PAM service the lock screen authenticates with:

```nix
{
  inputs.mandir.url = "github:Sanatana-Linux/mandir";
  outputs = { nixpkgs, mandir, ... }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      modules = [
        mandir.nixosModules.mandir
        { programs.mandir.enable = true; }
        # programs.mandir.shell.enable = false;   # bring your own bar
      ];
    };
  };
}
```

**Home Manager.** `mandir.homeManagerModules.mandir` writes
`~/.config/mandir/config.conf` from Nix and rejects it at build time when
`mctl check-config` finds an error (`checkConfig = false` when it
`sources` files that only exist in your home):

```nix
wayland.windowManager.mandir = {
  enable = true;
  settings = {
    border_radius = 6;
    bind = [ "SUPER,Return,spawn,foot" "ALT,R,setkeymode,resize" ];
    keymode.resize.bind = [ "NONE,Escape,setkeymode,default" ];
  };
};
```

The session entry, the portal and the PAM service are system-level: they
come from the NixOS module (or your distribution's package), not from
Home Manager. `nix flake check` evaluates a NixOS system with the module
enabled.

## Source install

Clone the repo and run the installer — it builds the local tree with
cargo (the same three feature-isolated build groups as the flake),
installs every binary plus the portal backend, session entries, example
configs and shell completions to `/usr`, and records every installed path
in `/usr/local/share/mandir/install-manifest.txt` so `uninstall` removes
exactly what was added:

```bash
git clone https://github.com/Sanatana-Linux/mandir
cd mandir
./install.sh            # build + install from source
./install.sh uninstall  # remove mandir
./install.sh --help
```

!!! warning "Requires GTK ≥ 4.20"
    mandir's GTK4 bindings need GTK 4.19+, so **Ubuntu 24.04 LTS (GTK 4.14)
    is not supported** — and `apt upgrade` won't help, because an LTS keeps
    the same GTK for its lifetime. Use **Ubuntu 25.10+ / 26.04 LTS** (or any
    distro with GTK 4.20+), or build inside `nix develop`, where the pinned
    GTK is provided. The installer verifies the GTK version up front and
    stops early with a clear message on older releases.

On Debian/Ubuntu the installer can also install the build dependencies
via `apt` and bootstrap the pinned Rust toolchain through `rustup`
(never changing your rustup default); elsewhere it expects the
dependencies to already be present (e.g. inside `nix develop`):

```bash
./install.sh deps       # install build dependencies only (apt systems)
./install.sh            # deps + Rust + build + install
```

See [install-script.md](install-script.md) for the installer design.

### Manual (any distro)

```bash
git clone https://github.com/Sanatana-Linux/mandir
cd mandir && cargo build --release --workspace
for bin in mandir start-mandir mctl mshell mshellctl mshellshare mlock mlogind mgreet \
           mpower mlayout mscreenshot mkeys mvpn mcal mpicker mdots mvisual mwizard; do
  sudo install -Dm755 target/release/$bin /usr/bin/$bin
done
sudo install -Dm644 mandir.desktop /usr/share/wayland-sessions/mandir.desktop
```

### System dependencies

| Required | Used for |
|---|---|
| `wayland`, `libinput`, `libxkbcommon`, `seatd`, `mesa`, `libdrm`, `pixman`, `pcre2` | compositor core |
| `gtk4` (≥ 4.20), `gtk4-layer-shell`, `cairo`, `pango`, `pam` | shell + lock screen |
| `pipewire`, `gstreamer` | screencast + media |
| `xorg-xwayland` | X11 client support (optional but recommended) |
| `grim`, `slurp`, `wl-clipboard` | screenshot pipeline (`mscreenshot`) |
| `wlr-randr` | live monitor re-layout via `mlayout` |

### Cargo features

```bash
# default = full feature set
cargo build --release

# disable screencast (drop pipewire dep)
cargo build --release --no-default-features --features dbus

# headless / pure compositor (no D-Bus, no screencast)
cargo build --release --no-default-features

# accessibility + tracy profiler (off by default)
cargo build --release --features a11y,profile-with-tracy
```

## First run

After installation, log out, pick **mandir** in your display manager's
session menu, log in. If you don't have a display manager:

```bash
# launch from a TTY via UWSM (recommended — gets the full systemd
# graphical-session.target wiring)
uwsm start mandir-uwsm.desktop
```

A blank screen with a cursor means mandir is running but no client / bar is
mapped yet. Spawn one:

```bash
super + Return        # default kitty
mctl spawn alacritty  # any other terminal
```

Drop a config:

```bash
mkdir -p ~/.config/mandir
cp /usr/share/doc/mandir*/config.example.conf ~/.config/mandir/config.conf
mctl reload
```

Validate it:

```bash
mctl check-config
```

For the full smoke-test pass after first install (lock screen, screenshots,
multi-monitor, idle, etc.), see [the manual checklist](manual-checklist.md).
