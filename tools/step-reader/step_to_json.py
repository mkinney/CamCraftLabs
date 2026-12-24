"""Reads a STEP file with OpenCascade (through the OCP wheel) and writes the
B-rep facts that the Rust analysis needs as JSON on stdout.

Provenance: OCP / OpenCascade API (LGPL-2.1 with exception); this script is
our own work. It runs only inside its container (tools/step-reader/Dockerfile).
Usage: step_to_json.py <file.step | -> [deflection_mm]   ("-" reads the STEP text from stdin)
"""

import json
import math
import os
import sys

from OCP.BRep import BRep_Tool
from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.BRepGProp import BRepGProp
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.BRepTools import BRepTools
from OCP.GeomAbs import GeomAbs_Line, GeomAbs_Cone, GeomAbs_Cylinder, GeomAbs_Plane, GeomAbs_Sphere, GeomAbs_Torus
from OCP.GeomAPI import GeomAPI_ProjectPointOnSurf
from OCP.GProp import GProp_GProps
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_REVERSED
from OCP.TopExp import TopExp_Explorer
from OCP.TopLoc import TopLoc_Location
from OCP.TopoDS import TopoDS
from OCP.BRepLProp import BRepLProp_SLProps
from OCP.gp import gp_Pnt
from OCP.BRepBndLib import BRepBndLib
from OCP.Bnd import Bnd_Box
from OCP.BRepTools import BRepTools as BT

KINDS = {
    GeomAbs_Plane: "plane",
    GeomAbs_Cylinder: "cylinder",
    GeomAbs_Cone: "cone",
    GeomAbs_Sphere: "sphere",
    GeomAbs_Torus: "torus",
}


def vec(v):
    return [v.X(), v.Y(), v.Z()]


def pnt(p):
    return [p.X(), p.Y(), p.Z()]


def outward_normal(face, u, v):
    """Unit normal at (u, v) of the face, pointing out of the solid."""
    s = BRepLProp_SLProps(BRepAdaptor_Surface(face), u, v, 1, 1e-6)
    n = s.Normal()
    if face.Orientation() == TopAbs_REVERSED:
        n.Reverse()
    return n


def edge_normals(face_shapes, owners, m):
    """The outward normals of the two faces that own an edge, at a point of it, from the faces'
    own surfaces (CamCraftLabs#1081): None when a projection or a normal is not there."""
    out = []
    for fi in owners:
        f = face_shapes[fi]
        proj = GeomAPI_ProjectPointOnSurf(m, BRep_Tool.Surface_s(f))
        if not proj.IsDone() or proj.LowerDistance() > 1e-3:
            return None
        u, v = proj.LowerDistanceParameters()
        props = BRepLProp_SLProps(BRepAdaptor_Surface(f), u, v, 1, 1e-6)
        if not props.IsNormalDefined():
            return None
        n = props.Normal()
        if f.Orientation() == TopAbs_REVERSED:
            n.Reverse()
        out.append(vec(n))
    return out


