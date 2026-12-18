"""Build After Hour Display: OTF and WOFF2 from the Python design source.

Run from the repository root:

    python tools/font/build.py
"""

from __future__ import annotations

import math
import shutil
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.pointPen import SegmentToPointPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.ttLib import TTFont
from fontTools.ufoLib import UFOWriter

from . import design
from .geom import Contour, dist, lerp, line
from .glyphs import GLYPHS
from .validate import validate_font, validate_source, validate_woff2

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "assets" / "fonts" / "after-hour-display"

FAMILY = "After Hour Display"
PS_NAME = "AfterHourDisplay-Regular"
VERSION = "0.1"


def _is_line(seg) -> bool:
    return dist(seg.c1, lerp(seg.p0, seg.p3, 1 / 3)) < 1e-6 and dist(
        seg.c2, lerp(seg.p0, seg.p3, 2 / 3)
    ) < 1e-6


def _charstring(contours: list[Contour], advance: int):
    pen = T2CharStringPen(advance, None)
    for c in contours:
        segs = c.segments
        pen.moveTo(segs[0].p0)
        for s in segs:
            if _is_line(s):
                pen.lineTo(s.p3)
            else:
                pen.curveTo(s.c1, s.c2, s.p3)
        pen.closePath()
    return pen.getCharString()


def _bounds(contours: list[Contour]):
    pts = [p for c in contours for p in c.sampled()]
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    return min(xs), min(ys), max(xs), max(ys)


def _notdef() -> list[Contour]:
    outer = Contour(
        [
            line((40, 0), (260, 0)),
            line((260, 0), (260, 640)),
            line((260, 640), (40, 640)),
            line((40, 640), (40, 0)),
        ]
    ).oriented(True)
    inner = Contour(
        [
            line((62, 22), (62, 618)),
            line((62, 618), (238, 618)),
            line((238, 618), (238, 22)),
            line((238, 22), (62, 22)),
        ]
    ).oriented(False)
    return [outer, inner]


def _kerning(outlines, advances) -> dict[tuple[str, str], int]:
    """Pair kerning from shape classes, so tight spacing stays even."""
    from .glyphs import SIDE_CLASS, SIDE_TARGET

    bounds = {n: _bounds(c) for n, c in outlines.items() if c}
    names = [n for n in outlines if n in SIDE_CLASS]
    pairs: dict[tuple[str, str], int] = {}
    for a in names:
        for b in names:
            gap = advances[a] - bounds[a][2] + bounds[b][0]
            target = SIDE_TARGET[SIDE_CLASS[a][1]] + SIDE_TARGET[SIDE_CLASS[b][0]]
            value = max(-60, min(60, round(target - gap)))
            if abs(value) >= 4:
                pairs[(a, b)] = value
    return pairs


def _write_ufo(outlines, advances, order, cmap, features: str = "") -> Path:
    """Export the outlines as a UFO source for inspection and interchange."""
    from types import SimpleNamespace

    path = ROOT / "tools" / "font" / "source" / f"{PS_NAME}.ufo"
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        shutil.rmtree(path)
    writer = UFOWriter(path, structure="package")
    writer.writeInfo(
        SimpleNamespace(
            familyName=FAMILY,
            styleName="Regular",
            unitsPerEm=design.UPM,
            ascender=design.ASCENDER,
            descender=design.DESCENDER,
            xHeight=design.X_HEIGHT,
            capHeight=design.CAP_HEIGHT,
            versionMajor=0,
            versionMinor=1,
        )
    )
    codes: dict[str, list[int]] = {}
    for code, name in cmap.items():
        codes.setdefault(name, []).append(code)
    glyph_set = writer.getGlyphSet()
    for name in order:
        contours = outlines[name]
        info = SimpleNamespace(width=advances[name], unicodes=codes.get(name, []))

        def draw(point_pen, contours=contours):
            pen = SegmentToPointPen(point_pen)
            for c in contours:
                segs = c.segments
                pen.moveTo(segs[0].p0)
                for s in segs:
                    pen.curveTo(s.c1, s.c2, s.p3)
                pen.closePath()

        glyph_set.writeGlyph(name, info, draw)
    glyph_set.writeContents()
    writer.writeLayerContents()
    if features:
        writer.writeFeatures(features)
    writer.writeLib({"public.glyphOrder": order})
    writer.close()
    return path


