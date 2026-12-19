"""Writes the machinability test part of CamCraftLabs#314 (sheet_bracket) as STEP and as reader
JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on make_parts_plain.py (the same helpers). It stands in for SolidCraft
headless, which this job could not run: tools/solidcraft-parts/sheet_bracket.json is the same
part as a SolidCraft command script. The part is a bent sheet-metal bracket, 1.5 mm sheet: a
profile in X and Y extruded along Z, so its bends are cylinders along Z. The STEP file and the
reader JSON come from one face list, so they agree.
Usage: make_parts_plain4.py <out_dir>
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_parts_plain import area2, axis_uv, ear_clip, fmt, key, tilted_u  # noqa: E402  (our own module)

STEP_DEG = 7.5  # mesh segment of an arc, in degrees
Z0, Z1 = 0.0, 30.0
AXIS = [0.0, 0.0, 1.0]


def segs(t0, t1):
    return max(1, round((t1 - t0) / STEP_DEG))


def arc_points(c, r, t0, t1, z):
    """Points of an arc in the XY plane at height z, centre c = (x, y), angles t0 to t1 (deg),
    counter-clockwise about +Z."""
    n = segs(t0, t1)
    return [[c[0] + r * math.cos(math.radians(t0 + (t1 - t0) * i / n)),
             c[1] + r * math.sin(math.radians(t0 + (t1 - t0) * i / n)), z] for i in range(n + 1)]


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
        """arc: (centre (x, y), r, t0, t1, z); its edge runs from t0 to t1."""
        c, r, t0, t1, z = arc
        pts = arc_points(c, r, t0, t1, z)
        k = ("A", key([c[0], c[1], z]), round(r, 6), t0, t1)
        return self.use(face, k, "arc", pts[0], pts[-1], pts[len(pts) // 2], forward, (c, r, z))

    def plane(self, n, loop):
        """A planar face. loop: items [x, y, z] (a corner) or ("arc", arc, forward) in order; the
        loop must run counter-clockwise seen from outside."""
        fid = len(self.faces)
        uv = axis_uv(n)
        pts = []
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
        self.faces.append({"kind": "plane", "n": n, "origin": list(clean[0]), "uses": uses,
                           "area": abs(area2(poly)), "verts": clean, "tris": ear_clip(poly)})

    def side(self, p, q):
        """The planar side face of the profile segment p -> q (profile counter-clockwise about +Z)."""
        d = [q[0] - p[0], q[1] - p[1]]
        m = math.hypot(*d)
        n = [d[1] / m + 0.0, -d[0] / m + 0.0, 0.0]
        corners = [[p[0], p[1], Z0], [q[0], q[1], Z0], [q[0], q[1], Z1], [p[0], p[1], Z1]]
        if area2([axis_uv(n)(c) for c in corners]) < 0:
            corners.reverse()
        self.plane(n, corners)

    def cylinder(self, c, r, t0, t1, concave):
        """A cylinder face along Z between the arcs at Z0 and Z1. The top end face runs a convex
        arc forward (t0 to t1) and a concave arc backward, so the cylinder runs each the other way."""
        fid = len(self.faces)
        top, bot = (c, r, t0, t1, Z1), (c, r, t0, t1, Z0)
        pt, pb = arc_points(*top), arc_points(*bot)
        if concave:
            uses = [self.arc(fid, top, True), self.line(fid, pt[-1], pb[-1]), self.arc(fid, bot, False),
                    self.line(fid, pb[0], pt[0])]
        else:
            uses = [self.arc(fid, top, False), self.line(fid, pt[0], pb[0]), self.arc(fid, bot, True),
                    self.line(fid, pb[-1], pt[-1])]
        verts = pb + pt
        n = len(pb)
        tris = []
        for i in range(n - 1):
            tris += [(i, i + 1, n + i + 1), (i, n + i + 1, n + i)]
        mid = math.radians((t0 + t1) / 2)
        radial = [math.cos(mid), math.sin(mid), 0.0]
        a, b, cc = verts[tris[0][0]], verts[tris[0][1]], verts[tris[0][2]]
        nrm = [(b[1] - a[1]) * (cc[2] - a[2]) - (b[2] - a[2]) * (cc[1] - a[1]),
               (b[2] - a[2]) * (cc[0] - a[0]) - (b[0] - a[0]) * (cc[2] - a[2]),
               (b[0] - a[0]) * (cc[1] - a[1]) - (b[1] - a[1]) * (cc[0] - a[0])]
        out = [-x for x in radial] if concave else radial
        if sum(nrm[i] * out[i] for i in range(3)) < 0:
            tris = [t[::-1] for t in tris]
        self.faces.append({"kind": "cylinder", "n": out, "origin": [c[0], c[1], Z0], "r": r,
                           "concave": concave, "uses": uses,
                           "area": r * math.radians(t1 - t0) * (Z1 - Z0), "verts": verts, "tris": tris})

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
                rec.update({"axis": AXIS, "radius": f["r"], "concave": f["concave"]})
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
                (cx, cy), r, z, *turned = e["extra"]  # turned: the axis and the zero direction
                axis, ref = turned or (AXIS, [1, 0, 0])
                curve = add(f"CIRCLE('',{placement([cx, cy, z], axis, ref)},{fmt(r)})")
            curves[k] = add(f"EDGE_CURVE('',{vertex(a)},{vertex(b)},{curve},.T.)")
            return curves[k]

        faces = []
        for f in self.faces:
            oes = [add(f"ORIENTED_EDGE('',*,*,{edge_curve(k)},{'.T.' if fw else '.F.'})") for k, fw in f["uses"]]
            loop = add(f"EDGE_LOOP('',({','.join(oes)}))")
            bound = add(f"FACE_OUTER_BOUND('',{loop},.T.)")
            sense = ".T."
            if f["kind"] == "plane":
                n = f["n"]
                ref = tilted_u(n) if max(abs(c) for c in n) < 1 - 1e-12 else [0, 0, 1] if abs(n[2]) < 0.5 else [1, 0, 0]
                surf = add(f"PLANE('',{placement(f['origin'], n, ref)})")
            elif f["kind"] == "cone":  # placed at its narrow end, opening along its axis
                surf = add(f"CONICAL_SURFACE('',{placement(f['origin'], f['axis'], f['seam'])},"
                           f"{fmt(f['r'])},{fmt(f['half_angle'])})")
                if f["concave"]:
                    sense = ".F."
            elif f["kind"] == "torus":  # a convex round about the part's axis
                surf = add(f"TOROIDAL_SURFACE('',{placement(f['origin'], AXIS, f['seam'])},"
                           f"{fmt(f['major'])},{fmt(f['r'])})")
            else:
                surf = add(f"CYLINDRICAL_SURFACE('',{placement(f['origin'], AXIS, [1, 0, 0])},{fmt(f['r'])})")
                if f["concave"]:
                    sense = ".F."
            faces.append(add(f"ADVANCED_FACE('',({bound}),{surf},{sense})"))
        shell = add(f"CLOSED_SHELL('',({','.join(faces)}))")
        solid = add(f"MANIFOLD_SOLID_BREP('{name}',{shell})")
        out[9] = f"#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',({origin},{solid}),{ctx});"
        head = ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('machinability test part'),'2;1');\n"
                f"FILE_NAME('{name}.step','2026-01-01T00:00:00',(''),(''),'make_parts_plain','make_parts_plain','');\n"
                "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n")
        return head + "\n".join(out) + "\nENDSEC;\nEND-ISO-10303-21;\n"


def sheet_bracket():
    """A bent sheet-metal bracket of 1.5 mm sheet, 30 mm long (Z): a base flange 40 mm wide (X)
    with an edge flange 30 mm high (Y) at each side, bent up with an inside radius of 1.5 mm, and
    a hem on top of the +X flange: the sheet folds 180 degrees inwards and runs back down to
    y 20.25, so the inside of the hem is a gap 0.5 mm wide (x 18 to 18.5), open at the bottom and
    closed by the fold, whose inside is a half round of R0.25 (centre x 18.25, y 28.25). The
    outside of the fold is two R1.5 rounds with a flat 0.5 mm top between them at y 30, the shape
    that SolidCraft makes by filleting the square top of the hem (tools/solidcraft-parts)."""
    t, ri, rh, z0, z1 = 1.5, 1.5, 0.25, Z0, Z1
    ro = ri + t
    fc = (20.0 - t - rh, 30.0 - t - rh)  # centre of the inside of the fold
    leg = 20.25  # bottom of the hem leg
    hl, hr = fc[0] - rh - t, fc[0] - rh  # the two sides of the hem leg (16.5, 18)
    fr, fl = (20.0 - t, 30.0 - t), (hl + t, 30.0 - t)  # the outside rounds of the fold
    br, bl = (20.0 - ro, ro), (-20.0 + ro, ro)  # centres of the two bends
    convex = [(br, ro, -90.0, 0.0), (fr, t, 0.0, 90.0), (fl, t, 90.0, 180.0), (bl, ro, 180.0, 270.0)]
    concave = [(fc, rh, 0.0, 180.0), (br, ri, -90.0, 0.0), (bl, ri, 180.0, 270.0)]

    def arc(a, z, fw):
        return ("arc", (a[0], a[1], a[2], a[3], z), fw)

    def profile(z):
        """The outline at height z, counter-clockwise seen from +Z."""
        return [
            [bl[0], 0.0, z], [br[0], 0.0, z],
            arc(convex[0], z, True),
            [20.0, fr[1], z],
            arc(convex[1], z, True),
            [fl[0], 30.0, z],
            arc(convex[2], z, True),
            [hl, leg, z], [hr, leg, z], [hr, fc[1], z],
            arc(concave[0], z, False),
            [20.0 - t, br[1], z],
            arc(concave[1], z, False),
            [bl[0], t, z],
            arc(concave[2], z, False),
            [-20.0 + t, 30.0, z], [-20.0, 30.0, z], [-20.0, bl[1], z],
            arc(convex[3], z, True),
        ]

    s = Part()
    s.plane([0.0, 0.0, 1.0], profile(z1))
    s.plane([0.0, 0.0, -1.0], [("arc", it[1], not it[2]) if it[0] == "arc" else it
                               for it in reversed(profile(z0))])
    # the side faces: each straight segment of the outline, in its order
    straight = [
        ((bl[0], 0.0), (br[0], 0.0)),  # bottom of the base
        ((20.0, br[1]), (20.0, fr[1])),  # outside of the +X flange
        ((fr[0], 30.0), (fl[0], 30.0)),  # the flat top of the fold
        ((hl, fl[1]), (hl, leg)), ((hl, leg), (hr, leg)), ((hr, leg), (hr, fc[1])),  # the hem leg
        ((20.0 - t, fc[1]), (20.0 - t, br[1])),  # inside of the +X flange (the far side of the gap)
        ((br[0], t), (bl[0], t)),  # top of the base
        ((-20.0 + t, bl[1]), (-20.0 + t, 30.0)), ((-20.0 + t, 30.0), (-20.0, 30.0)),  # the -X flange
        ((-20.0, 30.0), (-20.0, bl[1])),
    ]
    for p, q in straight:
        s.side(p, q)
    for c, r, a0, a1 in convex:
        s.cylinder(c, r, a0, a1, False)
    for c, r, a0, a1 in concave:
        s.cylinder(c, r, a0, a1, True)
    # the area of the outline: the base, the two bends, the two flanges up to the fold rounds,
    # the hem leg, the fold's top band less its two rounded corners, and the thin cap over the gap
    # less the half round of its end
    area = (2 * br[0] * t + 2 * math.pi / 4 * (ro ** 2 - ri ** 2) + (30.0 - ro) * t
            + (fr[1] - ro) * t + (fl[1] - leg) * t
            + (20.0 - hl) * t - 2 * t * t * (1 - math.pi / 4)
            + 2 * rh * (fr[1] - fc[1]) - math.pi * rh * rh / 2)
    return s, area * (z1 - z0)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in (("sheet_bracket", sheet_bracket),):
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
