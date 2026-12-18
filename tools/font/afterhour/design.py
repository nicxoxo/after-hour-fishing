"""Design system for After Hour Display.

A Glyph is a list of variable-width Strokes plus explicit hole contours. The
width profile gives vertical stress: strokes are thick where the centerline runs
vertically and hairline where it runs horizontally, so one rule produces the
whole high-contrast look.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

from .geom import (
    Contour,
    Cubic,
    Point,
    ellipse,
    ellipse_arc,
    line,
    polyline,
    smoothstep,
    stroke_contours,
    transformed,
)

# --- metrics -----------------------------------------------------------------

UPM = 1000
X_HEIGHT = 640
ASCENDER = 760
DESCENDER = -240
CAP_HEIGHT = 700
OVERSHOOT = 8
THICK = 60
THIN = 12
EXPO = 2.2
SIDEBEARING = 14


# --- width -------------------------------------------------------------------


@dataclass
class Width:
    """Width along a stroke.

    `thick` / `thin` are the extremes, reached where the centerline is vertical
    or horizontal. `expo` shapes the transition. `head` / `tail` scale the width
    near the ends (for swash terminals); `taper` is the fraction of the path over
    which that scaling blends in. Do not taper closed strokes: the seam would
    show.
    """

    thick: float = THICK
    thin: float = THIN
    expo: float = EXPO
    head: float = 1.0
    tail: float = 1.0
    taper: float = 0.18

    def __call__(self, s: float, tangent: Point) -> float:
        w = self.thin + (self.thick - self.thin) * abs(tangent[1]) ** self.expo
        if self.head != 1.0 and s < self.taper:
            w *= self.head + (1.0 - self.head) * smoothstep(s / self.taper)
        if self.tail != 1.0 and s > 1.0 - self.taper:
            w *= self.tail + (1.0 - self.tail) * smoothstep((1.0 - s) / self.taper)
        return w


# One width family for the whole alphabet: stems are even, curves get the
# vertical-stress contrast, diagonals sit between the two with a soft taper.
STEM = Width(thick=THICK, thin=THICK, expo=0.0)
CURVE = Width()
DIAGONAL = Width(thick=64, thin=12, expo=1.4, head=0.75, tail=0.6)
HAIRLINE = Width(thick=THIN, thin=THIN, expo=0.0)


# --- glyphs ------------------------------------------------------------------


@dataclass
class Stroke:
    segments: list[Cubic]
    width: Width = field(default_factory=Width)
    cap_start: str = "round"
    cap_end: str = "round"
    closed: bool = False

    def contours(self, tol: float = 0.5) -> list[Contour]:
        return stroke_contours(
            self.segments, self.width, self.cap_start, self.cap_end, self.closed, tol
        )


@dataclass
class Glyph:
    name: str
    advance: int
    strokes: list[Stroke] = field(default_factory=list)
    holes: list[Contour] = field(default_factory=list)
    fills: list[Contour] = field(default_factory=list)

    def contours(self, tol: float = 0.5) -> list[Contour]:
        out: list[Contour] = []
        for st in self.strokes:
            out.extend(st.contours(tol))
        out.extend(h.oriented(False) for h in self.holes)
        out.extend(f.oriented(True) for f in self.fills)
        return [c.split_extrema() for c in out if c.segments]

    def shifted(self, dx: float, dy: float = 0.0) -> Glyph:
        def f(p: Point) -> Point:
            return (p[0] + dx, p[1] + dy)

        return Glyph(
            self.name,
            self.advance,
            [
                Stroke(
                    transformed(st.segments, f), st.width, st.cap_start, st.cap_end, st.closed
                )
                for st in self.strokes
            ],
            [Contour(transformed(h.segments, f)) for h in self.holes],
            [Contour(transformed(fill.segments, f)) for fill in self.fills],
        )


# --- primitives --------------------------------------------------------------


def stroke(points: list[Point], width: Width | None = None, **caps) -> Stroke:
    return Stroke(polyline(points), width or Width(), **caps)


def cubic_stroke(segments: list[Cubic], width: Width | None = None, **caps) -> Stroke:
    return Stroke(segments, width or Width(), **caps)


def stem(
    x: float,
    y0: float,
    y1: float,
    thick: float = THICK,
    head: float = 1.0,
    tail: float = 1.0,
    cap_start: str = "flat",
    cap_end: str = "flat",
) -> Stroke:
    return Stroke(
        [line((x, y0), (x, y1))],
        Width(thick=thick, thin=thick, expo=0.0, head=head, tail=tail),
        cap_start,
        cap_end,
    )


def foot(x: float, y: float = 0.0, half: float = 34.0, lift: float = 14.0, thick: float = 22.0) -> Stroke:
    """Flared foot where a stem meets the baseline; crosses the line slightly."""
    seg = Cubic((x - half, y + lift), (x - half * 0.55, y - 6), (x + half * 0.55, y - 6), (x + half, y + lift))
    return Stroke([seg], Width(thick=thick, thin=thick * 0.55, expo=1.0))


def top_serif(
    x: float, y: float, length: float = 34.0, thick: float = 16.0, side: int = 1
) -> Stroke:
    """Hairline flag on the left (side=1) or right (side=-1) of a stem top."""
    s = 1 if side >= 0 else -1
    seg = Cubic(
        (x, y - 8),
        (x - s * length * 0.4, y - 2),
        (x - s * length * 0.8, y),
        (x - s * length, y + 8),
    )
    return Stroke([seg], Width(thick=thick, thin=thick * 0.5, expo=1.0))


def bowl(
    cx: float,
    cy: float,
    rx: float,
    ry: float,
    a0: float = 0.0,
    a1: float = 2 * math.pi,
    width: Width | None = None,
    cap_start: str = "round",
    cap_end: str = "round",
) -> Stroke:
    closed = abs(a1 - a0) >= 2 * math.pi - 1e-9
    return Stroke(
        ellipse_arc(cx, cy, rx, ry, a0, a1),
        width or Width(),
        cap_start,
        cap_end,
        closed=closed,
    )


def oval(cx: float, cy: float, rx: float, ry: float) -> Contour:
    """A hole contour (clockwise once a Glyph orients it)."""
    return Contour(ellipse(cx, cy, rx, ry))


def arc(cx: float, cy: float, rx: float, ry: float, a0: float, a1: float) -> list[Cubic]:
    return ellipse_arc(cx, cy, rx, ry, a0, a1)
