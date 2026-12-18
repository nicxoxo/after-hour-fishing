"""Glyph definitions for After Hour Display.

Each glyph is drawn in font units (y up, baseline 0) from variable-width
strokes. Coordinates are the design, not measurements: tune them by eye.
"""

import math

from .design import (
    Glyph,
    Width,
    bowl,
    cubic_stroke,
    foot,
    oval,
    stem,
    top_serif,
)
from .geom import Cubic, chain, ellipse_arc, transformed, translated


def _s() -> Glyph:
    segs = translated(
        chain(
            (188, 566),
            [
                ((198, 588), (190, 612), (166, 622)),  # top hook
                ((132, 634), (88, 640), (54, 610)),
                ((26, 584), (18, 540), (24, 500)),  # left shoulder
                ((32, 452), (78, 400), (112, 352)),  # spine
                ((146, 304), (172, 252), (170, 196)),  # lower right
                ((168, 100), (136, 48), (94, 24)),  # bottom curve
                ((56, 2), (24, 16), (18, 52)),
                ((14, 74), (20, 94), (36, 104)),  # bottom hook
            ],
        ),
        8,
        0,
    )
    segs = transformed(segs, lambda p: (p[0], (p[1] - 8) * 1.036 - 6))
    return Glyph("s", 215, [cubic_stroke(segs, Width(head=0.35, tail=0.35))])


def _p() -> Glyph:
    return Glyph(
        "p",
        250,
        [
            stem(52, -240, 644),
            foot(52, -240),
            bowl(128, 318, 72, 324),
        ],
    )


def _a() -> Glyph:
    stem_x = 182
    arch = chain(
        (stem_x, 596),
        [
            ((150, 628), (104, 636), (72, 604)),
            ((48, 540), (32, 460), (44, 384)),
        ],
    )
    return Glyph(
        "a",
        235,
        [
            stem(stem_x, 0, 646),
            foot(stem_x, 0),
            bowl(104, 170, 72, 170, width=Width(thick=58, thin=16)),
            cubic_stroke(arch, Width(tail=0.45)),
        ],
        fills=[oval(40, 358, 13, 17)],
    )


def _c() -> Glyph:
    segs = [Cubic((178, 610), (180, 590), (163, 572), (146, 582))]
    segs += ellipse_arc(109, 320, 68, 320, math.radians(55), math.radians(305))
    segs += [Cubic((146, 58), (164, 42), (182, 54), (186, 88))]
    return Glyph("c", 228, [cubic_stroke(segs, Width(head=0.3, tail=0.18))])


def _e() -> Glyph:
    body = ellipse_arc(111, 320, 72, 320, math.radians(48), math.radians(315))
    bar = Cubic((56, 432), (111, 440), (156, 432), (184, 424))
    return Glyph(
        "e",
        232,
        [
            cubic_stroke(body, Width(head=0.3, tail=0.3)),
            cubic_stroke([bar], Width(thick=26, thin=11, expo=1.0)),
        ],
    )


def _o() -> Glyph:
    return Glyph("o", 232, [bowl(112, 318, 68, 326)])


def _b() -> Glyph:
    return Glyph(
        "b",
        240,
        [
            stem(52, 0, 760),
            foot(52, 0),
            top_serif(52, 760, 30),
            bowl(128, 318, 66, 324),
        ],
    )


def _d() -> Glyph:
    return Glyph(
        "d",
        240,
        [
            stem(188, 0, 760),
            foot(188, 0),
            top_serif(188, 760, 30, side=-1),
            bowl(112, 318, 66, 324),
        ],
    )


def _q() -> Glyph:
    return Glyph(
        "q",
        250,
        [
            stem(198, -240, 644),
            foot(198, -240),
            bowl(122, 318, 72, 324),
        ],
    )


def _g() -> Glyph:
    tail = chain(
        (178, 470),
        [
            ((196, 250), (204, 40), (196, -110)),
            ((190, -190), (154, -238), (112, -232)),
            ((82, -228), (62, -206), (60, -180)),
        ],
    )
    return Glyph(
        "g",
        240,
        [
            bowl(112, 318, 66, 324),
            cubic_stroke(tail, Width(tail=0.35)),
        ],
    )