def build() -> Path:
    glyphs = {name: g.contours() for name, g in GLYPHS.items()}
    advances = {name: g.advance for name, g in GLYPHS.items()}
    order = [".notdef"] + sorted(glyphs)
    cmap = {ord(name): name for name in glyphs if len(name) == 1}
    if "space" in glyphs:
        cmap[0x20] = "space"

    outlines = {".notdef": _notdef(), **glyphs}
    advances = {".notdef": 300, **advances}
    charstrings = {n: _charstring(outlines[n], advances[n]) for n in order}

    fb = FontBuilder(design.UPM, isTTF=False)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupCFF(
        PS_NAME,
        {"FullName": f"{FAMILY} Regular", "version": VERSION},
        charstrings,
        {},
    )

    def lsb(name: str) -> int:
        pts = [p for c in outlines[name] for p in c.sampled()]
        return round(min(p[0] for p in pts)) if pts else 0

    fb.setupHorizontalMetrics({n: (advances[n], lsb(n)) for n in order})
    ys = [p[1] for n in order for c in outlines[n] for p in c.sampled()]
    top = max(design.ASCENDER, math.ceil(max(ys)))
    bottom = min(design.DESCENDER, math.floor(min(ys)))
    fb.setupHorizontalHeader(ascent=top, descent=bottom, lineGap=0)
    fb.setupNameTable(
        {
            "familyName": FAMILY,
            "styleName": "Regular",
            "uniqueFontIdentifier": f"{VERSION};{PS_NAME}",
            "fullName": f"{FAMILY} Regular",
            "psName": PS_NAME,
            "version": f"Version {VERSION}",
        }
    )
    fb.setupOS2(
        version=4,
        sTypoAscender=design.ASCENDER,
        sTypoDescender=design.DESCENDER,
        sTypoLineGap=0,
        usWinAscent=top,
        usWinDescent=-bottom,
        sxHeight=design.X_HEIGHT,
        sCapHeight=design.CAP_HEIGHT,
        fsSelection=0x40 | 0x80,  # REGULAR, USE_TYPO_METRICS
        achVendID="NONE",
    )
    fb.setupPost()
    fb.font["head"].fontRevision = float(VERSION)
    fb.font["post"].underlinePosition = -100
    fb.font["post"].underlineThickness = 50
    fb.font["OS/2"].fsType = 0
    fb.font["OS/2"].ulCodePageRange1 = 1  # Latin 1
    fb.font["OS/2"].yStrikeoutSize = 50

    kerning = _kerning(outlines, advances)
    features = ""
    if kerning:
        from fontTools.feaLib.builder import addOpenTypeFeaturesFromString

        lines = "\n".join(
            f"    pos {a} {b} {v};" for (a, b), v in sorted(kerning.items())
        )
        features = (
            "languagesystem DFLT dflt;\n"
            "languagesystem latn dflt;\n"
            f"feature kern {{\n{lines}\n}} kern;\n"
        )
        addOpenTypeFeaturesFromString(fb.font, features)

    OUT.mkdir(parents=True, exist_ok=True)
    otf = OUT / f"{PS_NAME}.otf"
    fb.save(otf)
    woff2 = OUT / f"{PS_NAME}.woff2"
    font = TTFont(otf)
    font.flavor = "woff2"
    font.save(woff2)

    problems = (
        validate_source(GLYPHS) + validate_font(otf, advances, cmap) + validate_woff2(woff2)
    )
    if problems:
        for problem in problems:
            print(f"  ! {problem}")
        raise SystemExit(f"validation failed: {len(problems)} problem(s)")

    ufo = _write_ufo(outlines, advances, order, cmap, features)
    print(f"{len(order)} glyphs, {len(cmap)} characters -> {otf.relative_to(ROOT)} + .woff2")
    print(f"validation: ok; {len(kerning)} kern pairs; source -> {ufo.relative_to(ROOT)}")
    return otf
