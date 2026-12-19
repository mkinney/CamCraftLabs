"""Writes the mold test parts of CamCraftLabs#610 (MOLD-CORE-PIN: deep round holes along the
pull) as STEP and as reader JSON, with the Python standard library only (no CAD kernel, no
network).

Our own script, built on make_parts_ribs_bosses.py and tools/step-reader/make_parts_plain4.py
(the same STEP writer and reader JSON). Each part is a square block with one round hole along
+Z from the top, blind (a flat floor) or through. The parts are test input for
crates/mold/tests/core_pins.rs and are not cases of data/mold/expected.json.
Usage: make_parts_core_pins.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
from make_parts_plain import area2, axis_uv  # noqa: E402  (our own module)
import make_parts_plain4 as p4  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]


def flat(s, n, pts):
    """A planar face from a loop of corners, turned to run counter-clockwise seen from outside."""
    if area2([axis_uv(n)(c) for c in pts]) < 0:
        pts = pts[::-1]
    s.plane(n, pts)


def block_hole(a, h, d, depth, half_x=None):
    """A block 2*half_x x 2a x h (half_x defaults to a) with a hole of diameter d along +Z at the middle, from the top down
    `depth` mm: blind when depth < h, through when depth == h. The faces round the hole are
    split at x = 0 so that each face has one loop."""
    ax = a if half_x is None else half_x
    s = p4.Part()
    r, c = d / 2.0, (0.0, 0.0)
    zb = h - depth
    through = zb <= 1e-9

    def arc(t0, t1, z, fw):
        return ("arc", (c, r, t0, t1, z), fw)

    # the top, round the hole's mouth (the arcs run backward: the hole is concave)
    s.plane(UP, [[0.0, -a, h], [0.0, -r, h], arc(90.0, 270.0, h, False), [0.0, r, h],
                 [0.0, a, h], [-ax, a, h], [-ax, -a, h]])
    s.plane(UP, [[0.0, a, h], [0.0, r, h], arc(-90.0, 90.0, h, False), [0.0, -r, h],
                 [0.0, -a, h], [ax, -a, h], [ax, a, h]])
    if through:
        s.plane(DOWN, [[0.0, a, 0.0], [0.0, r, 0.0], arc(90.0, 270.0, 0.0, True),
                       [0.0, -r, 0.0], [0.0, -a, 0.0], [-ax, -a, 0.0], [-ax, a, 0.0]])
        s.plane(DOWN, [[0.0, -a, 0.0], [0.0, -r, 0.0], arc(-90.0, 90.0, 0.0, True),
                       [0.0, r, 0.0], [0.0, a, 0.0], [ax, a, 0.0], [ax, -a, 0.0]])
    else:
        flat(s, DOWN, [[-ax, -a, 0.0], [ax, -a, 0.0], [ax, a, 0.0], [-ax, a, 0.0]])
        s.plane(UP, [arc(-90.0, 90.0, zb, True), arc(90.0, 270.0, zb, True)])
    # the sides at y = +-a meet the split at x = 0 of the top (and of the bottom, when through)
    low = [-ax, 0.0, ax] if through else [-ax, ax]
    for y, n in ((a, PY), (-a, NY)):
        flat(s, n, [[x, y, 0.0] for x in low] + [[ax, y, h], [0.0, y, h], [-ax, y, h]])
    for x, n in ((ax, PX), (-ax, NX)):
        flat(s, n, [[x, -a, 0.0], [x, a, 0.0], [x, a, h], [x, -a, h]])
    p4.Z0, p4.Z1 = zb, h
    s.cylinder(c, r, 90.0, 270.0, True)
    s.cylinder(c, r, -90.0, 90.0, True)
    volume = 4 * ax * a * h - math.pi * r * r * depth
    return s, volume


def pin_blind_deep():
    """A boss-sized block with a blind hole D4 x 12: 3 x, over the 2 x of a hole under 12.7 mm."""
    return block_hole(8.0, 14.0, 4.0, 12.0)


def pin_blind_short():
    """The same hole D4 x 8: 2 x, at the limit."""
    return block_hole(8.0, 14.0, 4.0, 8.0)


def pin_blind_large():
    """A blind hole D16 x 40: 2.5 x, under the 3 x of a hole of 12.7 mm or more."""
    return block_hole(20.0, 44.0, 16.0, 40.0)


def pin_through_thin():
    """A through hole D3 x 24: 8 x, over the 6 x of a core held at both ends."""
    return block_hole(8.0, 24.0, 3.0, 24.0)


def pin_through_ok():
    """A through hole D8 x 24: 3 x."""
    return block_hole(10.0, 24.0, 8.0, 24.0)


def block_counterbore(a, h, big, small, zc, zb):
    """A block 2a x 2a x h with a blind hole from the top: a counterbore of diameter `big` down
    to z = zc, then a bore of diameter `small` down to a flat floor at z = zb. The step at zc is
    an annulus, not a disc, so no face of it is a hole's floor of the hole's own size."""
    s = p4.Part()
    r_big, r_small, c = big / 2.0, small / 2.0, (0.0, 0.0)

    def arc(r, t0, t1, z, fw):
        return ("arc", (c, r, t0, t1, z), fw)

    s.plane(UP, [[0.0, -a, h], [0.0, -r_big, h], arc(r_big, 90.0, 270.0, h, False),
                 [0.0, r_big, h], [0.0, a, h], [-a, a, h], [-a, -a, h]])
    s.plane(UP, [[0.0, a, h], [0.0, r_big, h], arc(r_big, -90.0, 90.0, h, False),
                 [0.0, -r_big, h], [0.0, -a, h], [a, -a, h], [a, a, h]])
    # the step: two half annuli, facing up
    s.plane(UP, [arc(r_big, 90.0, 270.0, zc, True), arc(r_small, 90.0, 270.0, zc, False)])
    s.plane(UP, [arc(r_big, -90.0, 90.0, zc, True), arc(r_small, -90.0, 90.0, zc, False)])
    flat(s, DOWN, [[-a, -a, 0.0], [a, -a, 0.0], [a, a, 0.0], [-a, a, 0.0]])
    s.plane(UP, [arc(r_small, -90.0, 90.0, zb, True), arc(r_small, 90.0, 270.0, zb, True)])
    for y, n in ((a, PY), (-a, NY)):
        flat(s, n, [[-a, y, 0.0], [a, y, 0.0], [a, y, h], [0.0, y, h], [-a, y, h]])
    for x, n in ((a, PX), (-a, NX)):
        flat(s, n, [[x, -a, 0.0], [x, a, 0.0], [x, a, h], [x, -a, h]])
    p4.Z0, p4.Z1 = zc, h
    s.cylinder(c, r_big, 90.0, 270.0, True)
    s.cylinder(c, r_big, -90.0, 90.0, True)
    p4.Z0, p4.Z1 = zb, zc
    s.cylinder(c, r_small, 90.0, 270.0, True)
    s.cylinder(c, r_small, -90.0, 90.0, True)
    volume = (4 * a * a * h - math.pi * r_big ** 2 * (h - zc)
              - math.pi * r_small ** 2 * (zc - zb))
    return s, volume


def pin_blind_counterbore():
    """A blind counterbored hole: D14 x 50 down to a step, then D6 x 10 to the floor. The step
    is an annulus: the D14 bore (3.6 x) is blind and over 3 x; the D6 bore (1.7 x) passes."""
    return block_counterbore(12.0, 62.0, 14.0, 6.0, 12.0, 2.0)


PARTS = (("pin_blind_deep", pin_blind_deep), ("pin_blind_short", pin_blind_short),
         ("pin_blind_counterbore", pin_blind_counterbore),
         ("pin_blind_large", pin_blind_large), ("pin_through_thin", pin_through_thin),
         ("pin_through_ok", pin_through_ok))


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
