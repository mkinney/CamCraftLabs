"""Seeded faults on real CamCraft programs for the Tormach PathPilot and
LinuxCNC rule sets (CamCraftLabs#9): one fault per rule, each run through
`nc-lint lint` and through LinuxCNC rs274, to show which manual facts the
independent interpreter also enforces. Standard library only.

usage: python3 -I pilot/controls/seeded-faults.py <camcraft-checkout> <ssh-host> <container>

The container must hold LinuxCNC rs274 (see pilot/rs274-readback.sh). The
mutated program goes in on stdin and is read with a tool table T1-T1000 (D0 Z0);
rs274 gets 20 s and its first 100,000 output lines.
Results go to pilot/controls/results/seeded-faults.txt.
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
BIN = os.path.join(ROOT, "target", "release", "nc-lint")
G = "crates/app/tests/golden/nc/"
TC = G + "tormach/contour_disc_hole.nc"
TD = G + "tormach/drill_peck.nc"
TP = G + "tormach/probe_face.nc"
TW = "examples/catalog/multiaxis/wrapped/wrapped.nc"
LC = G + "linuxcnc/contour_disc_hole.nc"
LD = G + "linuxcnc/drill_peck.nc"
COMP_T = "G41 D2 G1 X1.5748 Y-0.1181 Z-0.0787 F19.69\n"
COMP_L = "G41 D2 G1 X0 Y-3 Z-2 F500\n"
TG73 = "G73 X0.7874 Y0.3937 Z-0.9449 R0 Q0.7087 F2.36"
LG73 = "G73 X20 Y10 Z-24 R0 Q18 F60"

# rule, file, 1-based line, the line as written (checked), its replacement
FAULTS = [
    ("TORMACH-PP-01", TC, 20, "G1 X1.6716 Y-0.1914 Z-0.0787 F3.94", "G1 X1.6716 Y-0.1914 Z-0.0787"),
    ("TORMACH-PP-02", TC, 17, "G0 X1.6716 Y-0.1914", "G0"),
    ("TORMACH-PP-03", TC, 24, "G2 X-0.1181 Y0 Z-0.0787 I0 J0.1181 F19.69", "G2 X0 Y-0.1181 Z-0.0787 R0.1181 F19.69"),
    ("TORMACH-PP-04", TC, 24, "G2 X-0.1181 Y0 Z-0.0787 I0 J0.1181 F19.69", "G2 X-0.1181 Y0 Z-0.0787 F19.69"),
    ("TORMACH-PP-05", TC, 15, "M8", "M8\nG4"),
    ("TORMACH-PP-06", TC, 22, "G1 X1.5748 Y-0.1181 Z-0.0787 F19.69", COMP_T + "G28"),
    ("TORMACH-PP-07", TC, 22, "G1 X1.5748 Y-0.1181 Z-0.0787 F19.69", COMP_T + "G42 D2 G1 X1. Y-0.1181"),
    ("TORMACH-PP-08", TD, 11, "G43 H4", "G43 H-4"),
    ("TORMACH-PP-09", TC, 22, "G1 X1.5748 Y-0.1181 Z-0.0787 F19.69", COMP_T + "G53 G0 Z0"),
    ("TORMACH-PP-10", TC, 22, "G1 X1.5748 Y-0.1181 Z-0.0787 F19.69", COMP_T + "G55"),
    ("TORMACH-PP-11", TC, 15, "M8", "M8\nG92"),
    ("TORMACH-PP-12", TW, 25, "G1 X-6.69 Y0 Z10.292 A-77.726 F162.016", "G1 X-6.69 Y0 Z10.292 A-77.726"),
    ("TORMACH-PP-13", TD, 19, TG73, "G41 D4 G1 X0.7874 Y0.3937 F2.36\n" + TG73),
    ("TORMACH-PP-14", TD, 18, "G99", "G93 G99"),
    ("TORMACH-PP-15", TD, 19, TG73, "G73 R0 Q0.7087 F2.36"),
    ("TORMACH-PP-16", TD, 19, TG73, "G73 X0.7874 Y0.3937 Z-0.9449 Q0.7087 F2.36"),
    ("TORMACH-PP-17", TD, 19, TG73, "G73 X0.7874 Y0.3937 Z-0.9449 R0 Q-0.7087 F2.36"),
    ("TORMACH-PP-18", TD, 21, "G0 X0.7874 Y0.3937 Z0.2362", "X0.7874 Y0.3937 Z0.2362"),
    ("TORMACH-PP-19", TD, 19, TG73, "G83 X0.7874 Y0.3937 Z-0.9449 R0 Q0 F2.36"),
    ("TORMACH-PP-20", TP, 16, "G38.3 X0.3937 Y0.1969 Z0.9843 F11.81", "G38.3 F11.81"),
    ("TORMACH-PP-21", TD, 13, "S1500 M3", "S-1500 M3"),
    ("TORMACH-PP-22", TD, 10, "T4 M6", "T1001 M6"),
    ("LINUXCNC-01", LC, 19, "G1 X42.458 Y-4.861 Z-2 F100", "G1 X42.458 Y-4.861 Z-2"),
    ("LINUXCNC-02", LC, 19, "G1 X42.458 Y-4.861 Z-2 F100", "G2 X42.458 Y-4.861 Z-2 I1. J0"),
    ("LINUXCNC-03", LC, 23, "G2 X-3 Y0 Z-2 I0 J3 F500", "G2 X-3 Y0 Z-2 F500"),
    ("LINUXCNC-04", LC, 23, "G2 X-3 Y0 Z-2 I0 J3 F500", "G2 X0 Y-3 Z-2 R3 F500"),
    ("LINUXCNC-05", LC, 14, "M8", "M8\nG4"),
    ("LINUXCNC-06", LD, 19, LG73, "G73 X20 Y10 Z-24 Q18 F60"),
    ("LINUXCNC-07", LD, 19, LG73, "G73 X20 Y10 Z-24 R0 Q-18 F60"),
    ("LINUXCNC-08", LD, 19, LG73, "G83 X20 Y10 Z-24 R0 F60"),
    ("LINUXCNC-09", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G28"),
    ("LINUXCNC-10", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G30"),
    ("LINUXCNC-11", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G53 G0 Z0"),
    ("LINUXCNC-12", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G55"),
    ("LINUXCNC-13", LD, 19, LG73, "G41 D4 G1 X20 Y10 F60\n" + LG73),
    ("LINUXCNC-14", LD, 18, "G99", "G93 G99"),
    ("LINUXCNC-15", LD, 19, LG73, "G73 R0 Q18 F60"),
    ("LINUXCNC-16", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G38.3 Z-5"),
    ("LINUXCNC-17", LD, 17, "G0 X20 Y10 Z0", "G0 X20 Y10 Z0\nG38.3 F60"),
    ("LINUXCNC-18", LC, 22, "G1 X0 Y-3 Z-2 F500", COMP_L + "G42 D2 G1 X-1 Y-3"),
    ("LINUXCNC-19", LC, 22, "G1 X0 Y-3 Z-2 F500", "G93 G1 X0 Y-3 Z-2 F1\nG1 X-1 Y-3 Z-2"),
    ("LINUXCNC-20", LD, 21, "G0 X20 Y10 Z6", "X20 Y10 Z6"),
    ("LINUXCNC-21", LD, 25, "M30", "M5"),
    ("LINUXCNC-22", LC, 14, "M8", "M8\nG92"),
    ("LINUXCNC-23", LD, 11, "G43 H4", "G43 H-4"),
    ("LINUXCNC-24", LD, 13, "S1500 M3", "S-1500 M3"),
    ("LINUXCNC-25", LD, 10, "T4 M6", "T-4 M6"),
    ("LINUXCNC-26", LD, 10, "T4 M6", "M6"),
]


def rules_of(rule):
    return "tormach-pathpilot" if rule.startswith("TORMACH") else "linuxcnc"


def main():
    src, host, container = sys.argv[1:4]
    out = os.path.join(ROOT, "scratch", "faults-controls")
    os.makedirs(out, exist_ok=True)
    rows = []
    for rule, path, line, old, new in FAULTS:
        lines = open(os.path.join(src, path)).read().split("\n")
        if lines[line - 1] != old:
            sys.exit(f"{rule}: line {line} of {path} is `{lines[line - 1]}`, not `{old}`")
        lines[line - 1] = new
        nc = os.path.join(out, rule + ".nc")
        text = "\n".join(lines)
        open(nc, "w").write(text)
        rules = os.path.join(ROOT, "rules", "generated", rules_of(rule) + ".toml")
        lint = subprocess.run([BIN, "lint", "--rules", rules, nc], capture_output=True, text=True).stdout
        cmd = ("docker exec -i %s sh -c 'cat > /tmp/f.nc; seq 1 1000 | sed \"s/.*/T& P& D0 Z0/\" > /tmp/t.tbl; "
               "timeout 20 rs274 -t /tmp/t.tbl -n 0 -g /tmp/f.nc 2>&1 </dev/null | head -n 100000'" % container)
        canon = subprocess.run(["ssh", "-o", "BatchMode=yes", host, cmd], input=text,
                               capture_output=True, text=True).stdout
        # rs274 repeats some errors (at the end of a file without M2/M30 it
        # does not stop), so keep each error line once; the timeout and the
        # line cap keep that case short.
        errors = []
        for x in canon.splitlines():
            x = x.strip()
            if x and "N....." not in x and x != "executing" and x not in errors:
                errors.append(x)
        hit = [x.split(": ", 1)[1] for x in lint.splitlines() if f"[{rule}]" in x]
        rows.append((rule, path, line, new.replace("\n", " / "), hit, errors))
    with open(os.path.join(HERE, "results", "seeded-faults.txt"), "w") as f:
        for rule, path, line, new, hit, errors in rows:
            f.write(f"## {rule}: {path}:{line} -> `{new}`\n")
            f.write("lint:\n" + "".join(f"  {x}\n" for x in hit or ["(nothing)"]))
            f.write("rs274:\n" + "".join(f"  {x}\n" for x in errors or ["(no error)"]))
    caught = sum(1 for r in rows if r[4])
    rs = sum(1 for r in rows if r[5])
    print(f"{len(rows)} faults: lint caught {caught}, rs274 reported an error on {rs}")


if __name__ == "__main__":
    main()
