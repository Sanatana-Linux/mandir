# mandir-portal

The **xdg-desktop-portal screencast / screenshot backend** for mandir. It lets
`xdg-desktop-portal-gnome` serve the Window / Entire-Screen ScreenCast tabs and
Screenshot without gnome-shell, by implementing five Mutter D-Bus shims backed
by mandir's own capture (compositor screencopy → PipeWire / PNG).

## How it runs

Not a user-facing CLI — it's **D-Bus-activated** and lives under `/usr/lib`:

```
/usr/lib/mandir/mandir-portal                                  # the binary
/usr/share/xdg-desktop-portal/portals/mandir.portal           # portal registration
/usr/share/dbus-1/services/…impl.portal.desktop.mandir.service # D-Bus activation
/usr/lib/systemd/user/mandir-portal.service                   # systemd user unit
```

When an app requests screen sharing, xdg-desktop-portal routes the
`org.freedesktop.impl.portal.*` calls to mandir-portal, which presents the
Window / Entire-Screen picker and streams the chosen source over PipeWire.

## Build

```bash
cargo build --release -p mandir-portal
sudo install -m755 target/release/mandir-portal /usr/lib/mandir/mandir-portal
```

(The package installs the `.portal`, D-Bus activation, and systemd unit
alongside it.) See [`mshellshare`](../mshellshare/) for the shell-side portal
screencast helper, and the [portal design notes](https://sanatana-linux.github.io/mandir/portal-design/)
for the architecture.

## License

GPL-3.0-or-later.
