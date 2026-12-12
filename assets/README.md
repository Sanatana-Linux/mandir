# Assets

Images and animation assets used by the README and tools.

## Showcase captures

New effect previews use animated WebP captured from a live terminal. See [`../demos/README.md`](../demos/README.md) for the recording and encoding steps.

## sanatana-linux-icon.txt

Braille ASCII art of the Sanatana Linux logo (Om in flames), 56 columns by 38 rows.
Ready for any text effect:

```bash
mandir -effect matrix-art -file assets/sanatana-linux-icon.txt -theme sanatana-linux -duration 15
```

## Mantra and yantra art

Braille transcriptions of the three motif images in this directory. Each is a
plain UTF-8 text file with no ANSI codes and blank cells written as spaces:

| File | Source | Size |
|------|--------|------|
| `om-symbol.txt` | `om-symbol.jpg` | 48 x 20 |
| `trishakti-yantra.txt` | `trishakti-yantra.jpg` | 34 x 29 |
| `Kali-Yantra-BW.txt` | `Kali-Yantra-BW.jpg` | 56 x 28 |

```bash
mandir -effect matrix-art -file assets/om-symbol.txt -theme sanatana-linux -duration 15
mandir -effect print -file assets/Kali-Yantra-BW.txt -theme sanatana-linux -duration 10
```

Regenerate from a source image (blank cells are converted to plain spaces, which is
what the text effects treat as transparent):

```bash
ascii-image-converter icon.png -b --threshold 128 -d 56,38 --save-txt .
sed -i 's/\xe2\xa0\x80/ /g; s/[[:space:]]*$//' icon-ascii-art.txt
```

Dark-on-light artwork needs `-n` so the motif becomes the dots instead of the
background: `ascii-image-converter art.jpg -b --threshold 128 -W 56 -n --save-txt .`
