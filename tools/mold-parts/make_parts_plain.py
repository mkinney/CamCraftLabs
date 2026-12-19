"""Writes the mold test parts (CamCraftLabs#232) as STEP and as reader JSON, with the Python
standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain.py (the same STEP writer and reader
JSON, used there for machinability parts). It stands in for SolidCraft headless when SolidCraft
cannot be run: each part is the same shape as the SolidCraft command script of the same name in
this folder (make.sh turns those into data/mold/solidcraft/). The CI lane reads these STEP files
through the real OpenCascade reader and checks the findings and the face, edge and volume counts
against the stored JSON.
Usage: make_parts_plain.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
from make_parts_plain import Solid  # noqa: E402  (our own module)
from make_parts_plain2 import convex  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]


def rect(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def wall_x(x, y0, y1, z0, z1):
    return [[x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]]


def wall_y(y, x0, x1, z0, z1):
    return [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]


def box_sides(s, x0, x1, y0, y1, z0, z1):
    s.plane(PX, wall_x(x1, y0, y1, z0, z1))
    s.plane(NX, wall_x(x0, y0, y1, z0, z1))
    s.plane(PY, wall_y(y1, x0, x1, z0, z1))
    s.plane(NY, wall_y(y0, x0, x1, z0, z1))


def clean():
    """A plate 60 x 40 x 3 mm whose four sides lean in 2 degrees towards the top."""
    a = math.radians(2.0)
    c, s = math.cos(a), math.sin(a)
    return convex([(DOWN, 0.0), (UP, 3.0), ([c, 0.0, s], 30 * c), ([-c, 0.0, s], 30 * c),
                   ([0.0, c, s], 20 * c), ([0.0, -c, s], 20 * c)])


def cup(sx, sy, h, w, floor, window=None):
    """An open box sx x sy x h mm, walls w and floor `floor` thick, square walls. window:
    (x0, x1, z0, z1) of a window through the +Y wall."""
    s = Solid()
    x0, x1, y0, y1 = -sx / 2, sx / 2, -sy / 2, sy / 2
    a0, a1, b0, b1 = x0 + w, x1 - w, y0 + w, y1 - w
    s.plane(DOWN, rect(x0, x1, y0, y1, 0.0))
    s.plane(PX, wall_x(x1, y0, y1, 0.0, h))
    s.plane(NX, wall_x(x0, y0, y1, 0.0, h))
    s.plane(NY, wall_y(y0, x0, x1, 0.0, h))
    s.plane(UP, rect(x0, x1, y0, y1, h), [rect(a0, a1, b0, b1, h)])
    s.plane(UP, rect(a0, a1, b0, b1, floor))
    s.plane(NX, wall_x(a1, b0, b1, floor, h))
    s.plane(PX, wall_x(a0, b0, b1, floor, h))
    s.plane(PY, wall_y(b0, a0, a1, floor, h))
    volume = sx * sy * h - (sx - 2 * w) * (sy - 2 * w) * (h - floor)
    if window is None:
        s.plane(PY, wall_y(y1, x0, x1, 0.0, h))
        s.plane(NY, wall_y(b1, a0, a1, floor, h))
        return s, volume
    wx0, wx1, wz0, wz1 = window
    s.plane(PY, wall_y(y1, x0, x1, 0.0, h), [wall_y(y1, wx0, wx1, wz0, wz1)])
    s.plane(NY, wall_y(b1, a0, a1, floor, h), [wall_y(b1, wx0, wx1, wz0, wz1)])
    s.plane(DOWN, rect(wx0, wx1, b1, y1, wz1))
    s.plane(UP, rect(wx0, wx1, b1, y1, wz0))
    s.plane(PX, wall_x(wx0, b1, y1, wz0, wz1))
    s.plane(NX, wall_x(wx1, b1, y1, wz0, wz1))
    return s, volume - (wx1 - wx0) * w * (wz1 - wz0)


def draft():
    """An open box 60 x 40 x 20 mm, walls and floor 2 mm, with no draft and sharp inside corners."""
    return cup(60.0, 40.0, 20.0, 2.0, 2.0)


def undercut():
    """The box of `draft` with a window 10 x 6 mm through its +Y wall."""
    return cup(60.0, 40.0, 20.0, 2.0, 2.0, window=(-5.0, 5.0, 8.0, 14.0))


def wall():
    """An open box 30 x 20 x 10 mm with walls and floor 0.5 mm thick."""
    return cup(30.0, 20.0, 10.0, 0.5, 0.5)


def strip():
    """A square tube 20 x 20 x 20 mm, wall 1.5 mm, with a bead 0.15 mm high all round from
    z 14 to 16: a 1.5 % undercut for the pull along +Z."""
    s = Solid()
    a, b, c, h, z0, z1 = 10.0, 8.5, 10.15, 20.0, 14.0, 16.0
    s.plane(DOWN, rect(-a, a, -a, a, 0.0), [rect(-b, b, -b, b, 0.0)])
    box_sides(s, -a, a, -a, a, 0.0, z0)
    s.plane(DOWN, rect(-c, c, -c, c, z0), [rect(-a, a, -a, a, z0)])
    box_sides(s, -c, c, -c, c, z0, z1)
    s.plane(UP, rect(-c, c, -c, c, z1), [rect(-a, a, -a, a, z1)])
    box_sides(s, -a, a, -a, a, z1, h)
    s.plane(UP, rect(-a, a, -a, a, h), [rect(-b, b, -b, b, h)])
    s.plane(NX, wall_x(b, -b, b, 0.0, h))
    s.plane(PX, wall_x(-b, -b, b, 0.0, h))
    s.plane(NY, wall_y(b, -b, b, 0.0, h))
    s.plane(PY, wall_y(-b, -b, b, 0.0, h))
    return s, (2 * a) ** 2 * h - (2 * b) ** 2 * h + ((2 * c) ** 2 - (2 * a) ** 2) * (z1 - z0)


def wall_uniform():
    """A plate 60 x 40 mm, 3 mm thick for x < 0 and 2 mm for x > 0: a step at x = 0."""
    s = Solid()
    x0, xs, x1, y0, y1, hi, lo = -20.0, 0.0, 40.0, -20.0, 20.0, 3.0, 2.0
    s.plane(DOWN, rect(x0, x1, y0, y1, 0.0))
    s.plane(UP, rect(x0, xs, y0, y1, hi))
    s.plane(PX, wall_x(xs, y0, y1, lo, hi))
    s.plane(UP, rect(xs, x1, y0, y1, lo))
    s.plane(NX, wall_x(x0, y0, y1, 0.0, hi))
    s.plane(PX, wall_x(x1, y0, y1, 0.0, lo))
    profile = [(x0, 0.0), (x1, 0.0), (x1, lo), (xs, lo), (xs, hi), (x0, hi)]
    for y, n in ((y0, NY), (y1, PY)):
        s.plane(n, [[x, y, z] for x, z in profile])
    return s, (xs - x0) * (y1 - y0) * hi + (x1 - xs) * (y1 - y0) * lo


def plate(s, hole):
    """The plate 60 x 40 x 2 mm under a feature: bottom, sides, and the top with `hole`."""
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0))
    box_sides(s, -30.0, 30.0, -20.0, 20.0, 0.0, 2.0)
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, 2.0), [hole])


def thick():
    """The plate with a solid block 10 x 10 x 8 mm on it: a thick section."""
    s = Solid()
    plate(s, rect(-5.0, 5.0, -5.0, 5.0, 2.0))
    box_sides(s, -5.0, 5.0, -5.0, 5.0, 2.0, 10.0)
    s.plane(UP, rect(-5.0, 5.0, -5.0, 5.0, 10.0))
    return s, 60 * 40 * 2 + 10 * 10 * 8


def rib():
    """The plate with a rib 30 mm long, 2 mm thick and 12 mm high along X."""
    s = Solid()
    plate(s, rect(-15.0, 15.0, -1.0, 1.0, 2.0))
    box_sides(s, -15.0, 15.0, -1.0, 1.0, 2.0, 14.0)
    s.plane(UP, rect(-15.0, 15.0, -1.0, 1.0, 14.0))
    return s, 60 * 40 * 2 + 30 * 2 * 12


def boss():
    """The plate with a round boss D12, 10 mm high, and a D3 hole through boss and plate."""
    s = Solid()
    ro, ri, zp, zt = 6.0, 1.5, 2.0, 12.0
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0), [("circle", 0.0, 0.0, 0.0, ri)])
    box_sides(s, -30.0, 30.0, -20.0, 20.0, 0.0, zp)
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, zp), [("circle", 0.0, 0.0, zp, ro)])
    s.cylinder(0.0, 0.0, zp, zt, ro, concave=False)
    s.plane(UP, ("circle", 0.0, 0.0, zt, ro), [("circle", 0.0, 0.0, zt, ri)])
    s.cylinder(0.0, 0.0, 0.0, zt, ri, concave=True)
    return s, 60 * 40 * zp - math.pi * ri ** 2 * zp + math.pi * (ro ** 2 - ri ** 2) * (zt - zp)


def hole():
    """The plate with a D8 hole through it, 15 mm off its centre: the flow splits round the hole
    and meets again behind it (the weld-line hints of CamCraftLabs#571)."""
    s = Solid()
    cx, r, zp = 15.0, 4.0, 2.0
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0), [("circle", cx, 0.0, 0.0, r)])
    box_sides(s, -30.0, 30.0, -20.0, 20.0, 0.0, zp)
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, zp), [("circle", cx, 0.0, zp, r)])
    s.cylinder(cx, 0.0, 0.0, zp, r, concave=True)
    return s, 60 * 40 * zp - math.pi * r ** 2 * zp


def hole_edge():
    """The plate with a D8 hole through it whose side is 4 mm from the plate's -X edge: a web of
    0.5 x the diameter (MOLD-HOLE-EDGE, CamCraftLabs#613)."""
    s = Solid()
    cx, r, zp = -22.0, 4.0, 2.0
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0), [("circle", cx, 0.0, 0.0, r)])
    box_sides(s, -30.0, 30.0, -20.0, 20.0, 0.0, zp)
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, zp), [("circle", cx, 0.0, zp, r)])
    s.cylinder(cx, 0.0, 0.0, zp, r, concave=True)
    return s, 60 * 40 * zp - math.pi * r ** 2 * zp


PARTS = (("clean", clean), ("draft", draft), ("undercut", undercut), ("strip", strip),
         ("wall", wall), ("wall_uniform", wall_uniform), ("thick", thick), ("rib", rib), ("boss", boss),
         ("hole", hole), ("hole_edge", hole_edge))


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in PARTS:
        solid, volume = build()
        solid.check()
        got = solid.mesh_volume()
        if abs(got - volume) > 2e-3 * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name).replace("machinability test part", "mold test part"))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
