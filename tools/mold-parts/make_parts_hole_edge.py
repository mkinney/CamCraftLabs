"""Writes the mold test parts of CamCraftLabs#613 (the web beside a hole, MOLD-HOLE-EDGE) as STEP
and as reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain.py (the same STEP writer and reader
JSON). Each part is a 2 mm plate with through holes, 60 x 40 mm unless its text says otherwise. The parts are test input for
crates/mold/tests/hole_edge.rs and are not cases of data/mold/expected.json.
Usage: make_parts_hole_edge.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
from make_parts_plain import Solid  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]
ZP = 2.0


def rect(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def plate_with_holes(holes):
    """The plate 60 x 40 x 2 mm with round through holes, each (centre x, radius) on y = 0."""
    s = Solid()
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0), [("circle", x, 0.0, 0.0, r) for x, r in holes])
    s.plane(PX, [[30.0, -20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, ZP], [30.0, -20.0, ZP]])
    s.plane(NX, [[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0], [-30.0, 20.0, ZP], [-30.0, -20.0, ZP]])
    s.plane(PY, [[-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, ZP], [-30.0, 20.0, ZP]])
    s.plane(NY, [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, ZP], [-30.0, -20.0, ZP]])
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, ZP), [("circle", x, 0.0, ZP, r) for x, r in holes])
    for x, r in holes:
        s.cylinder(x, 0.0, 0.0, ZP, r, concave=True)
    return s, 60 * 40 * ZP - sum(math.pi * r * r * ZP for _, r in holes)


def hole_edge_far():
    """One D8 hole whose side is 8 mm from the -X edge: a web of 1 x the diameter."""
    return plate_with_holes([(-18.0, 4.0)])


def holes_close():
    """Two D8 holes 12 mm apart, centre to centre: a web of 4 mm (0.5 x D)."""
    return plate_with_holes([(-6.0, 4.0), (6.0, 4.0)])


def holes_apart():
    """Two D8 holes 16 mm apart, centre to centre: a web of 8 mm (1 x D)."""
    return plate_with_holes([(-8.0, 4.0), (8.0, 4.0)])


def holes_mixed():
    """A D8 and a D4 hole 12 mm apart, centre to centre: a web of 6 mm, over the D4 but under
    the D8."""
    return plate_with_holes([(-6.0, 4.0), (6.0, 2.0)])


def holes_notched():
    """Two D8 holes 12 mm apart (as holes_close), and a through notch x = -1..1, y = -10..20 cut
    from the +Y edge between them: the holes stay closed, but air, not material, lies between
    their facing walls."""
    outline = [[-30.0, -20.0], [30.0, -20.0], [30.0, 20.0], [1.0, 20.0], [1.0, -10.0],
               [-1.0, -10.0], [-1.0, 20.0], [-30.0, 20.0]]
    return outline_plate(outline, [(-6.0, 4.0), (6.0, 4.0)], 60 * 40 - 2 * 30)


def holes_slit():
    """Two D8 holes 12 mm apart, and a through slit x = -0.2..0.2 from the +Y edge that stops at
    y = 0.5, just above the line of the centres: each hole has a web of hypot(5.8, 0.5) - 4 =
    1.82 mm to the end of the slit, off the line along the slit face's normal."""
    outline = [[-30.0, -20.0], [30.0, -20.0], [30.0, 20.0], [0.2, 20.0], [0.2, 0.5],
               [-0.2, 0.5], [-0.2, 20.0], [-30.0, 20.0]]
    return outline_plate(outline, [(-6.0, 4.0), (6.0, 4.0)], 60 * 40 - 0.4 * 19.5)


def hole_edge_step():
    """One D8 hole at (-25, 0) beside an inside corner of the outline: the -X side is at x = -30
    above y = 2 and at x = -45 below it, so the web is hypot(5, 2) - 4 = 1.39 mm, to the corner."""
    outline = [[-45.0, -20.0], [30.0, -20.0], [30.0, 20.0], [-30.0, 20.0], [-30.0, 2.0],
               [-45.0, 2.0]]
    return outline_plate(outline, [(-25.0, 4.0)], 75 * 22 + 60 * 18)


def outline_plate(outline, holes, area):
    """A 2 mm plate with this outline (counterclockwise, of this area) and round through holes,
    each (centre x, radius) on y = 0."""
    s = Solid()
    s.plane(DOWN, [[x, y, 0.0] for x, y in outline], [("circle", x, 0.0, 0.0, r) for x, r in holes])
    s.plane(UP, [[x, y, ZP] for x, y in outline], [("circle", x, 0.0, ZP, r) for x, r in holes])
    # One side face for each outline edge, the outward normal to the right of the edge.
    for (x0, y0), (x1, y1) in zip(outline, outline[1:] + outline[:1]):
        n = [y1 - y0, x0 - x1, 0.0]
        n = [c / math.hypot(n[0], n[1]) for c in n]
        s.plane(n, [[x0, y0, 0.0], [x1, y1, 0.0], [x1, y1, ZP], [x0, y0, ZP]])
    for x, r in holes:
        s.cylinder(x, 0.0, 0.0, ZP, r, concave=True)
    return s, area * ZP - sum(math.pi * r * r * ZP for _, r in holes)


def hole_edge_draft():
    """The plate with 2 degrees of draft on its four sides (they lean in towards the top) and one
    D8 hole whose side is 4 mm from the -X edge at the bottom and 3.93 mm at the top."""
    lean = math.radians(2.0)
    c, n, d = math.cos(lean), math.sin(lean), ZP * math.tan(lean)
    cx, r = -22.0, 4.0
    low = rect(-30.0, 30.0, -20.0, 20.0, 0.0)
    top = rect(-30.0 + d, 30.0 - d, -20.0 + d, 20.0 - d, ZP)
    s = Solid()
    s.plane(DOWN, low, [("circle", cx, 0.0, 0.0, r)])
    # The sides in the order of rect's corners: -Y, +X, +Y, -X.
    for i, out in enumerate((NY, PX, PY, NX)):
        j = (i + 1) % 4
        s.plane([c * out[0], c * out[1], n], [low[i], low[j], top[j], top[i]])
    s.plane(UP, top, [("circle", cx, 0.0, ZP, r)])
    s.cylinder(cx, 0.0, 0.0, ZP, r, concave=True)
    # A frustum: the integral of (60 - 2 z tan) (40 - 2 z tan) over the height.
    volume = 60 * 40 * ZP - (60 + 40) * d * ZP + 4 * d * d * ZP / 3
    return s, volume - math.pi * r * r * ZP


PARTS = (("hole_edge_far", hole_edge_far), ("hole_edge_draft", hole_edge_draft),
         ("holes_close", holes_close), ("holes_apart", holes_apart),
         ("holes_mixed", holes_mixed), ("holes_notched", holes_notched),
         ("holes_slit", holes_slit), ("hole_edge_step", hole_edge_step))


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
