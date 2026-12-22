"""Write data/support/machines.toml: the machine files of one CamCraft commit.

Provenance: reads `assets/machines/*.mch` of NeoTech/Camcraft (our own project
files, JSON) with `git show` and `git ls-tree` only; it never checks out,
fetches or writes in that repository. Nothing else is read.

    python3 -I support/gen_machines.py <camcraft-checkout> [--ref upstream/main] [--out FILE]

For each machine: vendor, model, type, post, the capabilities that the file
shows, max rpm and the travels. What a file cannot tell (for example whether a
rotary axis is indexing or simultaneous) is listed under `unconfirmed`: the
reporter confirms it in the form. Nothing is guessed.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python3 -I` does not add it

DIR = "assets/machines"
# The .mch `kind` values. The file cannot tell a VMC from an HMC, so "mill" is a VMC.
TYPES = {"mill": "mill (VMC)", "router": "router", "lathe": "lathe", "mill-turn": "mill-turn",
         "wire_edm": "wire EDM", "sinker_edm": "sinker EDM", "plasma": "plasma", "laser": "laser"}
# Most files say vendor "Camcraft" (the file's author, not the maker). The maker comes from
# the start of the file name; a file that matches none is a generic example machine.
PREFIX_VENDOR = [
    ("agiecut", "Agie"), ("carbide3d", "Carbide 3D"), ("doosan", "DN Solutions"), ("emco", "EMCO"),
    ("fehlmann", "Fehlmann"), ("g-edm", "G-EDM"), ("haas", "Haas"), ("inventables", "Inventables"),
    ("makera", "Makera"), ("maxicam", "MaxiCAM"), ("mikron", "Mikron"), ("ooznest", "Ooznest"),
    ("sainsmart", "SainSmart"), ("sienci", "Sienci"), ("sodick", "Sodick"), ("tormach", "Tormach"),
]
GENERIC = "Generic"


def git(repo, *args):
    r = subprocess.run(["git", "-C", repo, *args], capture_output=True, check=False)
    if r.returncode != 0:
        raise SystemExit(f"git {' '.join(args)} failed: {r.stderr.decode(errors='replace').strip()}")
    return r.stdout.decode()


def vendor_of(stem, file_vendor):
    if file_vendor and file_vendor.lower() != "camcraft":
        return file_vendor
    for prefix, vendor in PREFIX_VENDOR:
        if stem.startswith(prefix):
            return vendor
    return GENERIC


def walk(parts):
    for p in parts or []:
        yield p
        yield from walk(p.get("parts"))


def derive(doc, kind):
    """Return (capabilities, max_rpm, travels_mm, unconfirmed) from a machine document."""
    kin = doc.get("kinematics", {}).get("default", {})
    unit = kin.get("units", {}).get("length", "mm")
    scale = 25.4 if unit == "inch" else 1.0
    parts = list(walk(kin.get("parts")))
    linear = {p["name"]: p for p in parts if p.get("type") == "linear"}
    rotary = [p["name"] for p in parts if p.get("type") == "rotary"]
    caps, unconfirmed = [], []
    if kind != "wire_edm" and all(a in linear for a in "XYZ"):
        caps.append("3-axis")
    if "U" in linear and "V" in linear:
        caps.append("wire taper")
    for name, cap in (("C", "C axis"), ("B", "B axis")):
        if name in rotary:
            caps.append(cap)
    unconfirmed += [f"rotary axis {n} (indexing or simultaneous)" for n in rotary if n not in ("B", "C")]
    rpm = max([p["spindle"]["max_speed"] for p in parts if "spindle" in p and "max_speed" in p["spindle"]], default=None)
    if any(p.get("spindle", {}).get("rigid_tapping") for p in parts):
        caps.append("rigid tapping")
    coolants = [c.get("name", "").lower() for p in parts for c in p.get("tool_station", {}).get("coolants", [])]
    if any(not n.startswith("through") for n in coolants):
        caps.append("flood, mist or air")
    if any(n.startswith("through") for n in coolants):
        caps.append("through-spindle coolant")
    pockets = doc.get("tooling", {}).get("number_of_tools")
    if isinstance(pockets, int) and pockets > 1:
        caps.append("automatic tool changer")
    # Stroke is the physical axis length; travel can be a wider work-origin band.
    travels = {}
    for name, part in linear.items():
        if "stroke" in part:
            length = part["stroke"]
        elif "travel" in part:
            length = part["travel"]["max"] - part["travel"]["min"]
        else:
            continue
        travels[name] = round(length * scale, 1)
    return caps, rpm, travels, unconfirmed


def render(repo, ref):
    commit = git(repo, "rev-parse", f"{ref}^{{commit}}").strip()
    day = git(repo, "show", "-s", "--format=%cs", commit).strip()
    files = sorted(f for f in git(repo, "ls-tree", "--name-only", commit, f"{DIR}/").split() if f.endswith(".mch"))
    rows, skipped = [], []
    for f in files:
        stem = Path(f).stem
        doc = json.loads(git(repo, "show", f"{commit}:{f}"))
        gen = doc.get("general")
        if gen is None or gen.get("kind") not in TYPES:
            skipped.append(Path(f).name)  # an older file layout, or a kind we have no type for
            continue
        caps, rpm, travels, unconfirmed = derive(doc, gen["kind"])
        rows.append((Path(f).name, vendor_of(stem, gen.get("vendor")), gen["model"], TYPES[gen["kind"]],
                     doc.get("controller", {}).get("post", ""), caps, rpm, travels, unconfirmed))
    lines = [
        "# Generated by support/gen_machines.py. Do not edit by hand.",
        "# The machine files of NeoTech/Camcraft: assets/machines/*.mch, read with git show.",
        "# vendor: the file's vendor, or (when it says Camcraft, the file's author) the maker named by the file name.",
        "# capabilities: only what the file shows. `unconfirmed`: what it cannot show; a reporter confirms it.",
        "# travels_mm: physical stroke, falling back to travel.max - travel.min, converted to mm. max_rpm: highest spindle speed.",
        f"# not listed (older layout or no machine type): {', '.join(skipped) if skipped else 'none'}",
        "# camcraft_date: the commit date of that commit (the date of the list, shown on the page).",
        f'camcraft_commit = "{commit}"',
        f'camcraft_date = "{day}"',
        "",
    ]
    for file, vendor, model, typ, post, caps, rpm, travels, unconfirmed in rows:
        lines += ["[[machine]]", f"file = {json.dumps(file)}", f"vendor = {json.dumps(vendor)}",
                  f"model = {json.dumps(model)}", f"type = {json.dumps(typ)}", f"post = {json.dumps(post)}",
                  f"capabilities = {json.dumps(caps)}"]
        if rpm is not None:
            lines.append(f"max_rpm = {rpm:g}")
        if travels:
            lines.append("travels_mm = { " + ", ".join(f"{k} = {v:g}" for k, v in sorted(travels.items())) + " }")
        if unconfirmed:
            lines.append(f"unconfirmed = {json.dumps(unconfirmed)}")
        lines.append("")
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("checkout")
    ap.add_argument("--ref", default="upstream/main")
    ap.add_argument("--out", default="data/support/machines.toml")
    args = ap.parse_args()
    text = render(args.checkout, args.ref)
    if not re.search(r"^\[\[machine\]\]", text, flags=re.M):
        raise SystemExit("no machine file found")
    Path(args.out).write_text(text, encoding="utf-8")
    print(f"wrote {args.out}", file=sys.stderr)


if __name__ == "__main__":
    main()
