#!/usr/bin/env python3
"""Generate print.png + demo.gif (lilac kinship network) with PIL only."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(ROOT, "assets")
os.makedirs(ASSETS, exist_ok=True)

NODES = [
    ("Gregorian chant", 800), ("Polyphony", 1150), ("Baroque opera", 1600),
    ("Blues", 1890), ("Jazz", 1900), ("Samba", 1917), ("Rock and roll", 1950),
    ("Bossa nova", 1958), ("Funk", 1965), ("Tropicalia", 1967),
    ("Afrobeat", 1968), ("Hip hop", 1973), ("Electronic dance", 1980),
]
LINKS = [(0, 1), (1, 2), (2, 4), (3, 4), (3, 6), (4, 7), (5, 7), (5, 9),
         (6, 9), (4, 8), (8, 11), (4, 10), (8, 10), (11, 12), (8, 12)]
PATH = [0, 1, 2, 4, 8, 12]
DEGREE = [sum(1 for a, b in LINKS if i in (a, b)) for i in range(len(NODES))]


def font(size, bold=False):
    names = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for n in names:
        if os.path.exists(n):
            return ImageFont.truetype(n, size)
    return ImageFont.load_default()


def positions(cx, cy, rx, ry):
    return [
        (cx + rx * math.cos(2 * math.pi * i / len(NODES) - math.pi / 2),
         cy + ry * math.sin(2 * math.pi * i / len(NODES) - math.pi / 2))
        for i in range(len(NODES))
    ]


def frame(w, h, path_upto, title=True):
    img = Image.new("RGB", (w, h), (20, 10, 32))
    d = ImageDraw.Draw(img, "RGBA")
    for r in range(420, 0, -60):  # lilac glow
        d.ellipse([-r, -r, r, r], fill=(76, 29, 149, 26))
        d.ellipse([w - r, h - r, w + r, h + r], fill=(112, 26, 117, 22))
    if title:
        d.text((48, 36), "ARA 1383 — Cultural Genealogy Explorer", font=font(34, True), fill=(245, 240, 255))
        d.text((48, 84), "A lilac kinship web: who influenced whom, across 1,180 years",
               font=font(20), fill=(216, 199, 245))
        for i, label in enumerate(["EN", "PT", "ES"]):
            x = w - 240 + i * 68
            d.rounded_rectangle([x, 36, x + 56, 76], 20,
                                fill=(232, 121, 249) if i == 0 else (60, 35, 90))
            d.text((x + 14, 45), label, font=font(18, True),
                   fill=(59, 7, 100) if i == 0 else (233, 213, 255))
    pos = positions(w // 2, h // 2 + 70, w * 0.38, h * 0.32)
    hot = {(PATH[i], PATH[i + 1]) for i in range(min(path_upto, len(PATH) - 1))}
    hot |= {(b, a) for a, b in hot}
    for a, b in LINKS:
        if (a, b) in hot:
            d.line([pos[a], pos[b]], fill=(240, 171, 252), width=6)
        else:
            d.line([pos[a], pos[b]], fill=(167, 139, 250, 110), width=2)
    for i, (name, year) in enumerate(NODES):
        x, y = pos[i]
        r = 13 + DEGREE[i] * 4
        on = i in PATH[: path_upto + 1]
        d.ellipse([x - r - 7, y - r - 7, x + r + 7, y + r + 7],
                  fill=(232, 121, 249, 60) if on else (167, 139, 250, 35))
        d.ellipse([x - r, y - r, x + r, y + r],
                  fill=(232, 121, 249) if on else (167, 139, 250),
                  outline=(255, 255, 255), width=2)
        label = f"{name} · {year}"
        tw = d.textlength(label, font=font(16, True))
        d.rounded_rectangle([x - tw / 2 - 8, y - r - 36, x + tw / 2 + 8, y - r - 8], 10,
                            fill=(35, 18, 58, 215))
        d.text((x - tw / 2, y - r - 33), label, font=font(16, True), fill=(237, 233, 254))
    d.text((48, h - 52),
           "13 cultures · 15 links · hub Jazz (5) · path: Gregorian chant -> ... -> Electronic dance",
           font=font(19), fill=(201, 184, 236))
    return img


frame(1280, 800, len(PATH) - 1).save(os.path.join(ASSETS, "print.png"))
frames = [frame(960, 600, i) for i in range(len(PATH))]
frames += [frames[-1]] * 2
frames[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
               append_images=frames[1:], duration=650, loop=0)
print("wrote assets/print.png and assets/demo.gif")
