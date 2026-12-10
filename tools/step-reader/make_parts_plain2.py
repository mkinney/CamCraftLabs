"""Writes the machinability test parts of the web research pass (CamCraftLabs#33): thin_plate,
no_clamp and compound_angle, as STEP and as reader JSON, with the Python standard library only.

Our own script, built on make_parts_plain.py (same STEP writer and reader JSON). Each part is a
convex block cut by planes, so its faces come from the planes themselves: every corner is the
meeting point of three planes, and the faces share the same corner points.
Usage: make_parts_plain2.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import Solid, axis_uv, key  # noqa: E402  (our own module, same folder)


def unit(v):
    m = math.sqrt(sum(c * c for c in v))
    return [c / m for c in v]


def solve3(rows, rhs):
    """Solves a 3 x 3 linear system by Cramer's rule; None when it is singular."""
    def det(m):
        return (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
    d = det(rows)
    if abs(d) < 1e-12:
        return None
    out = []
    for k in range(3):
        m = [list(r) for r in rows]
        for i in range(3):
            m[i][k] = rhs[i]
        out.append(det(m) / d)
    return out


def convex(planes):
    """A convex solid from half-spaces n . p <= d (n a unit outward normal). Returns the Solid and its volume."""
    corners = {}
    for i in range(len(planes)):
        for j in range(i + 1, len(planes)):
            for k in range(j + 1, len(planes)):
                p = solve3([planes[i][0], planes[j][0], planes[k][0]], [planes[i][1], planes[j][1], planes[k][1]])
                if p is None or any(sum(n[c] * p[c] for c in range(3)) > d + 1e-9 for n, d in planes):
                    continue
                corners.setdefault(key(p), [round(c, 9) + 0.0 for c in p])
    s, volume = Solid(), 0.0
    for n, d in planes:
        on = [p for p in corners.values() if abs(sum(n[c] * p[c] for c in range(3)) - d) < 1e-7]
        if len(on) < 3:
            continue
        uv = axis_uv(n)
        cu = sum(uv(p)[0] for p in on) / len(on)
        cv = sum(uv(p)[1] for p in on) / len(on)
        on.sort(key=lambda p: math.atan2(uv(p)[1] - cv, uv(p)[0] - cu))
        s.plane(n, on)
        volume += d * s.faces[-1]["area"] / 3
    return s, volume


def box(x0, x1, y0, y1, z0, z1):
    return [([-1.0, 0.0, 0.0], -x0), ([1.0, 0.0, 0.0], x1), ([0.0, -1.0, 0.0], -y0), ([0.0, 1.0, 0.0], y1),
            ([0.0, 0.0, -1.0], -z0), ([0.0, 0.0, 1.0], z1)]


def cut(n, through):
    """The half-space n . p <= n . through, for a unit normal n."""
    return (n, sum(n[c] * through[c] for c in range(3)))


def thin_plate():
    """A plate 80 x 50 x 2 mm: too thin to grip in a vise."""
    return convex(box(-40.0, 40.0, -25.0, 25.0, 0.0, 2.0))


def no_clamp():
    """A block 60 x 40 x 30 mm with no two parallel faces: the top slopes down to -X at 30 degrees,
    the +X side leans back 30 degrees from upright and the +Y side is turned 30 degrees about Z,
    so only the -X, -Y and bottom faces are flat to an axis and none of them has an opposite face."""
    s30, c30 = 0.5, math.sqrt(3) / 2
    planes = [([-1.0, 0.0, 0.0], 30.0), ([0.0, -1.0, 0.0], 20.0), ([0.0, 0.0, -1.0], 0.0),
              cut([-s30, 0.0, c30], [30.0, 0.0, 40.0]),
              cut([c30, 0.0, s30], [30.0, 0.0, 0.0]),
              cut([s30, c30, 0.0], [-30.0, 20.0, 0.0])]
    return convex(planes)


def compound_angle():
    """A block 60 x 40 x 25 mm with two cut faces: the +X+Y top corner is cut by a plane at a
    compound angle (normal along 1, 1, 1.5), and the top edge at -X by a plane tilted 17.5 degrees
    about Y."""
    t = math.radians(17.5)
    planes = box(-30.0, 30.0, -20.0, 20.0, 0.0, 25.0) + [
        cut(unit([1.0, 1.0, 1.5]), [30.0, 20.0, 15.0]),
        cut([-math.sin(t), 0.0, math.cos(t)], [-15.0, 0.0, 25.0]),
    ]
    return convex(planes)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in (("thin_plate", thin_plate), ("no_clamp", no_clamp), ("compound_angle", compound_angle)):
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
