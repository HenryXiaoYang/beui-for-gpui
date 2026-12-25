#!/usr/bin/env python3
"""Cuts the static fonts in crates/beui/assets/fonts from the variable fonts beUI's site loads.

GPUI picks a font file per weight and can't set variation axes. The families get names of their
own so that they never collide with a copy of Inter installed on the user's machine.

usage: gen-fonts.py <ui-components checkout with node_modules>   (needs fonttools and brotli)
"""
import pathlib, sys
from fontTools.merge import Merger
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/beui/assets/fonts"
SOURCES = pathlib.Path(sys.argv[1]) / "node_modules/@fontsource-variable"
FONTS = [
    ("inter", "beUI Sans", "BeuiSans", [300, 400, 500, 600, 700]),
    ("jetbrains-mono", "beUI Mono", "BeuiMono", [400, 500, 600, 700]),
    ("plus-jakarta-sans", "beUI Display", "BeuiDisplay", [500, 600, 700]),
]
NAMES = {300: "Light", 400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}

for package, family, postscript, weights in FONTS:
    for weight in weights:
        parts = []
        for subset in ("latin", "latin-ext"):
            path = SOURCES / package / f"files/{package}-{subset}-wght-normal.woff2"
            font = instancer.instantiateVariableFont(TTFont(path), {"wght": weight}, updateFontNames=False)
            font.flavor = None
            part = OUT / f".{postscript}-{weight}-{subset}.ttf"
            font.save(part)
            parts.append(part)
        # The Latin file alone keeps the exact metrics and features Chromium uses for Latin text.
        font = TTFont(parts[0])
        style = NAMES[weight]
        for record in font["name"].names:
            text = {1: family, 2: "Regular", 4: f"{family} {style}", 6: f"{postscript}-{style}", 16: family, 17: style}
            if record.nameID in text:
                record.string = text[record.nameID]
        for name_id, text in ((1, family if weight in (400, 700) else f"{family} {style}"), (2, "Bold" if weight == 700 else "Regular"), (16, family), (17, style)):
            font["name"].setName(text, name_id, 3, 1, 0x409)
            font["name"].setName(text, name_id, 1, 0, 0)
        font["OS/2"].usWeightClass = weight
        font.save(OUT / f"{postscript}-{style}.ttf")
        for part in parts:
            part.unlink()
print(sorted(p.name for p in OUT.iterdir()))
