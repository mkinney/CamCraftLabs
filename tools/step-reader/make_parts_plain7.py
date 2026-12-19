"""Writes the bent-sheet test parts of CamCraftLabs#641 (MACH-SHEET-HOLE) as STEP and as reader
JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, on the helpers of make_parts_plain.py. A part is flat legs joined by bends along
Z. Each leg is a set of loops of lines and arcs in its own (u, z) plane, u from the bend's tangent
line, so a hole, a window, a tab or a corner radius is one loop or one item. The STEP file and
the reader JSON come from one face list, so they agree; the CI lane reads the STEP files through
the real reader and compares.
Usage: make_parts_plain7.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import area2, axis_uv, ear_clip, fmt, key, seg_cross  # noqa: E402  (our own module)

T, R, LZ = 1.5, 1.5, 40.0  # sheet, inside bend radius, length along the bends
STEP_DEG = 7.5  # mesh segment of an arc, in degrees


def add3(*vs):
    return [sum(c) + 0.0 for c in zip(*vs)]


def mul(v, k):
    return [c * k + 0.0 for c in v]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def bridge(outer, holes):
    """One simple polygon from an outer loop (counter-clockwise) and hole loops (clockwise). Unlike
    the one of make_parts_plain.py, a bridge never starts at a point that has one already and never
    runs through another point, so holes in a row do not stop the ear clipping."""
    poly, left = list(outer), list(holes)

    def clear(p, q):
        rings = [poly, *left]
        if any(seg_cross(p, q, g[i - 1], g[i]) for g in rings for i in range(len(g))):
            return False
        d = math.dist(p, q)
        return all(v in (p, q) or math.dist(p, v) + math.dist(v, q) > d + 1e-9 for g in rings for v in g)

    while left:
        found = min(((math.dist(p, q), i, g, j) for g, h in enumerate(left) for j, q in enumerate(h)
                     for i, p in enumerate(poly) if poly.count(p) == 1 and clear(p, q)), default=None)
        if found is None:
            raise ValueError("no bridge to a hole")
        _, i, g, j = found
        h = left.pop(g)
        poly = poly[: i + 1] + h[j:] + h[: j + 1] + poly[i:]
    return poly


class Arc:
    """An arc round `c` from a0 to a1 degrees (a0 < a1), counter-clockwise about `axis`, 0 along `x`."""

    def __init__(self, c, axis, x, r, a0, a1):
        self.c, self.axis, self.x, self.r, self.a0, self.a1 = c, axis, x, r, a0, a1
        y = cross(axis, x)
        n = 2 * max(1, round((a1 - a0) / STEP_DEG / 2))
        turn = [math.radians(a0 + (a1 - a0) * i / n) for i in range(n + 1)]
        self.pts = [add3(c, mul(x, r * math.cos(t)), mul(y, r * math.sin(t))) for t in turn]


class Line:
    def __init__(self, p, q):
        self.pts = [p, q]


class Solid:
    def __init__(self):
        self.faces, self.edges, self.volume = [], {}, 0.0

    def use(self, face, e, forward):
        """Uses edge e in a face; the first use stores it, a later one finds it by its points."""
        mid = e.pts[len(e.pts) // 2] if len(e.pts) > 2 else mul(add3(*e.pts), 0.5)
        k = (frozenset([key(e.pts[0]), key(e.pts[-1])]), key(mid))
        rec = self.edges.setdefault(k, {"e": e, "mid": mid, "owners": [], "uses": []})
        if key(rec["e"].pts[0]) != key(e.pts[0]):
            forward = not forward
        rec["owners"].append(face)
        rec["uses"].append(forward)
        return k, forward

    def plane(self, n, loops, area):
        """A planar face. A loop is (edge, forward) pairs, head to tail; loop 0 is the outer one."""
        fid, uv = len(self.faces), axis_uv(n)
        uses, rings = [], []
        for i, loop in enumerate(loops):
            pts = [p for e, fw in loop for p in (e.pts if fw else e.pts[::-1])[:-1]]
            if (area2([uv(p) for p in pts]) > 0) != (i == 0):
                pts.reverse()
                loop = [(e, not fw) for e, fw in reversed(loop)]
            uses.append([self.use(fid, e, fw) for e, fw in loop])
            rings.append(pts)
        flat = [[uv(p) for p in r] for r in rings]
        poly = bridge(flat[0], flat[1:]) if flat[1:] else flat[0]
        back = {key([*uv(p), 0.0]): p for r in rings for p in r}
        verts = [back[key([*q, 0.0])] for q in poly]
        self.faces.append({"kind": "plane", "n": n, "origin": rings[0][0], "uses": uses, "area": area,
                           "verts": verts, "tris": ear_clip(poly)})

    def patch(self, a, b, concave):
        """The cylinder face between arc a and the same arc b, moved along the axis."""
        fid, n, verts = len(self.faces), len(a.pts), a.pts + b.pts
        # round a, then towards b: the normal of that turn is radial when b lies along +axis
        out = (dot(add3(b.c, mul(a.c, -1)), a.axis) > 0) != concave
        loop = [(a, True), (Line(a.pts[-1], b.pts[-1]), True), (b, False), (Line(b.pts[0], a.pts[0]), True)]
        if not out:
            loop = [(e, not f) for e, f in reversed(loop)]
        tris = []
        for i in range(n - 1):
            quad = [(i, i + 1, n + i + 1), (i, n + i + 1, n + i)]
            tris += quad if out else [t[::-1] for t in quad]
        radial = mul(add3(a.pts[n // 2], mul(a.c, -1)), 1 / a.r)
        area = a.r * math.radians(a.a1 - a.a0) * math.dist(a.c, b.c)
        self.faces.append({"kind": "cylinder", "n": mul(radial, -1) if concave else radial, "origin": a.c,
                           "axis": a.axis, "x": a.x, "r": a.r, "concave": concave, "area": area,
                           "uses": [[self.use(fid, e, f) for e, f in loop]], "verts": verts, "tris": tris})

    def mesh_volume(self):
        return sum(dot(f["verts"][a], cross(f["verts"][b], f["verts"][c])) / 6
                   for f in self.faces for a, b, c in f["tris"])

    def check(self):
        for k, e in self.edges.items():
            if len(e["uses"]) != 2 or e["uses"][0] == e["uses"][1]:
                raise ValueError(f"edge {k} is not used twice in opposite directions: {e['uses']}")

    def brep_json(self):
        faces = []
        for i, f in enumerate(self.faces):
            ids, verts, tris = {}, [], []
            for t in f["tris"]:
                for p in (f["verts"][v] for v in t):
                    if key(p) not in ids:
                        ids[key(p)] = len(verts)
                        verts.append(p)
                tris.append([ids[key(f["verts"][v])] for v in t])
            rec = {"id": i, "kind": f["kind"], "area": f["area"], "normal": f["n"], "origin": f["origin"]}
            if f["kind"] == "cylinder":
                rec.update({"axis": f["axis"], "radius": f["r"], "concave": f["concave"]})
            rec.update({"vertices": verts, "triangles": tris})
            faces.append(rec)
        edges = [{"faces": e["owners"], "line": isinstance(e["e"], Line), "a": e["e"].pts[0],
                  "b": e["e"].pts[-1], "mid": e["mid"]} for e in self.edges.values()]
        every = [p for f in self.faces for p in f["verts"]]
        box = {"min": [min(p[k] for p in every) for k in range(3)],
               "max": [max(p[k] for p in every) for k in range(3)]}
        return {"units": "mm", "deflection": 0.05, "volume": self.volume, "bbox": box, "faces": faces, "edges": edges}

    def step(self, name):
        out, memo = [], {}

        def add(text):
            out.append(f"#{len(out) + 1} = {text};")
            return f"#{len(out)}"

        def once(k, text):
            if k not in memo:
                memo[k] = add(text)
            return memo[k]

        def xyz(p):
            return ",".join(fmt(c) for c in p)

        def point(p):
            return once(("P", key(p)), f"CARTESIAN_POINT('',({xyz(p)}))")

        def direction(d):
            return once(("D", key(d)), f"DIRECTION('',({xyz(d)}))")

        def vertex(p):
            return once(("V", key(p)), f"VERTEX_POINT('',{point(p)})")

        def placement(o, z, x):
            return add(f"AXIS2_PLACEMENT_3D('',{point(o)},{direction(z)},{direction(x)})")

        for text in ("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#2)",
                     "APPLICATION_CONTEXT('core data for automotive mechanical design processes')",
                     "SHAPE_DEFINITION_REPRESENTATION(#4,#10)", "PRODUCT_DEFINITION_SHAPE('','',#5)",
                     "PRODUCT_DEFINITION('design','',#6,#9)", "PRODUCT_DEFINITION_FORMATION('','',#7)",
                     f"PRODUCT('{name}','{name}','',(#8))", "PRODUCT_CONTEXT('',#2,'mechanical')",
                     "PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design')", "filled in at the end"):
            add(text)
        origin = placement([0, 0, 0], [0, 0, 1], [1, 0, 0])
        mm = add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )")
        rad = add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )")
        sr = add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
        unc = add(f"UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),{mm},'distance_accuracy_value','confusion accuracy')")
        ctx = add(f"( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(({unc})) "
                  f"GLOBAL_UNIT_ASSIGNED_CONTEXT(({mm},{rad},{sr})) "
                  "REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') )")
        curves = {}
        for k, rec in self.edges.items():
            e = rec["e"]
            a, b = e.pts[0], e.pts[-1]
            if isinstance(e, Line):
                d = add3(b, mul(a, -1))
                vec = add(f"VECTOR('',{direction(mul(d, 1 / math.sqrt(dot(d, d))))},1.0)")
                curve = add(f"LINE('',{point(a)},{vec})")
            else:
                curve = add(f"CIRCLE('',{placement(e.c, e.axis, e.x)},{fmt(e.r)})")
            curves[k] = add(f"EDGE_CURVE('',{vertex(a)},{vertex(b)},{curve},.T.)")
        faces = []
        for f in self.faces:
            bounds = []
            for i, loop in enumerate(f["uses"]):
                oes = [add(f"ORIENTED_EDGE('',*,*,{curves[k]},{'.T.' if fw else '.F.'})") for k, fw in loop]
                ring = add(f"EDGE_LOOP('',({','.join(oes)}))")
                bounds.append(add(f"{'FACE_BOUND' if i else 'FACE_OUTER_BOUND'}('',{ring},.T.)"))
            if f["kind"] == "plane":
                ref = [0, 0, 1] if abs(f["n"][2]) < 0.5 else [1, 0, 0]
                surf = add(f"PLANE('',{placement(f['origin'], f['n'], ref)})")
            else:
                surf = add(f"CYLINDRICAL_SURFACE('',{placement(f['origin'], f['axis'], f['x'])},{fmt(f['r'])})")
            sense = ".F." if f.get("concave") else ".T."
            faces.append(add(f"ADVANCED_FACE('',({','.join(bounds)}),{surf},{sense})"))
        shell = add(f"CLOSED_SHELL('',({','.join(faces)}))")
        solid = add(f"MANIFOLD_SOLID_BREP('{name}',{shell})")
        out[9] = f"#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',({origin},{solid}),{ctx});"
        head = ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('machinability test part'),'2;1');\n"
                f"FILE_NAME('{name}.step','2026-01-01T00:00:00',(''),(''),'make_parts_plain','make_parts_plain','');\n"
                "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n")
        return head + "\n".join(out) + "\nENDSEC;\nEND-ISO-10303-21;\n"


# A loop in a leg's (u, z) plane is a list of ("L", p, q, role) and ("A", centre, r, a0, a1) items,
# counter-clockwise round the outside and clockwise (a1 < a0) round a hole. The role "bend" is the
# tangent line of a bend, which has no face of its own.


def outline(points, bends=()):
    """The outside: (u, z, r) corners counter-clockwise, r the radius of a convex square corner (0:
    sharp). `bends`: the segments (corner i to i + 1) that are tangent lines of a bend."""
    n, ends, arcs = len(points), [], []
    for i, (u, z, r) in enumerate(points):
        a, b = (u - points[i - 1][0], z - points[i - 1][1]), (points[(i + 1) % n][0] - u, points[(i + 1) % n][1] - z)
        a, b = [(v[0] / math.hypot(*v), v[1] / math.hypot(*v)) for v in (a, b)]
        p, q = (u - a[0] * r, z - a[1] * r), (u + b[0] * r, z + b[1] * r)
        ends.append((p, q))
        a0 = round(math.degrees(math.atan2(-a[0], a[1]))) % 360
        arcs.append([("A", (p[0] - a[1] * r, p[1] + a[0] * r), r, a0, a0 + 90)] if r else [])
    items = []
    for i in range(n):
        items += arcs[i] + [("L", ends[i][1], ends[(i + 1) % n][0], "bend" if i in bends else "rim")]
    return items


def circle(u, z, d):
    return [("A", (u, z), d / 2, 180, 0), ("A", (u, z), d / 2, 360, 180)]


def window(u0, u1, z0, z1):
    p = [(u0, z0), (u0, z1), (u1, z1), (u1, z0)]
    return [("L", p[i], p[(i + 1) % 4], "rim") for i in range(4)]


def loop_area(items):
    a = 0.0
    for it in items:
        if it[0] == "L":
            a += (it[1][0] * it[2][1] - it[2][0] * it[1][1]) / 2
        else:
            (cu, cz), r, t0, t1 = it[1], it[2], math.radians(it[3]), math.radians(it[4])
            a += (r * r * (t1 - t0) + r * cu * (math.sin(t1) - math.sin(t0)) - r * cz * (math.cos(t1) - math.cos(t0))) / 2
    return a


def leg(s, o, u, w, loops):
    """A flat leg: `o` on the inside skin at the tangent line, `u` away from the bend, `w` from the
    inside skin to the outside one."""
    axis = cross(u, [0.0, 0.0, 1.0])  # counter-clockwise in (u, z)

    def at(p, h):
        return add3(o, mul(u, p[0]), [0.0, 0.0, p[1]], mul(w, h))

    def edge(it, h):
        if it[0] == "L":
            return Line(at(it[1], h), at(it[2], h)), True
        _, c, r, a0, a1 = it
        return Arc(at(c, h), axis, u, r, min(a0, a1), max(a0, a1)), a0 < a1

    area = sum(loop_area(lp) for lp in loops)
    s.volume += area * T
    for h, n in ((0.0, mul(w, -1.0)), (T, w)):
        s.plane(n, [[edge(it, h) for it in lp] for lp in loops], area)
    for it in (it for lp in loops for it in lp):
        if it[0] == "A":
            s.patch(edge(it, 0.0)[0], edge(it, T)[0], it[4] < it[3])
        elif it[3] == "rim":
            (pu, pz), (qu, qz) = it[1], it[2]
            m = math.hypot(qu - pu, qz - pz)
            n = add3(mul(u, (qz - pz) / m), [0.0, 0.0, (pu - qu) / m])  # right of the way round: outside
            c = [at(it[1], 0.0), at(it[2], 0.0), at(it[2], T), at(it[1], T)]
            s.plane(n, [[(Line(c[i], c[(i + 1) % 4]), True) for i in range(4)]], m * T)


def bend(s, cx, a0):
    """A 90 degree bend round (cx, 0), from angle a0, with its two flat ends."""
    def arc(r, z):
        return Arc([cx, 0.0, z], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], r, a0, a0 + 90)

    area = math.pi / 4 * ((R + T) ** 2 - R ** 2)
    s.patch(arc(R, 0.0), arc(R, LZ), True)
    s.patch(arc(R + T, 0.0), arc(R + T, LZ), False)
    for z, n in ((0.0, -1.0), (LZ, 1.0)):
        i, o = arc(R, z), arc(R + T, z)
        s.plane([0.0, 0.0, n], [[(o, True), (Line(o.pts[-1], i.pts[-1]), True), (i, False),
                                 (Line(i.pts[0], o.pts[0]), True)]], area)
    s.volume += area * LZ


def bracket(base, flange, width=None):
    """An L bracket, or with `width` a channel with the same flange on both sides. base and flange:
    the loops of each leg; the base runs to -X, the flanges up +Y."""
    s = Solid()
    leg(s, [0.0, -R, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], base)
    bend(s, 0.0, 270)
    leg(s, [R, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], flange)
    if width:
        bend(s, -width, 180)
        leg(s, [-width - R, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], flange)
    return s


def free_leg(length, r):
    return outline([(0, 0, 0), (length, 0, r), (length, LZ, r), (0, LZ, 0)], bends=(3,))


def tabbed_leg(r, tab):
    """A leg 30 mm long with a tab 10 mm long and `tab` wide on its free end."""
    z = 10 + tab
    return outline([(0, 0, 0), (30, 0, r), (30, 10, 0), (40, 10, r), (40, z, r), (30, z, 0), (30, LZ, r),
                    (0, LZ, 0)], bends=(7,))


def sheet_holes_ok():
    """Every distance exactly at its limit (t 1.5, R 1.5): a 2.25 mm wide tab, R0.8 corners, a D1.5
    hole (= t), two D5 holes 3 mm (2 t) apart and 1.5 mm (t) from the edge; in the flange a D4 hole
    2.25 mm from the tangent line, so 3.75 mm (1.5 t + R) from the inside of the base."""
    base = [tabbed_leg(0.8, 2.25), circle(15, 36, 5), circle(23, 36, 5), circle(15, 20, 1.5)]
    return bracket(base, [free_leg(25, 0.8), circle(4.25, 20, 4)])


def sheet_holes_bad():
    """Each problem once, and sharp corners: a 2 mm wide tab; in the base a D1 hole, two D5 holes
    2 mm apart and a D5 hole 1 mm from the edge; in the flange a D4 hole 2 mm from the tangent
    line."""
    base = [tabbed_leg(0, 2), circle(12, 25, 5), circle(19, 25, 5), circle(15, 36.5, 5), circle(15, 15, 1)]
    return bracket(base, [free_leg(25, 0), circle(4, 20, 4)])


def sheet_holes_channel():
    """A channel whose two flanges have the same holes on one axis: two D4 holes 2.1 mm from the
    tangent line, one of them with a relief window 1.5 mm below it. In the base a window lies between
    two D5 holes that are 2.9 mm apart."""
    flange = [free_leg(25, 2), circle(4.1, 12, 4), window(0.1, 0.6, 9, 15), circle(4.1, 28, 4)]
    base = outline([(0, 0, 0), (40, 0, 0), (40, LZ, 0), (0, LZ, 0)], bends=(1, 3))
    return bracket([base, circle(15, 20, 5), circle(22.9, 20, 5), window(18.5, 19.4, 15, 25)], flange, width=40.0)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for build in (sheet_holes_ok, sheet_holes_bad, sheet_holes_channel):
        name, solid = build.__name__, build()
        solid.check()
        got = solid.mesh_volume()
        if abs(got - solid.volume) > 3e-3 * solid.volume:
            print(f"{name}: mesh volume {got:.1f} differs from {solid.volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
