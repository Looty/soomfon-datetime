#!/usr/bin/env python3
"""Generates com.soomfondatetime.sdPlugin/images/icon.png.

A plain 144x144 black canvas: the key render background and the action-list
icon. The plugin's render.ps1 draws white time/date/weekday text on top of it.

Run:  python scripts/gen-background.py
Requires: Pillow (pip install pillow)
"""
from pathlib import Path

from PIL import Image

SIZE = 144
OUT = Path(__file__).resolve().parent.parent / "com.soomfondatetime.sdPlugin" / "images" / "icon.png"


def main():
    # Pure black: the user wants text white-on-black.
    img = Image.new("RGB", (SIZE, SIZE), (0, 0, 0))

    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT)
    print(f"wrote {OUT} ({img.size[0]}x{img.size[1]})")


if __name__ == "__main__":
    main()
