# Effects

43 effects, grouped by registry category. "Text" means the effect reads artwork
and needs `-file` (CLI) or a file selection (TUI); `IsTextBasedEffect(id)`
answers this in code. Without `-file`, text effects fall back to
`assets/MANDIR.txt`.

## Particle and abstract

| id | Category | Text | Description |
|---|---|---|---|
| `fire` | particle | — | Doom-style fire |
| `matrix` | particle | — | Classic Matrix digital rain |
| `rain` | particle | — | Falling rain characters |
| `fireworks` | particle | — | Animated fireworks |
| `beams` | abstract | — | Light beams crossing the screen |
| `sonar` | abstract | — | Sonar pulses radiating from centre to the viewport edges |
| `higgs-field` | abstract | — | Particle field with travelling waves and vortex motion |
| `cracktro` | scene | — | Demoscene cracktro: parallax stars, raster bars, wireframe |

## Text reveals

These draw the artwork first and then animate over or through it.

| id | Description |
|---|---|
| `fire-text` | Artwork as negative space cut from rising fire |
| `matrix-art` | Matrix streams crystallise into the artwork |
| `rain-art` | Falling rain reveals the artwork |
| `beam-text` | Light beams sweep the artwork; `-auto` fits the canvas, `-display` holds the final frame |
| `ring-text` | Coloured rings rotate around the artwork |
| `blackhole` | Artwork is pulled into a swirling black hole |
| `pour` | Artwork pours in from a direction with a gradient transition |
| `print` | Typewriter reveal |
| `decrypt` | Typing, scramble, then gradient reveal |

## Scenes

| id | Description |
|---|---|
| `aquarium` | Underwater scene: fish, seaweed, bubbles, diver, boat |
| `skull` | Skull with Tron grid, sonar pulses and a scanline sweep |
| `great-wave` | Hokusai's wave with animated foam and water |
| `wasteland` | Animated ASCII wasteland |

## Rotating braille models

Baked from 3D sources by `cmd/bake-model` and `cmd/bake-ak47`; licence and source
hashes per model are in [../animations/models/README.md](../animations/models/README.md).

| id | Description |
|---|---|
| `ak-47` | Lokeig's AK-47: two turns, particle swirl, reconstruction (CC BY-NC 4.0) |
| `ak-47-text` | AK-47 rotations with particle artwork and reconstruction (CC BY-NC 4.0) |
| `l2a1-sar` | notcplkerry's Australian L2A1 SAR (CC BY 4.0) |
| `jason` | noe-3d.at (CC BY-NC 4.0) |
| `nymphe-der-flora` | noe-3d.at (CC BY-NC 4.0) |
| `lowe` | noe-3d.at (CC BY-NC 4.0) |
| `grabfigur` | noe-3d.at (CC BY-NC 4.0) |
| `laocoon-and-his-sons` | Rigsters (CC BY 4.0) |
| `brandenburg-gate` | Resinnnn (CC BY 4.0) |
| `engel` | noe-3d.at (CC BY-NC 4.0) |
| `aspasia` | noe-3d.at (CC BY-NC 4.0) |
| `st-nepomuk` | noe-3d.at (CC BY-NC 4.0) |
| `lion-statue` | Thomas Flynn (CC0 1.0) |
| `f-14-tomcat` | bohmerang (CC BY-NC-SA 4.0) |
| `f-15e-strike-eagle` | bohmerang (CC BY-NC-SA 4.0) |
| `f-22-raptor` | bohmerang (CC BY-NC-SA 4.0) |
| `fa-18e-super-hornet` | 42manako (CC BY-NC 4.0) |

The model assets are not relicensed by the code licence. Commercial use of the
non-commercial models needs the original creator's permission.

## Spinning artwork plates

Braille artwork baked into a distance field and shaded as a spinning plate. The
art-to-shape step is [artwork.md](artwork.md).

| id | Source art |
|---|---|
| `om-logo` | `assets/om-symbol.txt` |
| `trishakti-logo` | `assets/trishakti-yantra.txt` |
| `kali-yantra` | `assets/Kali-Yantra-BW.txt` |
| `sanatana-logo` | `assets/sanatana-linux-icon.txt` |
| `cross-logo` | Built-in Latin cross geometry |

## Adding an effect

1. Write the effect in `animations/`: struct with width, height, palette and
   state; implement `Animation`, plus `TextUpdatable` and `Resize` when needed.
2. Add a `Get*Palette` function in `animations/palettes.go` returning slots in the
   order the renderer indexes them.
3. Register it in `EffectRegistry` (`animations/registry.go`) with id, category,
   `RequiresText` and description.
4. Add a `case` and runner in `cmd/mandir/main.go`.
5. Add a `case` in `tui/animfactory.go`.
6. Run `go test ./cmd/mandir/` — `TestKnownEffectsMatchSwitch` fails until the
   switch and registry agree.
7. Add a test in `animations/` covering render output and resize behaviour.

## Implementation notes

- **Fire** uses PSX-DOOM heat propagation: the bottom row is the heat source and
  flames rise with horizontal randomness. `fire-text` cuts the artwork out of the
  fire as negative space.
- **Matrix** streams fall at varying speeds with fade trails; `matrix-art`
  overlays the artwork as the crystallisation target.
- **Skull** drips with gravity, lights accents in sequence (top → eyes →
  cheekbones → teeth) and runs a two-layer ash particle system with wind drift.
- **Decrypt** is multi-phase: typing, scramble, gradient reveal.
- **Pour** moves artwork with physics-based easing and a gradient transition.

Effects must degrade gracefully at small terminal sizes: clamp dimensions,
never index past the canvas, and keep at least one renderable cell.
