"""Writes the mold test parts of CamCraftLabs#615 (snap-fit arm on a wall) as STEP and as reader
JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain4.py (the same STEP writer and reader
JSON as make_parts_hinge.py). Each part is a plate 40 x 40 mm (X and Z) with its top at y 0 and a
straight snap-fit arm on it: the arm stands along +Y, bends in X, is 10 mm wide (z 15 to 25), and
has a hook 3 mm long that stands 1.5 mm out in +X from y 22. A root corner is sharp or a fillet
of radius r. The plate's top is four faces round the arm (this stand-in cannot write a face with
a hole). Faces F0 to F6 are the arm without its fillets.
- snap_root_ok: plate 4, arm 2 (1/2 of the wall), fillets 0.5.
- snap_root_sink: plate 3.2, arm 2 (0.63 x), fillets 0.5.
- snap_root_thick: plate 2.5, arm 2 (0.8 x), fillets 0.5.
- snap_root_sharp: plate 4, arm 2, sharp corners.
- snap_root_tight: plate 4, arm 2, fillets 0.5 (+X) and 0.2 (-X).
The parts are test input for crates/mold/tests/snap_root.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_snap.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
import make_parts_plain4 as p4  # noqa: E402  (our own module)

HALF, ZW, ZA, ZB = 20.0, 40.0, 15.0, 25.0  # half the plate in X, its Z, the arm's Z
H, L, HOOK, Y = 1.0, 22.0, 3.0, 1.5  # half the arm's thickness, its length, the hook


def arm_on_plate(t, rp, rm):
    """The part with a plate t thick and root radii rp (+X side) and rm (-X side)."""
    s = p4.Part()
    xp, xm = H + rp, -H - rm  # where the arm's foot meets the plate's top
    right = ((xp, rp), rp, 180.0, 270.0)  # (centre, radius, start angle, end angle)
    left = ((xm, rm), rm, -90.0, 0.0)
    p4.Z0, p4.Z1 = ZA, ZB
    tip = L + HOOK
    for p, q in (
        ((H, rp), (H, L)),  # F0: the broad side below the hook
        ((H, L), (H + Y, L)),  # F1: the contact face
        ((H + Y, L), (H + Y, tip)),  # F2: the hook's outside
        ((H + Y, tip), (-H, tip)),  # F3: the tip
        ((-H, tip), (-H, rm)),  # F4: the other broad side
    ):
        s.side(p, q)

    def outline(z):
        """The arm's side at height z, counter-clockwise seen from +Z."""
        loop = [[xm, 0.0, z], [xp, 0.0, z]]
        if rp:
            loop.append(("arc", (*right, z), False))
        loop += [[H, L, z], [H + Y, L, z], [H + Y, tip, z], [-H, tip, z]]
        if rm:
            loop.append(("arc", (*left, z), False))
        return loop

    s.plane([0.0, 0.0, 1.0], outline(ZB))  # F5
    s.plane([0.0, 0.0, -1.0], [("arc", it[1], not it[2]) if it[0] == "arc" else it
                               for it in reversed(outline(ZA))])  # F6
    for c, r, t0, t1 in (right, left):
        if r:
            s.cylinder(c, r, t0, t1, True)
    up = [0.0, 1.0, 0.0]
    for loop in (  # the plate's top round the arm, counter-clockwise seen from +Y
        [(-HALF, 0.0), (-HALF, ZA), (xm, ZA), (xp, ZA), (HALF, ZA), (HALF, 0.0)],
        [(-HALF, ZB), (-HALF, ZW), (HALF, ZW), (HALF, ZB), (xp, ZB), (xm, ZB)],
        [(-HALF, ZA), (-HALF, ZB), (xm, ZB), (xm, ZA)],
        [(xp, ZA), (xp, ZB), (HALF, ZB), (HALF, ZA)],
    ):
        s.plane(up, [[x, 0.0, z] for x, z in loop])
    s.plane([0.0, -1.0, 0.0], [[-HALF, -t, 0.0], [HALF, -t, 0.0], [HALF, -t, ZW], [-HALF, -t, ZW]])
    s.plane([0.0, 0.0, -1.0], [[-HALF, -t, 0.0], [-HALF, 0.0, 0.0], [HALF, 0.0, 0.0], [HALF, -t, 0.0]])
    s.plane([0.0, 0.0, 1.0], [[-HALF, -t, ZW], [HALF, -t, ZW], [HALF, 0.0, ZW], [-HALF, 0.0, ZW]])
    s.plane([1.0, 0.0, 0.0], [[HALF, 0.0, 0.0], [HALF, 0.0, ZA], [HALF, 0.0, ZB], [HALF, 0.0, ZW],
                              [HALF, -t, ZW], [HALF, -t, 0.0]])
    s.plane([-1.0, 0.0, 0.0], [[-HALF, -t, 0.0], [-HALF, -t, ZW], [-HALF, 0.0, ZW], [-HALF, 0.0, ZB],
                               [-HALF, 0.0, ZA], [-HALF, 0.0, 0.0]])
    area = 2 * H * tip + Y * HOOK + (1 - math.pi / 4) * (rp * rp + rm * rm)
    return s, 2 * HALF * ZW * t + area * (ZB - ZA)


PARTS = (
    ("snap_root_ok", (4.0, 0.5, 0.5)),
    ("snap_root_sink", (3.2, 0.5, 0.5)),
    ("snap_root_thick", (2.5, 0.5, 0.5)),
    ("snap_root_sharp", (4.0, 0.0, 0.0)),
    ("snap_root_tight", (4.0, 0.5, 0.2)),
)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, spec in PARTS:
        solid, volume = arm_on_plate(*spec)
        solid.check()
        got = solid.mesh_volume()
        if abs(got - volume) > 1e-3 * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name).replace("machinability test part", "mold test part"))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(got), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
