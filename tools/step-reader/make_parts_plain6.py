"""Writes the test parts of the chamfer and widen-slot fixes (CamCraftLabs#573) as STEP and as
reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on make_parts_plain3.py (its Part class). It stands in for SolidCraft
headless, which this job could not run. Each part is a profile in X and Z extruded along Y:
- edge_round_chamfered: edge_round with its R7 round made a 45 degree chamfer, 7 mm each way
  (what "Chamfer instead of the round" does to edge_round's MACH-EDGE-ROUND finding);
- deep_groove: a 60 x 40 x 30 block with a groove 3 mm wide and 18 mm deep along Y, open at
  both ends (one MACH-DEEP-NARROW finding: 18 deep, 3 wide);
- deep_groove_widened: deep_groove after "Widen to a common cutter": the groove 4.7625 mm
  (3/16 in) wide;
- deep_groove_edge: deep_groove with the groove 1.5 mm from the +X side, so there is no room
  to widen it.
The STEP file and the reader JSON come from one face list, so they agree.
Usage: make_parts_plain6.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain3 import Part, Y0, Y1  # noqa: E402  (our own module)


def prism(profile):
    """A polygon profile [(x, z), ...], counter-clockwise seen from -Y, extruded from Y0 to Y1."""
    s = Part()
    s.plane([0.0, -1.0, 0.0], [[x, Y0, z] for x, z in profile])
    s.plane([0.0, 1.0, 0.0], [[x, Y1, z] for x, z in reversed(profile)])
    for i, (x0, z0) in enumerate(profile):
        x1, z1 = profile[(i + 1) % len(profile)]
        dx, dz = x1 - x0, z1 - z0
        n = math.hypot(dx, dz)
        s.plane([dz / n, 0.0, -dx / n], [[x0, Y0, z0], [x0, Y1, z0], [x1, Y1, z1], [x1, Y0, z1]])
    area = 0.0
    for i, (x0, z0) in enumerate(profile):
        x1, z1 = profile[(i + 1) % len(profile)]
        area += (x0 * z1 - x1 * z0) / 2
    return s, area * (Y1 - Y0)


def groove(g0, g1, floor=12.0):
    """The 60 x 30 profile with a groove from x g0 to g1 down to z floor."""
    return prism([(-30.0, 0.0), (30.0, 0.0), (30.0, 30.0), (g1, 30.0), (g1, floor), (g0, floor),
                  (g0, 30.0), (-30.0, 30.0)])


def edge_round_chamfered():
    """edge_round (make_parts_plain3.py) with the R7 round of the step made a 45 degree chamfer
    from (23, 12) to (30, 5): the 1/8 in round and the 3 mm chamfer are as they were."""
    s = Part()
    r1, ch, c7 = 3.175, 3.0, 7.0
    c1 = (-30.0 + r1, 20.0 - r1)

    def corners(y):
        return [
            [-30.0, y, 0.0], [30.0, y, 0.0], [30.0, y, 12.0 - c7], [30.0 - c7, y, 12.0],
            [0.0, y, 12.0], [0.0, y, 20.0 - ch], [-ch, y, 20.0],
            ("arc", (c1, r1, 90.0, 180.0, y), True),
        ]

    s.plane([0.0, -1.0, 0.0], corners(Y0))
    back = []
    for it in reversed(corners(Y1)):
        back.append(("arc", it[1], False) if it[0] == "arc" else it)
    s.plane([0.0, 1.0, 0.0], back)
    s.plane([0.0, 0.0, -1.0], [[-30.0, Y0, 0.0], [-30.0, Y1, 0.0], [30.0, Y1, 0.0], [30.0, Y0, 0.0]])
    s.plane([1.0, 0.0, 0.0], [[30.0, Y0, 0.0], [30.0, Y1, 0.0], [30.0, Y1, 12.0 - c7], [30.0, Y0, 12.0 - c7]])
    h = math.sqrt(0.5)
    s.plane([h, 0.0, h], [[30.0, Y0, 12.0 - c7], [30.0, Y1, 12.0 - c7], [30.0 - c7, Y1, 12.0],
                          [30.0 - c7, Y0, 12.0]])
    s.plane([0.0, 0.0, 1.0], [[30.0 - c7, Y0, 12.0], [30.0 - c7, Y1, 12.0], [0.0, Y1, 12.0], [0.0, Y0, 12.0]])
    s.plane([1.0, 0.0, 0.0], [[0.0, Y0, 12.0], [0.0, Y1, 12.0], [0.0, Y1, 17.0], [0.0, Y0, 17.0]])
    s.plane([h, 0.0, h], [[0.0, Y0, 17.0], [0.0, Y1, 17.0], [-ch, Y1, 20.0], [-ch, Y0, 20.0]])
    s.plane([0.0, 0.0, 1.0], [[-ch, Y0, 20.0], [-ch, Y1, 20.0], [c1[0], Y1, 20.0], [c1[0], Y0, 20.0]])
    s.cylinder((c1, r1, 90.0, 180.0, Y0), (c1, r1, 90.0, 180.0, Y1), r1)
    s.plane([-1.0, 0.0, 0.0], [[-30.0, Y0, c1[1]], [-30.0, Y1, c1[1]], [-30.0, Y1, 0.0], [-30.0, Y0, 0.0]])
    area = 60 * 12 + 30 * 8 - ch * ch / 2 - r1 * r1 * (1 - math.pi / 4) - c7 * c7 / 2
    return s, area * (Y1 - Y0)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    wide = 3.0 / 16.0 * 25.4
    parts = (
        ("edge_round_chamfered", edge_round_chamfered),
        ("deep_groove", lambda: groove(-1.5, 1.5)),
        ("deep_groove_widened", lambda: groove(-wide / 2, wide / 2)),
        ("deep_groove_edge", lambda: groove(25.5, 28.5)),
    )
    for name, build in parts:
        solid, volume = build()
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
