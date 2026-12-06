"""cl-check seeded faults: copies of real catalog programs, each with one known
fault, to measure what each check can see. Standard library only.

usage: python3 -I pilot/clcheck/seed-faults.py <camcraft-checkout> <outdir>

Writes <outdir>/seeded/<name>.nc; pilot/clcheck/seeded.toml names them (run
cl-check with --camcraft <outdir> --cases pilot/clcheck/seeded.toml --no-cl).
Each fault keeps the line count, so NC line numbers stay those of the
original program. Line numbers are those of NeoTech/Camcraft bd4890b60.
"""
import os
import re
import sys

RF = "examples/catalog/3d/rough-finish/rough-finish.nc"
REST = "examples/catalog/3d/rest/rest.nc"


def sub_word(line, letter, fn):
    """Replaces the value of one word (e.g. Z) in a block with fn(value)."""
    def rep(m):
        return f"{letter}{fn(float(m.group(1))):.3f}"
    new, n = re.subn(rf"{letter}(-?\d*\.?\d*)", rep, line, count=1)
    if n != 1:
        raise SystemExit(f"seed-faults: no {letter} word in {line!r}")
    return new


def edit(lines, no, expect, fn):
    """Applies fn to NC line `no` (1-based) after checking its text."""
    old = lines[no - 1]
    if not old.startswith(expect):
        raise SystemExit(f"seed-faults: line {no} is {old!r}, expected {expect!r}")
    lines[no - 1] = fn(old)


def rf_dip(lines):
    # A finish block 0.3 mm low on the dome flank (a gouge of up to 0.3 mm).
    edit(lines, 2294, "G01 X9.71 Y3.338 Z9.618", lambda l: sub_word(l, "Z", lambda z: z - 0.3))


def rf_arc_direction(lines):
    # A short ccw arc (R 4.4, centre 5.9 mm off the dome axis) posted as G02:
    # the same end point and centre, so the tool goes the long way round,
    # through the dome. (A moved centre with the same end points changes only
    # the sagitta, under 0.01 mm here; line 2291 reversed stays outside the
    # dome because its circle is nearly concentric with it.)
    edit(lines, 2292, "G03 X10.121 Y-1.908 Z9.618 I-4.143", lambda l: "G02" + l[3:])


def rf_pocket_low(lines):
    # The whole Z12 roughing level 0.6 mm low. The level kept 0.67 mm (3D) from
    # the dome at Z12; at Z11.4 it keeps about 0.21 of its 0.5 mm stock to
    # leave, and does not touch the part. The finish passes remove the stock.
    level = [i for i, l in enumerate(lines[:1412]) if re.search(r"Z12\.(\s|$)", l)]
    if not level:
        raise SystemExit("seed-faults: rf_pocket_low found no Z12. block")
    for i in level:
        lines[i] = re.sub(r"Z12\.(?=\s|$)", "Z11.4", lines[i])


def rest_wall(lines):
    # One pass of the 6 mm rest tool 0.5 mm closer to a rib wall: the tool
    # edge goes 0.29 mm into the rib (past its 0.2 mm stock to leave).
    for no in (2012, 2013):
        edit(lines, no, "G01 X0.79", lambda l: sub_word(l, "X", lambda x: x + 0.5))


def rest_missing(lines):
    # Five blocks of the rest tool's Z8 level dropped (made comments): the
    # tool goes straight from the block before to the block after. The lower
    # levels cut the same channel, so the final stock does not change: a
    # control fault that no check should report.
    for no in range(2011, 2016):
        if lines[no - 1].startswith("("):
            raise SystemExit(f"seed-faults: line {no} is already a comment")
        lines[no - 1] = f"(seeded: removed {lines[no - 1]})"


def rest_floor_missing(lines):
    # The rest tool's whole last level (every Z4.2 block after line 1573)
    # dropped: the channel floor keeps the Z6 level, 1.8 mm above its 0.2 mm
    # stock to leave. (Dropping only part of the level's zigzag changes
    # nothing: a later pass of the same level clears the floor anyway.)
    level = [i for i, l in enumerate(lines) if i >= 1573 and re.search(r"Z4\.2(\s|$)", l)]
    if len(level) < 50:
        raise SystemExit("seed-faults: the Z4.2 level of the rest tool was not found")
    for i in level:
        lines[i] = f"(seeded: removed {lines[i]})"


def unchanged(lines):
    # The program as posted, for the tool-model case (the fault is in the
    # case data: the ball finishing tool declared as a flat end mill).
    del lines[len(lines):]


FAULTS = {
    "rf-unchanged": (RF, unchanged),
    "rf-dip": (RF, rf_dip),
    "rf-arc-direction": (RF, rf_arc_direction),
    "rf-pocket-low": (RF, rf_pocket_low),
    "rest-wall": (REST, rest_wall),
    "rest-missing": (REST, rest_missing),
    "rest-floor-missing": (REST, rest_floor_missing),
}


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(os.path.join(out, "seeded"), exist_ok=True)
    for name, (path, fn) in FAULTS.items():
        with open(os.path.join(src, path)) as f:
            lines = f.read().split("\n")
        n = len(lines)
        fn(lines)
        if len(lines) != n:
            raise SystemExit(f"seed-faults: {name} changed the line count")
        with open(os.path.join(out, "seeded", name + ".nc"), "w") as f:
            f.write("\n".join(lines))
        print(f"{name}: {path}")


if __name__ == "__main__":
    main()
