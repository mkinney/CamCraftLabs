"""The Make Parametric plugin's headless pictures (CamCraftLabs#742): the sample plate as drawn, and
after the plugin's Apply with two of the new parameters changed.

    python3 -I pictures.py --package DIR --solidcraft PROGRAM --scratch DIR --out DIR

Installs the package the way Install does, then scans and applies on designs/plate.json's plate, so
the second picture is made through the plugin and not drawn by hand. `solidcraft-cli snapshot` draws
both with one camera (so the longer plate looks longer), and rsvg-convert puts the captions on:
  <out>/docs/cover.png                               1200 x 900, the Workshop cover: both plates
  <out>/docs/images/01-plate-as-drawn.png            1200 x 900
  <out>/docs/images/02-plate-after-the-change.png    1200 x 900
  <out>/icon-<size>.png                              the icon, to look at; not shipped
The names and the first values in the captions are the plugin's own scan reply. These are pictures
of the part; the panel needs SolidCraft's window (docs/make-parametric-plugin.md, "Pictures").
Needs a Vulkan driver (CI: Mesa's lavapipe) and rsvg-convert. Original code.
"""
import base64
import json
import os
import subprocess
import sys
from xml.sax.saxutils import escape

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import sequence_check as sc  # noqa: E402

# The parameters Apply makes here, and the ones changed after it.
GROUPS = ["plate_length", "fillet_radius", "m6_clearance"]
CHANGES = {"plate_length": "140 mm", "fillet_radius": "10 mm"}
# One view for both plates: its target is the middle of the longer one (mm; angles in radians).
CAMERA = {"target": [70, 30, 5], "yaw": -0.6, "pitch": 0.85, "distance": 190, "fov": 0}
COVER_DISTANCE = 150  # the cover's two pictures are low and wide: closer
WIDTH, HEIGHT, BAND_HEIGHT = 1200, 900, 110  # the band holds the captions
INK, BLUE, BAND = "#34465b", "#236ead", "#ffffff"


def steps():
    out = [{"entry": "scan"}, {"entry": "apply", "params": {"groups": GROUPS}},
           {"command": "file.save_as", "params": {"path": "$SCRATCH/before.sc"}}]
    out += [{"command": "parameters.change", "params": {"name": n, "expression": v}} for n, v in CHANGES.items()]
    return out + [{"command": "file.save_as", "params": {"path": "$SCRATCH/after.sc"}}]


def with_unit(group):
    """A group's value as a person writes it: the expression, with its unit when it has none."""
    text, unit = group["expression"], group.get("unit", "")
    return text if not unit or text.endswith(unit) else f"{text} {unit}"


def captions(scan):
    """(before, after): each a list of (name, value, changed) in GROUPS' order."""
    found = {g["name"]: with_unit(g) for g in scan.get("groups", [])}
    missing = [n for n in GROUPS if n not in found]
    if missing:
        raise SystemExit(f"the scan has no group {', '.join(missing)}: {sorted(found)}")
    before = [(n, found[n], False) for n in GROUPS]
    return before, [(n, CHANGES.get(n, found[n]), n in CHANGES) for n in GROUPS]


def snapshot(solidcraft, design, out, height, distance=CAMERA["distance"]):
    sc.plugin_ci.run([solidcraft, "snapshot", "--in", design, "--out", out, "--width", str(WIDTH), "--height",
                      str(height), "--camera", json.dumps(dict(CAMERA, distance=distance)), "--no-grid", "--no-axes"])


def panel(png, title, rows, top, height):
    """One plate with its caption band below it, as SVG, `height` high from `top`."""
    with open(png, "rb") as f:
        data = base64.b64encode(f.read()).decode("ascii")
    band = BAND_HEIGHT
    out = [f'<image x="0" y="{top}" width="{WIDTH}" height="{height - band}" href="data:image/png;base64,{data}"/>',
           f'<rect x="0" y="{top + height - band}" width="{WIDTH}" height="{band}" fill="{BAND}"/>',
           f'<text x="40" y="{top + height - band + 42}" font-size="30" font-weight="bold" fill="{INK}">'
           f"{escape(title)}</text>"]
    for k, (name, value, changed) in enumerate(rows):
        paint = f'fill="{BLUE}" font-weight="bold"' if changed else f'fill="{INK}"'
        out.append(f'<text x="{40 + k * 385}" y="{top + height - 24}" font-size="26" {paint}>'
                   f"{escape(name)} = {escape(value)}</text>")
    return "\n".join(out)


def to_png(body, out, scratch):
    os.makedirs(os.path.dirname(out), exist_ok=True)
    svg = os.path.join(scratch, os.path.basename(out) + ".svg")
    with open(svg, "w", encoding="utf-8") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" '
                f'viewBox="0 0 {WIDTH} {HEIGHT}" font-family="DejaVu Sans">\n'
                f'<rect width="{WIDTH}" height="{HEIGHT}" fill="{BAND}"/>\n{body}\n</svg>\n')
    sc.plugin_ci.run(["rsvg-convert", "--unlimited", "-o", out, svg])


def main(argv):
    f = sc.plugin_ci.flags(argv[1:], ["--package", "--solidcraft", "--scratch", "--out"])
    scratch, solidcraft, out = os.path.abspath(f["--scratch"]), f["--solidcraft"], os.path.abspath(f["--out"])
    cli, installed, approval, fails = sc.install(
        sc.make_zip(f["--package"], os.path.join(scratch, "dist")), solidcraft, scratch)
    if fails:
        raise SystemExit("; ".join(fails))
    design = os.path.abspath(os.path.join(f["--package"], "tests", "plate.sc"))
    script = sc.plugin_sequences.script(steps(), installed, approval)
    results, error = sc.plugin_sequences.run_steps(cli, script, design, scratch, "pictures", None, sc.PLUGIN_ID)
    if error is not None:
        raise SystemExit(f"the plate could not be made parametric: {error}")
    before, after = captions(sc.plugin_sequences.step_result(results[0]))
    made = os.path.join(scratch, "run-pictures")
    plates = [("before", "As drawn", before, "01-plate-as-drawn.png"),
              ("after", "Two parameters changed", after, "02-plate-after-the-change.png")]
    halves = []
    for k, (name, title, rows, file) in enumerate(plates):
        sc_file, big, half = (os.path.join(made, f"{name}{end}") for end in (".sc", "-big.png", "-half.png"))
        snapshot(solidcraft, sc_file, big, HEIGHT - BAND_HEIGHT)
        snapshot(solidcraft, sc_file, half, HEIGHT // 2 - BAND_HEIGHT, COVER_DISTANCE)
        to_png(panel(big, title, rows, 0, HEIGHT), os.path.join(out, "docs", "images", file), scratch)
        halves.append(panel(half, title, rows, k * HEIGHT // 2, HEIGHT // 2))
    to_png("\n".join(halves), os.path.join(out, "docs", "cover.png"), scratch)
    icon = os.path.join(f["--package"], "icons", f"{sc.PLUGIN_ID}.svg")
    for size in ("16", "24", "128"):
        sc.plugin_ci.run(["rsvg-convert", "-w", size, "-h", size, "-o", os.path.join(out, f"icon-{size}.png"), icon])
    print("pictures:", ", ".join(sorted(os.path.relpath(os.path.join(d, n), out)
                                        for d, _, names in os.walk(out) for n in names)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
