"""Writes the hold-ways test parts of CamCraftLabs#1084 (a plain block, a low plate, a round bar
and a plate with through holes) as STEP and as reader JSON, with the Python standard library only.

Our own script, built on make_parts_plain.py and make_parts_plain2.py (the same STEP writer and
reader JSON). The round bar is a full convex cylinder, so its mesh uses more segments of the
circle than the default 48 and its mesh volume stays within 0.2 % of the exact one. The four
parts are not in expected.json: they test the ways to hold, not the findings.
Usage: make_parts_hold_ways.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_parts_plain as mp  # noqa: E402  (our own module, same folder)
from make_parts_plain import Solid  # noqa: E402
from make_parts_plain2 import box, convex  # noqa: E402

TOL = 2e-3  # the mesh volume self-check share, as in make_parts_plain2.py


def plain_block():
    """A block 60 x 40 x 20 mm: the part a vise is made for."""
    return convex(box(-30.0, 30.0, -20.0, 20.0, 0.0, 20.0))


def low_plate():
    """A plate 80 x 50 x 12 mm: low enough that step jaws are worth naming."""
    return convex(box(-40.0, 40.0, -25.0, 25.0, 0.0, 12.0))


def round_bar():
    """A round bar R15 x 60 mm standing on Z: no plane but its two end discs."""
    s = Solid()
    s.cylinder(0.0, 0.0, 0.0, 60.0, 15.0, concave=False)
    s.plane([0.0, 0.0, -1.0], ("circle", 0.0, 0.0, 0.0, 15.0))
    s.plane([0.0, 0.0, 1.0], ("circle", 0.0, 0.0, 60.0, 15.0))
    return s, math.pi * 15.0 ** 2 * 60.0


def through_holes():
    """A plate 60 x 40 x 10 mm with four D6 through holes at (+-15, +-8): faces 6 to 9 are the
    hole walls."""
    s = Solid()
    x0, x1, y0, y1, z0, z1 = -30.0, 30.0, -20.0, 20.0, 0.0, 10.0
    spots = ((15.0, 8.0), (-15.0, 8.0), (-15.0, -8.0), (15.0, -8.0))
    bottom = [("circle", x, y, z0, 3.0) for (x, y) in spots]
    top = [("circle", x, y, z1, 3.0) for (x, y) in spots]

    def rect(z):
        return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]

    s.plane([0.0, 0.0, -1.0], rect(z0), bottom)
    s.plane([-1.0, 0.0, 0.0], [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]])
    s.plane([1.0, 0.0, 0.0], [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]])
    s.plane([0.0, -1.0, 0.0], [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]])
    s.plane([0.0, 1.0, 0.0], [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]])
    s.plane([0.0, 0.0, 1.0], rect(z1), top)
    for cx, cy in spots:
        s.cylinder(cx, cy, z0, z1, 3.0, concave=True)
    volume = 60.0 * 40.0 * 10.0 - 4.0 * math.pi * 3.0 ** 2 * 10.0
    return s, volume


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    parts = [("plain_block", plain_block), ("low_plate", low_plate),
             ("round_bar", round_bar), ("through_holes", through_holes)]
    for name, build in parts:
        if name == "round_bar":
            mp.N = 240  # a full cylinder of R15 needs more segments to stay within TOL
        solid, volume = build()
        if name == "round_bar":
            mp.N = 48
        solid.check()
        got = solid.mesh_volume()
        if abs(got - volume) > TOL * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(volume), f, separators=(",", ":"))
        print(f"{name}: {len(solid.faces)} faces, volume {volume:.1f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
