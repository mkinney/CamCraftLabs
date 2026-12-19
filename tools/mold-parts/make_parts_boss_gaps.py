"""Writes the mold test parts of CamCraftLabs#625 (boss gaps) as STEP and as reader JSON, with
the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain4.py (the same STEP writer and reader
JSON as make_parts_ribs_bosses.py). Each part is an ABS plate 60 x 40 x 2 mm with solid bosses
D8, 10 mm high, standing on it in a line along Y at x = 0:
- boss_wall_near, boss_wall_far, boss_wall_rib: one boss next to a wall 2 mm thick along the +Y
  edge (inside face at y = 18, 10 mm high): the clear gap is 1.5 mm, 4 mm, and 1.5 mm with a rib
  1.2 mm thick that is as high as the boss and joins the two.
- boss_pair_near, boss_pair_far: two bosses 3 mm and 5 mm apart (clear), no wall.
The plate's top is split at x = 0 into two faces (a face with a hole, which this stand-in cannot
write, is the only other way round the bosses), and each boss is made of quarter cylinders.
The parts are test input for crates/mold/tests/boss_gaps.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_boss_gaps.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
import make_parts_plain4 as p4  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]
RO, ZP, ZT, YW, T_RIB = 4.0, 2.0, 12.0, 18.0, 1.2


def pt(cy, ang, z):
    """The point of a boss circle (centre (0, cy), radius RO) at an angle in degrees."""
    return [RO * math.cos(math.radians(ang)), cy + RO * math.sin(math.radians(ang)), z]


def arc(cy, t0, t1, z, fw):
    return ("arc", ((0.0, cy), RO, t0, t1, z), fw)


def face(s, n, loop):
    """A planar face; the loop is turned to run counter-clockwise seen from outside."""
    try:
        s.plane(n, loop)
    except ValueError:
        s.plane(n, [it if it[0] != "arc" else ("arc", it[1], not it[2]) for it in reversed(loop)])


def build(centres, wall, rib):
    """Bosses at (0, cy) for each cy; wall: a wall along +Y at y 18 to 20; rib: a rib between
    the last boss and the wall (needs a wall)."""
    s = p4.Part()
    top = YW if wall else 20.0
    d = math.degrees(math.asin(T_RIB / 2 / RO)) if rib else 0.0
    # plate bottom and sides
    face(s, DOWN, [[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, -20.0, 0.0]])
    prof = [(-20.0, 0.0), (20.0, 0.0), (20.0, ZT), (YW, ZT), (YW, ZP), (-20.0, ZP)] if wall else \
        [(-20.0, 0.0), (20.0, 0.0), (20.0, ZP), (-20.0, ZP)]
    face(s, PX, [[30.0, y, z] for y, z in prof])
    face(s, NX, [[-30.0, y, z] for y, z in prof])
    face(s, NY, [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, ZP], [0.0, -20.0, ZP],
                 [-30.0, -20.0, ZP]])
    ytop = ZT if wall else ZP
    mid_top = [] if wall else [[0.0, 20.0, ZP]]
    face(s, PY, [[-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, ytop]] + mid_top
         + [[-30.0, 20.0, ytop]])
    if wall:
        mid = [[-T_RIB / 2, YW, ZT], [T_RIB / 2, YW, ZT]] if rib else []
        face(s, UP, [[-30.0, YW, ZT]] + mid + [[30.0, YW, ZT], [30.0, 20.0, ZT], [-30.0, 20.0, ZT]])
        xs = [-30.0, -T_RIB / 2, T_RIB / 2, 30.0]
        if rib:
            face(s, NY, [[-30.0, YW, ZP], [xs[1], YW, ZP], [xs[1], YW, ZT], [-30.0, YW, ZT]])
            face(s, NY, [[xs[2], YW, ZP], [30.0, YW, ZP], [30.0, YW, ZT], [xs[2], YW, ZT]])
        else:
            face(s, NY, [[-30.0, YW, ZP], [0.0, YW, ZP], [30.0, YW, ZP], [30.0, YW, ZT],
                         [-30.0, YW, ZT]])
    # the plate's top: left and right of x = 0, round each boss
    last = len(centres) - 1
    left = [[-30.0, -20.0, ZP], [0.0, -20.0, ZP]]
    right = [[0.0, -20.0, ZP], [30.0, -20.0, ZP], [30.0, top, ZP]]
    right_tail = []
    for i, cy in enumerate(centres):
        end = 90.0 + (d if rib and i == last else 0.0)
        lq = [arc(cy, 180.0, 270.0, ZP, False), arc(cy, end, 180.0, ZP, False)]
        end_r = 450.0 - (d if rib and i == last else 0.0)
        rq = [arc(cy, 270.0, 360.0, ZP, True), arc(cy, 360.0, end_r, ZP, True)]
        left += [pt(cy, 270.0, ZP)] + lq
        right_tail = ([] if (rib and i == last) else [pt(cy, 90.0, ZP)]) + \
            list(reversed([("arc", a[1], not a[2]) for a in rq])) + [pt(cy, 270.0, ZP)] + right_tail
        if i != last or not rib:
            left += [pt(cy, 90.0, ZP)]
        if i == last and rib:
            xr = T_RIB / 2
            yr = pt(cy, end, ZP)[1]
            left += [[-xr, YW, ZP]]
            right = right[:3] + [[xr, YW, ZP], [xr, yr, ZP]]
    if rib:
        left += [[-30.0, YW, ZP]]
    else:
        left += [[0.0, top, ZP], [-30.0, top, ZP]]
        right += [[0.0, top, ZP]]
    face(s, UP, left)
    face(s, UP, right + right_tail)
    # the rib
    if rib:
        cy = centres[-1]
        xr = T_RIB / 2
        yr = pt(cy, 90.0 + d, ZP)[1]
        for x, n in ((-xr, NX), (xr, PX)):
            face(s, n, [[x, yr, ZP], [x, YW, ZP], [x, YW, ZT], [x, yr, ZT]])
    # the tops of the bosses
    for i, cy in enumerate(centres):
        if rib and i == last:
            ring = [arc(cy, 90.0 + d, 180.0, ZT, True), arc(cy, 180.0, 270.0, ZT, True),
                    arc(cy, 270.0, 360.0, ZT, True), arc(cy, 360.0, 450.0 - d, ZT, True)]
            xr = T_RIB / 2
            face(s, UP, ring + [[xr, YW, ZT], [-xr, YW, ZT]])
        else:
            face(s, UP, [arc(cy, 90.0, 180.0, ZT, True), arc(cy, 180.0, 270.0, ZT, True),
                         arc(cy, 270.0, 360.0, ZT, True), arc(cy, 360.0, 450.0, ZT, True)])
    # the cylinders: quarters
    p4.Z0, p4.Z1 = ZP, ZT
    for i, cy in enumerate(centres):
        end = 90.0 + (d if rib and i == last else 0.0)
        end_r = 450.0 - (d if rib and i == last else 0.0)
        for t0, t1 in ((end, 180.0), (180.0, 270.0), (270.0, 360.0), (360.0, end_r)):
            s.cylinder((0.0, cy), RO, t0, t1, False)
    volume = 60 * 40 * ZP + len(centres) * math.pi * RO * RO * (ZT - ZP)
    if wall:
        volume += 60 * 2 * (ZT - ZP)
    if rib:
        cy = centres[-1]
        yr = pt(cy, 90.0, ZP)[1]
        volume += T_RIB * (YW - yr) * (ZT - ZP)
    return s, volume


def boss_wall(gap, rib=False):
    return build([YW - RO - gap], True, rib)


def boss_pair(gap):
    h = RO + gap / 2
    return build([-h, h], False, False)


PARTS = (
    ("boss_wall_near", lambda: boss_wall(1.5)),
    ("boss_wall_far", lambda: boss_wall(4.0)),
    ("boss_wall_rib", lambda: boss_wall(1.5, True)),
    ("boss_pair_near", lambda: boss_pair(3.0)),
    ("boss_pair_far", lambda: boss_pair(5.0)),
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
