"""Writes the machinability test part odd_draft_rib (CamCraftLabs#426) as STEP and as reader
JSON, with the Python standard library only.

Our own script, built on make_parts_plain.py (same STEP writer and reader JSON). The part is the
drafted_rib of CamCraftLabs#308 (tools/solidcraft-parts/drafted_rib.json): a 100 x 100 x 10 floor
with two ribs crossing at its centre, 20 mm tall, each side and each end drafted inwards and the
ribs 3.0 mm thick at mid-height, but with a 2.3 degree draft, an angle no stock tapered end mill
has. Every face is a plane; the corner points come from the draft by hand.
Usage: make_parts_plain5.py <out_dir> [<degrees> <name>]
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import Solid  # noqa: E402  (our own module, same folder)

HALF = 50.0  # half the floor and the rib length
FLOOR = 10.0
RIB = 20.0  # rib height above the floor
MID = 1.5  # half the rib thickness at mid-height


def drafted_rib(deg):
    """The crossing ribs on the floor, drafted `deg` degrees per side; returns the Solid and its volume."""
    t = math.tan(math.radians(deg))
    a = MID + RIB / 2 * t  # half-width at the foot
    c = a - RIB * t  # half-width at the top
    e = HALF - RIB * t  # half-length at the top
    z0, z1 = FLOOR, FLOOR + RIB
    cs, sn = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    s = Solid()
    s.plane([0, 0, -1], [[-HALF, -HALF, 0], [HALF, -HALF, 0], [HALF, HALF, 0], [-HALF, HALF, 0]])
    # The floor's sides: (axis, sign); a point of a side is (u along the side, v up) mapped to 3D.
    for k, sg in ((0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)):
        def p(u, z, k=k, sg=sg):
            return [sg * HALF, u, z] if k == 0 else [u, sg * HALF, z]
        n = [0.0, 0.0, 0.0]
        n[k] = sg
        s.plane(n, [p(-HALF, 0), p(HALF, 0), p(HALF, z0), p(a, z0), p(-a, z0), p(-HALF, z0)])
        # The rib end on this side, drafted inwards.
        ne = [0.0, 0.0, sn]
        ne[k] = sg * cs

        def q(u, z, k=k, sg=sg):
            return [sg * (HALF - (z - z0) * t), u, z] if k == 0 else [u, sg * (HALF - (z - z0) * t), z]
        s.plane(ne, [q(-a, z0), q(a, z0), q(c, z1), q(-c, z1)])
    # The floor top: four squares between the ribs.
    for sx in (1.0, -1.0):
        for sy in (1.0, -1.0):
            s.plane([0, 0, 1], [[sx * a, sy * a, z0], [sx * HALF, sy * a, z0], [sx * HALF, sy * HALF, z0], [sx * a, sy * HALF, z0]])
    # The rib sides, each in two halves either side of the crossing.
    for sx in (1.0, -1.0):
        for sy in (1.0, -1.0):
            # side of the rib along Y, facing sx, in the half sy
            s.plane([sx * cs, 0.0, sn], [[sx * a, sy * a, z0], [sx * a, sy * HALF, z0], [sx * c, sy * e, z1], [sx * c, sy * c, z1]])
            # side of the rib along X, facing sy, in the half sx
            s.plane([0.0, sy * cs, sn], [[sx * a, sy * a, z0], [sx * HALF, sy * a, z0], [sx * e, sy * c, z1], [sx * c, sy * c, z1]])
    cross = [(e, -c), (e, c), (c, c), (c, e), (-c, e), (-c, c), (-e, c), (-e, -c), (-c, -c), (-c, -e), (c, -e), (c, -c)]
    s.plane([0, 0, 1], [[x, y, z1] for x, y in cross])

    def rib(h):
        return 2 * (a - h * t) * 2 * (HALF - h * t)

    def both(h):
        return (2 * (a - h * t)) ** 2

    steps = 2000
    dh = RIB / steps
    ribs = sum((2 * rib((i + 0.5) * dh) - both((i + 0.5) * dh)) * dh for i in range(steps))
    return s, (2 * HALF) ** 2 * FLOOR + ribs


def main():
    out = sys.argv[1]
    deg, name = (float(sys.argv[2]), sys.argv[3]) if len(sys.argv) > 3 else (2.3, "odd_draft_rib")
    os.makedirs(out, exist_ok=True)
    solid, volume = drafted_rib(deg)
    solid.check()
    got = solid.mesh_volume()
    if abs(got - volume) > 2e-3 * volume:
        print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
        return 1
    with open(os.path.join(out, name + ".step"), "w") as f:
        f.write(solid.step(name))
    with open(os.path.join(out, name + ".brep.json"), "w") as f:
        json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
