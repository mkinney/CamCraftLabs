"""cl-check oracle: OpenCAMLib drop-cutter Z for sampled tool positions.

Runs inside the throwaway labs-clcheck-ocl container; OpenCAMLib (LGPL) is
used only inside its own container, called by cl-check as an external program. Method: the drop-cutter test of
OpenCAMLib's BatchDropCutter (the lowest tool-tip Z at which the cutter
touches the triangle mesh), as described in the OpenCAMLib documentation.

usage: python3 ocl_drop.py [--frame=<9 numbers>] <part-mesh> <cutter> [<cutter> ...] < points > drops

--frame is a row-major 3x3 rotation that cl-check chose for one tool axis
(indexed work): the part mesh is turned by it, so the tool axis is +Z in the
frame of the points, and the drop-cutter test is the same as for 3-axis work.

<cutter> is `shape:diameter:corner_r` with shape flat, ball or bull.
Each stdin line is `<cutter-index> <x> <y>`; each stdout line is the drop Z
for that point (in input order), with 6 decimals. A point with no triangle
under the cutter gets the floor value (mesh min Z - 100).
"""
import sys

import numpy as np
import opencamlib as ocl
import trimesh


def cutter(spec):
    shape, d, r = spec.split(":")
    d, r = float(d), float(r)
    length = 100.0
    if shape == "flat" or (shape == "bull" and r <= 0.0):
        return ocl.CylCutter(d, length)
    if shape == "ball" or (shape == "bull" and abs(2.0 * r - d) < 1e-9):
        return ocl.BallCutter(d, length)
    if shape == "bull":
        return ocl.BullCutter(d, r, length)
    raise SystemExit(f"ocl_drop: unknown cutter shape {shape!r}")


def surface(mesh):
    s = ocl.STLSurf()
    for tri in mesh.triangles:
        p = [ocl.Point(float(v[0]), float(v[1]), float(v[2])) for v in tri]
        s.addTriangle(ocl.Triangle(p[0], p[1], p[2]))
    return s


def main():
    argv = sys.argv[1:]
    frame = None
    if argv and argv[0].startswith("--frame="):
        vals = [float(v) for v in argv.pop(0)[len("--frame="):].split(",")]
        if len(vals) != 9:
            raise SystemExit("ocl_drop: --frame needs 9 numbers")
        frame = np.array(vals).reshape(3, 3)
    mesh = trimesh.load(argv[0], force="mesh")
    if frame is not None:
        t = np.eye(4)
        t[:3, :3] = frame
        mesh.apply_transform(t)
    cutters = [cutter(c) for c in argv[1:]]
    floor = float(mesh.bounds[0][2]) - 100.0
    rows = np.loadtxt(sys.stdin, ndmin=2)
    out = np.full(len(rows), floor)
    surf = surface(mesh)
    for ci, c in enumerate(cutters):
        idx = np.nonzero(rows[:, 0].astype(int) == ci)[0]
        if len(idx) == 0:
            continue
        bdc = ocl.BatchDropCutter()
        bdc.setSTL(surf)
        bdc.setCutter(c)
        bdc.setThreads(ocl.max_threads())
        for i in idx:
            bdc.appendPoint(ocl.CLPoint(float(rows[i, 1]), float(rows[i, 2]), floor))
        bdc.run()
        pts = bdc.getCLPoints()
        if len(pts) != len(idx):
            raise SystemExit("ocl_drop: OpenCAMLib returned a different point count")
        for i, p in zip(idx, pts):
            # BatchDropCutter keeps input order; check it, so a reorder fails loudly.
            if abs(p.x - rows[i, 1]) > 1e-9 or abs(p.y - rows[i, 2]) > 1e-9:
                raise SystemExit("ocl_drop: OpenCAMLib returned points out of order")
            out[i] = p.z
    sys.stdout.write("".join(f"{z:.6f}\n" for z in out))


if __name__ == "__main__":
    main()
