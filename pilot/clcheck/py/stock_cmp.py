"""cl-check stock compare: cut stock (CAMotics STL) against the part mesh.

Runs inside the throwaway labs-clcheck-ocl container; OpenCAMLib (LGPL) and
trimesh are used only as external programs. Methods: signed distance of each
cut-stock vertex to the part (trimesh.proximity, positive inside the part),
and a reachable envelope per operation - the morphological opening of the
part height field by the operation's tool, after an offset by its stock to
leave (drop-cutter with the tool grown by the stock to leave, as in the
offset-surface (inverse tool offset) method of the 3-axis CAM literature,
e.g. Choi & Jerard, "Sculptured Surface Machining", Kluwer 1998).

usage: python3 stock_cmp.py <cut.stl> <part-mesh> <grid> <dilate> <op> [<op> ...] > rows

<op> is `shape:diameter:corner_r:stock_to_leave:floor_z`. <grid> is the
envelope grid step in mm; <dilate> is the XY radius (mm) of a max filter
over the envelope, so that a vertex on a steep wall of the cut stock is
not compared with the envelope of the low side.

stdout: one line per cut-stock vertex, `x y z sd envelope` (sd > 0: inside
the part). stderr: counts and times.
"""
import math
import sys
import time

import numpy as np
import opencamlib as ocl
import trimesh
from scipy import ndimage

from ocl_drop import cutter, surface


def profile(shape, rad, corner, d):
    """Height of the tool's lower surface above its tip at radial distance d."""
    if shape == "flat" or corner <= 0.0:
        return np.zeros_like(d)
    flat = rad - corner
    t = np.clip(d - flat, 0.0, corner)
    return corner - np.sqrt(np.maximum(corner * corner - t * t, 0.0))


def envelope(surf, xs, ys, op, floor_mesh):
    shape, dia, corner, stl, floor_z = op.split(":")
    dia, corner, stl, floor_z = float(dia), float(corner), float(stl), float(floor_z)
    if shape == "ball":
        corner = dia / 2.0
    rad = dia / 2.0
    grown = f"{'flat' if corner + stl <= 0 else 'bull'}:{dia + 2 * stl}:{corner + stl}"
    # Keep the cutter in a name: BatchDropCutter holds a raw pointer to it,
    # and a temporary would be freed before run() (a segfault).
    tool = cutter(grown)
    bdc = ocl.BatchDropCutter()
    bdc.setSTL(surf)
    bdc.setCutter(tool)
    bdc.setThreads(ocl.max_threads())
    for y in ys:
        for x in xs:
            bdc.appendPoint(ocl.CLPoint(float(x), float(y), floor_mesh))
    bdc.run()
    tip = np.array([p.z for p in bdc.getCLPoints()]).reshape(len(ys), len(xs)) + stl
    tip = np.maximum(tip, floor_z)
    step = xs[1] - xs[0]
    n = int(math.ceil(rad / step))
    big = 1e9
    padded = np.pad(tip, n, constant_values=big)
    out = np.full(tip.shape, big)
    for j in range(-n, n + 1):
        for i in range(-n, n + 1):
            d = math.hypot(i * step, j * step)
            if d > rad:
                continue
            h = float(profile(shape, rad, corner, np.array([d]))[0])
            win = padded[n + j : n + j + tip.shape[0], n + i : n + i + tip.shape[1]]
            np.minimum(out, win + h, out=out)
    return out


def main():
    t0 = time.time()
    cut = trimesh.load(sys.argv[1], force="mesh")
    part = trimesh.load(sys.argv[2], force="mesh")
    grid, dilate = float(sys.argv[3]), float(sys.argv[4])
    ops = sys.argv[5:]
    lo, hi = cut.bounds
    pad = 1.0 + max(float(o.split(":")[1]) / 2 + float(o.split(":")[3]) for o in ops)
    xs = np.arange(lo[0] - pad, hi[0] + pad + grid, grid)
    ys = np.arange(lo[1] - pad, hi[1] + pad + grid, grid)
    surf = surface(part)
    floor_mesh = float(part.bounds[0][2]) - 100.0
    env = None
    for op in ops:
        e = envelope(surf, xs, ys, op, floor_mesh)
        env = e if env is None else np.minimum(env, e)
    k = max(1, int(math.ceil(dilate / grid)))
    yy, xx = np.mgrid[-k : k + 1, -k : k + 1]
    env = ndimage.maximum_filter(env, footprint=(xx * xx + yy * yy) <= k * k)
    t1 = time.time()
    v = cut.vertices
    sd = trimesh.proximity.signed_distance(part, v)
    t2 = time.time()
    ix = np.clip(np.rint((v[:, 0] - xs[0]) / grid).astype(int), 0, len(xs) - 1)
    iy = np.clip(np.rint((v[:, 1] - ys[0]) / grid).astype(int), 0, len(ys) - 1)
    ev = env[iy, ix]
    rows = np.column_stack([v, sd, ev])
    np.savetxt(sys.stdout, rows, fmt="%.4f")
    sys.stderr.write(
        f"stock_cmp: {len(v)} vertices, envelope {len(xs)}x{len(ys)} in {t1 - t0:.1f}s, "
        f"signed distance in {t2 - t1:.1f}s, watertight part={part.is_watertight} "
        f"cut={cut.is_watertight}\n"
    )


if __name__ == "__main__":
    main()
