"""Writes the machinability test parts of CamCraftLabs#97 (small features, thin tube) as STEP
and as reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script. It stands in for SolidCraft headless and for make_parts.py (OpenCascade) when
neither is on the machine. The STEP file and the reader JSON come from one face list, so they agree.
The CI lane reads the STEP files through the real reader and checks the findings and the face,
edge and volume counts against the stored JSON.
Usage: make_parts_plain.py <out_dir>
"""

import json
import math
import os
import sys

N = 48  # segments of a full circle in the mesh
TWO_PI = 2 * math.pi


def key(p):
    return tuple(round(c + 0.0, 6) for c in p)


def fmt(x):
    s = f"{x + 0.0:.9f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def tilted_u(n):
    """A unit vector square to the unit normal n, for a plane that is not square to an axis."""
    r = [1.0, 0.0, 0.0] if abs(n[0]) < 0.9 else [0.0, 1.0, 0.0]
    u = [r[i] - sum(r[j] * n[j] for j in range(3)) * n[i] for i in range(3)]
    return [c / math.sqrt(sum(x * x for x in u)) for c in u]


def axis_uv(n):
    """Map a point to (u, v) with u x v along the face normal n (along one axis, or tilted)."""
    k = max(range(3), key=lambda i: abs(n[i]))
    if abs(n[k]) < 1 - 1e-12:
        u = tilted_u(n)
        v = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]]
        return lambda p: (sum(p[i] * u[i] for i in range(3)), sum(p[i] * v[i] for i in range(3)))
    sign = 1 if n[k] > 0 else -1
    a, b = [(1, 2), (2, 0), (0, 1)][k]  # (a, b) is right-handed with k
    return lambda p: (p[a], p[b] * sign)


def area2(poly):
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2


