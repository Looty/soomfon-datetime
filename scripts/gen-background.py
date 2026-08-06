#!/usr/bin/env python3
"""Generates com.soomfondatetime.sdPlugin/images/icon.png.

A 144x144 dark base image (the key render canvas and the action-list icon):
a subtle top-to-bottom slate gradient plus a very faint clock-glyph watermark
in the center. The plugin's render.ps1 draws the live time/date text on top of
this, so the watermark is intentionally low-contrast -- visible enough to make
the icon recognizable in the action list, but it never competes with the text.

Run:  python scripts/gen-background.py
Requires: Pillow (pip install pillow)
"""
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 144
OUT = Path(__file__).resolve().parent.parent / "com.soomfondatetime.sdPlugin" / "images" / "icon.png"


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def main():
    top = (62, 72, 86)      # #3e4856 — lighter slate, like the reference key
    bottom = (40, 49, 60)   # #28313c
    img = Image.new("RGB", (SIZE, SIZE))
    px = img.load()
    for y in range(SIZE):
        c = lerp(top, bottom, y / (SIZE - 1))
        for x in range(SIZE):
            px[x, y] = c

    # Faint clock-glyph watermark (circle outline + hands), centered.
    overlay = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    cx, cy, r = SIZE // 2, SIZE // 2, 34
    d.ellipse((cx - r, cy - r, cx + r, cy + r), outline=(220, 230, 240, 26), width=2)
    # hands: hour -> ~10 o'clock, minute -> ~2 o'clock
    d.line((cx, cy, cx - 12, cy - 10), fill=(220, 230, 240, 32), width=3)
    d.line((cx, cy, cx + 12, cy - 2), fill=(220, 230, 240, 24), width=3)
    img = Image.alpha_composite(img.convert("RGBA"), overlay).convert("RGB")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT)
    print(f"wrote {OUT} ({img.size[0]}x{img.size[1]})")


if __name__ == "__main__":
    main()
