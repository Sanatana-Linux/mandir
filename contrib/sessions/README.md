# Wayland session integration

These files wire mandir into a display manager + UWSM session.

As of the current PKGBUILD, the package **installs** the uwsm session
entry, the two wrapper scripts, and the uwsm env file directly (to the
`/usr/bin` + `/etc/xdg` paths below). The systemd drop-in is left as a
copy-in starter (it is environment-specific). For a manual / non-package
install, copy the ones you want.

| File | Install path | Packaged? | Purpose |
|---|---|---|---|
| `mandir-uwsm.desktop` | `/usr/share/wayland-sessions/` | yes | Wayland session entry — picked up by gdm / sddm / ly / greetd-tuigreet. References `mandir-uwsm-session` (Exec rewritten to `/usr/bin` by the package). |
| `mandir-uwsm-session` | `/usr/bin/` (`/usr/local/bin/` for manual installs), `chmod +x` | yes | UWSM-first wrapper. Sets the standard XDG env vars, optionally sources `mandir-session-common(.sh)` for richer env cleanup / manager-env sync, resolves the best compositor command (`mandir-session` > `start-mandir` > `mandir`), and hands control to `uwsm start` for a transient-scope session. |
| `mandir-session` | `/usr/bin/` (`/usr/local/bin/` for manual installs), `chmod +x` | yes | Minimal compositor launcher. Prefers `start-mandir` (the watchdog supervisor) when installed; falls back to bare `mandir`. Pass-through for extra arguments. |
| `uwsm-env-mandir` | `/etc/xdg/uwsm/env-mandir` | yes | uwsm env file sourced for mandir sessions (uwsm scans `XDG_CONFIG_DIRS` → `/etc/xdg`). Restores the standard XDG user-bin dirs (`~/.local/bin`, `~/bin`) onto PATH that uwsm's login-shell env rebuild drops, so `uwsm app` keybinds/autostarts can find user-local tools. Per-user overrides go in `~/.config/uwsm/env`. |
| `systemd/user/wayland-wm@mandir-session.service.d/10-session-lifecycle.conf` | `~/.config/systemd/user/wayland-wm@mandir\x2dsession.service.d/10-session-lifecycle.conf` | no (copy-in) | UWSM `wayland-wm@.service` drop-in: sets `MANDIR_LOG`, fires the session-target fan-out, bumps Nice/CPUWeight. |

## Quick install

```bash
# from the cloned repo:
sudo install -m644 contrib/sessions/mandir-uwsm.desktop \
    /usr/share/wayland-sessions/mandir-uwsm.desktop
sudo install -m755 contrib/sessions/mandir-uwsm-session \
    /usr/local/bin/mandir-uwsm-session
sudo install -m755 contrib/sessions/mandir-session \
    /usr/local/bin/mandir-session

# Optional drop-in (matches UWSM's instance-encoded path; the literal
# \x2d is intentional — systemd encodes `-` that way inside template
# instance names):
install -Dm644 \
    "contrib/sessions/systemd/user/wayland-wm@mandir-session.service.d/10-session-lifecycle.conf" \
    "$HOME/.config/systemd/user/wayland-wm@mandir\\x2dsession.service.d/10-session-lifecycle.conf"
systemctl --user daemon-reload
```

After install, log out and pick **"Mandir (UWSM)"** from the DM session
chooser. The chain that runs once you authenticate:

```
DM
 └─ /usr/local/bin/mandir-uwsm-session     ← env setup + session_cmd pick
      └─ uwsm start -D mandir -e -- mandir-session
           └─ /usr/local/bin/mandir-session
                └─ exec start-mandir -- -c ~/.config/mandir/config.conf
                     └─ fork+exec mandir  (PR_SET_PDEATHSIG, watchdog loop)
```

## Tailoring

Distros that ship a richer integration can provide `mandir-session-common`
or `mandir-session-common.sh` in `~/.local/bin`, `/usr/local/bin`, or
`/usr/bin`. When present, `mandir-uwsm-session` uses it for runtime-dir
setup, environment.d loading, foreign compositor env scrubbing, PATH /
XDG_DATA_DIRS normalisation, and systemd user-manager env sync. Without
that helper, the wrapper stays minimal and works like the plain template.

If you don't want the watchdog at all (rare — useful only for
profiling a single session), point the `.desktop` `Exec=` line
directly at `mandir -c …` and skip the wrappers entirely.