def cross2(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def seg_cross(p, q, r, s):
    d1, d2 = cross2(p, q, r), cross2(p, q, s)
    d3, d4 = cross2(r, s, p), cross2(r, s, q)
    return d1 * d2 < -1e-12 and d3 * d4 < -1e-12


def inside(p, a, b, c):
    return cross2(a, b, p) >= -1e-9 and cross2(b, c, p) >= -1e-9 and cross2(c, a, p) >= -1e-9


def bridge(outer, holes):
    """One simple polygon from an outer loop (counter-clockwise) and hole loops (clockwise)."""
    poly = list(outer)
    for h in sorted(holes, key=lambda h: -max(p[0] for p in h)):
        hi = max(range(len(h)), key=lambda i: h[i][0])
        edges = [(poly[i], poly[(i + 1) % len(poly)]) for i in range(len(poly))]
        for g in holes:
            edges += [(g[i], g[(i + 1) % len(g)]) for i in range(len(g))]
        order = sorted(range(len(poly)), key=lambda i: math.dist(poly[i], h[hi]))
        for oi in order:
            if not any(seg_cross(poly[oi], h[hi], e[0], e[1]) for e in edges):
                ring = h[hi:] + h[:hi] + [h[hi]]
                poly = poly[: oi + 1] + ring + [poly[oi]] + poly[oi + 1 :]
                break
        else:
            raise ValueError("no bridge to a hole")
    return poly


def ear_clip(poly):
    idx = list(range(len(poly)))
    tris = []
    while len(idx) > 3:
        n = len(idx)
        for i in range(n):
            a, b, c = idx[i - 1], idx[i], idx[(i + 1) % n]
            if cross2(poly[a], poly[b], poly[c]) <= 1e-12:
                continue
            if any(inside(poly[p], poly[a], poly[b], poly[c]) for p in idx if poly[p] not in (poly[a], poly[b], poly[c])):
                continue
            tris.append((a, b, c))
            idx.pop(i)
            break
        else:
            flat = [i for i in range(n) if abs(cross2(poly[idx[i - 1]], poly[idx[i]], poly[idx[(i + 1) % n]])) <= 1e-12]
            if not flat:
                raise ValueError("ear clipping stalled")
            idx.pop(flat[0])
    tris.append(tuple(idx))
    return tris


class Solid:
    def __init__(self):
        self.faces = []  # dicts: kind, uses (list of loops), mesh, area, ...
        self.edges = {}  # key -> dict(kind, a, b, owners, uses)

    def edge(self, k, kind, a, b, mid, face, forward):
        e = self.edges.setdefault(k, {"kind": kind, "a": a, "b": b, "mid": mid, "owners": [], "uses": []})
        if face not in e["owners"]:
            e["owners"].append(face)
        e["uses"].append(forward)

    def line_use(self, face, p, q):
        k = ("L", frozenset([key(p), key(q)]))
        e = self.edges.get(k)
        forward = True if e is None else key(e["a"]) == key(p)
        mid = [(p[i] + q[i]) / 2 for i in range(3)]
        self.edge(k, "line", p, q, mid, face, forward)
        return k, forward

    def circle_use(self, face, c, forward):
        k = ("C",) + key(c)
        cx, cy, z, r = c
        self.edge(k, "circle", [cx + r, cy, z], [cx + r, cy, z], [cx - r, cy, z], face, forward)
        return k, forward

    def plane(self, n, outer, holes=()):
        """A planar face with unit axis normal n. A loop is a list of 3D points or ("circle", cx, cy, z, r)."""
        fid = len(self.faces)
        uv = axis_uv(n)
        loops = []  # (is_outer, pts 3D, circle or None, forward)
        for is_outer, lp in [(True, outer)] + [(False, h) for h in holes]:
            circ = lp if lp[0] == "circle" else None
            if circ:
                _, cx, cy, z, r = circ
                pts = [[cx + r * math.cos(TWO_PI * i / N), cy + r * math.sin(TWO_PI * i / N), z] for i in range(N)]
            else:
                pts = [list(p) for p in lp]
            ccw = area2([uv(p) for p in pts]) > 0
            forward = ccw == is_outer
            if not forward:
                pts.reverse()
            loops.append((is_outer, pts, circ, forward))
        uses, outer2, holes2, area = [], None, [], 0.0
        for is_outer, pts, circ, forward in loops:
            lu = []
            if circ:
                lu.append(self.circle_use(fid, circ[1:], forward))
                a = math.pi * circ[4] ** 2
            else:
                for i in range(len(pts)):
                    lu.append(self.line_use(fid, pts[i], pts[(i + 1) % len(pts)]))
                a = abs(area2([uv(p) for p in pts]))
            area += a if is_outer else -a
            uses.append((is_outer, lu))
            if is_outer:
                outer2 = [uv(p) for p in pts]
            else:
                holes2.append([uv(p) for p in pts])
        poly = bridge(outer2, holes2) if holes2 else outer2
        pts3 = [p for _, pts, _, _ in loops for p in pts]
        lookup = {}
        for p in pts3:
            lookup.setdefault(tuple(round(c, 6) for c in uv(p)), p)
        flat3 = [lookup[tuple(round(c, 6) for c in q)] for q in poly]
        tris = ear_clip(poly)
        self.faces.append({"kind": "plane", "n": n, "origin": list(loops[0][1][0]), "uses": uses, "area": area,
                           "verts": flat3, "tris": tris})

    def cylinder(self, cx, cy, z0, z1, r, concave):
        fid = len(self.faces)
        seam0, seam1 = [cx + r, cy, z0], [cx + r, cy, z1]
        # a convex wall goes round its bottom counter-clockwise, a concave one clockwise
        bottom = self.circle_use(fid, (cx, cy, z0, r), not concave)
        up = self.line_use(fid, seam0, seam1)
        top = self.circle_use(fid, (cx, cy, z1, r), concave)
        down = self.line_use(fid, seam1, seam0)
        verts = [[cx + r * math.cos(TWO_PI * i / N), cy + r * math.sin(TWO_PI * i / N), z] for z in (z0, z1) for i in range(N)]
        tris = []
        for i in range(N):
            j = (i + 1) % N
            quad = [(i, j, N + j), (i, N + j, N + i)]
            tris += [t[::-1] for t in quad] if concave else quad
        n = [1.0, 0.0, 0.0] if concave else [-1.0, 0.0, 0.0]
        self.faces.append({"kind": "cylinder", "n": n, "origin": [cx, cy, z0], "r": r, "concave": concave,
                           "uses": [(True, [bottom, up, top, down])], "area": TWO_PI * r * (z1 - z0),
                           "verts": verts, "tris": tris})

    def mesh_volume(self):
        v = 0.0
        for f in self.faces:
            for a, b, c in f["tris"]:
                p, q, s = f["verts"][a], f["verts"][b], f["verts"][c]
                v += (p[0] * (q[1] * s[2] - q[2] * s[1]) - p[1] * (q[0] * s[2] - q[2] * s[0]) + p[2] * (q[0] * s[1] - q[1] * s[0])) / 6
        return v

    def check(self):
        for k, e in self.edges.items():
            if len(e["uses"]) != 2 or e["uses"][0] == e["uses"][1]:
                raise ValueError(f"edge {k} is not used twice in opposite directions: {e['uses']}")

    def brep_json(self, volume):
        faces = []
        for i, f in enumerate(self.faces):
            ids = {}
            verts = []
            tris = []
            for t in f["tris"]:
                row = []
                for vi in t:
                    p = tuple(f["verts"][vi])
                    if p not in ids:
                        ids[p] = len(verts)
                        verts.append(list(p))
                    row.append(ids[p])
                tris.append(row)
            rec = {"id": i, "kind": f["kind"], "area": f["area"], "normal": f["n"], "origin": f["origin"]}
            if f["kind"] == "cylinder":
                rec.update({"axis": [0.0, 0.0, 1.0], "radius": f["r"], "concave": f["concave"]})
            rec.update({"vertices": verts, "triangles": tris})
            faces.append(rec)
        edges = [{"faces": e["owners"], "line": e["kind"] == "line", "a": e["a"], "b": e["b"], "mid": e["mid"]}
                 for e in self.edges.values() if len(e["owners"]) == 2]
        allv = [p for f in self.faces for p in f["verts"]]
        lo = [min(p[k] for p in allv) for k in range(3)]
        hi = [max(p[k] for p in allv) for k in range(3)]
        return {"units": "mm", "deflection": 0.05, "volume": volume, "bbox": {"min": lo, "max": hi},
                "faces": faces, "edges": edges}

    def step(self, name):
        out, memo = [], {}

        def add(text):
            out.append(f"#{len(out) + 1} = {text};")
            return f"#{len(out)}"

        def once(k, text):
            if k not in memo:
                memo[k] = add(text)
            return memo[k]

        def point(p):
            return once(("P", key(p)), f"CARTESIAN_POINT('',({fmt(p[0])},{fmt(p[1])},{fmt(p[2])}))")

        def direction(d):
            return once(("D", key(d)), f"DIRECTION('',({fmt(d[0])},{fmt(d[1])},{fmt(d[2])}))")

        def vertex(p):
            return once(("V", key(p)), f"VERTEX_POINT('',{point(p)})")

        def placement(o, z, x):
            return add(f"AXIS2_PLACEMENT_3D('',{point(o)},{direction(z)},{direction(x)})")

        # fixed head: product structure and units
        add("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#2)")
        add("APPLICATION_CONTEXT('core data for automotive mechanical design processes')")
        add("SHAPE_DEFINITION_REPRESENTATION(#4,#10)")
        add("PRODUCT_DEFINITION_SHAPE('','',#5)")
        add("PRODUCT_DEFINITION('design','',#6,#9)")
        add("PRODUCT_DEFINITION_FORMATION('','',#7)")
        add(f"PRODUCT('{name}','{name}','',(#8))")
        add("PRODUCT_CONTEXT('',#2,'mechanical')")
        add("PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design')")
        add("ADVANCED_BREP_SHAPE_REPRESENTATION('',(),())")  # #10, filled in at the end
        origin = placement([0, 0, 0], [0, 0, 1], [1, 0, 0])
        unit_len = add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )")
        unit_ang = add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )")
        unit_sol = add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
        unc = add(f"UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),{unit_len},'distance_accuracy_value','confusion accuracy')")
        ctx = add(f"( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(({unc})) "
                  f"GLOBAL_UNIT_ASSIGNED_CONTEXT(({unit_len},{unit_ang},{unit_sol})) "
                  "REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') )")
        curves = {}

        def edge_curve(k):
            if k in curves:
                return curves[k]
            e = self.edges[k]
            if e["kind"] == "line":
                a, b = e["a"], e["b"]
                d = [b[i] - a[i] for i in range(3)]
                length = math.sqrt(sum(c * c for c in d))
                vec = add(f"VECTOR('',{direction([c / length for c in d])},1.0)")
                line = add(f"LINE('',{point(a)},{vec})")
                curves[k] = add(f"EDGE_CURVE('',{vertex(a)},{vertex(b)},{line},.T.)")
            else:
                cx, cy, z, r = k[1:]
                circle = add(f"CIRCLE('',{placement([cx, cy, z], [0, 0, 1], [1, 0, 0])},{fmt(r)})")
                v = vertex(e["a"])
                curves[k] = add(f"EDGE_CURVE('',{v},{v},{circle},.T.)")
            return curves[k]

        faces = []
        for f in self.faces:
            bounds = []
            for is_outer, lu in f["uses"]:
                oes = [add(f"ORIENTED_EDGE('',*,*,{edge_curve(k)},{'.T.' if fw else '.F.'})") for k, fw in lu]
                loop = add(f"EDGE_LOOP('',({','.join(oes)}))")
                bounds.append(add(f"{'FACE_OUTER_BOUND' if is_outer else 'FACE_BOUND'}('',{loop},.T.)"))
            if f["kind"] == "plane":
                n = f["n"]
                ref = tilted_u(n) if max(abs(c) for c in n) < 1 - 1e-12 else [0, 0, 1] if abs(n[2]) < 0.5 else [1, 0, 0]
                surf = add(f"PLANE('',{placement(f['origin'], n, ref)})")
                sense = ".T."
            else:
                surf = add(f"CYLINDRICAL_SURFACE('',{placement(f['origin'], [0, 0, 1], [1, 0, 0])},{fmt(f['r'])})")
                sense = ".F." if f["concave"] else ".T."
            faces.append(add(f"ADVANCED_FACE('',({','.join(bounds)}),{surf},{sense})"))
        shell = add(f"CLOSED_SHELL('',({','.join(faces)}))")
        solid = add(f"MANIFOLD_SOLID_BREP('{name}',{shell})")
        out[9] = f"#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',({origin},{solid}),{ctx});"
        head = ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('machinability test part'),'2;1');\n"
                f"FILE_NAME('{name}.step','2026-01-01T00:00:00',(''),(''),'make_parts_plain','make_parts_plain','');\n"
                "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n")
        return head + "\n".join(out) + "\nENDSEC;\nEND-ISO-10303-21;\n"


