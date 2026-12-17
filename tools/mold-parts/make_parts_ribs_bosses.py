"""Writes the mold test parts of CamCraftLabs#568 (rib spacing, bosses joined to a wall) as
STEP and as reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain.py and make_parts_plain4.py (the same
STEP writer and reader JSON). The parts are test input for crates/mold/tests/ribs_bosses.rs and
are not cases of data/mold/expected.json.
Usage: make_parts_ribs_bosses.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
from make_parts_plain import Solid, area2, axis_uv  # noqa: E402  (our own module)
import make_parts_plain4 as p4  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]


def rect(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def box_sides(s, x0, x1, y0, y1, z0, z1):
    """The four sides of a box, as tools/mold-parts/make_parts_plain.py makes them."""
    s.plane(PX, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]])
    s.plane(NX, [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]])
    s.plane(PY, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]])
    s.plane(NY, [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]])


def two_ribs(centre_gap, t=1.0, h=6.0, length=30.0):
    """The plate 60 x 40 x 2 mm with two parallel ribs along X, t thick, h high, `length` long,
    their centres `centre_gap` mm apart. The plate's top is two faces, split at y = 0 between
    the ribs (one hole each), as a CAD kernel may leave it."""
    s = Solid()
    ys = (-centre_gap / 2, centre_gap / 2)
    x0, x1 = -length / 2, length / 2
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0))
    s.plane(PX, [[30.0, -20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, 2.0], [30.0, 0.0, 2.0],
                 [30.0, -20.0, 2.0]])
    s.plane(NX, [[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0], [-30.0, 20.0, 2.0], [-30.0, 0.0, 2.0],
                 [-30.0, -20.0, 2.0]])
    s.plane(PY, [[-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, 2.0], [-30.0, 20.0, 2.0]])
    s.plane(NY, [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, 2.0], [-30.0, -20.0, 2.0]])
    for y, (ya, yb) in zip(ys, ((-20.0, 0.0), (0.0, 20.0))):
        s.plane(UP, rect(-30.0, 30.0, ya, yb, 2.0), [rect(x0, x1, y - t / 2, y + t / 2, 2.0)])
    for y in ys:
        box_sides(s, x0, x1, y - t / 2, y + t / 2, 2.0, 2.0 + h)
        s.plane(UP, rect(x0, x1, y - t / 2, y + t / 2, 2.0 + h))
    return s, 60 * 40 * 2 + 2 * length * t * h


def ribs_close():
    """Two ribs 1 mm thick with centres 3 mm apart: under 2 x the 2 mm wall."""
    return two_ribs(3.0)


def ribs_medium():
    """Two ribs with centres 5 mm apart: between 2 and 3 x the wall."""
    return two_ribs(5.0)


def ribs_wide():
    """Two ribs with centres 10 mm apart: 5 x the wall."""
    return two_ribs(10.0)


def flat(s, n, pts):
    """A planar face from a loop of corners and arcs, turned to run counter-clockwise."""
    corners = [p for p in pts if p[0] != "arc"]
    if len(corners) == len(pts) and area2([axis_uv(n)(c) for c in corners]) < 0:
        pts = pts[::-1]
    s.plane(n, pts)


def boss_wall(ro, hole, cy):
    """The plate 60 x 40 x 2 mm with a wall 2 mm thick and 10 mm high along its +Y edge (y 18 to
    20), and a round boss of radius ro, 10 mm high, centred at (0, cy) so that it runs into the
    wall. hole: None for a solid boss, or the radius of a blind core hole from the top down to
    z 2, the top of the plate, so the plate is the floor of the hole (split at x = 0 so that each face has one loop)."""
    s = p4.Part()
    c, zp, zt, yw = (0.0, cy), 2.0, 12.0, 18.0
    ta = math.degrees(math.asin((yw - cy) / ro))  # the boss meets y = 18 at ta and 180 - ta
    a_left, a_right = 180.0 - ta, 360.0 + ta
    xa, xb = c[0] + ro * math.cos(math.radians(a_left)), c[0] + ro * math.cos(math.radians(a_right))
    # the boss's outside: two faces split at 270 deg (make_parts_plain4 turns a cylinder face by
    # its first triangle, which is right only for an arc under 180 deg)
    spans = [(a_left, 270.0), (270.0, a_right)]

    def arc(r, t0, t1, z, fw, at=c):
        return ("arc", (at, r, t0, t1, z), fw)

    s.plane(DOWN, [[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, -20.0, 0.0]])
    prof = [(-20.0, 0.0), (20.0, 0.0), (20.0, zt), (yw, zt), (yw, zp), (-20.0, zp)]
    s.plane(PX, [[30.0, y, z] for y, z in prof])
    s.plane(NX, [[-30.0, y, z] for y, z in reversed(prof)])
    flat(s, NY, [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, zp], [-30.0, -20.0, zp]])
    top_split = [] if hole is None else [[0.0, 20.0, zt]]
    flat(s, PY, [[-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, zt]] + top_split
         + [[-30.0, 20.0, zt]])
    # the plate's top, round the foot of the boss
    s.plane(UP, [[-30.0, -20.0, zp], [30.0, -20.0, zp], [30.0, yw, zp], [xb, yw, zp]]
            + [arc(ro, t0, t1, zp, False) for t0, t1 in reversed(spans)]
            + [[xa, yw, zp], [-30.0, yw, zp]])
    # the wall's inside face, either side of the boss
    flat(s, NY, [[-30.0, yw, zp], [xa, yw, zp], [xa, yw, zt], [-30.0, yw, zt]])
    flat(s, NY, [[xb, yw, zp], [30.0, yw, zp], [30.0, yw, zt], [xb, yw, zt]])
    ch = c
    if hole is None:
        s.plane(UP, [[-30.0, yw, zt], [xa, yw, zt], arc(ro, a_left, 270.0, zt, True),
                     arc(ro, 270.0, a_right, zt, True),
                     [xb, yw, zt], [30.0, yw, zt], [30.0, 20.0, zt], [-30.0, 20.0, zt]])
    else:
        lo, hi = cy - hole, cy + hole
        s.plane(UP, [[0.0, cy - ro, zt], [0.0, lo, zt], arc(hole, 90.0, 270.0, zt, False, ch),
                     [0.0, hi, zt], [0.0, 20.0, zt], [-30.0, 20.0, zt], [-30.0, yw, zt],
                     [xa, yw, zt], arc(ro, a_left, 270.0, zt, True)])
        s.plane(UP, [[0.0, 20.0, zt], [0.0, hi, zt], arc(hole, -90.0, 90.0, zt, False, ch),
                     [0.0, lo, zt], [0.0, cy - ro, zt], arc(ro, 270.0, a_right, zt, True),
                     [xb, yw, zt], [30.0, yw, zt], [30.0, 20.0, zt]])
        zh = zp
        s.plane(UP, [arc(hole, -90.0, 90.0, zh, True, ch), arc(hole, 90.0, 270.0, zh, True, ch)])
        p4.Z0, p4.Z1 = zh, zt
        s.cylinder(ch, hole, 90.0, 270.0, True)
        s.cylinder(ch, hole, -90.0, 90.0, True)
    p4.Z0, p4.Z1 = zp, zt
    for t0, t1 in spans:
        s.cylinder(c, ro, t0, t1, False)
    d = yw - cy
    segment = ro * ro * math.acos(d / ro) - d * math.sqrt(ro * ro - d * d)
    volume = 60 * 40 * zp + 60 * 2 * (zt - zp) + (math.pi * ro * ro - segment) * (zt - zp)
    if hole is not None:
        volume -= math.pi * hole * hole * (zt - zp)
    return s, volume


def boss_wall_solid():
    """A solid boss D8 whose centre is 3 mm from the wall: it merges into the wall as a lump."""
    return boss_wall(4.0, None, 15.0)


def boss_wall_cored():
    """A boss D6.4 with a D4 core hole, centre 2.5 mm from the wall: a thin joint."""
    return boss_wall(3.2, 2.0, 15.5)


PARTS = (("ribs_close", ribs_close), ("ribs_medium", ribs_medium), ("ribs_wide", ribs_wide),
         ("boss_wall_solid", boss_wall_solid), ("boss_wall_cored", boss_wall_cored))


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
