# mandir fork checklist

Fork of margo 5.7.0. Done in order; each item committed separately
where practical.

- [x] 1. Erased `.git`, ran `git init`, committed the margo baseline
      (`5d191ab`).
- [x] 2. README replaced with a single link describing mandir as a fork
      of margo, naming margo's own upstreams (mango → dwl → dwm,
      OkShell, lemurs, Amberol, niri, noctalia).
- [x] 3. All `margo` → `mandir` (paths, crates, strings, env vars,
      `org.mandir.*`, `~/.config/mandir`). Sole remaining occurrence:
      the upstream URL inside the README fork link (item 2), plus
      git history.
- [x] 4. Default colour scheme = Sanatana Linux base16
      (`/etc/nixos/external/base16_monokai_pro/base16-sanatana-linux.yaml`):
      compositor `Config::default`, shipped `default-config.conf` and
      `config.example.conf`, plus a new mshell static theme
      (`Themes::SanatanaLinux`; `Default` now aliases it and
      `Theme::default` uses it, CLUT included).
- [x] 5. Default tiling layout = `deck` (compositor default, shipped
      configs, `LayoutId::default`, fallback in window rules).
- [ ] 6. Default keybindings ≈ `/etc/nixos/external/awesome` bindings.
- [ ] 7. Paged keybinding helper on Mod4+F1 (awesome `hotkeys_popup`
      style: one section per page, ←/→/PgUp/PgDn paging).
- [ ] 8. Tags → independent workspaces (exclusive single-workspace
      view + assignment; no union/multi-home views).
- [ ] 9. Solid Glass styling (deeplethe/solid-glass) on surfaces a GTK
      theme cannot reach; mandir stays GTK-theme agnostic.
- [ ] 10. Arch package functionality removed (PKGBUILD, install
      script Arch paths, in-desktop pacman/AUR updaters); Nix-first.
- [x] 11. Eleven new tiling layouts (22 tileable total): cascade,
      cascade_tile, thrizen, equalarea, termfair, mstab, spiral,
      vstack, hstack, top_tile, centerwork_h — from awesomewm's
      custom layouts plus fibonacci-spiral/BSP exotics. Wired into
      the dispatcher, settings picker, layout menus and IPC state.

## Deviations / notes

- Item 8 keeps the internal tag **bitmask encoding** (device/driver
  level); the *semantics* change to exclusive workspaces at every
  entry point (view, assign, rules, session restore). Renaming every
  internal identifier would be pure churn with regression risk.
- Item 6: awesome has no equivalent for a few mandir actions (and
  vice versa: no `incncol`, no always-on-top, no urgent-jump action).
  Closest equivalents are used and documented in `default-binds.conf`.
