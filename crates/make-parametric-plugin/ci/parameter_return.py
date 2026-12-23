"""Is it the plugin or SolidCraft, when a dimension set back through a parameter ends apart from the
same dimension set back by hand (CamCraftLabs#803)?

    python3 -I parameter_return.py --config parameter-return.json --solidcraft-repo DIR
        --package DIR --solidcraft PROGRAM --scratch DIR --out DIR

For each case of the config (a design and one of its sketch dimensions) the dimension is made 10%
larger and set back in three ways, each on a fresh copy of the design:
- "typed": the numbers typed into the dimension itself;
- "by hand": a parameter made with `parameters.add`, the dimension set to its name, and the numbers
  typed into the parameter: no plugin takes part;
- "plugin": the same with the parameter that the plugin's Apply makes.
After each step the bodies, the failing features and every point of the sketch are read. Exits 1 when
"plugin" and "by hand" are not the same after every step, for that is the plugin's fault, or when a
case does not run. Where "typed" and "by hand" differ, SolidCraft does it; that is only reported.
SolidCraft 0.67.0 does: a dimension whose own number is typed keeps its first point, and one that
names a parameter is left to the solver, which may move both ends (its
crates/engine/src/cmd/parameters.rs, `keep_dimension_start`; Apache-2.0). SolidCraft 0.68.0 and
0.70.0 do the same. Reported: https://github.com/tangency-labs/solidcraft/issues/38040
A design of the config is a path in the checkout of SolidCraft (--solidcraft-repo, only read), or,
with "own": true, beside the config. Commands run as argument lists, never through a shell.
Original code, against SolidCraft 0.67.0's `sketch.inspect`, `parameters.add` and `parameters.change`.
"""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import corpus_check  # noqa: E402
import corpus_compare as cmp  # noqa: E402
import plugin_ci  # noqa: E402
import sequence_check  # noqa: E402

ROUTES = ("typed", "by hand", "plugin")
STAGES = ("start", "up", "back")


def look(sketch):
    return [*corpus_check.LOOK, {"command": "sketch.inspect", "params": {"sketch": sketch}}]


def route_steps(route, group, sketch, apply):
    """(the steps of `route`, where each stage's three replies begin). `apply` is the step that has
    the plugin make `group`'s parameter."""
    if route == "typed":
        link, values = [], cmp.by_hand
    elif route == "by hand":
        add = {"name": group["name"], "expression": group["expression"]}
        if group.get("unit") is not None:
            add["unit"] = group["unit"]
        link = [{"command": "parameters.add", "params": add},
                *corpus_check.change({m["param"]: group["name"] for m in group["members"]})]
        values = cmp.by_parameter
    else:
        link, values = [apply], cmp.by_parameter
    steps, at = [], []
    for part in (link, corpus_check.change(values(group, True)), corpus_check.change(values(group, False))):
        steps += part
        at.append(len(steps))
        steps += look(sketch)
    return steps, at


def stage(results, at):
    """What the three replies from `at` on show: the state, and each sketch point's place."""
    doc, measure, sketch = results[at:at + 3]
    return {**cmp.state(doc, measure), "points": {p["id"]: p["at"] for p in sketch["points"]}}


def moved(a, b):
    """The sketch points that are not in the same place: {id: [place in a, place in b]}."""
    ids = sorted(set(a["points"]) | set(b["points"]))
    return {i: [a["points"].get(i), b["points"].get(i)] for i in ids
            if not cmp.same_point(a["points"].get(i), b["points"].get(i), 0.0)}


def apart(a, b):
    """What differs between two routes at one stage, as lines."""
    out = [f"{n} fails only in the first" for n in a["failing"] if n not in b["failing"]]
    out += [f"{n} fails only in the second" for n in b["failing"] if n not in a["failing"]]
    if a["unmeasured"] != b["unmeasured"]:
        out.append(f"not measured: {a['unmeasured']} / {b['unmeasured']}")
    out += cmp.differs(a, b)
    out += [f"point {i}: {p} -> {q}" for i, (p, q) in moved(a, b).items()]
    return out


