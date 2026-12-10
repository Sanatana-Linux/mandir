#!/usr/bin/env python3
"""Bake braille artwork into logo-spin shape files.

Each braille dot becomes one unit; contiguous dots on a row become one
horizontal stroke. Output is one binary per input, written to
animations/models/shape-<slug>.bin:

    magic  "MSHP"            4 bytes
    count  uint32 little-endian
    runs   count x 4 int32   x0, y0, x1, y1 (thickness is always 1)

animations/art_shapes.go embeds and decodes these at start-up.

Usage: python3 tools/gen_art_shapes.py assets/om-symbol.txt ...
"""

import os
import struct
import sys

DOTS = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]
MAGIC = b"MSHP"


def load(path):
    dots = set()
    with open(path, encoding="utf-8") as fh:
        for row, line in enumerate(fh.read().splitlines()):
            for col, ch in enumerate(line):
                code = ord(ch)
                if not 0x2800 <= code <= 0x28FF:
                    continue
                bits = code - 0x2800
                for bit, (dx, dy) in enumerate(DOTS):
                    if bits & (1 << bit):
                        dots.add((2 * col + dx, 4 * row + dy))
    return dots


def runs(dots):
    by_row = {}
    for x, y in dots:
        by_row.setdefault(y, []).append(x)
    out = []
    for y in sorted(by_row):
        xs = sorted(set(by_row[y]))
        start = prev = xs[0]
        for x in xs[1:]:
            if x == prev + 1:
                prev = x
                continue
            out.append((start, y, prev + 1, y))
            start = prev = x
        out.append((start, y, prev + 1, y))
    return out


def slug(path):
    stem = os.path.splitext(os.path.basename(path))[0]
    return "".join(c if c.isalnum() else "-" for c in stem.lower()).strip("-").replace("--", "-")


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    outdir = os.path.join(root, "animations", "models")
    os.makedirs(outdir, exist_ok=True)
    for path in sys.argv[1:]:
        dots = load(path)
        if not dots:
            raise SystemExit(f"{path}: no braille dots found")
        r = runs(dots)
        name = slug(path)
        dest = os.path.join(outdir, f"shape-{name}.bin")
        with open(dest, "wb") as fh:
            fh.write(MAGIC)
            fh.write(struct.pack("<I", len(r)))
            for run in r:
                fh.write(struct.pack("<4i", *run))
        w = max(x for x, _ in dots) + 1
        h = max(y for _, y in dots) + 1
        print(f"{dest}: {w}x{h} dots, {len(r)} runs, {os.path.getsize(dest)} bytes")


if __name__ == "__main__":
    main()
