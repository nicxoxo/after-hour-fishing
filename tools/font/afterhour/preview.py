"""Render quick PNG previews of the in-progress font with Pillow.

Run from the repository root:

    python tools/font/preview.py "space"

Writes tools/font/out/preview.png: one dusk panel (cream fill with the pink
offset echo) and one white panel (flat black).
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from .build import build
from .design import UPM
from .glyphs import GLYPHS

OUT = Path(__file__).resolve().parents[1] / "out"

CREAM = (246, 241, 231)
PINK = (242, 109, 133)
DUSK = (25, 12, 42)
INK = (20, 16, 24)


def render(text: str = "space", size: int = 180) -> Path:
    otf = build()
    font = ImageFont.truetype(str(otf), size)

    probe = ImageDraw.Draw(Image.new("RGB", (1, 1)))
    width = int(probe.textlength(text, font=font))
    pad = int(size * 0.35)
    panel_w = width + 2 * pad
    panel_h = int(size * 1.5)

    img = Image.new("RGB", (panel_w, panel_h * 2), DUSK)
    draw = ImageDraw.Draw(img)
    baseline = int(size * 0.95)

    echo = max(2, round(size * 0.03))
    draw.text((pad - echo, baseline + echo), text, font=font, fill=PINK, anchor="ls")
    draw.text((pad, baseline), text, font=font, fill=CREAM, anchor="ls")

    draw.rectangle((0, panel_h, panel_w, panel_h * 2), fill=(255, 255, 255))
    draw.text((pad, panel_h + baseline), text, font=font, fill=INK, anchor="ls")

    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "preview.png"
    img.save(path)
    print(f"preview -> {path}")
    return path


def render_alphabet(size: int = 150) -> Path:
    """Alphabet and sample words, cream with the pink echo on dusk, then flat black."""
    otf = build()
    font = ImageFont.truetype(str(otf), size)
    lines = [
        "abcdefg",
        "hijklmn",
        "opqrstu",
        "vwxyz",
        "space",
        "after hour fishing",
        "nicolas merayo",
        "who am i",
        "curriculum vitae",
        "projects",
        "contact",
    ]
    probe = ImageDraw.Draw(Image.new("RGB", (1, 1)))
    width = int(max(probe.textlength(t, font=font) for t in lines)) + int(size * 0.6)
    row = int(size * 1.35)
    panel_h = row * len(lines) + int(size * 0.4)

    img = Image.new("RGB", (width, panel_h * 2), DUSK)
    draw = ImageDraw.Draw(img)
    echo = max(2, round(size * 0.03))
    for i, text in enumerate(lines):
        baseline = int(size * 0.3) + row * i + int(size * 0.95)
        draw.text((echo * 2 - echo, baseline + echo), text, font=font, fill=PINK, anchor="ls")
        draw.text((echo * 2, baseline), text, font=font, fill=CREAM, anchor="ls")

    draw.rectangle((0, panel_h, width, panel_h * 2), fill=(255, 255, 255))
    for i, text in enumerate(lines):
        baseline = panel_h + int(size * 0.3) + row * i + int(size * 0.95)
        draw.text((echo * 2, baseline), text, font=font, fill=INK, anchor="ls")

    path = OUT / "alphabet.png"
    img.save(path)
    print(f"alphabet -> {path}")
    return path


def render_grid(size: int = 300) -> Path:
    """Every glyph on its own row, with its advance box and right edge marked."""
    otf = build()
    font = ImageFont.truetype(str(otf), size)
    label = ImageFont.load_default()
    names = sorted(n for n in GLYPHS if n != "space")
    scale = size / UPM
    max_adv = max(GLYPHS[n].advance for n in names)
    left = 90
    width = int(left + max_adv * scale) + 100
    row_h = int(size * 1.4)
    img = Image.new("RGB", (width, row_h * len(names)), (255, 255, 255))
    draw = ImageDraw.Draw(img)
    for i, name in enumerate(names):
        top = i * row_h
        baseline = top + int(size * 1.0)
        adv = GLYPHS[name].advance
        draw.rectangle(
            [left, top + 20, left + adv * scale, top + row_h - 20], outline=(225, 225, 225)
        )
        draw.line(
            [(left + adv * scale, top + 20), (left + adv * scale, top + row_h - 20)],
            fill=(242, 109, 133),
            width=1,
        )
        draw.text((40, baseline - 10), name, font=label, fill=(130, 130, 130))
        draw.text((left, baseline), name, font=font, fill=(20, 16, 24), anchor="ls")

    path = OUT / "grid.png"
    img.save(path)
    print(f"grid -> {path}")
    return path
