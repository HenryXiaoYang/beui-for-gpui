#!/usr/bin/env python3
"""Enlarges part of a pair of images: Chrome on top, GPUI below, then the difference.
usage: zoom.py <image without .chrome.png> <x> <y> <width> <height> [out.png]   (CSS pixels)"""
import sys
from PIL import Image, ImageChops, ImageOps

path = sys.argv[1]
x, y, w, h = (int(float(v) * 2) for v in sys.argv[2:6])
out = sys.argv[6] if len(sys.argv) > 6 else f"{path}.zoom.png"
factor = max(1, min(8, 1400 // w))
crops = [Image.open(f"{path}.{side}.png").convert("RGB").crop((x, y, x + w, y + h)) for side in ("chrome", "gpui")]
crops.append(ImageOps.invert(ImageChops.difference(*crops)))
sheet = Image.new("RGB", (w * factor, (h * factor + 8) * 3), "magenta")
for i, crop in enumerate(crops):
    sheet.paste(crop.resize((w * factor, h * factor), Image.NEAREST), (0, i * (h * factor + 8)))
sheet.save(out)
print(out)
