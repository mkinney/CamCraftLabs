"""Writes the machinability test part cross_holes (CamCraftLabs#636) as STEP and as reader JSON,
with the Python standard library only (no CAD kernel, no network).

Our own script, built on the mesh helpers of make_parts_plain.py. It stands in for SolidCraft
headless, which this job could not run: tools/solidcraft-parts/cross_holes.json is the same part
as a SolidCraft command script. The part is a 60 x 24 x 16 block with its right third (x over 10)
stepped down to 8 mm, and three holes:
- a D8 hole along Z and a D8 hole along Y that meet with their axes crossing (two equal round
  holes meet in two ellipses, so the STEP file is exact);
- a D6 hole along Z with its axis on the wall of the step: below the step floor it is a whole
  ring, above it a half round.
The STEP file and the reader JSON come from one face list, so they agree.
Usage: make_parts_cross_holes.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import area2, axis_uv, bridge, ear_clip, fmt, key  # noqa: E402  (our own module)

SEG = 24  # mesh segments of half a turn
H = math.sqrt(0.5)
X, Y, Z = [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


class Edge:
    """A line from a to b, or the arc c + p cos(t) + q sin(t) for t from t0 to t1 (degrees)."""

    def __init__(self, a=None, b=None, c=None, p=None, q=None, t0=0.0, t1=360.0):
        self.c, self.p, self.q, self.owners, self.uses = c, p, q, [], []
        if c is None:
            self.pts = [a, b]
            self.mid = [(a[i] + b[i]) / 2 for i in range(3)]
        else:
            n = round(SEG * (t1 - t0) / 180.0)
            ts = [math.radians(t0 + (t1 - t0) * i / n) for i in range(n + 1)]
            self.pts = [[c[k] + p[k] * math.cos(t) + q[k] * math.sin(t) for k in range(3)] for t in ts]
            self.mid = self.pts[n // 2]


class Part:
    def __init__(self):
        self.faces, self.lines = [], {}

    def line(self, a, b):
        """The line edge between a and b, and True when it runs from a to b."""
        k = frozenset([key(a), key(b)])
        e = self.lines.setdefault(k, Edge(a=a, b=b))
        return e, key(e.pts[0]) == key(a)

    def face(self, rec, loops):
        for e, fw in (u for lp in loops for u in lp):
            if len(self.faces) not in e.owners:
                e.owners.append(len(self.faces))
            e.uses.append(fw)
        self.faces.append({**rec, "loops": loops})

    def plane(self, n, outer, holes=()):
        """A flat face. outer: corners [x, y, z] and (edge, forward) in order, counter-clockwise
        from outside; holes: (edge, forward) of whole circles."""
        uses, at, start = [], None, None
        for it in [*outer, None]:
            if it is None:
                first = last = start
            elif isinstance(it, tuple):
                pts = it[0].pts if it[1] else it[0].pts[::-1]
                first, last = pts[0], pts[-1]
            else:
                first = last = it
            if at is not None and key(at) != key(first):
                uses.append(self.line(at, first))
            if isinstance(it, tuple):
                uses.append(it)
            at, start = last, start or first
        loops = [uses] + [[h] for h in holes]
        uv = axis_uv(n)
        rings = []
        for lp in loops:
            rings.append([p for e, fw in lp for p in (e.pts if fw else e.pts[::-1])[:-1]])
        areas = [area2([uv(p) for p in r]) for r in rings]
        if areas[0] <= 0 or any(a >= 0 for a in areas[1:]):
            raise ValueError(f"face {len(self.faces)}: a loop runs the wrong way")
        flat = [[uv(p) for p in r] for r in rings]
        poly = bridge(flat[0], flat[1:]) if holes else flat[0]
        back = {tuple(round(c, 6) for c in uv(p)): p for r in rings for p in r}
        # The exact area: a circle or a half circle for its polygon.
        exact = areas[0] + sum(areas[1:])
        for e, fw in (u for lp in loops for u in lp):
            if e.c is not None:
                r2 = sum(c * c for c in e.p)
                turn = math.pi * (len(e.pts) - 1) / SEG
                seg = r2 / 2 * (turn - (len(e.pts) - 1) * math.sin(math.pi / SEG))
                exact += seg if fw == (sum(a * b for a, b in zip(cross(e.p, e.q), n)) > 0) else -seg
        self.face({"kind": "plane", "normal": n, "origin": rings[0][0], "area": exact,
                   "verts": [back[tuple(round(c, 6) for c in q)] for q in poly], "tris": ear_clip(poly)}, loops)

    def bore(self, o, axis, r, area, low, seam, high, bands):
        """The wall of a hole round `axis` through o. low and high: the (edge, forward) uses that
        bound it, both counter-clockwise about the axis and starting at the seam; bands: pairs of
        point lists that the mesh joins."""
        verts, tris = [], []
        for a, b in bands:
            k, n = len(verts), len(a)
            verts += a + b
            for i in range(n - 1):
                # Turned to face the axis.
                tris += [(k + i, k + n + i + 1, k + i + 1), (k + i, k + n + i, k + n + i + 1)]
        tris = [t for t in tris if len({key(verts[i]) for i in t}) == 3]
        loop = [(e, not fw) for e, fw in reversed(low)] + [(seam, True)] + high + [(seam, False)]
        self.face({"kind": "cylinder", "normal": X, "origin": o, "axis": axis, "radius": r, "concave": True,
                   "area": area, "verts": verts, "tris": tris}, [loop])

    def edges(self):
        seen = []
        for f in self.faces:
            for e, _ in (u for lp in f["loops"] for u in lp):
                if e not in seen:
                    seen.append(e)
        return seen

    def check(self):
        for e in self.edges():
            if sorted(e.uses) != [False, True]:
                raise ValueError(f"edge {e.pts[0]} to {e.pts[-1]} is not used once each way: {e.uses}")

    def volume(self):
        v = 0.0
        for f in self.faces:
            for t in f["tris"]:
                p, q, s = (f["verts"][i] for i in t)
                v += sum(a * b for a, b in zip(p, cross(q, s))) / 6
        return v

    def brep_json(self, volume):
        faces = []
        for i, f in enumerate(self.faces):
            ids, verts = {}, []
            for p in f["verts"]:
                if key(p) not in ids:
                    ids[key(p)] = len(verts)
                    verts.append(p)
            rec = {"id": i, **{k: f[k] for k in ("kind", "area", "normal", "origin", "axis", "radius", "concave") if k in f}}
            rec.update({"vertices": verts, "triangles": [[ids[key(f["verts"][v])] for v in t] for t in f["tris"]]})
            faces.append(rec)
        edges = [{"faces": e.owners, "line": e.c is None, "a": e.pts[0], "b": e.pts[-1], "mid": e.mid}
                 for e in self.edges() if len(e.owners) == 2]
        pts = [p for f in self.faces for p in f["verts"]]
        box = {"min": [min(p[k] for p in pts) for k in range(3)], "max": [max(p[k] for p in pts) for k in range(3)]}
        return {"units": "mm", "deflection": 0.05, "volume": volume, "bbox": box, "faces": faces, "edges": edges}

    def step(self, name):
        out, memo = [], {}

        def add(text):
            out.append(f"#{len(out) + 1} = {text};")
            return f"#{len(out)}"

        def once(text):
            if text not in memo:
                memo[text] = add(text)
            return memo[text]

        def triple(kind, p):
            return once(f"{kind}('',({fmt(p[0])},{fmt(p[1])},{fmt(p[2])}))")

        def vertex(p):
            return once(f"VERTEX_POINT('',{triple('CARTESIAN_POINT', p)})")

        def unit(v):
            n = math.sqrt(sum(c * c for c in v))
            return [c / n for c in v], n

        def placement(o, z, x):
            return add(f"AXIS2_PLACEMENT_3D('',{triple('CARTESIAN_POINT', o)},{triple('DIRECTION', z)},{triple('DIRECTION', x)})")

        for text in ("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#2)",
                     "APPLICATION_CONTEXT('core data for automotive mechanical design processes')",
                     "SHAPE_DEFINITION_REPRESENTATION(#4,#10)", "PRODUCT_DEFINITION_SHAPE('','',#5)",
                     "PRODUCT_DEFINITION('design','',#6,#9)", "PRODUCT_DEFINITION_FORMATION('','',#7)",
                     f"PRODUCT('{name}','{name}','',(#8))", "PRODUCT_CONTEXT('',#2,'mechanical')",
                     "PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design')",
                     "ADVANCED_BREP_SHAPE_REPRESENTATION('',(),())",  # #10, filled in at the end
                     "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )",
                     "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )",
                     "( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )",
                     "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#11,'distance_accuracy_value','confusion accuracy')",
                     "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#14)) "
                     "GLOBAL_UNIT_ASSIGNED_CONTEXT((#11,#12,#13)) "
                     "REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') )"):
            add(text)
        origin = placement([0.0, 0.0, 0.0], Z, X)
        curves = {}

        def curve(e):
            if id(e) in curves:
                return curves[id(e)]
            a, b = e.pts[0], e.pts[-1]
            if e.c is None:
                d, _ = unit([b[i] - a[i] for i in range(3)])
                text = f"LINE('',{triple('CARTESIAN_POINT', a)},{add(f'''VECTOR('',{triple('DIRECTION', d)},1.0)''')})"
            else:
                (p, rp), (q, rq) = unit(e.p), unit(e.q)
                if abs(rp - rq) < 1e-9:
                    text = f"CIRCLE('',{placement(e.c, cross(p, q), p)},{fmt(rp)})"
                else:  # the long half axis is q: the curve turns from q to -p as from p to q
                    text = f"ELLIPSE('',{placement(e.c, cross(p, q), q)},{fmt(rq)},{fmt(rp)})"
            curves[id(e)] = add(f"EDGE_CURVE('',{vertex(a)},{vertex(b)},{add(text)},.T.)")
            return curves[id(e)]

        faces = []
        for f in self.faces:
            bounds = []
            for i, lp in enumerate(f["loops"]):
                uses = [add(f"ORIENTED_EDGE('',*,*,{curve(e)},{'.T.' if fw else '.F.'})") for e, fw in lp]
                loop = add(f"EDGE_LOOP('',({','.join(uses)}))")
                bounds.append(add(f"{'FACE_BOUND' if i else 'FACE_OUTER_BOUND'}('',{loop},.T.)"))
            if f["kind"] == "plane":
                n = f["normal"]
                surf, sense = add(f"PLANE('',{placement(f['origin'], n, X if abs(n[0]) < 0.5 else Z)})"), ".T."
            else:
                surf, sense = add(f"CYLINDRICAL_SURFACE('',{placement(f['origin'], f['axis'], X)},{fmt(f['radius'])})"), ".F."
            faces.append(add(f"ADVANCED_FACE('',({','.join(bounds)}),{surf},{sense})"))
        solid = add(f"MANIFOLD_SOLID_BREP('{name}',{add(f'''CLOSED_SHELL('',({','.join(faces)}))''')})")
        out[9] = f"#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',({origin},{solid}),#15);"
        head = ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('machinability test part'),'2;1');\n"
                f"FILE_NAME('{name}.step','2026-01-01T00:00:00',(''),(''),'make_parts_plain','make_parts_plain','');\n"
                "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n")
        return head + "\n".join(out) + "\nENDSEC;\nEND-ISO-10303-21;\n"


def scaled(v, k):
    return [c * k for c in v]


def cross_holes():
    s = Part()
    x0, xs, x1, y0, y1, zf, zt = -30.0, 10.0, 30.0, -12.0, 12.0, 8.0, 16.0
    # The two D8 holes: centre c, where their axes cross. The ellipse halves run from +X to -X
    # (a, d) and back (b, e); a and b bound the upper half of the Z hole, d and e the lower.
    r, c = 4.0, [-12.0, 0.0, 8.0]
    px = scaled(X, r)
    rising, falling = [0.0, r, r], [0.0, r, -r]
    a, b = Edge(c=c, p=px, q=rising, t1=180.0), Edge(c=c, p=px, q=falling, t0=180.0)
    d, e = Edge(c=c, p=px, q=falling, t1=180.0), Edge(c=c, p=px, q=rising, t0=180.0)
    v = a.pts[0]

    def ring(centre, q, p=px):
        return Edge(c=centre, p=p, q=q)

    z_low, z_top = ring([c[0], 0.0, 0.0], scaled(Y, r)), ring([c[0], 0.0, zt], scaled(Y, r))
    down = [0.0, 0.0, -r]  # counter-clockwise about +Y: from +X to -Z
    y_low, y_high = ring([c[0], y0, c[2]], down), ring([c[0], y1, c[2]], down)
    # Each half of a hole wall: 2 pi r times its length, less the 4 r^2 that the other hole takes.
    half_z, half_y = 2 * math.pi * r * 8.0 - 4 * r * r, 2 * math.pi * r * 12.0 - 4 * r * r
    up, low = a.pts + b.pts[1:], d.pts + e.pts[1:]
    right, left = d.pts + a.pts[::-1][1:], e.pts[::-1] + b.pts[1:]

    def seam(q):
        return Edge(a=v, b=q)

    def seam_to(q):
        return Edge(a=q, b=v)

    s.bore(c, Z, r, half_z, [(a, True), (b, True)], seam(z_top.pts[0]), [(z_top, True)], [(up, z_top.pts)])
    s.bore(c, Z, r, half_z, [(z_low, True)], seam_to(z_low.pts[0]), [(d, True), (e, True)], [(z_low.pts, low)])
    s.bore(c, Y, r, half_y, [(d, True), (a, False)], seam(y_high.pts[0]), [(y_high, True)], [(right, y_high.pts)])
    s.bore(c, Y, r, half_y, [(y_low, True)], seam_to(y_low.pts[0]), [(e, False), (b, True)], [(y_low.pts, left)])
    # The D6 hole: its axis is on the step wall x = 10; its seam is at +Y, on the wall.
    q = 3.0
    py, qx = scaled(Y, q), scaled(X, -q)

    def turn(z, t0, t1):
        return Edge(c=[xs, 0.0, z], p=py, q=qx, t0=t0, t1=t1)

    bottom, top, floor = turn(0.0, 0.0, 360.0), turn(zt, 0.0, 180.0), turn(zf, 180.0, 360.0)
    behind = turn(zf, 0.0, 180.0)  # mesh points only: no edge of the part
    p_up, p_down = s.line([xs, q, zf], [xs, q, zt]), s.line([xs, -q, zt], [xs, -q, zf])
    s.bore([xs, 0.0, 0.0], Z, q, 2 * math.pi * q * zf + math.pi * q * (zt - zf), [(bottom, True)],
           Edge(a=[xs, q, 0.0], b=[xs, q, zf]), [p_up, (top, True), p_down, (floor, True)],
           [(bottom.pts, behind.pts + floor.pts[1:]), (behind.pts, top.pts)])
    s.plane([0.0, 0.0, -1.0], [[x0, y0, 0.0], [x0, y1, 0.0], [x1, y1, 0.0], [x1, y0, 0.0]],
            [(z_low, True), (bottom, True)])
    s.plane(Z, [[x0, y0, zt], [xs, y0, zt], (top, False), [xs, y1, zt], [x0, y1, zt]], [(z_top, False)])
    s.plane(Z, [[xs, y0, zf], [x1, y0, zf], [x1, y1, zf], [xs, y1, zf], (floor, False)])
    s.plane(X, [[xs, y0, zf], [xs, -q, zf], [xs, -q, zt], [xs, y0, zt]])
    s.plane(X, [[xs, q, zf], [xs, y1, zf], [xs, y1, zt], [xs, q, zt]])
    s.plane(X, [[x1, y0, 0.0], [x1, y1, 0.0], [x1, y1, zf], [x1, y0, zf]])
    s.plane([-1.0, 0.0, 0.0], [[x0, y0, 0.0], [x0, y0, zt], [x0, y1, zt], [x0, y1, 0.0]])
    step = [(x0, 0.0), (x1, 0.0), (x1, zf), (xs, zf), (xs, zt), (x0, zt)]
    s.plane([0.0, -1.0, 0.0], [[x, y0, z] for x, z in step], [(y_low, True)])
    s.plane(Y, [[x, y1, z] for x, z in reversed(step)], [(y_high, False)])
    volume = 800.0 * 24.0 - math.pi * r * r * (16.0 + 24.0) + 16.0 * r**3 / 3 - math.pi * q * q * (zf + 4.0)
    return s, volume


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    solid, volume = cross_holes()
    solid.check()
    got = solid.volume()
    if abs(got - volume) > 2e-3 * volume:
        print(f"cross_holes: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
        return 1
    with open(os.path.join(out, "cross_holes.step"), "w") as f:
        f.write(solid.step("cross_holes"))
    with open(os.path.join(out, "cross_holes.brep.json"), "w") as f:
        json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
