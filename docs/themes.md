# Themes

Themes are base16 schemes. 382 ship in the binary: 373 from the
[tinted-theming catalogue](https://github.com/tinted-theming/schemes) plus the
project's own Monokai Pro variants.

The default is `sanatana-linux`. It is used when a theme is empty, missing or
unknown.

## Lookup

`animations.ThemeScheme(name)`:

1. lowercases, converts underscores and spaces to `-`;
2. strips a `base16-` prefix;
3. matches a scheme name, otherwise falls back to the default.

```bash
mandir -theme sanatana-linux
mandir -theme Dracula                  # case-insensitive
mandir -theme base16-gruvbox-dark-hard # prefix optional
mandir -theme no-such-scheme           # falls back to sanatana-linux
```

## The sixteen slots

| Slot | Role | Accessor |
|---|---|---|
| `base00` | default background | `Background()` |
| `base01` | lighter background | `Surface()` |
| `base02` | selection background | `Overlay()` |
| `base03` | comments, muted | `Muted()` |
| `base04` | light foreground | `Subtle()` |
| `base05` | default foreground | `Foreground()` |
| `base06` | light accent foreground | `Bright()` |
| `base07` | brightest foreground | `White()` |
| `base08` | red | `Red()` |
| `base09` | orange | `Orange()` |
| `base0A` | yellow | `Yellow()` |
| `base0B` | green | `Green()` |
| `base0C` | cyan | `Cyan()` |
| `base0D` | blue | `Blue()` |
| `base0E` | violet | `Violet()` |
| `base0F` | brown | `Brown()` |

## Per-effect palettes

Each `Get*Palette(theme)` returns the slots one effect indexes, in that effect's
order. The list is fixed; only the colours change per scheme.

| Function | Slots |
|---|---|
| `GetFirePalette` | background, surface, muted, red, orange, yellow, white |
| `GetMatrixPalette` | background, surface, muted, cyan, green, red |
| `GetParticlePalette` | violet, cyan, blue, bright |
| `GetRainPalette` | cyan, green, blue, subtle |
| `GetFireworksPalette` | the eight accents, red through brown |
| `GetScreensaverPalette` | background, violet, cyan, green, yellow, white |
| `GetBurnPalette` | 9-step ember ramp, 2 smoke tones, background |
| `GetSkullPalette` | surface, muted, blue, cyan, white, background, background |
| `GetCracktroPalette` | overlay, subtle, white, blue, cyan, white, background |
| `GetLogoPalette` | background, tinted shadow, tinted mid, tinted lit, white, cyan, background |

CLI and TUI helpers build gradients, beam, ring, blackhole and aquarium colours
from the same slots: `GetGradientStops`, `GetPrintGradientStops`,
`GetBeamGradientStops`, `GetBeamFinalGradientStops`, `GetRingColors`,
`GetRingFinalGradientStops`, `GetBlackholePalette`, `GetAquariumPalette`.

## Shaded ramps

base16 backgrounds are near-neutral, so the mesh and plate shaders need shaded
versions of accent colours. `Base16Scheme.Shade(color, amount)` mixes a colour
toward the scheme background, keeping hue while dropping luminance; `Mix(a, b,
weight)` is the underlying blend. `GetLogoPalette` uses this for its shadow, mid
and lit slots.

## Regenerating the scheme table

```bash
python3 tools/gen_base16.py \
    /path/to/tinted-schemes/base16 \
    /etc/nixos/external/base16_monokai_pro

go build ./...
```

Later directories win on a name collision. The generator reads the `palette:`
block of each YAML, takes the title from `scheme:` or `name:`, and slugs the
scheme name from the filename minus a `base16-` prefix.

Output is `animations/base16_schemes.go`; `ThemeRegistry` is derived from it at
init, default scheme first.
