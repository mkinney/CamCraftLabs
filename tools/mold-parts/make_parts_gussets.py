"""Writes the mold test parts of CamCraftLabs#624 (gussets) as STEP and as reader JSON, with the
Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain4.py (the same STEP writer and reader
JSON as make_parts_ribs_bosses.py). Each part is an ABS plate 60 x 40 x 2 mm with a solid boss
D10, 15 mm high above the plate, in the middle and four gussets (+X, +Y, -X, -Y) round it. A
gusset is a trapezoid in side view: as high as `h` from the boss out to x 6.5 mm from the boss
axis, then sloping down to the plate at x 9 mm (a base of about 4 mm along the plate). Its
sides stand on the plate; the corner to the boss is sharp, or rounded with a vertical R1 fillet
(a concave cylinder, as the MOLD-CORNER limit asks for a 2 mm wall). A gusset as high as the boss
(15 mm) is flush with the boss top, so its top is part of the boss's top face.
The plate's top is split at y = 0 into two faces (a face with a hole, which this stand-in cannot
write, is the only other way round the footprint of the boss and the gussets).
The `gusset_wall` parts are a floor with a wall along one end and one gusset on the wall, at two
places along X and with a chamfer on the wall's top.
The parts are test input for crates/mold/tests/gussets.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_gussets.py <out_dir>
"""

import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
import make_parts_plain4 as p4  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
R, ZP, ZB, ZL = 5.0, 2.0, 17.0, 16.0  # boss radius, plate top, boss top, top of a 14 mm gusset
XE, XF, RF = 9.0, 6.5, 1.0  # end of the base, end of the flat top, fillet radius
ORIGIN = (0.0, 0.0)


def rot(k, p):
    """A local point (x, y) turned by k quarter turns about the boss axis (exact)."""
    x, y = p
    return [(x, y), (-y, x), (-x, -y), (y, -x)][k % 4]


