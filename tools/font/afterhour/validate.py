"""Structural checks for After Hour Display.

Checks the design contours (closure, continuity, winding, self-intersections,
extrema) and the compiled font (tables, metrics, character map, names).
"""

from __future__ import annotations

import math

from fontTools.pens.recordingPen import RecordingPen
from fontTools.ttLib import TTFont

from . import design
from .geom import Contour, Cubic, dist, extrema_ts

REQUIRED_TABLES = {"head", "hhea", "hmtx", "maxp", "cmap", "name", "OS/2", "post", "CFF "}


def _poly(contour: Contour, steps: int = 6) -> list[tuple[float, float]]:
    raw = [contour.segments[0].p0]
    for seg in contour.segments:
        for k in range(1, steps + 1):
            raw.append(seg.point(k / steps))
    pts: list[tuple[float, float]] = []
    for p in raw:
        if not pts or dist(p, pts[-1]) > 1e-9:
            pts.append(p)
    if len(pts) > 1 and dist(pts[0], pts[-1]) <= 1e-9:
        pts.pop()
    return pts


def _cross(o, p, q):
    return (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])


def _properly_cross(a, b, c, d) -> bool:
    d1, d2 = _cross(c, d, a), _cross(c, d, b)
    d3, d4 = _cross(a, b, c), _cross(a, b, d)
    return (d1 > 0) != (d2 > 0) and (d3 > 0) != (d4 > 0)


def _rounded(contour: Contour) -> Contour:
    """The contour as it is compiled: coordinates rounded to integers."""
    return Contour(
        [
            Cubic(
                tuple(round(v) for v in s.p0),
                tuple(round(v) for v in s.c1),
                tuple(round(v) for v in s.c2),
                tuple(round(v) for v in s.p3),
            )
            for s in contour.segments
        ]
    )


def _self_intersects(contour: Contour, steps: int = 16) -> bool:
    pts = _poly(contour, steps)
    n = len(pts)
    edges = [(pts[i], pts[(i + 1) % n]) for i in range(n)]
    boxes = [
        (min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1]))
        for a, b in edges
    ]
    for i in range(n):
        bx0, by0, bx1, by1 = boxes[i]
        for j in range(i + 2, n):
            if i == 0 and j == n - 1:
                continue
            b = boxes[j]
            if b[0] > bx1 or b[2] < bx0 or b[1] > by1 or b[3] < by0:
                continue
            if _properly_cross(edges[i][0], edges[i][1], edges[j][0], edges[j][1]):
                return True
    return False


def _inside(pt, poly) -> bool:
    x, y = pt
    hit = False
    for i in range(len(poly)):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % len(poly)]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1):
            hit = not hit
    return hit


def validate_source(glyphs) -> list[str]:
    problems: list[str] = []
    for name, glyph in sorted(glyphs.items()):
        contours = glyph.contours()
        for ci, c in enumerate(contours):
            tag = f"{name}[{ci}]"
            if not c.segments:
                problems.append(f"{tag}: empty contour")
                continue
            for i, s in enumerate(c.segments):
                pts = (s.p0, s.c1, s.c2, s.p3)
                if any(not math.isfinite(v) for p in pts for v in p):
                    problems.append(f"{tag}: non-finite point")
                if i + 1 < len(c.segments) and dist(s.p3, c.segments[i + 1].p0) > 1e-6:
                    problems.append(f"{tag}: segments {i}/{i + 1} are not continuous")
                if dist(s.p0, s.p3) < 1e-6:
                    problems.append(f"{tag}: zero-length segment {i}")
                if any(
                    dist(s.point(t), s.p0) > 1.0 and dist(s.point(t), s.p3) > 1.0
                    for t in extrema_ts(s)
                ):
                    problems.append(f"{tag}: segment {i} has an interior extremum")
            if dist(c.segments[-1].p3, c.segments[0].p0) > 1e-6:
                problems.append(f"{tag}: contour is not closed")
            if abs(c.area()) < 1e-3:
                problems.append(f"{tag}: zero area")
            if _self_intersects(c) or _self_intersects(_rounded(c)):
                problems.append(f"{tag}: self-intersection")
        outers = [c for c in contours if c.area() > 0]
        holes = [c for c in contours if c.area() < 0]
        polys = [_poly(c) for c in outers]
        for h in holes:
            hp = _poly(h)
            pt = (sum(p[0] for p in hp) / len(hp), sum(p[1] for p in hp) / len(hp))
            if sum(_inside(pt, p) for p in polys) % 2 != 1:
                problems.append(f"{name}: a counter is not inside an outer contour")
    return problems


def validate_font(path, advances: dict[str, int], cmap: dict[int, str]) -> list[str]:
    problems: list[str] = []
    font = TTFont(path)
    missing = REQUIRED_TABLES - set(font.keys())
    if missing:
        problems.append(f"missing tables: {sorted(missing)}")
    if font["head"].unitsPerEm != design.UPM:
        problems.append(f"unitsPerEm {font['head'].unitsPerEm} != {design.UPM}")
    hmtx = font["hmtx"].metrics
    for name, adv in advances.items():
        if name not in hmtx:
            problems.append(f"hmtx missing {name}")
        elif hmtx[name][0] != adv:
            problems.append(f"hmtx {name}: advance {hmtx[name][0]} != {adv}")
    font_cmap = font.getBestCmap()
    for code, name in cmap.items():
        if font_cmap.get(code) != name:
            problems.append(f"cmap U+{code:04X}: {font_cmap.get(code)!r} != {name!r}")
    for code in range(ord("a"), ord("z") + 1):
        if code not in font_cmap:
            problems.append(f"cmap missing U+{code:04X}")
    if 0x20 not in font_cmap:
        problems.append("cmap missing space")
    if font["OS/2"].sxHeight != design.X_HEIGHT:
        problems.append(f"OS/2 sxHeight {font['OS/2'].sxHeight} != {design.X_HEIGHT}")
    names = font["name"]
    for nid in (1, 2, 4, 6):
        if not names.getDebugName(nid):
            problems.append(f"name ID {nid} missing")
    glyph_set = font.getGlyphSet()
    for name in glyph_set.keys():
        glyph_set[name].draw(RecordingPen())
    return problems


def validate_woff2(path) -> list[str]:
    problems: list[str] = []
    font = TTFont(path)
    if font.flavor != "woff2":
        problems.append(f"woff2: flavor is {font.flavor!r}")
    try:
        font.getGlyphSet()
    except Exception as exc:  # noqa: BLE001
        problems.append(f"woff2: {exc}")
    return problems