def _n() -> Glyph:
    arch = chain(
        (52, 520),
        [
            ((52, 610), (110, 650), (160, 610)),
            ((180, 590), (188, 560), (188, 520)),
            ((188, 300), (188, 120), (188, 0)),
        ],
    )
    return Glyph(
        "n",
        240,
        [stem(52, 0, 640), foot(52, 0), cubic_stroke(arch, cap_end="flat"), foot(188, 0)],
    )


def _m() -> Glyph:
    strokes = [stem(48, 0, 640), stem(170, 0, 520), stem(292, 0, 640)]
    strokes += [foot(x, 0) for x in (48, 170, 292)]
    for a, b in zip((48, 170), (170, 292)):
        strokes.append(
            cubic_stroke(
                chain(
                    (a, 520),
                    [
                        ((a, 610), ((a + b) / 2, 650), (b, 610)),
                        ((b, 580), (b, 550), (b, 520)),
                    ],
                )
            )
        )
    return Glyph("m", 305, strokes)


def _h() -> Glyph:
    arch = chain(
        (52, 520),
        [
            ((52, 620), (110, 650), (160, 620)),
            ((180, 600), (188, 560), (188, 520)),
            ((188, 300), (188, 120), (188, 0)),
        ],
    )
    return Glyph(
        "h",
        240,
        [
            stem(52, 0, 760),
            foot(52, 0),
            top_serif(52, 760, 30),
            cubic_stroke(arch, cap_end="flat"),
            foot(188, 0),
        ],
    )


def _u() -> Glyph:
    segs = [Cubic((52, 640), (52, 500), (52, 300), (52, 180))]
    segs += ellipse_arc(120, 180, 68, 180, math.pi, 2 * math.pi)
    segs += [Cubic((188, 180), (188, 360), (188, 520), (188, 640))]
    return Glyph(
        "u",
        240,
        [
            cubic_stroke(segs, Width(head=0.85), cap_end="flat"),
            foot(188, 0),
            top_serif(52, 640, 26),
        ],
    )


def _r() -> Glyph:
    arch = chain(
        (52, 470),
        [
            ((52, 580), (100, 630), (150, 630)),
            ((170, 630), (182, 618), (184, 600)),
        ],
    )
    return Glyph(
        "r",
        190,
        [
            stem(52, 0, 640),
            foot(52, 0),
            top_serif(52, 640, 26),
            cubic_stroke(arch, Width(tail=0.4)),
        ],
    )


def _i() -> Glyph:
    return Glyph(
        "i",
        130,
        [stem(52, 0, 640), foot(52, 0), top_serif(52, 640, 22)],
        fills=[oval(52, 720, 12, 18)],
    )


def _j() -> Glyph:
    segs = chain(
        (70, 640),
        [
            ((70, 300), (70, -60), (70, -140)),
            ((70, -215), (40, -240), (12, -206)),
        ],
    )
    return Glyph(
        "j",
        150,
        [cubic_stroke(segs, Width(head=0.85, tail=0.35))],
        fills=[oval(70, 720, 12, 18)],
    )


def _l() -> Glyph:
    return Glyph("l", 120, [stem(52, 0, 760), foot(52, 0), top_serif(52, 760, 28)])


def _t() -> Glyph:
    stem_path = chain(
        (62, 690),
        [
            ((62, 480), (62, 280), (62, 150)),
            ((62, 50), (92, 6), (124, 0)),
            ((146, -4), (162, 10), (164, 36)),
        ],
    )
    cross = Cubic((12, 556), (60, 564), (112, 560), (142, 552))
    return Glyph(
        "t",
        165,
        [
            cubic_stroke(stem_path, Width(tail=0.45)),
            cubic_stroke([cross], Width(thick=26, thin=12, expo=1.0)),
        ],
    )


def _f() -> Glyph:
    stem_path = chain(
        (70, 0),
        [
            ((70, 300), (70, 600), (70, 700)),
            ((70, 742), (92, 762), (122, 756)),
            ((142, 752), (154, 740), (156, 724)),
        ],
    )
    cross = Cubic((18, 556), (60, 564), (112, 560), (142, 552))
    return Glyph(
        "f",
        180,
        [
            cubic_stroke(stem_path, Width(head=0.85, tail=0.35), cap_start="flat"),
            foot(70, 0),
            cubic_stroke([cross], Width(thick=26, thin=12, expo=1.0)),
        ],
    )


