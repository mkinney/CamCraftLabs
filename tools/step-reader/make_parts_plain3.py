"""Writes the machinability test parts of CamCraftLabs#291 (edge_round) and CamCraftLabs#425
(edge_chamfer) as STEP and as reader JSON, with the Python standard library only (no CAD kernel,
no network).

Our own script, built on make_parts_plain.py (the same helpers). It stands in for SolidCraft
headless, which this job could not run: tools/solidcraft-parts/<name>.json is the same part as
a SolidCraft command script. The part is a profile in X and Z extruded along Y, so its round
edges are quarter cylinders along Y and its end faces have arcs in their outline. The STEP file
and the reader JSON come from one face list, so they agree.
Usage: make_parts_plain3.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import area2, axis_uv, ear_clip, fmt, key, tilted_u  # noqa: E402  (our own module)

SEG = 12  # mesh segments of a quarter circle
Y0, Y1 = -20.0, 20.0
# The arcs turn counter-clockwise about -Y: from +X towards +Z.
ARC_AXIS = [0.0, -1.0, 0.0]


def arc_points(c, r, t0, t1, y):
    """Points of an arc in the XZ plane at height y, centre c = (x, z), angles t0 to t1 (deg)."""
    return [[c[0] + r * math.cos(math.radians(t0 + (t1 - t0) * i / SEG)), y,
             c[1] + r * math.sin(math.radians(t0 + (t1 - t0) * i / SEG))] for i in range(SEG + 1)]


class Part:
    def __init__(self):
        self.faces = []
        self.edges = {}

    def use(self, face, k, kind, a, b, mid, forward, extra=None):
        e = self.edges.setdefault(k, {"kind": kind, "a": a, "b": b, "mid": mid, "owners": [], "uses": [],
                                      "extra": extra})
        if face not in e["owners"]:
            e["owners"].append(face)
        e["uses"].append(forward)
        return k, forward

    def line(self, face, p, q):
        k = ("L", frozenset([key(p), key(q)]))
        e = self.edges.get(k)
        forward = True if e is None else key(e["a"]) == key(p)
        return self.use(face, k, "line", p, q, [(p[i] + q[i]) / 2 for i in range(3)], forward)

    def arc(self, face, arc, forward):
        """arc: (centre (x, z), r, t0, t1, y); its edge runs from t0 to t1 (counter-clockwise about -Y)."""
        c, r, t0, t1, y = arc
        pts = arc_points(c, r, t0, t1, y)
        k = ("A", key([c[0], y, c[1]]), round(r, 6), t0, t1)
        return self.use(face, k, "arc", pts[0], pts[-1], pts[SEG // 2], forward, (c, r, y))

    def plane(self, n, loop):
        """A planar face. loop: items [x, y, z] (a corner) or ("arc", arc, forward) in order; the
        loop is turned to run counter-clockwise seen from outside."""
        fid = len(self.faces)
        uv = axis_uv(n)
        pts = []  # mesh outline
        for it in loop:
            if it[0] == "arc":
                _, a, fw = it
                p = arc_points(*a)
                pts += p if fw else p[::-1]
            else:
                pts.append(list(it))
        clean = []
        for p in pts:
            if not clean or key(clean[-1]) != key(p):
                clean.append(p)
        if key(clean[0]) == key(clean[-1]):
            clean.pop()
        if area2([uv(p) for p in clean]) < 0:
            raise ValueError(f"face {fid}: loop runs clockwise seen from outside")
        # The edges in loop order: an arc, or a line between two points that differ.
        uses, cur, start = [], None, None
        for it in loop:
            if it[0] == "arc":
                _, a, fw = it
                p = arc_points(*a)
                first, last = (p[0], p[-1]) if fw else (p[-1], p[0])
                if cur is not None and key(cur) != key(first):
                    uses.append(self.line(fid, cur, first))
                uses.append(self.arc(fid, a, fw))
                cur = last
            else:
                first = list(it)
                if cur is not None and key(cur) != key(first):
                    uses.append(self.line(fid, cur, first))
                cur = first
            if start is None:
                start = first
        if key(cur) != key(start):
            uses.append(self.line(fid, cur, start))
        poly = [uv(p) for p in clean]
        tris = ear_clip(poly)
        self.faces.append({"kind": "plane", "n": n, "origin": list(clean[0]), "uses": uses,
                           "area": abs(area2(poly)), "verts": clean, "tris": tris})

    def cylinder(self, arc0, arc1, r):
        """A convex quarter cylinder along Y between the arc at Y0 and the arc at Y1."""
        fid = len(self.faces)
        c, _, t0, t1, _ = arc0
        p0, p1 = arc_points(*arc0), arc_points(*arc1)
        uses = [self.arc(fid, arc0, False), self.line(fid, p0[0], p1[0]), self.arc(fid, arc1, True),
                self.line(fid, p1[-1], p0[-1])]
        verts = p0 + p1
        n = SEG + 1
        tris = []
        for i in range(SEG):
            for t in ((i, i + 1, n + i + 1), (i, n + i + 1, n + i)):
                tris.append(t)
        mid = math.radians((t0 + t1) / 2)
        # turn the triangles to face out (away from the axis)
        a, b, cc = verts[tris[0][0]], verts[tris[0][1]], verts[tris[0][2]]
        nrm = [(b[1] - a[1]) * (cc[2] - a[2]) - (b[2] - a[2]) * (cc[1] - a[1]),
               (b[2] - a[2]) * (cc[0] - a[0]) - (b[0] - a[0]) * (cc[2] - a[2]),
               (b[0] - a[0]) * (cc[1] - a[1]) - (b[1] - a[1]) * (cc[0] - a[0])]
        out = [math.cos(mid), 0.0, math.sin(mid)]
        if sum(nrm[i] * out[i] for i in range(3)) < 0:
            tris = [t[::-1] for t in tris]
        self.faces.append({"kind": "cylinder", "n": out, "origin": [c[0], Y0, c[1]], "r": r, "uses": uses,
                           "area": r * math.radians(t1 - t0) * (Y1 - Y0), "verts": verts, "tris": tris})

    def mesh_volume(self):
        v = 0.0
        for f in self.faces:
            for a, b, c in f["tris"]:
                p, q, s = f["verts"][a], f["verts"][b], f["verts"][c]
                v += (p[0] * (q[1] * s[2] - q[2] * s[1]) - p[1] * (q[0] * s[2] - q[2] * s[0])
                      + p[2] * (q[0] * s[1] - q[1] * s[0])) / 6
        return v

    def check(self):
        for k, e in self.edges.items():
            if len(e["uses"]) != 2 or e["uses"][0] == e["uses"][1]:
                raise ValueError(f"edge {k} is not used twice in opposite directions: {e['uses']}")

    def brep_json(self, volume):
        faces = []
        for i, f in enumerate(self.faces):
            ids, verts, tris = {}, [], []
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
                rec.update({"axis": ARC_AXIS, "radius": f["r"], "concave": False})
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
            a, b = e["a"], e["b"]
            if e["kind"] == "line":
                d = [b[i] - a[i] for i in range(3)]
                length = math.sqrt(sum(c * c for c in d))
                vec = add(f"VECTOR('',{direction([c / length for c in d])},1.0)")
                curve = add(f"LINE('',{point(a)},{vec})")
            else:
                (cx, cz), r, y = e["extra"]
                curve = add(f"CIRCLE('',{placement([cx, y, cz], ARC_AXIS, [1, 0, 0])},{fmt(r)})")
            curves[k] = add(f"EDGE_CURVE('',{vertex(a)},{vertex(b)},{curve},.T.)")
            return curves[k]

        faces = []
        for f in self.faces:
            oes = [add(f"ORIENTED_EDGE('',*,*,{edge_curve(k)},{'.T.' if fw else '.F.'})") for k, fw in f["uses"]]
            loop = add(f"EDGE_LOOP('',({','.join(oes)}))")
            bound = add(f"FACE_OUTER_BOUND('',{loop},.T.)")
            if f["kind"] == "plane":
                n = f["n"]
                ref = tilted_u(n) if max(abs(c) for c in n) < 1 - 1e-12 else [0, 0, 1] if abs(n[2]) < 0.5 else [1, 0, 0]
                surf = add(f"PLANE('',{placement(f['origin'], n, ref)})")
            else:
                surf = add(f"CYLINDRICAL_SURFACE('',{placement(f['origin'], ARC_AXIS, [1, 0, 0])},{fmt(f['r'])})")
            faces.append(add(f"ADVANCED_FACE('',({bound}),{surf},.T.)"))
        shell = add(f"CLOSED_SHELL('',({','.join(faces)}))")
        solid = add(f"MANIFOLD_SOLID_BREP('{name}',{shell})")
        out[9] = f"#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',({origin},{solid}),{ctx});"
        head = ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('machinability test part'),'2;1');\n"
                f"FILE_NAME('{name}.step','2026-01-01T00:00:00',(''),(''),'make_parts_plain','make_parts_plain','');\n"
                "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n")
        return head + "\n".join(out) + "\nENDSEC;\nEND-ISO-10303-21;\n"


def edge_round():
    """Block 60 x 40 x 20 mm, stepped down to 12 mm on its right half, with its top edges along Y
    rounded and chamfered: the left top edge R3.175 (1/8 in, a stock corner-rounding radius), the
    right top edge of the step R7 (no stock cutter), and the top of the step riser a 45 degree
    chamfer, 3 mm each way. The profile in X and Z (x right, z up), extruded from y -20 to 20."""
    s = Part()
    r1, r2, ch = 3.175, 7.0, 3.0
    c1 = (-30.0 + r1, 20.0 - r1)  # R3.175 centre
    c2 = (30.0 - r2, 12.0 - r2)  # R7 centre

    def corners(y):
        """The profile at height y, counter-clockwise in (x, z): corners and arcs."""
        return [
            [-30.0, y, 0.0], [30.0, y, 0.0],
            ("arc", (c2, r2, 0.0, 90.0, y), True),
            [0.0, y, 12.0], [0.0, y, 20.0 - ch], [-ch, y, 20.0],
            ("arc", (c1, r1, 90.0, 180.0, y), True),
        ]

    # front (y = Y0, normal -Y): counter-clockwise in (x, z) seen from -Y
    s.plane([0.0, -1.0, 0.0], corners(Y0))
    # back (y = Y1, normal +Y): the same outline the other way round
    back = []
    for it in reversed(corners(Y1)):
        back.append(("arc", it[1], False) if it[0] == "arc" else it)
    s.plane([0.0, 1.0, 0.0], back)
    s.plane([0.0, 0.0, -1.0], [[-30.0, Y0, 0.0], [-30.0, Y1, 0.0], [30.0, Y1, 0.0], [30.0, Y0, 0.0]])
    s.plane([1.0, 0.0, 0.0], [[30.0, Y0, 0.0], [30.0, Y1, 0.0], [30.0, Y1, c2[1]], [30.0, Y0, c2[1]]])
    s.cylinder((c2, r2, 0.0, 90.0, Y0), (c2, r2, 0.0, 90.0, Y1), r2)
    s.plane([0.0, 0.0, 1.0], [[c2[0], Y0, 12.0], [c2[0], Y1, 12.0], [0.0, Y1, 12.0], [0.0, Y0, 12.0]])
    s.plane([1.0, 0.0, 0.0], [[0.0, Y0, 12.0], [0.0, Y1, 12.0], [0.0, Y1, 17.0], [0.0, Y0, 17.0]])
    h = math.sqrt(0.5)
    s.plane([h, 0.0, h], [[0.0, Y0, 17.0], [0.0, Y1, 17.0], [-ch, Y1, 20.0], [-ch, Y0, 20.0]])
    s.plane([0.0, 0.0, 1.0], [[-ch, Y0, 20.0], [-ch, Y1, 20.0], [c1[0], Y1, 20.0], [c1[0], Y0, 20.0]])
    s.cylinder((c1, r1, 90.0, 180.0, Y0), (c1, r1, 90.0, 180.0, Y1), r1)
    s.plane([-1.0, 0.0, 0.0], [[-30.0, Y0, c1[1]], [-30.0, Y1, c1[1]], [-30.0, Y1, 0.0], [-30.0, Y0, 0.0]])
    area = 60 * 12 + 30 * 8 - ch * ch / 2 - (r1 * r1 + r2 * r2) * (1 - math.pi / 4)
    return s, area * (Y1 - Y0)


def edge_chamfer():
    """Block 60 x 40 x 20 mm with its two top edges along Y chamfered: the -X edge at 45 degrees,
    3 mm each way (a 90 degree chamfer mill from the top: no finding), and the +X edge at 20
    degrees to the top face, 8 mm across and 2.91 mm down (a 140 degree tool from the top, a 40
    degree tool from the side: no stock chamfer tool). The profile in X and Z, extruded along Y."""
    s = Part()
    ch, run = 3.0, 8.0
    drop = run * math.tan(math.radians(20.0))

    def corners(y):
        return [[-30.0, y, 0.0], [30.0, y, 0.0], [30.0, y, 20.0 - drop], [30.0 - run, y, 20.0],
                [-30.0 + ch, y, 20.0], [-30.0, y, 20.0 - ch]]

    s.plane([0.0, -1.0, 0.0], corners(Y0))
    s.plane([0.0, 1.0, 0.0], list(reversed(corners(Y1))))
    s.plane([0.0, 0.0, -1.0], [[-30.0, Y0, 0.0], [-30.0, Y1, 0.0], [30.0, Y1, 0.0], [30.0, Y0, 0.0]])
    s.plane([1.0, 0.0, 0.0], [[30.0, Y0, 0.0], [30.0, Y1, 0.0], [30.0, Y1, 20.0 - drop], [30.0, Y0, 20.0 - drop]])
    t = math.radians(20.0)
    s.plane([math.sin(t), 0.0, math.cos(t)],
            [[30.0, Y0, 20.0 - drop], [30.0, Y1, 20.0 - drop], [30.0 - run, Y1, 20.0], [30.0 - run, Y0, 20.0]])
    s.plane([0.0, 0.0, 1.0], [[30.0 - run, Y0, 20.0], [30.0 - run, Y1, 20.0], [-30.0 + ch, Y1, 20.0],
                              [-30.0 + ch, Y0, 20.0]])
    h = math.sqrt(0.5)
    s.plane([-h, 0.0, h], [[-30.0 + ch, Y0, 20.0], [-30.0 + ch, Y1, 20.0], [-30.0, Y1, 20.0 - ch],
                           [-30.0, Y0, 20.0 - ch]])
    s.plane([-1.0, 0.0, 0.0], [[-30.0, Y0, 20.0 - ch], [-30.0, Y1, 20.0 - ch], [-30.0, Y1, 0.0], [-30.0, Y0, 0.0]])
    area = 60 * 20 - ch * ch / 2 - run * drop / 2
    return s, area * (Y1 - Y0)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in (("edge_round", edge_round), ("edge_chamfer", edge_chamfer)):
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
