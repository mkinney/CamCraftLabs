"""cl-check seeded faults: copies of real catalog programs, each with one known
fault, to measure what each check can see. Standard library only.

usage: python3 -I pilot/clcheck/seed-faults.py <camcraft-checkout> <outdir>

Writes <outdir>/seeded/<name>.nc; pilot/clcheck/seeded.toml names them (run
cl-check with --camcraft <outdir> --cases pilot/clcheck/seeded.toml --no-cl).
Each fault keeps the line count, so NC line numbers stay those of the
original program. The 3D line numbers are those of NeoTech/Camcraft
bd4890b60; the indexed and table (wrapped) ones are those of bd6c63e.
Indexed cases also need their .camproj, so it is copied to <outdir> at the
same relative path.
"""
import os
import re
import shutil
import sys

RF = "examples/catalog/3d/rough-finish/rough-finish.nc"
REST = "examples/catalog/3d/rest/rest.nc"
INDEXED = "examples/catalog/multiaxis/indexed/indexed.nc"
INDEXED_PROJECT = "examples/catalog/multiaxis/indexed/indexed.camproj"
TABLE = "examples/catalog/multiaxis/wrapped/wrapped.nc"
TABLE_PROJECT = "examples/catalog/multiaxis/wrapped/wrapped.camproj"
PROJECTS = {INDEXED: INDEXED_PROJECT, TABLE: TABLE_PROJECT}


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


def indexed_wrong_angle(lines):
    # The front pocket's A90 index posted as A80: the tool axis is 10 degrees
    # from the CL axis, at the block that holds the wrong word.
    edit(lines, 14, "G00 X10.243 Y-40. Z12.743 A90. B0.", lambda l: l.replace("A90.", "A80.", 1))


def indexed_rotated_gouge(lines):
    # The front pocket floor is 2 mm along -Y from the Y-15 face. This feed
    # ends 0.3 mm deeper along the indexed tool axis, inside the part.
    edit(lines, 45, "G01 X-4. Y-13. Z-4. F800.", lambda l: l.replace("Y-13.", "Y-12.700", 1))


def table_wrong_angle(lines):
    # The Wrap finish index word on the part-turning A axis posted 10 degrees
    # off (A38.826 -> A28.826). The part is a solid of revolution, so the
    # drop-cutter test cannot see it; the posted/CL axis comparison finds it
    # at the block that holds the word (CamCraftLabs#129).
    edit(lines, 3241, "G0 A38.826", lambda l: l.replace("A38.826", "A28.826", 1))


def table_rotated_gouge(lines):
    # A Wrap finish pass along X at A29.636 ends 0.5 mm closer to the A axis
    # (machine Z, the tool axis in the turned frame): 0.5 mm inside the
    # 10 mm skin, past the operation's 0.2 mm tolerance.
    edit(lines, 3268, "G1 X8.648 Y0 Z9.999 F800", lambda l: l.replace("Z9.999", "Z9.499", 1))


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
    "indexed-wrong-angle": (INDEXED, indexed_wrong_angle),
    "indexed-rotated-gouge": (INDEXED, indexed_rotated_gouge),
    "table-wrong-angle": (TABLE, table_wrong_angle),
    "table-rotated-gouge": (TABLE, table_rotated_gouge),
}


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(os.path.join(out, "seeded"), exist_ok=True)
    for nc, rel in PROJECTS.items():
        if not any(path == nc for path, _ in FAULTS.values()):
            continue
        project = os.path.join(out, rel)
        os.makedirs(os.path.dirname(project), exist_ok=True)
        shutil.copyfile(os.path.join(src, rel), project)
        print(f"project: {rel}")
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
