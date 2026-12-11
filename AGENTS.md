# AGENTS.md

Guidance for AI agents and contributors working in this repository.

## Project

`mandir` is a terminal animation library for Go: 43 effects, a CLI, a Bubble Tea
TUI, a FIGlet font converter, and offline bake tools. It is a rebrand of
sysc-Go.

Effects are `Update`/`Render`/`Reset` implementations that emit ANSI frames.
Themes are base16 schemes: 382 ship in the binary, `sanatana-linux` by default.

## Commands

```bash
go build ./...
go build -o mandir ./cmd/mandir/
go test ./...
go test -run TestName ./animations/
golangci-lint run
```

```bash
./mandir                                            # fire, sanatana-linux, 10s
./mandir -effect matrix -theme nord -duration 30
./mandir -effect matrix-art -file assets/MANDIR.txt -duration 15
./mandir-tui
./flf2bit myfont.flf output.bit
```

## Documents

Read these before changing behaviour:

| Document | Contents |
|---|---|
| [docs/architecture.md](docs/architecture.md) | packages, interfaces, render and palette pipelines |
| [docs/effects.md](docs/effects.md) | effect catalogue and how to add one |
| [docs/themes.md](docs/themes.md) | base16 slots, lookup, per-effect palettes |
| [docs/artwork.md](docs/artwork.md) | image → art → spinning plate |
| [docs/development.md](docs/development.md) | build, test, lint, packaging, commit rules |
| [GUIDE.md](GUIDE.md) | CLI and library usage |
| `flake.nix` | Nix packages, dev shell and the NixOS module |

## Layout

```
animations/      core library: effects, palettes, registries, engines
tui/             Bubble Tea UI (selectors, editors, preview)
cmd/mandir/      plain CLI
cmd/mandir-tui/  TUI entry point
cmd/flf2bit/     FIGlet → .bit converter
cmd/bake-model/  GLB → braille samples
cmd/bake-ak47/   FBX → braille samples
internal/        artfile, mesh, termcell, termtext
assets/          text art and captured previews
docs/            documentation
tools/           generators (base16 schemes, art shapes, image→ASCII)
```

## Core rules

- **Effect ids exist in three places**: `EffectRegistry`, the `switch` in
  `cmd/mandir/main.go`, and the factory in `tui/animfactory.go`.
  `TestKnownEffectsMatchSwitch` enforces the first two.
- **Palettes are slot lists.** `Get*Palette(theme)` returns a fixed-length list of
  base16 slots in the order the renderer indexes them. Never hardcode hex values
  per theme; add a scheme instead.
- **Timing is frame-based.** 20 FPS, 50 ms per frame. Duration maps to
  `duration * 20` frames, `0` = infinite. No wall-clock animation logic.
- **Art is data.** UTF-8, no ANSI, ≤ 64 KiB, ASCII spaces for blanks. The effect
  palette supplies colour.
- **Small terminals matter.** Clamp dimensions and never index past the canvas.
- **No executable files in the repo root.** Generators go in `tools/`, installers
  everything else is a Go package.

## Generated files

Do not hand-edit; run the generator:

| File | Generator |
|---|---|
| `animations/base16_schemes.go` | `python3 tools/gen_base16.py <dir> [dir...]` |
| `animations/models/shape-*.bin` | `python3 tools/gen_art_shapes.py <art.txt> ...` |

## Conventions

- `PascalCase` exported, `camelCase` unexported; document every exported symbol.
- Imports grouped: standard library, third-party, internal.
- Wrap errors with context: `fmt.Errorf("doing x: %w", err)`.
- Configuration via structs, not variadic parameters.
- Tests live beside the code; render tests assert visible output, not internals.

## Commits

- Commit only when asked.
- Author must be `Thomas Leon Highbaugh <me@thomasleonhighbaugh.me>`.
- No AI attribution of any kind — no `Co-authored-by`, no assistant mentions in
  messages, code, or comments.
- Pushing is allowed while the attribution rules hold.

## Known environment failures

`TestAssetSearchPathsIncludeUserDataDir` assumes a literal `/home/user` while
the lookup reads the real `$HOME`/`$XDG_DATA_HOME`. It fails independently of code
changes, as does the wall-clock `TestRotatingModelPerformanceBudget` under load.
