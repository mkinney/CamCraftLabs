"""Makes the mold test parts of CamCraftLabs#1229 (bosses with rounded tops) with SolidCraft
headless, as the audit of that issue made them.

Our own script, the same as tools/mold-parts/make.sh: provenance is SolidCraft headless and
the audit parts of the issue.

This driver writes one command script per boss (a square plate 40 mm wide and 4 mm high with one
solid boss on it: radius 3 to 12 mm, 1.6, 5 and 10 mm high, the top edge rounded by 0.5 to 2 mm;
and the larger ones of LARGER, on a plate of 3 radii when that is wider),
runs it through SolidCraft headless (`solidcraft-cli` on PATH, `SOLIDCRAFT=<command>` overrides
it, as tools/mold-parts/make.sh does), and keeps the STEP it exports. Each boss is kept twice:
straight (pull +Z) and turned 30 degrees about Y, as the audit turned the part together with its
pull; the turned file is the straight one with every point and direction of the STEP turned by
the same angle, as a CAD system writes a turned part.

SolidCraft gives a round whose torus would cross itself (a rounding of half the boss radius
or deeper) as a B-spline rather than as a toroidal surface, as it does in the parts of the audit;
the parts are test input for crates/moldability-plugin/tests/round_tops.rs, read by the plugin's
own STEP reader (machinability-web), and are not cases of data/mold/expected.json. They carry no
reader JSON: the plugin path is what CamCraftLabs#1229 is about.
Usage: make_round_tops.py <out_dir>
"""

import json
import math
import os
import re
import subprocess
import sys
import tempfile

RADII = (3.0, 4.0, 6.0, 8.0, 10.0, 12.0)
HEIGHTS = (1.6, 5.0, 10.0)
ROUNDS = (0.5, 1.0, 1.5, 2.0)
# Larger bosses, as (radius, height, round, post): a round of half the radius and more on them is a
# B-spline whose mesh lies further off its circle, and a torus on them can start with a leaning
# triangle. With a post, one stands on the boss, its foot rounded over the whole flat of the top.
LARGER = (
    (6.0, 3.2, 3.0, False),
    (6.0, 10.0, 3.0, False),
    (8.0, 10.0, 4.0, False),
    (13.0, 20.0, 11.7, False),
    (20.0, 3.2, 3.0, False),
    (12.0, 10.0, 6.0, True),
)
PLATE = 40.0
PLATE_H = 4.0
TILT_DEG = 30.0


def fmt(x):
    """A number as the STEP files of tools write it (the same as make_parts_plain.fmt)."""
    s = f"{x + 0.0:.9f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def script(r, h, f, post=False):
    """The SolidCraft command script of the boss: the plate, the boss, the round on its top edge,
    and the post on it with its foot fillet."""
    plate = max(PLATE, 3 * r)
    top = PLATE_H + h
    flat = r - f
    on_top = [
        {"command": "solid.cylinder",
         "params": {"diameter": flat, "height": r, "base": [0, 0, top],
                    "operation": "join", "name": "Post"}},
        {"command": "solid.fillet",
         "params": {"edges": [[flat / 2, 0, top]], "radius": flat / 2}},
    ]
    return {
        "note": f"CamCraftLabs#1229 boss D{r * 2:g} x {h:g} mm on a {PLATE_H:g} mm plate, "
        f"top edge rounded {f:g} mm",
        "commands": [
            {"command": "solid.box",
             "params": {"length": plate, "width": plate, "height": PLATE_H,
                        "corner": [-plate / 2, -plate / 2, 0], "name": "Plate"}},
            {"command": "solid.cylinder",
             "params": {"diameter": r * 2, "height": h, "base": [0, 0, PLATE_H],
                        "operation": "join", "name": "Boss"}},
            {"command": "solid.fillet",
             "params": {"edges": [[r, 0, top]], "radius": f}},
        ] + (on_top if post else []),
    }


def tilt(text, deg):
    """The STEP of a part turned by `deg` about Y through the origin: every point and every
    direction of the file turned by the same angle, as a CAD system writes a turned part."""
    a = math.radians(deg)
    ca, sa = math.cos(a), math.sin(a)
    for kind in ("CARTESIAN_POINT", "DIRECTION", "VECTOR"):
        def turned(m, kind=kind):
            x, y, z = (float(g) for g in m.groups())
            return (f"{kind}('',({fmt(x * ca + z * sa)},"
                    f"{fmt(y)},{fmt(-x * sa + z * ca)})")

        text = re.sub(rf"{kind}\('',\((-?[\d.Ee+-]+),(-?[\d.Ee+-]+),(-?[\d.Ee+-]+)\)", turned, text)
    return text


def name(r, h, f, post=False):
    """The file name of a boss: radius, height and round, as boss_r3_h1p6_f0p5[_post]."""
    word = lambda x: f"{x:g}".replace(".", "p")
    return f"boss_r{word(r)}_h{word(h)}_f{word(f)}" + ("_post" if post else "")


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    sc = os.environ.get("SOLIDCRAFT", "solidcraft-cli")
    made = skipped = 0
    # A round as deep as the boss or as wide as its radius is no round.
    matrix = [(r, h, f, False) for r in RADII for h in HEIGHTS for f in ROUNDS if f < h and f < r]
    for r, h, f, post in (*matrix, *LARGER):
        stem = name(r, h, f, post)
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as fh:
            json.dump(script(r, h, f, post), fh)
            src = fh.name
        try:
            run = subprocess.run([sc, "run", src, "--out", os.path.join(out, stem + ".step"),
                                  "--quiet"], capture_output=True, text=True)
        finally:
            os.unlink(src)
        if run.returncode != 0:
            print(f"{stem}: SolidCraft refused the boss: {run.stderr.strip()}", file=sys.stderr)
            skipped += 1
            continue
        with open(os.path.join(out, stem + ".step")) as fh:
            step = fh.read()
        with open(os.path.join(out, stem + "_t30.step"), "w") as fh:
            fh.write(tilt(step, TILT_DEG))
        made += 2
    print(f"{made} STEP files in {out}" + (f", {skipped} refused" if skipped else ""))
    return 1 if made == 0 else 0


if __name__ == "__main__":
    sys.exit(main())