def face_record(face, index):
    surf = BRepAdaptor_Surface(face)
    kind = KINDS.get(surf.GetType(), "other")
    props = GProp_GProps()
    BRepGProp.SurfaceProperties_s(face, props)
    umin, umax, vmin, vmax = BT.UVBounds_s(face)
    um, vm = (umin + umax) / 2, (vmin + vmax) / 2
    n = outward_normal(face, um, vm)
    # The face's own geometric tolerance from the model (mm): how far the face may lie off its
    # ideal surface. The mold check reads it to tell a face that lies on the parting plane from
    # one that is a hair off it (CamCraftLabs#971).
    rec = {
        "id": index,
        "kind": kind,
        "area": props.Mass(),
        "normal": vec(n),
        "tolerance": BRep_Tool.Tolerance_s(face),
    }
    if kind == "plane":
        rec["origin"] = pnt(surf.Plane().Location())
    if kind == "cylinder":
        cyl = surf.Cylinder()
        rec["origin"] = pnt(cyl.Location())
        rec["axis"] = vec(cyl.Axis().Direction())
        rec["radius"] = cyl.Radius()
        # concave (a hole or pocket wall) when the outward normal points to the axis
        p = surf.Value(um, vm)
        a = cyl.Axis().Direction()
        o = cyl.Location()
        d = [p.X() - o.X(), p.Y() - o.Y(), p.Z() - o.Z()]
        t = d[0] * a.X() + d[1] * a.Y() + d[2] * a.Z()
        radial = [d[0] - t * a.X(), d[1] - t * a.Y(), d[2] - t * a.Z()]
        rec["concave"] = (radial[0] * n.X() + radial[1] * n.Y() + radial[2] * n.Z()) < 0
    if kind == "torus":
        # The round that the torus is: the radius of its tube, and an inside one when the outward
        # normal points to the middle of the tube (CamCraftLabs#1081).
        tor = surf.Torus()
        rec["radius"] = tor.MinorRadius()
        p, o = surf.Value(um, vm), tor.Location()
        # u runs round the axis: the way out from it at um, in the plane of the tube's middle.
        x, y = tor.XAxis().Direction(), tor.YAxis().Direction()
        c, s, major = math.cos(um), math.sin(um), tor.MajorRadius()
        tube = [
            p.X() - o.X() - major * (x.X() * c + y.X() * s),
            p.Y() - o.Y() - major * (x.Y() * c + y.Y() * s),
            p.Z() - o.Z() - major * (x.Z() * c + y.Z() * s),
        ]
        rec["concave"] = (tube[0] * n.X() + tube[1] * n.Y() + tube[2] * n.Z()) < 0
    # mesh
    loc = TopLoc_Location()
    tri = BRep_Tool.Triangulation_s(face, loc)
    verts, tris = [], []
    if tri is not None:
        tr = loc.Transformation()
        for i in range(1, tri.NbNodes() + 1):
            p = tri.Node(i).Transformed(tr)
            verts.append(pnt(p))
        rev = face.Orientation() == TopAbs_REVERSED
        for i in range(1, tri.NbTriangles() + 1):
            a, b, c = tri.Triangle(i).Get()
            tris.append([a - 1, c - 1, b - 1] if rev else [a - 1, b - 1, c - 1])
    rec["vertices"] = verts
    rec["triangles"] = tris
    return rec


def main():
    # OpenCascade prints progress to stdout; keep the real stdout for the JSON only.
    real_out = os.fdopen(os.dup(1), "w")
    os.dup2(2, 1)
    path = sys.argv[1]
    if path == "-":  # STEP text on stdin (the container needs no mounted folder)
        path = "/tmp/in.step"
        with open(path, "wb") as f:
            f.write(sys.stdin.buffer.read())
    deflection = float(sys.argv[2]) if len(sys.argv) > 2 else 0.05
    reader = STEPControl_Reader()
    if reader.ReadFile(path) != IFSelect_RetDone:
        print(json.dumps({"error": "cannot read STEP file"}), file=real_out)
        return 1
    reader.TransferRoots()
    shape = reader.OneShape()
    if shape.IsNull():
        print(json.dumps({"error": "STEP file holds no shape"}), file=real_out)
        return 1
    BRepMesh_IncrementalMesh(shape, deflection, False, 0.3, True)

    faces = []
    exp = TopExp_Explorer(shape, TopAbs_FACE)
    face_shapes = []
    while exp.More():
        f = TopoDS.Face_s(exp.Current())
        face_shapes.append(f)
        exp.Next()
    for i, f in enumerate(face_shapes):
        faces.append(face_record(f, i))

    # edges with their two faces (matched with IsSame; the parts are small)
    uniq = []  # (edge, [face ids])
    for fi, f in enumerate(face_shapes):
        ex = TopExp_Explorer(f, TopAbs_EDGE)
        while ex.More():
            e = TopoDS.Edge_s(ex.Current())
            for u in uniq:
                if u[0].IsSame(e):
                    if fi not in u[1]:
                        u[1].append(fi)
                    break
            else:
                uniq.append((e, [fi]))
            ex.Next()
    edges = []
    for e, owners in uniq:
        if len(owners) != 2:
            continue
        c = BRepAdaptor_Curve(e)
        t0, t1 = c.FirstParameter(), c.LastParameter()
        a, b, m = c.Value(t0), c.Value(t1), c.Value((t0 + t1) / 2)
        rec = {
            "faces": owners,
            "line": c.GetType() == GeomAbs_Line,
            "a": pnt(a),
            "b": pnt(b),
            "mid": pnt(m),
        }
        normals = edge_normals(face_shapes, owners, m)
        if normals is not None:
            rec["normals"] = normals
        edges.append(rec)
    box = Bnd_Box()
    BRepBndLib.Add_s(shape, box)
    mn, mx = box.CornerMin(), box.CornerMax()
    vp = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, vp)
    out = {
        "units": "mm",
        "deflection": deflection,
        "volume": vp.Mass(),
        "bbox": {"min": pnt(mn), "max": pnt(mx)},
        "faces": faces,
        "edges": edges,
    }
    json.dump(out, real_out, separators=(",", ":"))
    real_out.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main())
