#!/usr/bin/env python3
"""Cuts the static fonts in crates/beui/assets/fonts from the variable fonts beUI's site loads.

GPUI picks a font file per weight and can't set variation axes. The families get names of their
own so that they never collide with a copy of Inter installed on the user's machine.

usage: gen-fonts.py <ui-components checkout with node_modules>   (needs fonttools and brotli)
"""
import pathlib, sys, tempfile
from fontTools.merge import Merger
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/beui/assets/fonts"
SOURCES = pathlib.Path(sys.argv[1]) / "node_modules/@fontsource-variable"
FONTS = [
    ("inter", "beUI Sans", "BeuiSans", [300, 400, 500, 600, 700]),
    ("jetbrains-mono", "beUI Mono", "BeuiMono", [400, 500, 600, 700]),
    ("plus-jakarta-sans", "beUI Display", "BeuiDisplay", [300, 500, 600, 700]),
]
NAMES = {300: "Light", 400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}

# The site's fonts come in one file per script. Latin first: where two have a letter, it wins.
SCRIPTS = ["latin", "latin-ext", "vietnamese", "cyrillic", "cyrillic-ext", "greek", "greek-ext"]


def whole_font(package, weight):
    """All scripts of one weight in one font."""
    seen, parts = set(), []
    with tempfile.TemporaryDirectory() as folder:
        for script in SCRIPTS:
            path = SOURCES / package / f"files/{package}-{script}-wght-normal.woff2"
            if not path.exists():
                continue
            font = instancer.instantiateVariableFont(TTFont(path), {"wght": weight}, updateFontNames=False)
            font.flavor = None
            new = set(font.getBestCmap()) - seen
            seen |= new
            if parts:
                options = Options(layout_features=["*"], notdef_outline=True, hinting=False)
                subsetter = Subsetter(options)
                subsetter.populate(unicodes=new)
                subsetter.subset(font)
            parts.append(f"{folder}/{script}.ttf")
            font.save(parts[-1])
        return Merger().merge(parts)


for package, family, postscript, weights in FONTS:
    for weight in weights:
        font = whole_font(package, weight)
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
print(sorted(p.name for p in OUT.iterdir()))
