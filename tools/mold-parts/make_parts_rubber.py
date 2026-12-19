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
  rubber_grommet_2_5x a grommet 5 mm high with a through hole D2 (2.5 x its diameter)
  rubber_ring_flat    a round lip seal (the lip runs round +Z at radius 10 mm) with a 0.25 mm flat
                      at its tip, pull +Z
  rubber_ring_sliver  the same round lip with a 0.20 mm flat
  rubber_seal_round_020, rubber_seal_round_025
                      the lip of rubber_seal_flat with a full round at its tip, 0.20 and 0.25 mm
                      across where it meets the sides of the lip
  rubber_ring_round_020, rubber_ring_round_025
                      the same full rounds on the round lip (a torus)
  rubber_grommet_round  a grommet 8 mm high with a hole D4 and a round R1 on its outer bottom edge
  rubber_pad_corners  a 20 x 20 x 2 mm pad with corner radii of 0.10, 0.50, 1.50 and 0.25 mm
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


def tip_round(across):
    """The full round `across` mm wide on the lip of `seal`, tangent to both sides of the lip: its
    radius, the drop of its centre below the tip line y = 10, and the angle it starts at (deg)."""
    h = across / 2.0
    lean = math.atan2(3.0 - h, 6.0)
    return h / math.cos(lean), h * math.tan(lean), math.degrees(lean)


def cap_area(r, t0):
    """The area of a round of radius `r` from `t0` to 180 - `t0` degrees above its chord."""
    turn = math.radians(180.0 - 2 * t0)
    return r * r / 2 * (turn - math.sin(turn))


def seal_round(across, length=20.0):
    """The lip seal of `seal` with a full round at its tip in place of the flat."""
    r, drop, t0 = tip_round(across)
    h = across / 2.0
    arc = ((10.0, 10.0 - drop), r, t0, 180.0 - t0)
    p4.Z0, p4.Z1 = 0.0, length
    right = [[0.0, 0.0], [20.0, 0.0], [20.0, 4.0], [13.0, 4.0], [10.0 + h, 10.0]]
    left = [[10.0 - h, 10.0], [7.0, 4.0], [0.0, 4.0], [0.0, 0.0]]
    s = p4.Part()
    for line in (right, left):
        for p, q in zip(line, line[1:]):
            s.side(p, q)
    s.cylinder(*arc, False)
    s.plane(UP, [[x, y, length] for x, y in right[:4]] + [("arc", (*arc, length), True)]
            + [[x, y, length] for x, y in left[1:3]])
    s.plane(DOWN, [[x, y, 0.0] for x, y in left[1:3][::-1]] + [("arc", (*arc, 0.0), False)]
            + [[x, y, 0.0] for x, y in right[:4][::-1]])
    return s, (80.0 + (6.0 + across) / 2 * 6.0 + cap_area(r, t0)) * length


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


