# Documentation

Terminal animation library for Go, with a CLI and a Bubble Tea TUI. Effects are
plain `Update`/`Render`/`Reset` implementations that emit ANSI frames, so they
drop into any TUI or terminal program.

- 43 effects: particles, text reveals, animated scenes, rotating braille models
- 382 base16 color schemes, `sanatana-linux` by default
- Shared library, CLI, TUI, FIGlet font converter, and three bake tools

This is a rebrand of [sysc-Go](https://github.com/Nomadcxx/sysc-Go).

## Documents

| Document | Contents |
|---|---|
| [architecture.md](architecture.md) | Packages, interfaces, render and palette pipelines |
| [effects.md](effects.md) | Every effect, its category and text requirement |
| [themes.md](themes.md) | base16 slots, scheme lookup, per-effect palettes |
| [artwork.md](artwork.md) | Turning images into art, and art into spinning plates |
| [development.md](development.md) | Build, test, lint, package, commit rules |
| [../GUIDE.md](../GUIDE.md) | CLI and library usage guide |
| [../README.md](../README.md) | Project overview and effect gallery |
