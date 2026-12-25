#!/usr/bin/env python3
"""Draws hinges of many sizes with SolidCraft and measures the bodies (CamCraftLabs#1297).

For each case: every feature builds without an error or a warning, each body has the calculated
volume (a blank has its leaf's), and from closed to the asked opening the bodies keep their gaps.
Then sizes are changed in the drawn design, as a user does, and it must still build and keep them.

Usage: design_check.py <folder for the files> [case ...]
Needs solidcraft-cli on PATH and cargo. Original script; standard library only.
"""

import concurrent.futures
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
CASES = json.loads((pathlib.Path(__file__).parent / "design-cases.json").read_text())
VOLUME = 1e-4  # as a part of the volume
GAP = 1e-3  # mm


def call(args, **more):
    done = subprocess.run(args, capture_output=True, text=True, **more)
    if done.returncode:
        raise RuntimeError(f"{args[0]} {args[1]}: {done.stderr.strip() or done.stdout[-800:]}")
    return done.stdout


def make(name, form, folder):
    """The design script and the check of one case, made by the crate."""
    out = folder / name
    call(["cargo", "run", "-q", "--locked", "-p", "shop-recipes-plugin", "--bin", "shop-recipe",
          "--", "hinge", json.dumps(form), str(out)], cwd=ROOT)
    return (json.loads((out / "design.json").read_text())["commands"],
            json.loads((out / "check.json").read_text()))


def replies(commands, path):
    """The reply of each command of a script, run in one SolidCraft session."""
    path.write_text(json.dumps({"commands": commands}))
    return json.loads(call(["solidcraft-cli", "run", str(path), "--results",
                            "--param-check", "strict"]))


def eval_faults(commands, volumes, path):
    path.write_text(json.dumps({"commands": commands}))
    state = json.loads(call(["solidcraft-cli", "eval", str(path)]))
    bad = [f"{f['name']}: {f['error'] or f['warning']}" for f in state["timeline"]
           if f["error"] or f["warning"]]
    got = {b["name"]: b["volume_mm3"] for b in state["bodies"]}
    if volumes is not None:
        want = {v["body"]: v["mm3"] for v in volumes}
        if set(got) != set(want):
            bad.append(f"bodies {sorted(got)}, not {sorted(want)}")
        bad += [f"{b}: {got.get(b)} mm3, not {v}" for b, v in want.items()
                if abs((got.get(b) or 0) - v) > VOLUME * v]
    return bad


def measure(commands, motion, places, path):
    """The clearance reply of each (angle, pair) of `places`."""
    steps, asked = list(commands), []
    for value, pair in places:
        steps.append({"command": "parameters.change", "params": {
            "name": motion["parameter"], "expression": f"{value} {motion['unit']}"}})
        asked.append(len(steps))
        steps.append({"command": "inspect.clearance", "params": pair["call"]})
    got = replies(steps, path)
    return [got[k].get("result", got[k]) for k in asked]


def motion_faults(commands, motion, path):
    places = [(v, p) for v in motion["values"] for p in motion["pairs"]]
    found = list(zip(places, measure(commands, motion, places, path)))
    end = max(motion["values"])
    # Where SolidCraft's kernel gives up, the places beside it count, as in the plugin
    # (check::beside). At least one of them must be measured, and none may be a collision.
    for (value, pair), reply in [f for f in found if f[1]["unchecked_count"]]:
        beside = [(v, pair) for v in (value - 0.5, value + 0.5, value - 1, value + 1)
                  if 0 <= v <= end]
        near = list(zip(beside, measure(commands, motion, beside, path)))
        good = [f for f in near if not f[1]["unchecked_count"]]
        if good:
            found.remove(((value, pair), reply))
            found += good
    bad = []
    for (value, pair), reply in found:
        names = " and ".join(pair["call"]["pairs"][0])
        if reply["overlaps"] or reply["unchecked_count"] or reply["bodies"] != 2:
            bad.append(f"{names} at {value}: {json.dumps(reply)[:300]}")
        bad += [f"{names} at {value}: {n['distance_mm']} mm, not {pair['gap']}"
                for n in reply["near"] if n["distance_mm"] < pair["gap"] - GAP]
    return bad


def check(case, folder):
    name = case["name"]
    commands, want = make(name, case["form"], folder)
    bad = eval_faults(commands, want["volumes"], folder / f"{name}.eval.json")
    bad += motion_faults(commands, want["motion"], folder / f"{name}.motion.json")
    changes = [{"command": "parameters.change", "params": {"name": k, "expression": v}}
               for k, v in case.get("change", {}).items()]
    if changes:
        # The same sizes typed in the form at once are what the changed design must be.
        _, target = make(f"{name}-changed", {**case["form"], **case["changed_form"]}, folder)
        found = eval_faults(commands + changes, target["volumes"], folder / f"{name}.changed.json")
        bad += [f"changed: {b}" for b in found]
    return bad


def main():
    folder = pathlib.Path(sys.argv[1]).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    cases = [c for c in CASES if not sys.argv[2:] or c["name"] in sys.argv[2:]]
    call(["cargo", "build", "-q", "--locked", "-p", "shop-recipes-plugin"], cwd=ROOT)
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for case, job in [(c, pool.submit(check, c, folder)) for c in cases]:
            try:
                bad = job.result()
            except RuntimeError as e:
                bad = [str(e)]
            failed += bool(bad)
            print(f"{'FAIL' if bad else 'ok  '} {case['name']}")
            for line in bad:
                print(f"     {line}")
    print(f"{len(cases) - failed} of {len(cases)} cases are good")
    return 1 if failed or not cases else 0


if __name__ == "__main__":
    sys.exit(main())
