"""Writes the machinability test parts as STEP files (CamCraftLabs#33).

Our own script on the OCP wheel (OpenCascade, LGPL; runs only in the step-reader
container). It stands in for SolidCraft headless, which was not available when
these parts were made; see docs/decisions/33-machinability.md.
Usage: make_parts.py <out_dir>
"""

import math
import os
import sys

from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.gp import gp_Ax1, gp_Trsf
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.GeomAbs import GeomAbs_Line
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_AsIs, STEPControl_Writer
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt


def box(x0, y0, z0, x1, y1, z1):
    return BRepPrimAPI_MakeBox(gp_Pnt(x0, y0, z0), gp_Pnt(x1, y1, z1)).Shape()


def rbox(x0, y0, z0, x1, y1, z1, r, axis):
    """A box whose edges parallel to `axis` (0, 1 or 2) are rounded with radius r."""
    shape = box(x0, y0, z0, x1, y1, z1)
    fil = BRepFilletAPI_MakeFillet(shape)
    exp = TopExp_Explorer(shape, TopAbs_EDGE)
    while exp.More():
        e = TopoDS.Edge_s(exp.Current())
        c = BRepAdaptor_Curve(e)
        if c.GetType() == GeomAbs_Line:
            d = c.Line().Direction()
            comp = [abs(d.X()), abs(d.Y()), abs(d.Z())]
            if comp[axis] > 0.999:
                fil.Add(r, e)
        exp.Next()
    return fil.Shape()


def cyl(x, y, z0, z1, r):
    return BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(x, y, z0), gp_Dir(0, 0, 1)), r, z1 - z0).Shape()


def tilt(deg, at):
    """Rotation about the Y axis through `at`."""
    t = gp_Trsf()
    t.SetRotation(gp_Ax1(at, gp_Dir(0, 1, 0)), math.radians(deg))
    return t


def cut(a, *tools):
    for t in tools:
        a = BRepAlgoAPI_Cut(a, t).Shape()
    return a


def fuse(a, b):
    return BRepAlgoAPI_Fuse(a, b).Shape()


def parts():
    block = lambda h: box(-30, -20, 0, 30, 20, h)
    yield "clean", cut(
        block(20),
        rbox(-20, -10, 12, 0, 10, 21, 5, 2),
        cyl(15, 0, -1, 21, 4),
    )
    yield "sharp_corner", cut(block(20), box(-10, -10, 12, 10, 10, 21))
    # T-slot, closed at both ends: the head ceiling cannot be reached from any of the 6 directions.
    yield "undercut", cut(
        block(20),
        rbox(-4, -12, 10, 4, 12, 21, 3, 2),
        rbox(-8, -14, 5, 8, 14, 10, 3, 2),
    )
    yield "deep_slot", cut(box(-30, -20, 0, 30, 20, 40), rbox(-12, -1.5, 20, 12, 1.5, 41, 1.45, 2))
    yield "thin_wall", fuse(block(8), box(-0.5, -15, 7, 0.5, 15, 23))
    yield "deep_hole", cut(box(-20, -20, 0, 20, 20, 30), cyl(0, 0, 6, 31, 2))
    # D6.3 is not a common drill size; the hole starts on a ramp that is 20 degrees off square.
    ramp = BRepBuilderAPI_Transform(box(-60, -40, 20, 60, 40, 60), tilt(20.0, gp_Pnt(-20, 0, 20)), True).Shape()
    yield "odd_hole", cut(box(-20, -20, 0, 20, 20, 20), ramp, cyl(0, 0, -1, 25, 3.15))
    yield "three_setups", cut(
        block(30),
        rbox(-10, -8, 22, 10, 8, 31, 4, 2),
        rbox(-10, -25, 8, 10, -12, 20, 4, 1),
        rbox(22, -8, 8, 35, 8, 20, 4, 0),
    )


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, shape in parts():
        w = STEPControl_Writer()
        w.Transfer(shape, STEPControl_AsIs)
        if w.Write(os.path.join(out, name + ".step")) != IFSelect_RetDone:
            print("write failed:", name, file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
