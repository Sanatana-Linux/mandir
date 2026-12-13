# mandir wiki

**mandir** is Sanatana Linux's Rust + [Smithay](https://github.com/Smithay/smithay)
Wayland tiling compositor in the dwl/mango tradition — independent workspaces
instead of multi-select tags, a 22-layout catalogue (deck by default),
awesome-style keybindings, spring/bezier animations, and a complete
first-party desktop stack (shell, locker, login manager, screenshot, power
manager). Nix-first: install via the flake, configure in
`~/.config/mandir/`.

## Start here

- **[[Configuration]]** — the complete config guide: layouts, the full
  dispatch-action catalogue (`setlayout`, `switch_layout`,
  `switch_proportion_preset`, …), keybindings, and window/tag/layer rules.
- **Full annotated reference** — every knob with inline commentary:
  <https://sanatana-linux.github.io/mandir/config-reference/> (rendered from
  [`mandir/src/config.example.conf`](https://github.com/Sanatana-Linux/mandir/blob/main/mandir/src/config.example.conf)).
- **Companion tools** — `mctl`, `mlayout`, `mscreenshot`, `mlogind`, `mpower`:
  <https://sanatana-linux.github.io/mandir/companion-tools/>.
- **Install** — <https://sanatana-linux.github.io/mandir/install/>.

## At a glance

- Config lives at `~/.config/mandir/config.conf` (plain `key = value`,
  hot-reloadable with `mctl reload`).
- Validate offline before reloading: `mctl check-config`.
- Discover everything the running compositor accepts: `mctl actions --verbose`.

> The website (<https://sanatana-linux.github.io/mandir/>) is the canonical,
> always-current documentation. This wiki mirrors the configuration guide for
> quick browsing on GitHub.
