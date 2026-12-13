# mandir

<p align="center">
  <em>Sanatana Linux's Wayland tiling compositor and desktop — Rust + Smithay, independent workspaces, 22 tiling layouts, a complete first-party GTK4 shell, Nix-first.</em>
</p>

<p align="center">
  <a href="https://github.com/Sanatana-Linux/mandir/actions/workflows/ci.yml"><img src="https://github.com/Sanatana-Linux/mandir/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg" alt="License"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.95%2B-orange?logo=rust" alt="Rust"></a>
  <a href="https://github.com/Smithay/smithay"><img src="https://img.shields.io/badge/built%20on-Smithay-blueviolet" alt="Smithay"></a>
</p>

> **Fork notice.** mandir is a fork of [margo](https://github.com/kenanpelit/margo)
> (v5.7.0) — itself a Rust/Smithay rewrite of [mango](https://github.com/mangowm/mango),
> a fork of [dwl](https://codeberg.org/dwl/dwl), a dwm-on-wlroots descendant. The
> shell (mshell) forked from OkShell, the login manager (mlogind) from
> [lemurs](https://github.com/coastalwhite/lemurs), and the music player (mtune)
> from [Amberol](https://gitlab.gnome.org/World/amberol); Wayland protocol and
> widget patterns were ported from [niri](https://github.com/YaLTeR/niri) and
> [noctalia](https://github.com/noctalia-dev/noctalia-shell). Full attributions
> are preserved under `licenses/`.

**mandir** is developed on NixOS by the Sanatana Linux project. It is a Wayland
compositor in the dwl/mango tradition with a complete first-party desktop: a
GTK4 shell (`mshell`) with bar, menus, notifications, OSD and settings, a
control CLI (`mctl`), a screen locker (`mlock`), a login manager (`mlogind`)
with a GTK4 greeter (`mgreet`), monitor profiles (`mlayout`), screenshots, an
on-screen keyboard, a calendar, a music player and more — all from one
workspace and one release. Package management is handled by Nix (or your
terminal), never by the desktop: mandir ships no package-manager GUI.

## What's different from margo

- **Independent workspaces.** The dwm-style multi-select tag bitmask is gone:
  a monitor views exactly one workspace, and each window has exactly one home
  workspace. No union views, no multi-home windows (`toggleview`/`toggletag`
  remain as legacy action names that now mean exclusive view/move).
- **Deck by default.** The default tiling layout is `deck` (master column +
  tabbed stack); the layout catalogue grows from 11 to **22** — cascade,
  cascade_tile, thrizen, equalarea (BSP), termfair, mstab, spiral (fibonacci),
  vstack, hstack, top_tile and centerwork_h join tile, scroller, grid,
  monocle, center_tile, right_tile, tgmix, dwindle, floating and mosaic.
- **Sanatana Linux default scheme.** The default colour palette is the
  Sanatana Linux base16 scheme (grey ramp + Monokai-Pro-derived accents) in
  the compositor defaults, the shipped configs, and as the shell's default
  static theme. Wallpaper-derived Material You theming still works on top.
- **Awesome-style keybindings.** Default binds mirror the Sanatana awesomewm
  configuration: `Mod4+j/k` focus by index, `Mod4+h/l` master width,
  `Mod4+Shift+h/l` master count, `Mod4+arrows` swap, `Mod4+1..9` workspaces,
  `Mod4+Space` cycle layout, `Mod4+r` reload, `Mod4+w` close — with the
  deviations (where mandir has no equivalent action) documented inline in
  `mandir/assets/default-binds.conf`.
- **Paged keybinding helper.** `Mod4+F1` opens the shortcut cheatsheet paged
  one category per page (awesome's hotkeys-popup style), with PgUp/PgDn or
  Prev/Next paging and a search filter that spans all pages.
- **Solid Glass surfaces.** mshell's own layer-shell surfaces (frame, menus,
  OSD, lock capsule) use the Solid Glass material — heavy translucent
  panels, hairline light borders, rim light — over the compositor's layer
  blur, which is on by default. mandir is GTK-theme agnostic; regular apps
  take whatever GTK theme you already use (e.g. sharabha-gtk-theme).
- **No Arch package machinery.** No PKGBUILD, no pacman/AUR functionality in
  the desktop (the system-updater GUI and the privileged helper's pacman /
  pacnew verbs were removed, polkit actions included). Install with Nix.

## Install

NixOS / Nix (preferred):

```bash
nix run github:Sanatana-Linux/mandir   # run the compositor
nix build github:Sanatana-Linux/mandir # the whole stack in ./result
```

On NixOS, use the flake's `nixosModules.mandir` (`programs.mandir.enable`)
and `homeManagerModules.mandir` (`wayland.windowManager.mandir`) — see
[docs/install.md](docs/install.md).

From source (distro-agnostic; needs GTK ≥ 4.20 and a current Rust):

```bash
./install.sh            # build + install to /usr (manifest-tracked)
./install.sh uninstall  # remove exactly what was installed
```

Inside a dev shell: `nix develop` provides the full build environment.

## Configure

All user config lives in `~/.config/mandir/` (`config.conf`, `binds.conf`,
`init.rhai` for Rhai scripting, `mtune.toml`, monitor profiles, twilight
presets, and `mshell/` for the shell). Validate before reloading with
`mctl check-config`, reload with `mctl reload` (or `Mod4+r`). Start with the
[configuration guide](docs/configuration.md) and the
[full key reference](docs/config-reference.md).

```ini
# config.conf — excerpt
default_layout = deck
default_mfact  = 0.55
bind = super,j,focusstack,1
bindn = super,1,view,1
bindn = super+shift,1,tag,1
```

## Binaries

Each binary lives in its own top-level directory (compositor `mandir`,
supervisor `start-mandir`, `mctl`, `mshell`/`mshellctl`, `mlock`, `mlogind` +
`mgreet`, `mpower`, `mlayout`, `mscreenshot`, `mkeys`, `mvpn`, `mcal`,
`mtune`, `mtm`, `mpicker`, `mdots`, `mvisual`, `mwizard`, `mandir-portal`) —
see the [companion tools guide](docs/companion-tools.md).

## Documentation

- [Documentation site](https://sanatana-linux.github.io/mandir/) (mkdocs;
  Pages deployment is enabled from this repo's Actions).
- [`docs/`](docs/) — install, configuration, features, widgets, scripting,
  protocol notes.
- [`CHANGELOG.md`](CHANGELOG.md) — release history (pre-fork entries describe
  margo's history, preserved verbatim).
- `mctl --help`, `mctl actions --verbose`, `mshellctl --help` — generated
  from source, always current.
- `docs/mandir-fork-checklist.md` — the fork checklist and deviation notes.

Historical design documents under `docs/superpowers/` and the roadmaps are
preserved as the upstream record; where they describe removed features
(multi-tag views, the system updater, Arch packaging), the changelog and the
fork checklist say what replaced them.

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE). Derived portions remain under
their respective licenses in `licenses/` (mango, dwl, OkShell, niri:
GPL-3.0-or-later; dwm, noctalia: MIT).
