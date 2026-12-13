"""Draws the pairing QR from a saved LaptopState JSON as a PNG poster.

Usage: python qr-poster.py <state.json> <poster.png>
"""
import json, sys
from PIL import Image
rows = json.load(open(sys.argv[1]))['qr']
n, scale, quiet = len(rows), 24, 4
img = Image.new('L', ((n + 2 * quiet) * scale,) * 2, 255)
for y, row in enumerate(rows):
    for x, c in enumerate(row):
        if c == '1':
            img.paste(0, ((x + quiet) * scale, (y + quiet) * scale, (x + quiet + 1) * scale, (y + quiet + 1) * scale))
img.save(sys.argv[2])
print(n, img.size)