def _k() -> Glyph:
    arm = chain((52, 420), [((92, 486), (132, 556), (168, 632))])
    leg = chain((60, 400), [((100, 336), (140, 210), (186, 0))])
    return Glyph(
        "k",
        220,
        [
            stem(52, 0, 760),
            foot(52, 0),
            top_serif(52, 760, 30),
            cubic_stroke(arm, Width(tail=0.5)),
            cubic_stroke(leg, Width(tail=0.7)),
        ],
    )


def _v() -> Glyph:
    left = chain((28, 640), [((58, 430), (88, 180), (106, 6))])
    right = chain((197, 640), [((166, 430), (136, 180), (118, 6))])
    return Glyph(
        "v",
        225,
        [
            cubic_stroke(left, Width(head=0.7, tail=0.35)),
            cubic_stroke(right, Width(head=0.7, tail=0.35)),
        ],
    )


def _w() -> Glyph:
    paths = [
        chain((18, 640), [((44, 430), (62, 180), (74, 4))]),
        chain((82, 4), [((102, 200), (120, 430), (138, 556))]),
        chain((142, 556), [((160, 430), (180, 200), (198, 4))]),
        chain((206, 4), [((226, 180), (244, 430), (262, 640))]),
    ]
    return Glyph(
        "w",
        300,
        [cubic_stroke(p, Width(head=0.6, tail=0.4)) for p in paths],
    )


def _x() -> Glyph:
    thick = chain((28, 640), [((70, 430), (130, 200), (190, 0))])
    hair = chain((190, 640), [((150, 430), (90, 200), (30, 0))])
    return Glyph(
        "x",
        225,
        [
            cubic_stroke(thick, Width(head=0.7, tail=0.7)),
            cubic_stroke(hair, Width(thick=26, thin=12, expo=1.0)),
        ],
    )


def _y() -> Glyph:
    left = chain((28, 640), [((58, 430), (88, 230), (108, 140))])
    right = chain(
        (198, 640),
        [
            ((166, 430), (130, 200), (108, 140)),
            ((92, 60), (90, -60), (74, -140)),
            ((60, -206), (36, -236), (12, -220)),
            ((0, -210), (-4, -190), (2, -172)),
        ],
    )
    return Glyph(
        "y",
        230,
        [
            cubic_stroke(left, Width(head=0.7)),
            cubic_stroke(right, Width(head=0.7, tail=0.3)),
        ],
    )


def _z() -> Glyph:
    top = Cubic((28, 640), (84, 644), (140, 644), (186, 640))
    diag = chain((176, 630), [((130, 430), (70, 210), (32, 6))])
    bottom = Cubic((24, 0), (80, -4), (140, -6), (190, 0))
    return Glyph(
        "z",
        215,
        [
            cubic_stroke([top], Width(head=0.7, tail=0.7)),
            cubic_stroke(diag, Width(head=0.8, tail=0.8)),
            cubic_stroke([bottom], Width(head=0.7, tail=0.7)),
        ],
    )


def _space() -> Glyph:
    return Glyph("space", 170)


def _spaced(g: Glyph, left: float = 14.0) -> Glyph:
    """Center the outline in its advance with a consistent sidebearing."""
    contours = g.contours()
    if not contours:
        return g
    xs = [p[0] for c in contours for p in c.sampled()]
    xmin, xmax = min(xs), max(xs)
    g = g.shifted(left - xmin)
    g.advance = round((xmax - xmin) + 2 * left)
    return g


GLYPHS = {
    g.name: _spaced(g)
    for g in (
        _a(),
        _b(),
        _c(),
        _d(),
        _e(),
        _f(),
        _g(),
        _h(),
        _i(),
        _j(),
        _k(),
        _l(),
        _m(),
        _n(),
        _o(),
        _p(),
        _q(),
        _r(),
        _s(),
        _space(),
        _t(),
        _u(),
        _v(),
        _w(),
        _x(),
        _y(),
        _z(),
    )
}
