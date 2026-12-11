# Development

## Requirements

- Go 1.24.2 or newer
- `golangci-lint` for linting
- `gh` and `chafa` only for repo maintenance, not for the build

## Build and run

```bash
go build -o mandir ./cmd/mandir/
go build -o mandir-tui ./cmd/mandir-tui/
go build -o flf2bit ./cmd/flf2bit/
go build ./...                    # every package

./mandir                          # fire, sanatana-linux, 10s
./mandir -effect matrix -theme nord -duration 30
./mandir -effect matrix-art -file assets/MANDIR.txt -duration 15
./mandir -effect fire-text -file art.txt -theme dracula -duration 0
./mandir-tui
```

## Test and lint

```bash
go test ./...
go test -run TestFire ./animations/
go test -v ./...
golangci-lint run
```

Two tests are environment-dependent and fail off the reference host:

| Test | Reason |
|---|---|
| `cmd/mandir` `TestAssetSearchPathsIncludeUserDataDir` | asserts a literal `/home/user` while the code reads the real `$HOME` and `$XDG_DATA_HOME` |

`TestRotatingModelPerformanceBudget` is a wall-clock budget and is flaky under
parallel load; it passes when run alone.

## Layout

```
animations/     effects, palettes, registries, braille and shading engines
tui/            Bubble Tea UI
cmd/mandir/     CLI
cmd/mandir-tui/ TUI entry point
cmd/flf2bit/    FIGlet → .bit font converter
cmd/bake-model/ GLB → braille samples
cmd/bake-ak47/  FBX → braille samples
internal/       artfile, mesh, termcell, termtext
assets/         text art and captured previews
docs/           this documentation
examples/       runnable library examples
tools/          generators, not part of the build
```

## Conventions

- `PascalCase` exported, `camelCase` unexported; document every exported symbol.
- Imports grouped: standard library, third-party, internal.
- Wrap errors with context (`fmt.Errorf("...: %w", err)`).
- Animation timing is frame-based, never wall-clock. 20 FPS = 50 ms per frame.
- Configuration goes in a struct, not variadic parameters.
- Effects must survive small terminals: clamp sizes, never index past the canvas.
- Do not create executable scripts in the repo root. Tools live in `tools/`,
  build targets in Go; installation is the flake.

## Packaging

`flake.nix` builds the CLI, TUI and FIGlet converter with `buildGoModule`, installs
the sample artwork to `$out/share/mandir/assets`, and wraps `mandir`/`mandir-tui`
with `MANDIR_ASSETS` pointing there.

```bash
nix build .                    # ./result/bin/{mandir,mandir-tui,flf2bit}
nix develop                    # go, gopls, golangci-lint, python3, chafa
nix flake check                # evaluates every output
```

The NixOS module installs the package system-wide:

```nix
imports = [ inputs.mandir.nixosModules.default ];
programs.mandir.enable = true;
```

CI (`.github/workflows/flake.yml`) evaluates every output with
`nix flake check --no-build` and builds the package on `x86_64-linux`, then smoke
tests the binaries. Only `x86_64-linux` is supported.

Releases do not depend on the flake: `.github/workflows/release.yml` still builds
static binaries and exports `MANDIR_RELEASE_VERSION` from the pushed tag.

The two animated captures in `assets/` exceed 50 MB:

```bash
# recompress rather than commit another one this size
chafa --format webp -o out.webp in.gif
```

## Commits

- Commit only when asked.
- Author must be `Thomas Leon Highbaugh <me@thomasleonhighbaugh.me>`.
- No AI or assistant attribution: no `Co-authored-by`, no mention of tooling.
- Pushing is allowed when the attribution rules hold.

## Adding documentation

Real documentation describes what the code does now: cite the file and function
that implements the behaviour. Design plans, speculation and "after action"
summaries belong in the issue or pull request, not in `docs/`.
