# mvisual

A GTK4 tiling-layout previewer for Mandir. It compares the available layouts
and lets you rehearse independent layout parameters for each preview output
and workspace. It is a local design tool, not a controller for the running
compositor.

## Usage

```bash
mvisual --help
```

The output selector and workspace rail keep separate layout state. Selecting
the same workspace on two preview outputs can therefore show two different
layouts. Geometry is rendered with the shared `mandir-layouts` implementation.

## Build

```bash
cargo build --release -p mvisual
sudo install -m755 target/release/mvisual /usr/bin/mvisual
```

## License

GPL-3.0-or-later.