def d2(p, q):
    return (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2


class Gusset:
    """The numbers of gusset k (local frame: it runs along +X) with thickness t, height h, and a
    fillet radius rf (0 for a sharp corner at the boss)."""

    def __init__(self, k, t, h, rf):
        self.k, self.t, self.h, self.rf = k, t, h, rf
        self.hw, self.zg = t / 2, ZP + h
        self.flush = self.zg >= ZB
        if rf > 0:
            self.cx = math.sqrt((R + rf) ** 2 - (self.hw + rf) ** 2)
            self.th = math.degrees(math.atan2(self.hw + rf, self.cx))
            self.tx = self.cx
        else:
            self.tx = math.sqrt(R * R - self.hw * self.hw)
            self.th = math.degrees(math.atan2(self.hw, self.tx))

    def w(self, p):
        return rot(self.k, p)

    def B(self, s):  # where its side s (+1 or -1) leaves the boss cylinder
        return self.w((R * math.cos(math.radians(self.th)), s * R * math.sin(math.radians(self.th))))

    def T(self, s):  # where its side runs on past the fillet
        return self.w((self.tx, s * self.hw))

    def E(self, s):
        return self.w((XE, s * self.hw))

    def F(self, s):
        return self.w((XF, s * self.hw))

    def mid(self):
        return self.w((XE, 0.0))

    def fillet(self, s):
        """The fillet arc (centre, r, t0, t1) between side s and the boss, counter-clockwise."""
        c = self.w((self.cx, s * (self.hw + self.rf)))
        a = 90.0 * self.k
        return (c, self.rf, a + self.th - 180.0, a - 90.0) if s > 0 else (c, self.rf, a + 90.0, a + 180.0 - self.th)

    def sector(self):
        return (ORIGIN, R, 90.0 * self.k - self.th, 90.0 * self.k + self.th)


def big(gs, k):
    """The boss arc between gusset k and the next gusset."""
    a, b = gs[k], gs[(k + 1) % 4]
    return (ORIGIN, R, 90.0 * k + a.th, 90.0 * (k + 1) - b.th)


def arc_tok(spec, start, end):
    return ("A", spec, start, end)


def items(tokens, z):
    """Loop items at height z from tokens: ("P", (x, y)) or ("A", spec, start, end)."""
    out = []
    for tok in tokens:
        if tok[0] == "P":
            out.append([tok[1][0], tok[1][1], z])
        else:
            _, spec, a, _b = tok
            pts = p4.arc_points(*spec, z)
            out.append(("arc", (*spec, z), d2(pts[0], a) <= d2(pts[-1], a)))
    return out


def reverse(tokens):
    return [t if t[0] == "P" else ("A", t[1], t[3], t[2]) for t in reversed(tokens)]


def face(s, n, loop):
    """A planar face; the loop is turned to run counter-clockwise seen from outside."""
    try:
        s.plane(n, loop)
    except ValueError:
        s.plane(n, [it if it[0] != "arc" else ("arc", it[1], not it[2]) for it in reversed(loop)])


def ring(gs):
    """The footprint of the boss and the gussets on the plate, counter-clockwise: tokens, and
    the index of the token at the tip of each gusset."""
    toks, tips = [], []
    for k, g in enumerate(gs):
        if g.rf > 0:
            toks.append(arc_tok(g.fillet(-1), g.B(-1), g.T(-1)))
        else:
            toks.append(("P", g.B(-1)))
        toks += [("P", g.E(-1))]
        tips.append(len(toks))
        toks += [("P", g.mid()), ("P", g.E(1))]
        if g.rf > 0:
            toks.append(arc_tok(g.fillet(1), g.T(1), g.B(1)))
        else:
            toks.append(("P", g.B(1)))
        toks.append(arc_tok(big(gs, k), g.B(1), gs[(k + 1) % 4].B(-1)))
    return toks, tips


def build(specs):
    gs = [Gusset(k, *specs[k]) for k in range(4)]
    s = p4.Part()
    # the plate: bottom, four sides (the top edges of the long sides are split at y = 0)
    face(s, DOWN, [[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, -20.0, 0.0]])
    for x, n in ((30.0, [1.0, 0.0, 0.0]), (-30.0, [-1.0, 0.0, 0.0])):
        face(s, n, [[x, -20.0, 0.0], [x, 20.0, 0.0], [x, 20.0, ZP], [x, 0.0, ZP], [x, -20.0, ZP]])
    face(s, [0.0, -1.0, 0.0], [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, ZP], [-30.0, -20.0, ZP]])
    face(s, [0.0, 1.0, 0.0], [[-30.0, 20.0, 0.0], [30.0, 20.0, 0.0], [30.0, 20.0, ZP], [-30.0, 20.0, ZP]])
    # the plate's top, two faces round the footprint, split at y = 0 (clockwise round it)
    toks, tips = ring(gs)
    cw = reverse(toks)
    n = len(toks)
    pos = [n - 1 - t for t in tips]  # tip of each gusset in the reversed order
    upper = cw[pos[2]:pos[0] + 1]
    lower = (cw[pos[0]:] + cw[:pos[2] + 1])
    face(s, UP, [[-30.0, 0.0, ZP]] + items(upper, ZP) + [[30.0, 0.0, ZP], [30.0, 20.0, ZP], [-30.0, 20.0, ZP]])
    face(s, UP, [[30.0, 0.0, ZP]] + items(lower, ZP) + [[-30.0, 0.0, ZP], [-30.0, -20.0, ZP], [30.0, -20.0, ZP]])
    # the boss's top: its circle, and a flush gusset's flat top, one face
    top = []
    for k, g in enumerate(gs):
        if g.flush:
            top += [("P", g.B(-1)), ("P", g.F(-1)), ("P", g.F(1)), ("P", g.B(1))]
        else:
            top.append(arc_tok(g.sector(), g.B(-1), g.B(1)))
        top.append(arc_tok(big(gs, k), g.B(1), gs[(k + 1) % 4].B(-1)))
    face(s, UP, items(top, ZB))
    for g in gs:
        zg = g.zg
        for sd in (-1, 1):  # the sides of the gusset
            pts = [[*g.T(sd), ZP], [*g.E(sd), ZP], [*g.F(sd), zg], [*g.T(sd), zg]]
            if g.flush:
                pts.append([*g.T(sd), ZL])
            nx, ny = rot(g.k, (0.0, float(sd)))
            face(s, [nx, ny, 0.0], pts)
        # the sloped free edge
        slope = (zg - ZP, XE - XF)
        m = math.hypot(*slope)
        nx, ny = rot(g.k, (slope[0] / m, 0.0))
        face(s, [nx, ny, slope[1] / m],
             [[*g.F(-1), zg], [*g.E(-1), ZP], [*g.mid(), ZP], [*g.E(1), ZP], [*g.F(1), zg]])
        if not g.flush:  # the flat top, up to the boss
            tk = ([arc_tok(g.fillet(-1), g.B(-1), g.T(-1))] if g.rf > 0 else [("P", g.B(-1))])
            tk += [("P", g.F(-1)), ("P", g.F(1))]
            tk += ([arc_tok(g.fillet(1), g.T(1), g.B(1))] if g.rf > 0 else [("P", g.B(1))])
            tk.append(arc_tok(g.sector(), g.B(1), g.B(-1)))
            face(s, UP, items(tk, zg))
    # the cylinders: the boss in two bands (the gussets end at z 16), a sector over each
    # gusset that is lower than the boss, and a concave fillet at each rounded corner
    p4.Z0, p4.Z1 = ZP, ZL
    for k in range(4):
        c, r, t0, t1 = big(gs, k)
        s.cylinder(c, r, t0, t1, False)
    p4.Z0, p4.Z1 = ZL, ZB
    for k in range(4):
        c, r, t0, t1 = big(gs, k)
        s.cylinder(c, r, t0, t1, False)
        if not gs[k].flush:
            c, r, t0, t1 = gs[k].sector()
            s.cylinder(c, r, t0, t1, False)
    for g in gs:
        if g.rf > 0:
            p4.Z0, p4.Z1 = ZP, g.zg
            for sd in (-1, 1):
                c, r, t0, t1 = g.fillet(sd)
                s.cylinder(c, r, t0, t1, True)
    volume = 60 * 40 * ZP + math.pi * R * R * (ZB - ZP)
    for g in gs:
        xb = R * math.cos(math.radians(g.th))
        volume += g.t * g.h * ((XE - xb) + (XF - xb)) / 2
    return s, volume