class Ring(p4.Part):
    """A part of faces round the Z axis, each in two halves split at x = 0."""

    HALVES = ((-90.0, 90.0), (90.0, 270.0))

    def band(self, n, r_in, r_out, z):
        """A flat ring that looks along `n` (up or down)."""
        up = n[2] > 0
        for t0, t1 in self.HALVES:
            self.plane(n, [("arc", ((0.0, 0.0), r_out, t0, t1, z), up),
                           ("arc", ((0.0, 0.0), r_in, t0, t1, z), not up)])

    def cone(self, r0, z0, r1, z1, concave):
        """A cone from radius r0 at z0 up to r1 at z1; `concave` when the solid is outside it."""
        slope = math.hypot(r1 - r0, z1 - z0)
        for t0, t1 in self.HALVES:
            fid = len(self.faces)
            bot, top = ((0.0, 0.0), r0, t0, t1, z0), ((0.0, 0.0), r1, t0, t1, z1)
            pb, pt = p4.arc_points(*bot), p4.arc_points(*top)
            if concave:
                uses = [self.arc(fid, top, True), self.line(fid, pt[-1], pb[-1]),
                        self.arc(fid, bot, False), self.line(fid, pb[0], pt[0])]
            else:
                uses = [self.arc(fid, top, False), self.line(fid, pt[0], pb[0]),
                        self.arc(fid, bot, True), self.line(fid, pb[-1], pt[-1])]
            n, tris = len(pb), []
            for i in range(n - 1):
                tris += [(i, i + 1, n + i + 1), (i, n + i + 1, n + i)]
            if concave:
                tris = [t[::-1] for t in tris]
            mid, side = math.radians((t0 + t1) / 2), -1.0 if concave else 1.0
            out = [side * (z1 - z0) / slope * math.cos(mid),
                   side * (z1 - z0) / slope * math.sin(mid), side * (r0 - r1) / slope]
            opens = r1 > r0
            # the seam of the cone lies at the split, where its angle starts, as CAD systems write it
            start = t0 if opens else t1
            seam = [round(math.cos(math.radians(start))) + 0.0,
                    round(math.sin(math.radians(start))) + 0.0, 0.0]
            self.faces.append({"kind": "cone", "n": out, "concave": concave, "uses": uses,
                               "origin": [0.0, 0.0, z0 if opens else z1],
                               "axis": UP if opens else DOWN, "r": min(r0, r1), "seam": seam,
                               "half_angle": math.atan2(abs(r1 - r0), z1 - z0),
                               "area": math.radians(t1 - t0) / 2 * (r0 + r1) * slope,
                               "verts": pb + pt, "tris": tris})

    def meridian(self, fid, c, r, v0, v1, t, forward):
        """The edge of a torus at angle `t` about Z: an arc about (c[0], c[1]) in radius and z."""
        u = [round(math.cos(math.radians(t))) + 0.0, round(math.sin(math.radians(t))) + 0.0, 0.0]
        pts = [[(c[0] + r * math.cos(v)) * u[0], (c[0] + r * math.cos(v)) * u[1], c[1] + r * math.sin(v)]
               for v in (math.radians(v0), math.radians(v1), math.radians((v0 + v1) / 2))]
        k = ("M", c, round(r, 6), v0, v1, p4.key(u))
        centre = (c[0] * u[0], c[0] * u[1])
        return self.use(fid, k, "arc", *pts, forward, (centre, r, c[1], [u[1], -u[0], 0.0], u))

    def torus(self, c, r, v0, v1):
        """A convex round of radius `r` about the circle of radius c[0] at z = c[1], from angle
        `v0` to `v1` (deg; 0 looks away from Z, 90 looks up)."""
        rim = [(c[0] + r * math.cos(math.radians(v)), c[1] + r * math.sin(math.radians(v)))
               for v in (v0, v1)]
        m = max(2, round((v1 - v0) / 15.0))
        for t0, t1 in self.HALVES:
            fid = len(self.faces)
            lo, hi = [((0.0, 0.0), q, t0, t1, z) for q, z in rim]
            uses = [self.arc(fid, lo, True), self.meridian(fid, c, r, v0, v1, t1, True),
                    self.arc(fid, hi, False), self.meridian(fid, c, r, v0, v1, t0, False)]
            verts = p4.arc_points(*lo)
            n, tris = len(verts), []
            for j in range(1, m):
                v = math.radians(v0 + (v1 - v0) * j / m)
                verts += p4.arc_points((0.0, 0.0), c[0] + r * math.cos(v), t0, t1, c[1] + r * math.sin(v))
            verts += p4.arc_points(*hi)
            for j in range(m):
                for i in range(n - 1):
                    a, b = j * n + i, (j + 1) * n + i
                    tris += [(a, a + 1, b + 1), (a, b + 1, b)]
            v, mid = math.radians((v0 + v1) / 2), math.radians((t0 + t1) / 2)
            out = [math.cos(v) * math.cos(mid), math.cos(v) * math.sin(mid), math.sin(v)]
            seam = [round(math.cos(math.radians(t0))) + 0.0, round(math.sin(math.radians(t0))) + 0.0, 0.0]
            area = math.radians(t1 - t0) * r * (
                c[0] * math.radians(v1 - v0)
                + r * (math.sin(math.radians(v1)) - math.sin(math.radians(v0))))
            self.faces.append({"kind": "torus", "n": out, "concave": False, "uses": uses,
                               "origin": [0.0, 0.0, c[1]], "major": c[0], "r": r, "seam": seam,
                               "area": area, "verts": verts, "tris": tris})


