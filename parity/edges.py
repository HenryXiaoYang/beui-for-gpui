#!/usr/bin/env python3
"""Prints where things start and end on one row or column of a pair of images, in CSS pixels.
usage: edges.py <image without .chrome.png> row|col <css position>"""
import sys
from PIL import Image

path, axis, at = sys.argv[1], sys.argv[2], int(float(sys.argv[3]) * 2)
for side in ("chrome", "gpui"):
    image = Image.open(f"{path}.{side}.png").convert("RGB")
    count = image.width if axis == "row" else image.height
    line = [image.getpixel((i, at) if axis == "row" else (at, i)) for i in range(count)]
    edges = [i / 2 for i in range(1, count) if max(abs(a - b) for a, b in zip(line[i], line[i - 1])) > 6]
    print(f"{side:>6}", *edges)
