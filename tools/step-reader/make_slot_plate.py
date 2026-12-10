"""Writes the machinability test part 'slot_plate' of CamCraftLabs#263 as STEP and as reader JSON,
with the Python standard library only (no CAD kernel, no network).

Our own script, on the face list writer of make_parts_plain.py. The part is the same as
tools/solidcraft-parts/slot_plate.json: a vent plate 120 x 80 x 4 mm with 18 rectangular
through-slots 5 x 16 mm with sharp corners (6 columns at x -45 to 45 step 18, 3 rows at y -24,
0 and 24), so 72 sharp inside corners of one kind. It stands in for SolidCraft headless until
`make.sh slot_plate` stores the SolidCraft output.
Usage: make_slot_plate.py <out_dir>
"""

import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import Solid, area2, axis_uv  # noqa: E402  (our own module, same folder)

X0, X1, Y0, Y1, Z0, Z1 = -60.0, 60.0, -40.0, 40.0, 0.0, 4.0
HALF_W, HALF_L = 2.5, 8.0
COLUMNS = (-45.0, -27.0, -9.0, 9.0, 27.0, 45.0)
ROWS = (-24.0, 0.0, 24.0)


def slots():
    return [(x - HALF_W, x + HALF_W, y - HALF_L, y + HALF_L) for y in ROWS for x in COLUMNS]


def ring(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def grid_plane(s, up, z, holes):
    """The top (up) or bottom face of the plate, with rectangular holes. Solid.plane's ear
    clipping stalls on 18 bridged holes, so this face is meshed on the grid of the hole sides:
    each grid cell outside the holes is two triangles. The loops are registered as in Solid.plane."""
    fid = len(s.faces)
    n = [0, 0, 1] if up else [0, 0, -1]
    uv = axis_uv(n)
    uses = []
    for is_outer, pts in [(True, ring(X0, X1, Y0, Y1, z))] + [(False, ring(*h, z)) for h in holes]:
        if (area2([uv(p) for p in pts]) > 0) != is_outer:
            pts.reverse()
        uses.append((is_outer, [s.line_use(fid, pts[i], pts[(i + 1) % 4]) for i in range(4)]))
    xs = sorted({X0, X1} | {h[0] for h in holes} | {h[1] for h in holes})
    ys = sorted({Y0, Y1} | {h[2] for h in holes} | {h[3] for h in holes})
    verts = [[x, y, z] for y in ys for x in xs]
    tris = []
    for j in range(len(ys) - 1):
        for i in range(len(xs) - 1):
            cx, cy = (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2
            if any(h[0] < cx < h[1] and h[2] < cy < h[3] for h in holes):
                continue
            a, b = j * len(xs) + i, j * len(xs) + i + 1
            c, d = b + len(xs), a + len(xs)
            quad = [(a, b, c), (a, c, d)]  # counter-clockwise seen from +Z
            tris += quad if up else [t[::-1] for t in quad]
    area = (X1 - X0) * (Y1 - Y0) - sum((h[1] - h[0]) * (h[3] - h[2]) for h in holes)
    s.faces.append({"kind": "plane", "n": n, "origin": [X0, Y0, z], "uses": uses, "area": area,
                    "verts": verts, "tris": tris})


def slot_plate():
    s = Solid()
    holes = slots()
    grid_plane(s, True, Z1, holes)
    grid_plane(s, False, Z0, holes)
    s.plane([0, -1, 0], [[X0, Y0, Z0], [X1, Y0, Z0], [X1, Y0, Z1], [X0, Y0, Z1]])
    s.plane([0, 1, 0], [[X0, Y1, Z0], [X1, Y1, Z0], [X1, Y1, Z1], [X0, Y1, Z1]])
    s.plane([-1, 0, 0], [[X0, Y0, Z0], [X0, Y1, Z0], [X0, Y1, Z1], [X0, Y0, Z1]])
    s.plane([1, 0, 0], [[X1, Y0, Z0], [X1, Y1, Z0], [X1, Y1, Z1], [X1, Y0, Z1]])
    for x0, x1, y0, y1 in holes:
        # the walls of a slot face into the void
        s.plane([0, 1, 0], [[x0, y0, Z0], [x1, y0, Z0], [x1, y0, Z1], [x0, y0, Z1]])
        s.plane([0, -1, 0], [[x0, y1, Z0], [x1, y1, Z0], [x1, y1, Z1], [x0, y1, Z1]])
        s.plane([1, 0, 0], [[x0, y0, Z0], [x0, y1, Z0], [x0, y1, Z1], [x0, y0, Z1]])
        s.plane([-1, 0, 0], [[x1, y0, Z0], [x1, y1, Z0], [x1, y1, Z1], [x1, y0, Z1]])
    volume = (X1 - X0) * (Y1 - Y0) * (Z1 - Z0) - len(holes) * 4 * HALF_W * HALF_L * (Z1 - Z0)
    return s, volume


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    solid, volume = slot_plate()
    solid.check()
    got = solid.mesh_volume()
    if abs(got - volume) > 2e-3 * volume:
        print(f"slot_plate: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
        return 1
    with open(os.path.join(out, "slot_plate.step"), "w") as f:
        f.write(solid.step("slot_plate"))
    with open(os.path.join(out, "slot_plate.brep.json"), "w") as f:
        json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