def small_features():
    """Block 60 x 40 x 10 mm with three engraved features, each 0.6 mm wide and 0.4 mm deep: two
    lines that run across the whole top and one closed slot, 30 mm long."""
    s = Solid()
    x0, x1, y0, y1, z0, z1, zf = -30.0, 30.0, -20.0, 20.0, 0.0, 10.0, 9.6
    g1 = (-10.3, -9.7)
    g2 = (-0.3, 0.3)
    sl = (-15.0, 15.0, 9.7, 10.3)

    def rect(y_a, y_b, z):
        return [[x0, y_a, z], [x1, y_a, z], [x1, y_b, z], [x0, y_b, z]]

    up, down = [0, 0, 1], [0, 0, -1]
    s.plane(up, rect(y0, g1[0], z1))
    s.plane(up, rect(g1[1], g2[0], z1))
    slot_top = [[sl[0], sl[2], z1], [sl[1], sl[2], z1], [sl[1], sl[3], z1], [sl[0], sl[3], z1]]
    s.plane(up, rect(g2[1], y1, z1), [slot_top])
    s.plane(up, rect(*g1, zf))
    s.plane(up, rect(*g2, zf))
    s.plane(up, [[sl[0], sl[2], zf], [sl[1], sl[2], zf], [sl[1], sl[3], zf], [sl[0], sl[3], zf]])
    for g in (g1, g2):  # walls of the through lines: the void is between them
        s.plane([0, 1, 0], [[x0, g[0], zf], [x1, g[0], zf], [x1, g[0], z1], [x0, g[0], z1]])
        s.plane([0, -1, 0], [[x0, g[1], zf], [x1, g[1], zf], [x1, g[1], z1], [x0, g[1], z1]])
    s.plane([0, 1, 0], [[sl[0], sl[2], zf], [sl[1], sl[2], zf], [sl[1], sl[2], z1], [sl[0], sl[2], z1]])
    s.plane([0, -1, 0], [[sl[0], sl[3], zf], [sl[1], sl[3], zf], [sl[1], sl[3], z1], [sl[0], sl[3], z1]])
    s.plane([1, 0, 0], [[sl[0], sl[2], zf], [sl[0], sl[3], zf], [sl[0], sl[3], z1], [sl[0], sl[2], z1]])
    s.plane([-1, 0, 0], [[sl[1], sl[2], zf], [sl[1], sl[3], zf], [sl[1], sl[3], z1], [sl[1], sl[2], z1]])
    notched = [(y0, z0), (y1, z0), (y1, z1), (g2[1], z1), (g2[1], zf), (g2[0], zf), (g2[0], z1),
               (g1[1], z1), (g1[1], zf), (g1[0], zf), (g1[0], z1), (y0, z1)]
    s.plane([-1, 0, 0], [[x0, y, z] for y, z in notched])
    s.plane([1, 0, 0], [[x1, y, z] for y, z in notched])
    s.plane([0, -1, 0], [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]])
    s.plane([0, 1, 0], [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]])
    s.plane(down, rect(y0, y1, z0))
    cut = 60 * 0.6 * 0.4 * 2 + 30 * 0.6 * 0.4
    return s, 60 * 40 * 10 - cut


