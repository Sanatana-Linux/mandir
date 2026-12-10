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
| `cmd/installer` `TestInstallScript*`, `TestBuildStagedDisablesBuildVCS` | the installer tests exec `/bin/bash`; NixOS has none at that path |
| `cmd/mandir` `TestAssetSearchPathsIncludeUserDataDir` | asserts a literal `/home/user` while the code reads the real `$HOME` |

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
cmd/installer/  installer backend for install.sh
internal/       artfile, mesh, termcell, termtext
assets/         text art and captured previews
docs/           this documentation
examples/       runnable library examples
packaging/      PKGBUILD consistency tests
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
  installers in `install.sh`, build targets in Go.

## Packaging

`PKGBUILD` and `.SRCINFO` describe the Arch package. `packaging/` asserts they
agree with each other and with the module version. `install.sh` builds and
installs `mandir`/`mandir-tui`; the only build-time variable is
`MANDIR_RELEASE_VERSION`, exported by `.github/workflows/release.yml` from the
pushed tag.

The two animated captures in `assets/` exceed 50 MB:

```bash
# recompress rather than commit another one this size
chafa --format webp -o out.webp in.gif
```

## Commits

- Commit only when asked.
- Author must be `Nomadcxx <noovie@gmail.com>`.
- No AI or assistant attribution: no `Co-authored-by`, no mention of tooling.
- Pushing is allowed when the attribution rules hold.

## Adding documentation

Real documentation describes what the code does now: cite the file and function
that implements the behaviour. Design plans, speculation and "after action"
summaries belong in the issue or pull request, not in `docs/`.
