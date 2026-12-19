"""Writes three more mold test parts of CamCraftLabs#625 (boss gaps) as STEP and as reader JSON,
with the Python standard library only (no CAD kernel, no network).

Our own script, built on make_parts_boss_gaps.py (the same plate, wall, boss and helpers). Each
part is the plate 60 x 40 x 2 mm with the wall along +Y (inside face at y = 18) and one boss D8,
10 mm high, 1.5 mm from that wall:
- boss_wall_rib_low: a rib 1.2 mm thick and 8 mm high joins the boss to the wall. The rib is lower
  than the wall, so the wall stays one face, in front of which the boss stands.
- boss_two_walls_rib: the same, and a second wall (inside face at y = 7) 1.5 mm from the other
  side of the boss, with no rib.
- boss_wall_pocket: no rib; a blind pocket 5 x 5 mm, 8 mm deep, in the top of the boss.
The parts are test input for crates/mold/tests/boss_gaps.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_boss_walls.py <out_dir>
"""

import math
import sys

import make_parts_boss_gaps as bg  # (our own module, in this folder)
from make_parts_boss_gaps import DOWN, NX, NY, PX, PY, RO, T_RIB, UP, YW, ZP, ZT, arc, face, p4, pt

CY = YW - RO - 1.5  # the centre of the boss
ZR = 10.0  # the top of the rib
LOW0, LOW1 = 5.0, 7.0  # the second wall, in y
PK, ZK = 2.5, 4.0  # half the pocket's width, and its floor


def rect(y0, y1, z):
    return [[-30.0, y0, z], [30.0, y0, z], [30.0, y1, z], [-30.0, y1, z]]


def upright(y, z0, z1, mid=None):
    """A rectangle across the plate at y; mid: points on its lower edge, from -X to +X."""
    return [[-30.0, y, z0]] + (mid or []) + [[30.0, y, z0], [30.0, y, z1], [-30.0, y, z1]]


def plate(s, rib, low):
    """The plate, the wall along +Y and, with low, the second wall."""
    face(s, DOWN, rect(-20.0, 20.0, 0.0))
    prof = [(-20.0, 0.0), (20.0, 0.0), (20.0, ZT), (YW, ZT), (YW, ZP)]
    if low:
        prof += [(LOW1, ZP), (LOW1, ZT), (LOW0, ZT), (LOW0, ZP)]
    prof += [(-20.0, ZP)]
    face(s, PX, [[30.0, y, z] for y, z in prof])
    face(s, NX, [[-30.0, y, z] for y, z in prof])
    face(s, PY, upright(20.0, 0.0, ZT))
    face(s, UP, rect(YW, 20.0, ZT))
    xr = T_RIB / 2
    notch = [[-xr, YW, ZP], [-xr, YW, ZR], [xr, YW, ZR], [xr, YW, ZP]]
    face(s, NY, upright(YW, ZP, ZT, notch if rib else [[0.0, YW, ZP]]))
    front = [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, ZP]]
    if low:
        face(s, NY, front + [[-30.0, -20.0, ZP]])
        face(s, UP, rect(-20.0, LOW0, ZP))
        face(s, NY, upright(LOW0, ZP, ZT))
        face(s, UP, rect(LOW0, LOW1, ZT))
        face(s, PY, upright(LOW1, ZP, ZT, [[0.0, LOW1, ZP]]))
    else:
        face(s, NY, front + [[0.0, -20.0, ZP], [-30.0, -20.0, ZP]])


def pocket(s):
    """The walls and the floor of the pocket, and the top of the boss in two halves round it."""
    y0, y1 = CY - PK, CY + PK
    for x, n in ((-PK, PX), (PK, NX)):
        face(s, n, [[x, y0, ZK], [x, y1, ZK], [x, y1, ZT], [x, y0, ZT]])
    for y, n in ((y0, PY), (y1, NY)):
        face(s, n, [[-PK, y, ZK], [PK, y, ZK], [PK, y, ZT], [0.0, y, ZT], [-PK, y, ZT]])
    face(s, UP, [[-PK, y0, ZK], [PK, y0, ZK], [PK, y1, ZK], [-PK, y1, ZK]])
    face(s, UP, [arc(CY, 90.0, 180.0, ZT, True), arc(CY, 180.0, 270.0, ZT, True),
                 [0.0, y0, ZT], [-PK, y0, ZT], [-PK, y1, ZT], [0.0, y1, ZT]])
    face(s, UP, [arc(CY, 270.0, 360.0, ZT, True), arc(CY, 360.0, 450.0, ZT, True),
                 [0.0, y1, ZT], [PK, y1, ZT], [PK, y0, ZT], [0.0, y0, ZT]])


def build(rib=False, low=False, hollow=False):
    s = p4.Part()
    plate(s, rib, low)
    d = math.degrees(math.asin(T_RIB / 2 / RO)) if rib else 0.0
    xr = T_RIB / 2 if rib else 0.0
    quarters = ((90.0 + d, 180.0), (180.0, 270.0), (270.0, 360.0), (360.0, 450.0 - d))
    # the top of the plate: left and right of x = 0, round the boss
    y0 = LOW1 if low else -20.0
    back = [arc(CY, t0, t1, ZP, False) for t0, t1 in quarters]
    face(s, UP, [[-30.0, y0, ZP], [0.0, y0, ZP], back[1], back[0], [-xr, YW, ZP], [-30.0, YW, ZP]])
    face(s, UP, [[0.0, y0, ZP], [30.0, y0, ZP], [30.0, YW, ZP], [xr, YW, ZP], back[3], back[2]])
    strip = (90.0 - d, 90.0 + d)  # the boss above the rib
    if rib:
        yr = pt(CY, 90.0 + d, ZP)[1]
        for x, n in ((-xr, NX), (xr, PX)):
            face(s, n, [[x, yr, ZP], [x, YW, ZP], [x, YW, ZR], [x, yr, ZR]])
        face(s, UP, [[xr, YW, ZR], [-xr, YW, ZR], arc(CY, *strip, ZR, False)])
    if hollow:
        pocket(s)
    else:
        face(s, UP, [arc(CY, t0, t1, ZT, True) for t0, t1 in quarters + ((strip,) if rib else ())])
    rows = ((ZP, ZR, quarters), (ZR, ZT, quarters + (strip,))) if rib else ((ZP, ZT, quarters),)
    for z0, z1, spans in rows:
        p4.Z0, p4.Z1 = z0, z1
        for t0, t1 in spans:
            s.cylinder((0.0, CY), RO, t0, t1, False)
    volume = 60 * 40 * ZP + 60 * 2 * (ZT - ZP) * (2 if low else 1) + math.pi * RO * RO * (ZT - ZP)
    if rib:
        volume += T_RIB * 1.5 * (ZR - ZP)
    if hollow:
        volume -= (2 * PK) ** 2 * (ZT - ZK)
    return s, volume


bg.PARTS = (
    ("boss_wall_rib_low", lambda: build(rib=True)),
    ("boss_two_walls_rib", lambda: build(rib=True, low=True)),
    ("boss_wall_pocket", lambda: build(hollow=True)),
)

if __name__ == "__main__":
    sys.exit(bg.main())