def compare(routes):
    """(the plugin's faults, where SolidCraft itself parts a typed number from a parameter)."""
    faults, solidcraft = [], []
    for s in STAGES:
        faults += [f"{s}: plugin, not as by hand: {d}"
                   for d in apart(routes["plugin"][s], routes["by hand"][s])]
        solidcraft += [f"{s}: {d}" for d in apart(routes["typed"][s], routes["by hand"][s])]
    return faults, solidcraft


def group_of(scan, parameter):
    """The group of a scan that has the design's `parameter`."""
    for g in scan["groups"]:
        if any(m["param"] == parameter for m in g["members"]):
            return g
    raise ValueError(f"the scan has no group with {parameter}")


def check(run, source, case):
    """One case's row: its routes, stage by stage, and what they say."""
    row = {"design": case["design"], "parameter": case["parameter"]}
    design, error = run.open_copy(source)
    if error:
        return {**row, "faults": [f"not opened: {error}"], "solidcraft": []}
    results, error = run.steps(design, [run.entry("scan")])
    if error:
        return {**row, "faults": [f"scan: {error}"], "solidcraft": []}
    group = group_of(results[0], case["parameter"])
    row["group"] = {k: group.get(k) for k in ("name", "expression", "unit")}
    row["routes"], faults = {}, []
    for route in ROUTES:
        steps, at = route_steps(route, group, case["sketch"], run.entry("apply", {"groups": [group["id"]]}))
        results, error = run.steps(design, steps)
        if error:
            faults.append(f"{route}: {error}")
            continue
        row["routes"][route] = {s: stage(results, k) for s, k in zip(STAGES, at)}
    if faults:
        return {**row, "faults": faults, "solidcraft": []}
    row["faults"], row["solidcraft"] = compare(row["routes"])
    return row


def show(row):
    print(f"## {row['design']} {row['parameter']} {json.dumps(row.get('group'))}")
    for route, stages in row.get("routes", {}).items():
        for s in STAGES:
            now = stages[s]
            print(f"  {route}, {s}: volume {now['volume']}, box {cmp.rounded(now['box'])}, "
                  f"failing {json.dumps(now['failing'])[:400]}")
            for i, (a, b) in moved(stages["start"], now).items():
                print(f"    point {i}: {a} -> {b}")
    for d in row["solidcraft"]:
        print("  SolidCraft, typed -> by hand:", d)
    if not row["solidcraft"] and not row["faults"]:
        print("  NOTE a typed number and a parameter end the same here: look at corpus.json's `expected`")
    for f in row["faults"]:
        print("  FAIL", f)


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--config", "--solidcraft-repo", "--package", "--solidcraft",
                                   "--scratch", "--out"])
    with open(f["--config"], encoding="utf-8") as fh:
        config = json.load(fh)
    scratch = os.path.abspath(f["--scratch"])
    os.makedirs(f["--out"], exist_ok=True)
    zip_path = sequence_check.make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sequence_check.install(zip_path, f["--solidcraft"], scratch)
    rows = []
    for k, case in enumerate(config["cases"]):
        top = os.path.dirname(os.path.abspath(f["--config"])) if case.get("own") else f["--solidcraft-repo"]
        run = corpus_check.Runner(sc, installed, approval, os.path.join(scratch, f"case-{k}"),
                                  config["seconds_per_run"], time.monotonic() + config["seconds_per_case"])
        try:
            row = check(run, os.path.abspath(os.path.join(top, case["design"])), case)
        except corpus_check.OutOfTime:
            row = {"design": case["design"], "parameter": case["parameter"],
                   "faults": ["out of time"], "solidcraft": []}
        show(row)
        rows.append(row)
        fails += [f"{row['design']}: {e}" for e in row["faults"]]
    with open(os.path.join(f["--out"], "parameter-return.json"), "w", encoding="utf-8") as fh:
        json.dump(rows, fh, indent=1)
    if not rows:
        fails.append("no case in the config")
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
