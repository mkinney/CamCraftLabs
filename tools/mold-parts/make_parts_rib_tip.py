"""Writes the mold test parts of CamCraftLabs#643 (MOLD-RIB-TIP: drafted ribs) as STEP and as
reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain.py (the same STEP writer and reader
JSON). Each part is a plate 2 mm thick with one drafted rib, 1.2 mm thick at its base where the
part does not say otherwise. The parts
are test input for crates/mold/tests/rib_tip.rs and are not cases of data/mold/expected.json.
Usage: make_parts_rib_tip.py <out_dir>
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
WALL, BASE = 2.0, 1.2


def rect(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def box_sides(s, x0, x1, y0, y1, z0, z1):
    s.plane(PX, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]])
    s.plane(NX, [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]])
    s.plane(PY, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]])
    s.plane(NY, [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]])


def rib(h, deg, step=None, length=30.0, base=BASE):
    """The plate 60 x 40 x 2 with a rib along X, h high, drafted `deg` per side (its ends are
    square). step: (thickness, height, place) of a narrower square step on the rib's top, whose
    middle is `place` mm from the rib's middle."""
    s = Solid()
    d = math.radians(deg)
    x0, x1, z0, z1 = -length / 2, length / 2, WALL, WALL + h
    yb, yt = base / 2, base / 2 - h * math.tan(d)
    s.plane(DOWN, rect(-30.0, 30.0, -20.0, 20.0, 0.0))
    box_sides(s, -30.0, 30.0, -20.0, 20.0, 0.0, WALL)
    s.plane(UP, rect(-30.0, 30.0, -20.0, 20.0, WALL), [rect(x0, x1, -yb, yb, z0)])
    for k in (1.0, -1.0):
        s.plane([0.0, k * math.cos(d), math.sin(d)],
                [[x0, k * yb, z0], [x1, k * yb, z0], [x1, k * yt, z1], [x0, k * yt, z1]])
        x = k * x1
        s.plane([k, 0.0, 0.0], [[x, -yb, z0], [x, yb, z0], [x, yt, z1], [x, -yt, z1]])
    volume = 60 * 40 * WALL + length * h * (yb + yt)
    if step is None:
        s.plane(UP, rect(x0, x1, -yt, yt, z1))
    else:
        t, up, place = step
        sx0, sx1, sy0, sy1 = x0 + 1.0, x1 - 1.0, place - t / 2, place + t / 2
        s.plane(UP, rect(x0, x1, -yt, yt, z1), [rect(sx0, sx1, sy0, sy1, z1)])
        box_sides(s, sx0, sx1, sy0, sy1, z1, z1 + up)
        s.plane(UP, rect(sx0, sx1, sy0, sy1, z1 + up))
        volume += (sx1 - sx0) * t * up
    return s, volume


def rib_tip_note():
    """10 high, 1 deg per side: 0.85 mm at the tip, 8.3 x its base high."""
    return rib(10.0, 1.0)


def rib_tip_thin():
    """15 high, 1.5 deg per side: 0.41 mm at the tip."""
    return rib(15.0, 1.5)


def rib_tip_low():
    """3 high, 1 deg per side: 2.5 x its base."""
    return rib(3.0, 1.0)


def rib_tip_stepped():
    """2 high with a step 0.4 mm thick and 1.5 high on its top: 2.9 x its base, a thin top."""
    return rib(2.0, 1.0, step=(0.4, 1.5, 0.0))


def rib_tip_step_aside():
    """3 thick at its base and 4 high, with a step 0.4 thick and 1.5 high whose middle is 0.45 mm
    from the rib's middle: 1.8 x its base, a thin top."""
    return rib(4.0, 1.0, step=(0.4, 1.5, 0.45), base=3.0)


def rib_tip_step_far():
    """6 thick at its base and 7 high, with a step 0.4 thick and 4 high whose middle is 1 mm from
    the rib's middle: 1.8 x its base, a thin top."""
    return rib(7.0, 1.0, step=(0.4, 4.0, 1.0), base=6.0)


