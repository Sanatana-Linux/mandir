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
- [x] 6. Default keybindings ≈ `/etc/nixos/external/awesome` bindings
      (rewritten `default-binds.conf`; deviations noted inline).
- [x] 7. Paged keybinding helper on Mod4+F1 (awesome `hotkeys_popup`
      style: one category per page, PgUp/PgDn + Prev/Next paging,
      search falls back to an all-sections view).
- [x] 8. Tags → independent workspaces (exclusive single-workspace
      view + assignment enforced in view/tag/rules/session paths;
      no union/multi-home views; `workspacerule` config aliases).
- [x] 9. Solid Glass styling (deeplethe/solid-glass) on surfaces a GTK
      theme cannot reach (frame rim-light, frameless bar/menu edge,
      OSD, lock capsule; `blur_layer` on by default); mandir stays
      GTK-theme agnostic.
- [x] 10. Arch package functionality removed, Nix-first: PKGBUILD +
      `.install` deleted, `install.sh` is now the generic source
      installer, CI/justfile gates repointed at it, the desktop
      system-updater (pacman/AUR/Flatpak GUI, bar pill, settings
      page, dashboard cards) deleted, `mshell-privileged` pacman +
      pacnew verbs and their polkit actions deleted, launcher Arch
      provider and storage pacman/AUR items deleted.
      One deliberate remainder: `mdots` (a terminal tool) still has
      its pacman backend — it is its only package backend, and on
      NixOS it is inert (no pacman present). Replacing it needs a
      designed Nix backend for mdots; flagged, not half-done.
- [x] 11. Eleven new tiling layouts (22 tileable total): cascade,
      cascade_tile, thrizen, equalarea, termfair, mstab, spiral,
      vstack, hstack, top_tile, centerwork_h — from awesomewm's
      custom layouts plus fibonacci-spiral/BSP exotics. Wired into
      the dispatcher, settings picker, layout menus and IPC state.

- [x] Repo created at https://github.com/Sanatana-Linux/mandir (public)
      and the full history pushed; documentation rewritten for mandir
      (README, mkdocs pages, wiki, man URLs, install/contributing/
      features/widgets/configuration spot-fixes; generated action
      tables regenerated from the catalogue). Historical records
      (CHANGELOG, superpowers specs/plans, roadmap bodies) are
      preserved as the upstream record.

## Deviations / notes

- Item 8 keeps the internal tag **bitmask encoding** (device/driver
  level); the *semantics* change to exclusive workspaces at every
  entry point (view, assign, rules, session restore). Renaming every
  internal identifier would be pure churn with regression risk.
- Item 6: awesome has no equivalent for a few mandir actions (and
  vice versa: no `incncol`, no always-on-top, no urgent-jump action).
  Closest equivalents are used and documented in `default-binds.conf`.
