# mlogind

<p align="center">
  <img src="assets/cover.webp" alt="mgreet login card" width="760">
</p>

mandir's **display manager**: it hosts the native GTK4 greeter
[mgreet](../mgreet) under a throwaway mandir compositor (one login card on
every monitor), authenticates through PAM, and launches the chosen X11 /
Wayland session. It runs on a dedicated VT and owns the login path.

> **Fork.** mlogind was forked from
> [lemurs](https://github.com/coastalwhite/lemurs) by Gijs Burghoorn
> (MIT OR Apache-2.0 — see `LICENSE-MIT` / `LICENSE-APACHE`). The lemurs
> TUI greeter has been removed; what remains is the display-manager core.

## How it works

1. A systemd service (`extra/mlogind.service`) runs `mlogind` as root on a
   dedicated VT.
2. The orchestrator forks a **session runner** per greeter cycle. The runner
   opens a logind session for the unprivileged `mlogind-greeter` user and
   starts the greeter host: `mandir` with a throwaway config whose
   `--startup-command` is `mlogind __greeter-startup mgreet mctl [mkeys]`.
3. `mgreet` draws the login card and speaks the `mlogind-proto` socket it
   inherits (`$MLOGIND_SOCK_FD`); it runs no PAM itself. Every PAM question
   is forwarded to the card by the runner.
4. On success the runner re-runs PAM's session phase in its own process,
   sets up the environment + utmpx record, and launches the selected
   session (`wayland-sessions` / `xsessions` entries, or the script dirs
   below). When the session exits the greeter starts again.
5. The greeter compositor is torn down before the session compositor opens
   DRM; the runner stays alive for the whole session so logind can manage it.

`mlogind` also supports one optional **autologin** per boot
(`[autologin] user`/`session` in `config.toml`), which runs a session
without any greeter and falls back to the greeter when it ends.

## Paths

| Purpose | Default |
|---|---|
| Main config | `/etc/mlogind/config.toml` |
| Session scripts (Wayland) | `/etc/mlogind/wayland` |
| Session scripts (X11) | `/etc/mlogind/wms` |
| X setup script | `/etc/mlogind/xsetup.sh` |
| Last user / session cache | `/var/cache/mlogind` |
| Greeter assets (theme, backdrop, avatar) | `/var/lib/mgreet/` |
| Logs | `/var/log/mlogind*.log` |
| PAM service | `/etc/pam.d/mlogind` (template: `extra/mlogind.pam`) |

## Enabling mlogind

mlogind installs like any display manager but is **never auto-enabled** —
switching your login manager is a deliberate step. On a packaged install the
unit, config, and PAM stack are already in place
(`/usr/lib/systemd/system/mlogind.service`, `/etc/mlogind/`,
`/etc/pam.d/mlogind`); from a source build, install `extra/mlogind.service`,
`extra/mlogind.pam`, and `extra/config.toml` to those paths first.

```bash
# 1. Disable your current DM (skip if you have none):
sudo systemctl disable --now gdm        # …or sddm / lightdm

# 2. Enable mlogind — its unit Alias=display-manager.service makes it the DM:
sudo systemctl enable mlogind           # tty2 by default

# 3. Reboot:
sudo reboot
```

If step 2 reports that `display-manager.service` already exists, a stale DM
symlink is lingering: `sudo systemctl enable --force mlogind` overrides it
(or run step 1 first).

**Keep your old DM installed** until a clean reboot confirms mlogind works.
If login breaks, switch to another VT (`Ctrl+Alt+F3`), log in, and run
`sudo systemctl disable mlogind` to fall back.

Requires `mandir`, `mgreet` and `mctl` on PATH (plus `mkeys` when
`[display] osk = true`). A missing binary is a logged error at start; there is
no text-mode fallback greeter.

## Theme sync

mgreet renders a blurred copy of the user's wallpaper, the matugen colour
tokens (`~/.cache/mshell/last_theme.css`) and the user's `~/.face`. Root
carries them into `/var/lib/mgreet/` after every login (and at logout), via an
unprivileged reader process, so the unprivileged greeter never reads the
user's home directly. To refresh them by hand:

```bash
sudo mlogind sync-theme
```

`[display] background_dir` can supply a directory of images for one random
backdrop per greeter start; `[display] greeter_css` layers an admin CSS file
over the palette. See `extra/config.toml` for every option.

## Fingerprint

Fingerprint login is handled at the PAM level, not in mlogind: the PAM
conversation forwards every prompt to mgreet, so `pam_fprintd` reads the
finger from the sensor directly. Enroll (`fprintd-enroll`), then uncomment the
`pam_fprintd.so` line in `extra/mlogind.pam` (installed to
`/etc/pam.d/mlogind`).

## Launching mandir

mandir already installs `/usr/share/wayland-sessions/mandir.desktop`, so
mlogind lists **mandir** out of the box and can launch it. For a supervised
launch — respawn-on-crash, signal forwarding, and `PR_SET_PDEATHSIG` (no
orphaned compositor) — install `extra/sessions/mandir.desktop` over it; that
entry runs `start-mandir` instead of the bare `mandir` binary:

```bash
sudo install -m644 extra/sessions/mandir.desktop /usr/share/wayland-sessions/mandir.desktop
```