def rib_tip_two_way():
    """A standing plate (2 x 40 x 40) with an upright rib 3 mm out from it, z 5 to 35, drafted
    1.5 deg both ways from the parting plane at z 20: 0.41 mm at its two ends."""
    s = Solid()
    d = math.radians(1.5)
    x0, x1, z0, zm, z1 = WALL, WALL + 3.0, 5.0, 20.0, 35.0
    y, e = BASE / 2, BASE / 2 - 15.0 * math.tan(d)
    s.plane(NX, [[0.0, -20.0, 0.0], [0.0, 20.0, 0.0], [0.0, 20.0, 40.0], [0.0, -20.0, 40.0]])
    outline = [(-e, z0), (e, z0), (y, zm), (e, z1), (-e, z1), (-y, zm)]
    s.plane(PX, [[x0, -20.0, 0.0], [x0, 20.0, 0.0], [x0, 20.0, 40.0], [x0, -20.0, 40.0]],
            [[[x0, a, b] for a, b in outline]])
    s.plane(UP, rect(0.0, x0, -20.0, 20.0, 40.0))
    s.plane(DOWN, rect(0.0, x0, -20.0, 20.0, 0.0))
    for k, n in ((1.0, PY), (-1.0, NY)):
        s.plane(n, [[0.0, k * 20.0, 0.0], [x0, k * 20.0, 0.0], [x0, k * 20.0, 40.0],
                    [0.0, k * 20.0, 40.0]])
        for zend, up in ((z1, 1.0), (z0, -1.0)):
            s.plane([0.0, k * math.cos(d), up * math.sin(d)],
                    [[x0, k * y, zm], [x1, k * y, zm], [x1, k * e, zend], [x0, k * e, zend]])
    s.plane(PX, [[x1, a, b] for a, b in outline])
    s.plane(UP, rect(x0, x1, -e, e, z1))
    s.plane(DOWN, rect(x0, x1, -e, e, z0))
    return s, 2 * 40 * 40 + 3.0 * 30.0 * (y + e)


def rib_tip_between():
    """The plate with a wall 2 mm thick and 10 high at each end (x 15 to 17) and a rib 6 high,
    1 deg per side, from wall to wall: it splits the plate's top, and its base is the plate, not a
    wall. 0.99 mm at the tip, 5 x its base high."""
    s = Solid()
    h, d, xi, xo, zt = 6.0, math.radians(1.0), 15.0, 17.0, 12.0
    yb, yt, zr = BASE / 2, BASE / 2 - h * math.tan(d), WALL + h
    s.plane(DOWN, rect(-xo, xo, -20.0, 20.0, 0.0))
    prof = [(-xo, 0.0), (xo, 0.0), (xo, zt), (xi, zt), (xi, WALL), (-xi, WALL), (-xi, zt),
            (-xo, zt)]
    s.plane(PY, [[x, 20.0, z] for x, z in prof])
    s.plane(NY, [[x, -20.0, z] for x, z in prof])
    for k in (1.0, -1.0):
        x, y = k * xo, k * yb
        s.plane([k, 0.0, 0.0], [[x, -20.0, 0.0], [x, 20.0, 0.0], [x, 20.0, zt], [x, -20.0, zt]])
        s.plane([-k, 0.0, 0.0], [[k * xi, a, b] for a, b in (
            (-20.0, WALL), (-yb, WALL), (-yt, zr), (yt, zr), (yb, WALL), (20.0, WALL),
            (20.0, zt), (-20.0, zt))])
        s.plane(UP, rect(min(k * xi, x), max(k * xi, x), -20.0, 20.0, zt))
        s.plane(UP, rect(-xi, xi, min(y, k * 20.0), max(y, k * 20.0), WALL))
        s.plane([0.0, k * math.cos(d), math.sin(d)],
                [[-xi, y, WALL], [xi, y, WALL], [xi, k * yt, zr], [-xi, k * yt, zr]])
    s.plane(UP, rect(-xi, xi, -yt, yt, zr))
    return s, 34 * 40 * WALL + 2 * 2 * 40 * 10 + 30.0 * h * (yb + yt)


PARTS = (("rib_tip_note", rib_tip_note), ("rib_tip_thin", rib_tip_thin),
         ("rib_tip_low", rib_tip_low), ("rib_tip_stepped", rib_tip_stepped),
         ("rib_tip_step_aside", rib_tip_step_aside), ("rib_tip_step_far", rib_tip_step_far),
         ("rib_tip_two_way", rib_tip_two_way), ("rib_tip_between", rib_tip_between))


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