OK = (1.2, 14.0, RF)
PARTS = (
    ("gusset_ok", [OK] * 4),
    ("gusset_tall", [(1.2, 15.0, 0.0)] + [OK] * 3),
    ("gusset_thick", [(2.0, 14.0, RF)] + [OK] * 3),
    ("gusset_sharp", [(1.2, 14.0, 0.0)] + [OK] * 3),
)


def build_wall(x0, h, c):
    """A floor 60 x 40 x 2 from x = x0 with a wall 2 thick and 15 high along that end and one
    gusset 1.2 thick and h high on it; c is a chamfer on the wall's inner top edge."""
    s = p4.Part()
    xi, xg, xf, zw, zg, y = x0 + 2.0, x0 + 6.0, x0 + 3.5, ZB, ZP + h, 0.6
    end = [(x0, 0.0), (x0 + 60.0, 0.0), (x0 + 60.0, ZP), (xi, ZP)]
    end += [(xi, zw - c), (xi - c, zw), (x0, zw)] if c else [(xi, zw), (x0, zw)]
    for yy, n in ((-20.0, -1.0), (20.0, 1.0)):
        face(s, [0.0, n, 0.0], [[x, yy, z] for x, z in end])
    for n, x1, z1, x2, z2 in (
        (DOWN, x0, 0.0, x0 + 60.0, 0.0),
        ([1.0, 0.0, 0.0], x0 + 60.0, 0.0, x0 + 60.0, ZP),
        ([-1.0, 0.0, 0.0], x0, 0.0, x0, zw),
        (UP, x0, zw, xi - c, zw),
    ):
        face(s, n, [[x1, -20.0, z1], [x2, -20.0, z2], [x2, 20.0, z2], [x1, 20.0, z1]])
    if c:
        r = math.sqrt(0.5)
        face(s, [r, 0.0, r], [[xi - c, -20.0, zw], [xi, -20.0, zw - c], [xi, 20.0, zw - c], [xi - c, 20.0, zw]])
    # the floor's top and the wall's inner face, each notched round the gusset
    floor = ((xi, -20.0), (x0 + 60.0, -20.0), (x0 + 60.0, 20.0), (xi, 20.0),
             (xi, y), (xg, y), (xg, -y), (xi, -y))
    face(s, UP, [[x, yy, ZP] for x, yy in floor])
    inner = ((-20.0, ZP), (-y, ZP), (-y, zg), (y, zg), (y, ZP), (20.0, ZP),
             (20.0, zw - c), (-20.0, zw - c))
    face(s, [1.0, 0.0, 0.0], [[xi, yy, z] for yy, z in inner])
    for sd in (-1.0, 1.0):
        face(s, [0.0, sd, 0.0], [[x, sd * y, z] for x, z in ((xi, ZP), (xg, ZP), (xf, zg), (xi, zg))])
    slope = (zg - ZP, xg - xf)
    m = math.hypot(*slope)
    face(s, [slope[0] / m, 0.0, slope[1] / m], [[xf, -y, zg], [xg, -y, ZP], [xg, y, ZP], [xf, y, zg]])
    face(s, UP, [[xi, -y, zg], [xf, -y, zg], [xf, y, zg], [xi, y, zg]])
    volume = 40 * (60 * ZP + 2 * (zw - ZP) - c * c / 2) + 2 * y * h * ((xg - xi) + (xf - xi)) / 2
    return s, volume


WALL_PARTS = (
    ("gusset_wall", (-30.0, 14.9, 0.0)),
    ("gusset_wall_far", (100.0, 14.9, 0.0)),
    ("gusset_wall_chamfer", (-30.0, 14.0, 0.8)),
)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    built = [(name, build(specs)) for name, specs in PARTS]
    built += [(name, build_wall(*spec)) for name, spec in WALL_PARTS]
    for name, (solid, volume) in built:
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