def thin_tube():
    """Plate 60 x 40 x 8 mm with a tube on it: outer R8, inner R7.5 (a 0.5 mm wall), 20 mm free
    height; the bore goes through the plate."""
    s = Solid()
    x0, x1, y0, y1, ro, ri, zp, zt = -30.0, 30.0, -20.0, 20.0, 8.0, 7.5, 8.0, 28.0
    s.plane([0, 0, -1], [[x0, y0, 0], [x1, y0, 0], [x1, y1, 0], [x0, y1, 0]], [("circle", 0.0, 0.0, 0.0, ri)])
    s.plane([0, 0, 1], [[x0, y0, zp], [x1, y0, zp], [x1, y1, zp], [x0, y1, zp]], [("circle", 0.0, 0.0, zp, ro)])
    s.plane([0, -1, 0], [[x0, y0, 0], [x1, y0, 0], [x1, y0, zp], [x0, y0, zp]])
    s.plane([0, 1, 0], [[x0, y1, 0], [x1, y1, 0], [x1, y1, zp], [x0, y1, zp]])
    s.plane([-1, 0, 0], [[x0, y0, 0], [x0, y1, 0], [x0, y1, zp], [x0, y0, zp]])
    s.plane([1, 0, 0], [[x1, y0, 0], [x1, y1, 0], [x1, y1, zp], [x1, y0, zp]])
    s.cylinder(0.0, 0.0, zp, zt, ro, concave=False)
    s.plane([0, 0, 1], ("circle", 0.0, 0.0, zt, ro), [("circle", 0.0, 0.0, zt, ri)])
    s.cylinder(0.0, 0.0, 0.0, zt, ri, concave=True)
    volume = 60 * 40 * zp - math.pi * ri**2 * zp + math.pi * (ro**2 - ri**2) * (zt - zp)
    return s, volume


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in (("small_features", small_features), ("thin_tube", thin_tube)):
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
