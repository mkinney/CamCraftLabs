"""Writes the mold test parts of CamCraftLabs#626 (living hinge) as STEP and as reader JSON, with
the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain4.py (the same STEP writer and reader
JSON as make_parts_boss_gaps.py). Each part is a strip of PP 60 mm long (Z): two panels 1.5 mm
thick, 20 mm wide each, joined by a living hinge along Z. The hinge is a groove in the top face
with a flat floor (the web); the bottom face is flat. A box with a lid (the example of the issue)
has the same cross-section at the hinge, so the strip stands in for it: the rules measure the web,
the land and the shoulder rounds, not the box. The groove walls are rounded with a concave round
at the floor and a convex round at the shoulder, both of radius R.
- hinge_ok: web 0.4, land 1.5 (3.75 x), radius 0.5.
- hinge_short: web 0.4, land 0.8 (2 x), radius 0.5.
- hinge_sharp: web 0.4, land 1.5, radius 0.1.
The parts are test input for crates/mold/tests/hinges.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_hinge.py <out_dir>
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
import make_parts_plain4 as p4  # noqa: E402  (our own module)

T, HALF, LENGTH = 1.5, 20.0, 60.0


def strip(web, land, r):
    """The strip: a profile in X and Y, extruded along Z. Returns the part and its volume."""
    p4.Z0, p4.Z1 = 0.0, LENGTH
    xa, xb = -land / 2, land / 2
    # (centre, radius, start angle, end angle) of the four rounds
    conv_r = ((xb + 2 * r, T - r), r, 90.0, 180.0)
    conc_r = ((xb, web + r), r, -90.0, 0.0)
    conc_l = ((xa, web + r), r, 180.0, 270.0)
    conv_l = ((xa - 2 * r, T - r), r, 0.0, 90.0)

    def arc(a, z, fw):
        return ("arc", (a[0], a[1], a[2], a[3], z), fw)

    def profile(z):
        """The outline at height z, counter-clockwise seen from +Z."""
        return [
            [-HALF, 0.0, z], [HALF, 0.0, z], [HALF, T, z],
            arc(conv_r, z, True), arc(conc_r, z, False),
            arc(conc_l, z, False), arc(conv_l, z, True),
            [-HALF, T, z],
        ]

    s = p4.Part()
    s.plane([0.0, 0.0, 1.0], profile(p4.Z1))
    s.plane([0.0, 0.0, -1.0], [("arc", it[1], not it[2]) if it[0] == "arc" else it
                               for it in reversed(profile(p4.Z0))])
    for p, q in (
        ((-HALF, 0.0), (HALF, 0.0)),
        ((HALF, 0.0), (HALF, T)),
        ((HALF, T), (xb + 2 * r, T)),
        ((xb + r, T - r), (xb + r, web + r)),
        ((xb, web), (xa, web)),
        ((xa - r, web + r), (xa - r, T - r)),
        ((xa - 2 * r, T), (-HALF, T)),
        ((-HALF, T), (-HALF, 0.0)),
    ):
        s.side(p, q)
    for c, rad, t0, t1 in (conv_r, conv_l):
        s.cylinder(c, rad, t0, t1, False)
    for c, rad, t0, t1 in (conc_r, conc_l):
        s.cylinder(c, rad, t0, t1, True)
    # the cross-section: the plate less the groove (the rounds cancel: see the cuts and fills)
    area = 2 * HALF * T - (land + 2 * r) * (T - web)
    return s, area * LENGTH


PARTS = (
    ("hinge_ok", lambda: strip(0.4, 1.5, 0.5)),
    ("hinge_short", lambda: strip(0.4, 0.8, 0.5)),
    ("hinge_sharp", lambda: strip(0.4, 1.5, 0.1)),
)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, make in PARTS:
        solid, volume = make()
        solid.check()
        got = solid.mesh_volume()
        if abs(got - volume) > 1.5e-2 * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name).replace("machinability test part", "mold test part"))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(got), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
