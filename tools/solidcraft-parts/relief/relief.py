"""Corner relief on the made-up parts of CamCraftLabs#1285, measured by SolidCraft headless.

For each <part>.json beside this file and each shape (diagonal, side): SolidCraft makes the part,
`machinability fix --shape` relieves it, the square part goes in 1 mm above the floor, and
SolidCraft counts the overlaps and measures the gap to the walls, which must be the 0.05 mm that
the square part is smaller on each side.

A part's script has: `commands` (the part), `square` (the square part, when it is not in the part
already), `up` (away from the floor), `arguments` (of the CLI) and `relieved` (how many corners
each shape relieves; the others are left with a reason).

Usage: relief.py --cli <machinability> [--solidcraft <command>] [--store <folder>] [part ...]
--store writes <part>.step and <part>-<shape>.step, which every CI reads without SolidCraft
(crates/machinability-plugin/tests/relieve.rs). The STEP reader is the CLI's own choice.
Original code, Python standard library only.
"""
import argparse
import json
import pathlib
import shlex
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
GAP = 0.05  # mm, on each side of the square part
NEAR = 0.5  # mm, how far SolidCraft looks for the walls


def run(args):
    p = subprocess.run([str(a) for a in args], capture_output=True, text=True, check=False)
    if p.returncode:
        raise RuntimeError(f"{p.args[:3]}: {(p.stderr or p.stdout)[-800:]}")
    return p.stdout


def write(path, commands):
    path.write_text(json.dumps({"commands": commands}), encoding="utf-8")
    return path


def fit(sc, part, design, work):
    """(overlaps, gaps in mm) of the square part in the changed design."""
    names = [c["params"]["body_name"] for c in part.get("square", []) if "body_name" in c["params"]]
    lift = {"bodies": names or ["Key"], "translate": [f"{x} mm" for x in part["up"]]}
    script = write(work / "measure.json", part.get("square", []) + [
        {"command": "solid.move", "params": lift},
        {"command": "inspect.interference", "params": {}},
        {"command": "inspect.clearance", "params": {"clearance": NEAR}}])
    out = work / "measured.json"
    run([*sc, "run", script, "--in", design, "--results", "--json-out", out])
    got = json.loads(out.read_text(encoding="utf-8"))
    overlap, clear = (got if isinstance(got, list) else got["results"])[-2:]
    return overlap["count"], [n["distance_mm"] for n in clear["near"]]


def check(name, sc, cli, store, work):
    part = json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
    design, step = work / f"{name}.sc", work / f"{name}.step"
    run([*sc, "run", write(work / "part.json", part["commands"]), "--save", design, "--out", step, "--quiet"])
    if store:
        shutil.copy(step, store / step.name)
    fails = []
    for shape in ("diagonal", "side"):
        fixed, out = work / f"{name}-{shape}.sc", work / f"{name}-{shape}.step"
        reply = json.loads(run([*cli, "fix", design, "--rule", "MACH-SHARP-CORNER", "--shape", shape, "--out", out,
                                "--save", fixed, "--format", "json", *part["arguments"]]))
        corners = reply["outcome"]["corners"]
        overlaps, gaps = fit(sc, part, fixed, work)
        ok = (corners == part["relieved"][shape] and overlaps == 0
              and gaps and all(abs(g - GAP) < 1e-3 for g in gaps))
        # A corner that stays sharp fits the square part as it is.
        print(f"{name} {shape}: {corners} corners relieved, {overlaps} overlaps, "
              f"gap {', '.join(f'{g:.4f}' for g in gaps) or 'none'} mm: {'ok' if ok else 'FAILED'}")
        if not ok:
            fails.append(f"{name} {shape}")
        if store:
            shutil.copy(out, store / out.name)
    return fails


def main():
    a = argparse.ArgumentParser(description="Corner relief on the parts of CamCraftLabs#1285.")
    a.add_argument("--cli", required=True, type=shlex.split)
    a.add_argument("--solidcraft", default="solidcraft-cli", type=shlex.split)
    a.add_argument("--store", type=pathlib.Path)
    a.add_argument("part", nargs="*")
    o = a.parse_args()
    if o.store:
        o.store.mkdir(parents=True, exist_ok=True)
    fails = []
    for name in o.part or sorted(p.stem for p in HERE.glob("*.json")):
        with tempfile.TemporaryDirectory() as work:
            try:
                fails += check(name, o.solidcraft, o.cli, o.store, pathlib.Path(work))
            except (RuntimeError, KeyError, ValueError) as e:
                print(f"{name}: FAILED: {e}")
                fails.append(name)
    if fails:
        sys.exit(f"{len(fails)} failed: {', '.join(fails)}")


if __name__ == "__main__":
    main()
