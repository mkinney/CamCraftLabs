"""Seeded-fault check for the pilot: puts one known fault into a copy of a
posted program, then runs `nc-lint lint` and the rs274 read-back on it, to
show what each check can see. Standard library only.

usage: python3 -I pilot/seeded-faults.py <camcraft-checkout> <ssh-host> <container>

The container must hold LinuxCNC rs274 (see pilot/rs274-readback.sh); the
mutated program goes in on stdin and is read with a tool table T1-T30 (D0 Z0).
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
BIN = os.path.join(ROOT, "target", "release", "nc-lint")
G = "crates/app/tests/golden/nc/"

# id, file, rule set, 1-based line, old text, new text, what the fault is
FAULTS = [
    ("arc-centre", G + "haas/contour_disc_hole.nc", "haas-ngc-mill", 20, "J3.", "J3.5",
     "arc centre off by 0.5 mm (start and end radius differ)"),
    ("no-decimal", "examples/catalog/2d/first-part/first-part.nc", "fanuc-0if-mc", 14, "X55.", "X55",
     "X without a decimal point (Fanuc reads 0.055 mm)"),
    ("g73-no-q", G + "drill_peck.nc", "fanuc-0if-mc", 16, "Q18. ", "",
     "peck cycle without Q"),
    ("two-m", G + "haas/face_square_40x40.nc", "haas-ngc-mill", 26, "M9", "M9 M5",
     "two M codes in one block on Haas"),
    ("h-zero", G + "haas/contour_disc_hole.nc", "haas-ngc-mill", 9, "H2", "H0",
     "G43 with H0"),
    ("r-and-ijk", G + "haas/contour_disc_hole.nc", "haas-ngc-mill", 22, "I3. J0.", "R3. I3. J0.",
     "arc with both R and I/J"),
    ("g28-in-cycle", G + "drill_peck.nc", "fanuc-0if-mc", 16, "F60.", "F60.\nG28 Z0.",
     "G28 while the canned cycle is active"),
    ("no-feed", G + "slot_fullwidth_centerline.nc", "fanuc-0if-mc", 15, " F100.", "",
     "first G01 without any F"),
]


def main():
    src, host, container = sys.argv[1:4]
    out = os.path.join(ROOT, "scratch", "faults")
    os.makedirs(out, exist_ok=True)
    rows = []
    for fid, path, rules, line, old, new, what in FAULTS:
        lines = open(os.path.join(src, path)).read().split("\n")
        assert old in lines[line - 1], (fid, lines[line - 1])
        lines[line - 1] = lines[line - 1].replace(old, new, 1)
        nc = os.path.join(out, fid + ".nc")
        open(nc, "w").write("\n".join(lines))
        lint = subprocess.run([BIN, "lint", "--rules", os.path.join(ROOT, "rules", "generated", rules + ".toml"), nc],
                              capture_output=True, text=True).stdout
        cmd = ("docker exec -i %s sh -c 'cat > /tmp/f.nc; seq 1 30 | sed \"s/.*/T& P& D0 Z0/\" > /tmp/t.tbl; "
               "rs274 -t /tmp/t.tbl -n 0 -g /tmp/f.nc 2>&1 </dev/null'" % container)
        canon = subprocess.run(["ssh", "-o", "BatchMode=yes", host, cmd], input="\n".join(lines),
                               capture_output=True, text=True).stdout
        cpath = nc + ".canon"
        open(cpath, "w").write(canon)
        rb = subprocess.run([BIN, "readback", "--noise", os.path.join(HERE, "rs274-noise.toml"), nc, cpath],
                            capture_output=True, text=True).stdout
        lint_hit = [x.split(": ", 1)[1] for x in lint.splitlines()]
        rb_hit = [x.split(": ", 1)[1] for x in rb.splitlines() if " issue " in x]
        rows.append((fid, what, lint_hit, rb_hit))
    with open(os.path.join(HERE, "results", "seeded-faults.txt"), "w") as f:
        for fid, what, lh, rh in rows:
            f.write(f"## {fid}: {what}\n")
            f.write("lint:\n" + "".join(f"  {x}\n" for x in lh or ["(nothing)"]))
            f.write("read-back:\n" + "".join(f"  {x}\n" for x in rh or ["(nothing)"]))
    print(open(os.path.join(HERE, "results", "seeded-faults.txt")).read())


if __name__ == "__main__":
    main()
