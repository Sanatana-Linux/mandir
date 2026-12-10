# Artwork

Text effects animate literal UTF-8 artwork. The art is data, not an image: no
ANSI colours, no source-image playback, and the effect's palette supplies colour.

## Asset lookup

`-file` accepts a path or a bare name. Bare names are resolved through
`assetSearchPaths` in this order:

1. `$HOME/mandir/assets/<name>` (legacy checkout)
2. `$XDG_DATA_HOME/mandir/assets/<name>` (default `~/.local/share/mandir/assets`,
   where the TUI saves exports)
3. `./assets/<name>`
4. `../assets/<name>`
5. `<name>` in the current directory
6. beside the binary: `<binary dir>/assets/<name>`
7. `/usr/local/share/mandir/assets/<name>`
8. `/usr/share/mandir/assets/<name>`

A candidate only counts when it is a readable regular file, so a directory entry
cannot shadow a good match later.

## Rules for art files

| Rule | Why |
|---|---|
| UTF-8, no ANSI escapes | effects apply the theme palette themselves |
| Regular file, ≤ 64 KiB | `internal/artfile` refuses pipes and oversized input |
| Blank cells are ASCII spaces | renderers treat `' '` as transparent |
| No `U+2800` braille blanks | it is not a space to the `' '` checks |
| 40–60 columns | fits a standard terminal; the 3D plates scale to any size |

High-contrast silhouettes convert best. Detail budgets are tight: a 56-column
braille capture is already 112×152 dots, which is near the plate field's usable
resolution.

## Image → braille art

Braille is the highest-resolution text art: each cell is a 2×4 dot matrix.

```bash
# light motif on dark background
ascii-image-converter input.png -b --threshold 128 -W 56 --save-txt .

# dark motif on light background: invert so the motif becomes dots
ascii-image-converter input.jpg -b --threshold 128 -W 56 -n --save-txt .

# cleaner gradients (dithering): noisier output, better tone
ascii-image-converter input.png -b --dither -W 56 --save-txt .
```

Then normalise the output:

```bash
sed -i 's/\xe2\xa0\x80/ /g; s/[[:space:]]*$//' input-ascii-art.txt
```

`-W` keeps the aspect ratio. `-d` sets an explicit character box instead.

## Image → block art

For dense silhouettes and the wordmark files:

```bash
# two-symbol map: space for background, full block for ink
ascii-image-converter banner.png -m ' █' -d 100,14

# or the repo script (needs Pillow)
python3 tools/image_to_block_ascii.py input.png 50 block
```

`ascii-image-converter` needs an image input; render text first with ImageMagick
if you are producing a wordmark:

```bash
magick -background black -fill white -font DejaVu-Sans-Bold -pointsize 120 \
    label:MANDIR png:banner.png
```

## Art → spinning plate

The logo effects bake art into a signed distance field, then shade it as a
rotating plate.

```bash
python3 tools/gen_art_shapes.py \
    assets/om-symbol.txt assets/trishakti-yantra.txt \
    assets/Kali-Yantra-BW.txt assets/sanatana-linux-icon.txt
```

The generator decodes braille dots into rows of contiguous runs and writes
`animations/art_shapes.go`. Strokes in, distance field out; no geometry is
written by hand. Add a new plate by generating its shape and mapping the effect
id in `logoShapeName` (`animations/logospin.go`).

Art shapes default to the shaded plate mode: their contours are far denser than
the built-in font shapes, so the wireframe mode reads as a solid block.

## Current art

| File | What | Source |
|---|---|---|
| `MANDIR.txt` | MANDIR wordmark, 99×9 | generated |
| `MANDIR2.txt` | MANDIR wordmark, 83×9 | generated |
| `MANDIR3.txt` | MANDIR wordmark, 83×5 | generated |
| `header.txt` | wide MANDIR banner, 103×6 | generated |
| `sanatana-linux-icon.txt` | Om in flames, 56×38 | Sanatana Linux icon |
| `om-symbol.txt` | Om, 48×20 | `om-symbol.jpg` |
| `trishakti-yantra.txt` | Trishakti, 34×29 | `trishakti-yantra.jpg` |
| `Kali-Yantra-BW.txt` | Kali yantra, 56×28 | `Kali-Yantra-BW.jpg` |
| `skull_reference.txt` | skull silhouette reference | hand-tuned |

The TUI writes new art into the user data directory, not the checkout.
