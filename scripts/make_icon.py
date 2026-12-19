#!/usr/bin/env python3
"""Generate the app icon (solid-color duck) and the menu-bar template icon.

Flat design: one duck silhouette assembled from a rotated body ellipse,
head circle, beak polygon, tail triangle and a wing in a darker shade.
Run: python3 scripts/make_icon.py
Outputs assets/AppIcon.png (1024), assets/AppIcon.icns,
assets/menubar-duck.png (36px, @2x for an 18pt status item).
"""
import math
import pathlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"

BG = (12, 12, 12, 255)          # solid black background
DUCK = (255, 255, 255, 255)     # solid white duck (cartoon)
WING = (12, 12, 12, 255)        # wing cut out in the background color
INK = (0, 0, 0, 255)            # menu-bar template


def rotated_ellipse(cx, cy, rx, ry, angle_deg, points=64):
    a = math.radians(angle_deg)
    pts = []
    for i in range(points):
        t = 2 * math.pi * i / points
        x, y = rx * math.cos(t), ry * math.sin(t)
        pts.append((cx + x * math.cos(a) - y * math.sin(a),
                    cy + x * math.sin(a) + y * math.cos(a)))
    return pts


def draw_duck(draw, s, body_color, wing_color, eye_color):
    """Draw the duck inside a unit box scaled by s (design grid 1000x1000)."""
    def P(x, y):
        return (x * s, y * s)
    # tail: small and round for the cartoon proportions
    draw.polygon([P(250, 575), P(150, 452), P(322, 492), P(338, 592)], fill=body_color)
    # body: round and chubby
    draw.polygon(rotated_ellipse(498 * s, 635 * s, 292 * s, 205 * s, -6), fill=body_color)
    # neck blend: thick line from body center to head center
    draw.line([P(565, 585), P(705, 415)], fill=body_color, width=int(205 * s))
    # head: oversized cartoon head
    draw.ellipse([P(705 - 158, 378 - 158), P(705 + 158, 378 + 158)], fill=body_color)
    # beak: short and rounded
    draw.polygon([P(838, 368), P(948, 422), P(836, 472), P(812, 420)], fill=body_color)
    # wing: cut-out shape in the contrasting color
    draw.polygon(rotated_ellipse(462 * s, 642 * s, 150 * s, 98 * s, -12), fill=wing_color)
    # eye: solid dot
    draw.ellipse([P(735 - 19, 348 - 19), P(735 + 19, 348 + 19)], fill=eye_color)


def rounded_rect_mask(size, radius):
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    d.rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    return mask


def make_app_icon(px):
    img = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    bg = Image.new("RGBA", (px, px), BG)
    bg.putalpha(rounded_rect_mask(px, int(px * 0.225)))
    img.alpha_composite(bg)
    duck_layer = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    draw_duck(ImageDraw.Draw(duck_layer), px / 1000.0, DUCK, WING, BG)
    # water ripples under the duck, light flat strokes
    d = ImageDraw.Draw(duck_layer)
    ripple = (255, 255, 255, 255)
    y = int(px * 0.89)
    for (x0, x1) in [(0.30, 0.48), (0.55, 0.76)]:
        d.line([(px * x0, y), (px * x1, y)], fill=ripple, width=max(2, int(px * 0.016)))
    img.alpha_composite(duck_layer)
    return img


def make_menubar_icon(px=36):
    big = Image.new("RGBA", (px * 8, px * 8), (0, 0, 0, 0))
    draw_duck(ImageDraw.Draw(big), (px * 8) / 1000.0, INK, INK, (0, 0, 0, 0))
    bbox = big.getbbox()
    cropped = big.crop(bbox)
    side = max(cropped.size) + 4
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.paste(cropped, ((side - cropped.width) // 2, (side - cropped.height) // 2), cropped)
    return canvas.resize((px, px), Image.LANCZOS)


def main():
    ASSETS.mkdir(exist_ok=True)
    master = make_app_icon(1024)
    master.save(ASSETS / "AppIcon.png")
    iconset = ASSETS / "AppIcon.iconset"
    iconset.mkdir(exist_ok=True)
    sizes = [
        ("icon_16x16.png", 16), ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32), ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128), ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256), ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512), ("icon_512x512@2x.png", 1024),
    ]
    for name, px in sizes:
        master.resize((px, px), Image.LANCZOS).save(iconset / name)
    make_menubar_icon(36).save(ASSETS / "menubar-duck@2x.png")
    make_menubar_icon(18).save(ASSETS / "menubar-duck.png")
    print("wrote", ASSETS / "AppIcon.png", "and iconset")


if __name__ == "__main__":
    main()
