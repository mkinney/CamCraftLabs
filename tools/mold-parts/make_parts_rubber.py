"""Writes the mold test parts of CamCraftLabs#619 (molded rubber: knife edge, hole depth) as STEP
and as reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on make_parts_core_pins.py and tools/step-reader/make_parts_plain4.py (the
same STEP writer and reader JSON). The parts are test input for crates/mold/tests/rubber.rs and
are not cases of data/mold/expected.json.
  rubber_seal_knife   a lip seal whose lip runs out to a line (0 mm), pull +Y
  rubber_seal_flat    the same lip with a 0.25 mm flat at its tip
  rubber_seal_sliver  the same lip with a 0.10 mm flat at its tip
  rubber_grommet_deep a round grommet, 20 mm across and 8 mm high, with a through hole D2 x 8
                      (4 x its diameter)
  rubber_grommet_ok   the same grommet with a hole D4 x 8 (2 x)
  rubber_grommet_tiny a grommet 1 mm high with a through hole D1 (under 1.27 mm, 1 x deep)
Usage: make_parts_rubber.py <out_dir>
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


def flat(s, n, pts):
    """A planar face from a loop of corners, turned to run counter-clockwise seen from outside."""
    if area2([axis_uv(n)(c) for c in pts]) < 0:
        pts = pts[::-1]
    s.plane(n, pts)


def seal(tip, length=20.0):
    """A lip seal: a 20 x 4 mm base with a lip that rises to y = 10 from x = 7 to x = 13, the
    profile in X and Y extruded `length` along Z. `tip` is the width of the flat at the top of
    the lip, 0 for a lip that runs out to a line. The pull of the test is +Y, along the lip."""
    h = tip / 2.0
    top = [[10.0 + h, 10.0], [10.0 - h, 10.0]] if tip > 0 else [[10.0, 10.0]]
    prof = [[0.0, 0.0], [20.0, 0.0], [20.0, 4.0], [13.0, 4.0]] + top + [[7.0, 4.0], [0.0, 4.0]]
    p4.Z0, p4.Z1 = 0.0, length
    s = p4.Part()
    for i, p in enumerate(prof):
        s.side(p, prof[(i + 1) % len(prof)])
    s.plane(UP, [[x, y, length] for x, y in prof])
    s.plane(DOWN, [[x, y, 0.0] for x, y in prof][::-1])
    area = 0.5 * abs(sum(prof[i][0] * prof[(i + 1) % len(prof)][1]
                         - prof[(i + 1) % len(prof)][0] * prof[i][1] for i in range(len(prof))))
    return s, area * length


def grommet(r_out, h, d):
    """A round grommet of radius `r_out` and height `h` with a through hole of diameter `d` along
    +Z. Each face round the axis is in two halves, split at x = 0."""
    s = p4.Part()
    r, c = d / 2.0, (0.0, 0.0)

    def arc(rad, t0, t1, z, fw):
        return ("arc", (c, rad, t0, t1, z), fw)

    for t0, t1 in ((-90.0, 90.0), (90.0, 270.0)):
        # the top and the bottom: half rings; the bottom runs the other way seen from outside
        s.plane(UP, [arc(r_out, t0, t1, h, True), arc(r, t0, t1, h, False)])
        s.plane(DOWN, [arc(r_out, t0, t1, 0.0, False), arc(r, t0, t1, 0.0, True)])
    p4.Z0, p4.Z1 = 0.0, h
    for t0, t1 in ((-90.0, 90.0), (90.0, 270.0)):
        s.cylinder(c, r_out, t0, t1, False)
        s.cylinder(c, r, t0, t1, True)
    return s, math.pi * (r_out ** 2 - r ** 2) * h


PARTS = (
    ("rubber_seal_knife", lambda: seal(0.0)),
    ("rubber_seal_flat", lambda: seal(0.25)),
    ("rubber_seal_sliver", lambda: seal(0.10)),
    ("rubber_grommet_deep", lambda: grommet(10.0, 8.0, 2.0)),
    ("rubber_grommet_ok", lambda: grommet(10.0, 8.0, 4.0)),
    ("rubber_grommet_tiny", lambda: grommet(10.0, 1.0, 1.0)),
)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in PARTS:
        solid, volume = build()
        solid.check()
        got = solid.mesh_volume()
        # the round grommets are meshed in 7.5 degree chords, which lose 0.3 % of the volume
        if abs(got - volume) > 5e-3 * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name).replace("machinability test part", "mold test part"))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
