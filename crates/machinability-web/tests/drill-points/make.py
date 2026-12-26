#!/usr/bin/env python3
"""Makes the plates with blind drilled holes of tests/drill_plates.rs with SolidCraft headless.

Our own parts. Each has three drill sizes, points of 90 and 118 degrees, and countersinks:

- holes.step: made with the Hole command, which places the cone of a drill point at its wide end;
- cuts.step: made with a cylinder and a cone cut, which places the cone at its tip with radius 0
  (mkinney/nc2sc#140), on uneven places over the plate;
- slope.step: both ways, square to a face that slopes 12 degrees.

Needs solidcraft-cli on PATH (SOLIDCRAFT=<command> overrides it). Writes the STEP files beside this
script and prints the volume that SolidCraft measures, which the test has as a number.
Usage: make.py [name ...]; with no names it makes each part.
"""

import json
import math
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SOLIDCRAFT = os.environ.get("SOLIDCRAFT", "solidcraft-cli")
SIZES = [3, 5, 10]
ANGLES = [90, 118]
UP = [0, 0, 1]


def command(what, **params):
    return {"command": what, "params": params}


def along(p, up, s):
    return [p[i] + up[i] * s for i in range(3)]


def hole(p, up, d, depth, angle):
    """A blind hole of the Hole command."""
    down = [-c for c in up]
    return [command("solid.hole", position=p, direction=down, diameter=d, depth=depth, type="drilled", tip_angle=angle)]


def cuts(p, up, d, depth, angle):
    """The same hole as a cylinder and a cone cut."""
    down = [-c for c in up]
    floor = along(p, up, -depth)
    tip = d / 2 / math.tan(math.radians(angle / 2))
    return [
        command("solid.cylinder", diameter=d, height=depth + 2, base=floor, axis=up, operation="cut"),
        command("solid.cone", radius=d / 2, top_radius=0, height=tip, base=floor, axis=down, operation="cut"),
    ]


def countersink(p, up, d, wide):
    """A 90 degree countersink, `wide` across at the face, on a hole of diameter `d`."""
    h = (wide - d) / 2
    return [command("solid.cone", radius=d / 2, top_radius=wide / 2, height=h, base=along(p, up, -h), axis=up, operation="cut")]


def plate(l, w, h):
    return [command("solid.box", length=l, width=w, height=h, corner=[-l / 2, -w / 2, -h])]


def holes():
    out = plate(70, 40, 16)
    for j, angle in enumerate(ANGLES):
        for i, d in enumerate(SIZES):
            out += hole([-26 + 15 * i, -10 + 20 * j, 0], UP, d, 8, angle)
    for y, d in [(-10, 3), (10, 5)]:
        p = [22, y, 0]
        out.append(command("solid.hole", position=p, diameter=d, depth=8, type="countersink", cs_diameter=d + 4, cs_angle=90, tip_angle=118))
    return out


def cut_holes():
    out = plate(100, 60, 14)
    for i in range(6):
        for j in range(3):
            d, angle = SIZES[(i + j) % 3], ANGLES[i % 2]
            p = [-40 + 16 * i + 0.37 * j, -19 + 19 * j + 0.123 * i, 0]
            out += cuts(p, UP, d, 5.5, angle)
            if d == 5:
                out += countersink(p, UP, d, d + 4)
    return out


def slope():
    t = math.radians(12)
    s = math.tan(t)
    up = [math.sin(t), 0, math.cos(t)]
    # On the XZ plane the second coordinate of a sketch is -Z.
    outline = [[-40, 25], [40, 25], [40, 40 * s], [-40, -40 * s]]
    out = [
        command("sketch.create", plane="XZ", name="Side"),
        command("sketch.line", points=outline, closed=True),
        command("sketch.finish"),
        command("solid.extrude", distance=64, direction="symmetric", name="Wedge"),
    ]
    for j, angle in enumerate(ANGLES):
        for i, d in enumerate(SIZES):
            for k, way in enumerate([hole, cuts]):
                x = -28 + 15 * i + 0.37 * k
                p = [x, -24 + 16 * j + 32 * k, -x * s]
                out += way(p, up, d, 5, angle)
                if d == 5:
                    out += countersink(p, up, d, d + 4)
    return out


PARTS = {"holes": holes, "cuts": cut_holes, "slope": slope}


def main():
    for name in sys.argv[1:] or PARTS:
        with tempfile.TemporaryDirectory() as tmp:
            script, report = os.path.join(tmp, name + ".json"), os.path.join(tmp, "report.json")
            with open(script, "w") as f:
                json.dump({"commands": PARTS[name]()}, f)
            step = os.path.join(HERE, name + ".step")
            subprocess.run([SOLIDCRAFT, "run", script, "--out", step, "--quiet"], check=True)
            subprocess.run([SOLIDCRAFT, "eval", script, "--quiet", "--json-out", report], check=True)
            with open(report) as f:
                text = f.read()
        print(name, [line.strip() for line in text.splitlines() if "volume_mm3" in line][-1])


if __name__ == "__main__":
    main()
