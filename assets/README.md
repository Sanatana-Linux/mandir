# Assets

Images and animation assets used by the README and tools.

## Showcase captures

New effect previews use animated WebP captured from a live terminal. See [`../demos/README.md`](../demos/README.md) for the recording and encoding steps.

## sanatana-linux-icon.txt

Braille ASCII art of the Sanatana Linux Om-in-flames icon, 56 columns by 38 rows.
Ready for any text effect:

```bash
mandir -effect matrix-art -file assets/sanatana-linux-icon.txt -theme eldritch -duration 15
```

Regenerate from a source PNG (blank cells are converted to plain spaces, which is what
the text effects treat as transparent):

```bash
ascii-image-converter icon.png -b --threshold 128 -d 56,38 --save-txt .
sed -i 's/\xe2\xa0\x80/ /g; s/[[:space:]]*$//' icon-ascii-art.txt
```
