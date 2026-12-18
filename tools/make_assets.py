#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1495 (PIL only, offline).

Reflects the real UI: dark premium glass, silver #cbd5e1 palette, and the
halo orbit loop hero with module nodes around the Moon. The GIF moves a
station marker along the loop.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SILVER = "#cbd5e1"
CYAN = "#38bdf8"
MODULES = [("PPE", True), ("HALO", True), ("I-HAB", False),
           ("Logistics", False), ("ESPRIT", False), ("Airlock", False)]


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 20))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7 + int(8 * y / H), 11 + int(12 * y / H), 20 + int(20 * y / H)))
    # stars
    for i in range(90):
        x = (i * 137) % W
        y = (i * 89) % H
        d.ellipse([x, y, x + 2, y + 2], fill=(203, 213, 225, 90))
    d.ellipse([760, -260, 1340, 300], fill=hx(SILVER) + (38,))
    d.ellipse([-220, 470, 360, 940], fill=hx(CYAN) + (30,))
    # top bar pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(203, 213, 225, 20), outline=(203, 213, 225, 60))
    d.text((72, 50), "ARA 1495 · Lunar Gateway Planner", font=font(25, True), fill=(241, 245, 249))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=hx(SILVER) if i == 0 else (203, 213, 225, 22))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(15, 23, 42) if i == 0 else (203, 213, 225))
    d.text((52, 118), "Halo orbit loop · NRHO", font=font(30, True), fill=(241, 245, 249))
    # hero panel: the loop
    d.rounded_rectangle([48, 180, 712, 690], 32, fill=(148, 163, 184, 22),
                        outline=(203, 213, 225, 55), width=2)
    cx, cy, rx, ry = 380, 435, 268, 150
    for k in range(72):
        a0 = k * 2 * math.pi / 72
        a1 = a0 + 0.045
        if k % 2 == 0:
            d.line([(cx + rx * math.cos(a0), cy + ry * math.sin(a0)),
                    (cx + rx * math.cos(a1), cy + ry * math.sin(a1))],
                   fill=hx(SILVER) + (200,), width=3)
    # Moon
    d.ellipse([cx - 62, cy - 62, cx + 62, cy + 62], fill=(30, 41, 59),
              outline=hx(SILVER), width=3)
    d.ellipse([cx - 34, cy - 30, cx - 8, cy - 4], fill=(51, 65, 85))
    d.ellipse([cx + 12, cy + 14, cx + 34, cy + 36], fill=(51, 65, 85))
    d.text((cx - 34, cy - 12), "MOON", font=font(20, True), fill=hx(SILVER))
    # module nodes
    for i, (name, docked) in enumerate(MODULES):
        a = -math.pi / 2 + i * 2 * math.pi / len(MODULES)
        x, y = cx + rx * math.cos(a), cy + ry * math.sin(a)
        r = 24 if i == 2 else 19
        d.ellipse([x - r, y - r, x + r, y + r],
                   fill=hx(SILVER) if docked else (51, 65, 85),
                   outline=(226, 232, 240), width=3)
        tw = d.textlength(name, font=font(19, True))
        d.text((x - tw / 2, y - r - 30), name, font=font(19, True), fill=(226, 232, 240))
    # moving station marker
    a = t * 2 * math.pi
    x, y = cx + rx * math.cos(a), cy + ry * math.sin(a)
    d.ellipse([x - 10, y - 10, x + 10, y + 10], fill=hx(CYAN), outline=(224, 242, 254), width=3)
    d.text((80, 636), "silver = docked · slate = planned", font=font(20), fill=(168, 182, 200))
    # side cards
    cards = [("READINESS", "38.3%"), ("TOTAL MASS", "41,300 kg"),
             ("POWER MARGIN", "+16.0 kW"), ("CREW", "2 / 8")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([744, y, 1152, y + 112], 28, fill=(203, 213, 225, 20),
                            outline=(203, 213, 225, 55))
        d.text((774, y + 18), lab, font=font(19, True), fill=hx(SILVER))
        d.text((774, y + 48), val, font=font(38, True), fill=(248, 250, 252))
        if i == 0:
            d.rounded_rectangle([774, y + 92, 1122, y + 104], 6, fill=(203, 213, 225, 40))
            d.rounded_rectangle([774, y + 92, 774 + 348 * 0.383, y + 104], 6, fill=hx(CYAN))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.12).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 16) for i in range(16)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=130, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