def ring_seal(tip, rounded=False):
    """The lip of `seal` bent into a ring: a base of 5 to 20 mm radius and 4 mm high, with a lip
    that rises to z = 10 from the radii 7 and 13 to a flat `tip` mm wide about radius 10, or to
    a full round that wide."""
    s, h = Ring(), tip / 2.0
    s.band(DOWN, 5.0, 20.0, 0.0)
    s.band(UP, 13.0, 20.0, 4.0)
    s.band(UP, 5.0, 7.0, 4.0)
    cap = 0.0
    if rounded:
        r, drop, t0 = tip_round(tip)
        s.torus((10.0, 10.0 - drop), r, t0, 180.0 - t0)
        cap = cap_area(r, t0) * 2 * math.pi * 10.0
    else:
        s.band(UP, 10.0 - h, 10.0 + h, 10.0)
    p4.Z0, p4.Z1 = 0.0, 4.0
    for t0, t1 in Ring.HALVES:
        s.cylinder((0.0, 0.0), 20.0, t0, t1, False)
        s.cylinder((0.0, 0.0), 5.0, t0, t1, True)
    s.cone(13.0, 4.0, 10.0 + h, 10.0, False)
    s.cone(7.0, 4.0, 10.0 - h, 10.0, True)
    # the base, and the lip: a trapezoid about radius 10, turned round the axis
    lip = (6.0 + tip) / 2 * 6.0 * 2 * math.pi * 10.0
    return s, math.pi * (20.0 ** 2 - 5.0 ** 2) * 4.0 + lip + cap


def round_grommet(r_out, h, d, r):
    """The grommet of `grommet` with a convex round of radius `r` on its outer bottom edge."""
    s = Ring()
    s.band(UP, d / 2.0, r_out, h)
    s.band(DOWN, d / 2.0, r_out - r, 0.0)
    s.torus((r_out - r, r), r, -90.0, 0.0)
    for t0, t1 in Ring.HALVES:
        p4.Z0, p4.Z1 = r, h
        s.cylinder((0.0, 0.0), r_out, t0, t1, False)
        p4.Z0, p4.Z1 = 0.0, h
        s.cylinder((0.0, 0.0), d / 2.0, t0, t1, True)
    # the round takes off a square less a quarter disc, turned round the axis
    off = (r_out - r / 2) * r * r - (r_out - r + 4 * r / (3 * math.pi)) * math.pi / 4 * r * r
    return s, math.pi * (r_out ** 2 - d * d / 4) * h - 2 * math.pi * off


def pad(radii, size=20.0, h=2.0):
    """A square pad `h` high whose corners, counter-clockwise from the origin, have `radii`."""
    s = p4.Part()
    p4.Z0, p4.Z1 = 0.0, h
    corners = ((0.0, 0.0, 180.0), (size, 0.0, 270.0), (size, size, 0.0), (0.0, size, 90.0))
    arcs = []
    for (x, y, t0), r in zip(corners, radii):
        centre = (r if x == 0.0 else size - r, r if y == 0.0 else size - r)
        arcs.append((centre, r, t0, t0 + 90.0))
    s.plane(UP, [("arc", (*a, h), True) for a in arcs])
    s.plane(DOWN, [("arc", (*a, 0.0), False) for a in reversed(arcs)])
    for i, a in enumerate(arcs):
        s.cylinder(*a, False)
        s.side(p4.arc_points(*a, 0.0)[-1][:2], p4.arc_points(*arcs[(i + 1) % 4], 0.0)[0][:2])
    return s, (size ** 2 - sum((1 - math.pi / 4) * r * r for r in radii)) * h


PARTS = (
    ("rubber_seal_knife", lambda: seal(0.0)),
    ("rubber_seal_flat", lambda: seal(0.25)),
    ("rubber_seal_sliver", lambda: seal(0.10)),
    ("rubber_grommet_deep", lambda: grommet(10.0, 8.0, 2.0)),
    ("rubber_grommet_ok", lambda: grommet(10.0, 8.0, 4.0)),
    ("rubber_grommet_tiny", lambda: grommet(10.0, 1.0, 1.0)),
    ("rubber_grommet_2_5x", lambda: grommet(10.0, 5.0, 2.0)),
    ("rubber_ring_flat", lambda: ring_seal(0.25)),
    ("rubber_ring_sliver", lambda: ring_seal(0.20)),
    ("rubber_seal_round_020", lambda: seal_round(0.20)),
    ("rubber_seal_round_025", lambda: seal_round(0.25)),
    ("rubber_ring_round_020", lambda: ring_seal(0.20, True)),
    ("rubber_ring_round_025", lambda: ring_seal(0.25, True)),
    ("rubber_grommet_round", lambda: round_grommet(10.0, 8.0, 4.0, 1.0)),
    ("rubber_pad_corners", lambda: pad((0.10, 0.50, 1.50, 0.25))),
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
