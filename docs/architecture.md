# Architecture

## Packages

| Package | Role |
|---|---|
| `animations` | Effects, palette functions, registries, braille and shading engines |
| `tui` | Bubble Tea UI: selectors, live preview, text and BIT editors |
| `cmd/mandir` | CLI: flag parsing, per-effect runners, asset lookup |
| `cmd/mandir-tui` | TUI entry point |
| `cmd/flf2bit` | FIGlet `.flf` → `.bit` JSON font converter |
| `cmd/bake-model` | Offline GLB → braille sample baker for rotating models |
| `cmd/bake-ak47` | Offline FBX → braille sample baker for the AK-47 model |
| `cmd/installer` | Installer used by `install.sh` |
| `internal/artfile` | Bounded (64 KiB), non-blocking artwork file reader |
| `internal/mesh` | Mesh sampling and projection helpers shared by bake tools |
| `internal/termcell` | Terminal cell and ANSI-truecolor helpers |
| `internal/termtext` | Text normalization, sanitizing and wrapping |
| `packaging` | PKGBUILD consistency tests |
| `examples` | Runnable library examples |

## Core interfaces

`animations/common.go`:

```go
type Animation interface {
    Update()        // advance one frame
    Render() string // current frame as ANSI text
    Reset()         // restart
}

type TextUpdatable interface { // optional
    SetText(text string)
}
```

Effects that care about terminal size implement `Resize(width, height int)`. The
CLI and TUI both call it on `SIGWINCH`.

## Registries

`animations/registry.go` holds:

- `EffectRegistry` — id, description, `Category`, `RequiresText`, `VersionAdded`.
  `IsTextBasedEffect(id)` answers the text question; `GetEffectNames` returns
  ids sorted for pickers and help output.
- `ThemeRegistry` — built at init from the generated base16 table, default scheme
  first, so the picker and `-theme` default share one source.

The CLI keeps a `switch` over effect ids in `cmd/mandir/main.go`. A test
(`TestKnownEffectsMatchSwitch`) asserts that switch and the registry agree, so a
new effect must be added to both.

## Palette pipeline

```
base16 YAML ──tools/gen_base16.py──▶ animations/base16_schemes.go
                                     │
                          ThemeScheme(name)  ← case-insensitive, prefix-tolerant
                                     │
                    role accessors Background…Brown
                                     │
      Get*Palette(theme) ──▶ []string slot list expected by one effect
```

`animations/palettes.go` holds one function per effect, each a fixed list of
sixteen-slot colours in the order that effect's renderer indexes. See
[themes.md](themes.md).

## Logo and mesh pipeline

`animations/logospin.go` renders 3D-looking braille plates:

1. A shape is a list of `logoStroke` rectangles — hand-built for the cross, or
   decoded from braille artwork by `tools/gen_art_shapes.py`.
2. `logoSegments` expands strokes to closed loops and normalizes the bounding box
   to `[-1,1]`.
3. `logoBake` fills the loops with an even-odd scanline over a 160×160 grid, then
   runs a chamfer distance transform: a signed distance field, cached per shape.
4. `Render` samples that field under rotation, tilt and a lighting model
   (`litShadow`, `litFill`, `litKey`, `litHigh`, `litRim`) and z-buffers the
   result into braille dots.

`animations/meshspin.go` reuses the same field for the rotating-model effects,
projecting baked surface samples instead of a flat plate.

Artwork shapes default to the shaded plate mode. Their contours are far denser
than the font shapes, so the wireframe mode reads as a solid block.

## Artwork rendering

Text effects consume literal UTF-8 art (`internal/artfile` bounds it at 64 KiB
and rejects pipes). Braille art is the highest-resolution form: each cell is a
2×4 dot matrix, so a 56-column capture carries 112×152 dots. Blank cells are
plain spaces; effects treat `' '` as transparent.

## CLI

`cmd/mandir/main.go` parses flags, resolves the terminal size, converts the
duration to frame counts (`duration * 20`, `0` = infinite), then dispatches to a
per-effect `run*` function driven by `cliFrameClock` at 50 ms.

```go
fmt.Print("\033[2J\033[H") // clear once
fmt.Print("\033[?25l")     // hide cursor
fmt.Print("\033[H")        // top of frame
fmt.Print("\033[?25h")     // restore on exit
```

Text effects fall back to `assets/MANDIR.txt` through a search path rather than
the current directory; see [artwork.md](artwork.md).

## TUI

`tui/model.go` owns selectors (effect, theme, file, duration), live preview state
and the two editors:

- `editorMode` — plain text editing with save/export into `assets/`.
- `bitEditorMode` — banner rendering from `.bit` JSON fonts, with gradient,
  shadow, scale, alignment and kerning.

`tui/animfactory.go` maps an effect id to a constructed `Animation`, mirroring the
CLI switch. Palette-derived colours (gradients, beams, aquarium, ring) come from
`animations` helpers so both front ends stay in step.

## Timing

Everything is frame-based, never wall-clock based. 20 FPS is the target: 50 ms
sleeps in the CLI, `tea.Tick(50 * time.Millisecond)` in the TUI. Animation
classes count frames; `UpdateElapsed` exists only for tests and seeks.
