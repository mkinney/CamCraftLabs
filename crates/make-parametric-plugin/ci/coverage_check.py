"""The coverage sweep of the Make Parametric SolidCraft plugin (CamCraftLabs#742).

    python3 -I coverage_check.py --package DIR --cases DIR[,DIR] --solidcraft PROGRAM --scratch DIR

One case per SolidCraft feature kind (coverage/*.json), and the worked examples (examples/*.json).
A case builds its own small design from commands (no design file), then:
1. scan: the plugin's `scan` finds every plain-number input of each checked feature, with the right
   quantity (length in mm, angle in deg, count with no unit), and exactly the fields the case
   lists. `parameters.list` is read in the same run, and each nonzero plain-number input it lists
   for that feature, and each driving sketch dimension of the design, must be in the scan too, so
   a field the case forgot is caught;
2. apply: `apply` makes the case's parameters (each the group holding one owner's field, under the
   case's name), and the part measures as before;
3. follows: each parameter is set to its new expression, the design rebuilds, and the part measures
   like the reference design (the case's design drawn with the new numbers): body count, volume,
   bounding box, and with "radii": true the radii of its cylindrical faces.
A case with "skip" is a kind Make Parametric cannot change in SolidCraft 0.67, or a sketch with no
dimension yet: the scan must run without error and list the feature under `skipped` with that reason, and offer nothing of it.
Each case runs as `solidcraft-cli run` scripts on a fresh design (no --in), as the package's
designs are made. Commands run as argument lists, never through a shell. Original code.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402
import sequence_check  # noqa: E402

UNIT = {"length": "mm", "angle": "deg", "count": ""}
TOLERANCE = 1e-6
BOX_TOLERANCE = 1e-4


def run_script(sc, commands, scratch, tag):
    """Runs `commands` on a new design. Returns (results, error)."""
    d = os.path.join(scratch, tag)
    os.makedirs(os.path.join(d, "settings"), exist_ok=True)
    path = os.path.join(d, "script.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"commands": commands}, f)
    env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(d, "settings"))
    p = subprocess.run(sc + ["run", path, "--results"], capture_output=True, text=True,
                       check=False, env=env)
    try:
        out = plugin_ci.first_json(p.stdout)
    except ValueError:
        out = {}
    if p.returncode == 0 and isinstance(out, list):
        return [plugin_sequences.step_result(r) for r in out], None
    results = out.get("results", []) if isinstance(out, dict) else []
    error = (out.get("error") if isinstance(out, dict) else None) or p.stderr[-2000:] or f"exit {p.returncode}"
    return [plugin_sequences.step_result(r) for r in results], str(error)


def entry(installed, approval, name, params=None):
    return {"command": "plugin.run", "params": {
        "path": installed, "approval": approval, "entry": name, "params": params or {}}}


def plain(expression):
    """The plugin's own test of a plain number (src/scan.rs `is_plain`), for the cross-check."""
    s = (expression or "").strip()
    for u in ("inch", "deg", "rad", "mm", "cm", "in", "ft", "m", "°"):
        if s.endswith(u):
            s = s[: -len(u)].strip()
            break
    if not s or s[0] not in "0123456789.-+" or any(c not in "0123456789.-+eE" for c in s):
        return False
    try:
        return float(s) == float(s)
    except ValueError:
        return False


def members_of(scan, owner):
    """`owner`'s inputs in a scan reply: [{field, quantity, param, group, value}], in order."""
    out = []
    for g in scan.get("groups", []):
        for m in g.get("members", []):
            if m.get("owner") == owner:
                out.append({"field": m.get("field"), "quantity": g.get("quantity"),
                            "param": m.get("param"), "group": g.get("id"), "value": g.get("value")})
    return out


def listed_plain(plist, params_of_owner):
    """The parameters of `params_of_owner` that `parameters.list` lists as nonzero plain numbers."""
    rows = {r.get("name"): r for r in plist.get("parameters", [])}
    out = {}
    for p in params_of_owner:
        r = rows.get(p)
        if r and plain(r.get("expression")) and r.get("value") not in (0, 0.0, None):
            out[p] = r
    return out


def owner_rows(plist, owner):
    """The parameters `parameters.list` gives a feature (by its `feature` field)."""
    return [r.get("name") for r in plist.get("parameters", [])
            if r.get("feature") == owner and r.get("source") == "feature"]


def check_scan(case, scan, plist):
    """What the scan got wrong for each checked owner of `case`."""
    fails = []
    rows = {r.get("name"): r for r in plist.get("parameters", [])}
    for owner, want in case.get("inputs", {}).items():
        got = members_of(scan, owner)
        got_q = sorted((m["field"], m["quantity"]) for m in got)
        want_q = sorted((w["field"], w["quantity"]) for w in want)
        if got_q != want_q:
            fails.append(f"{owner}: scanned (field, quantity) {got_q} != {want_q}")
        for m in got:
            unit = (rows.get(m["param"]) or {}).get("unit")
            if m["quantity"] in UNIT and unit != UNIT[m["quantity"]]:
                fails.append(f"{owner}.{m['field']}: SolidCraft's unit {unit!r} is not {UNIT[m['quantity']]!r}")
        scanned = {m["param"] for m in got}
        missed = set(listed_plain(plist, owner_rows(plist, owner))) - scanned
        if missed:
            fails.append(f"{owner}: plain inputs {sorted(missed)} are in parameters.list, not in the scan")
    # A sketch dimension's row does not name its sketch, so the whole design's are compared.
    dims = [r.get("name") for r in plist.get("parameters", []) if r.get("source") == "sketch"]
    offered = {m.get("param") for g in scan.get("groups", []) for m in g.get("members", [])}
    missed = set(listed_plain(plist, dims)) - offered
    if missed:
        fails.append(f"sketch dimensions {sorted(missed)} are in parameters.list, not in the scan")
    return fails


def check_skip(case, scan):
    skip = case["skip"]
    fails = []
    hits = [s for s in scan.get("skipped", []) if s.get("owner") == skip["owner"]]
    if not any(s.get("reason") == skip["reason"] for s in hits):
        fails.append(f"{skip['owner']}: not skipped as {skip['reason']}: {hits}")
    if members_of(scan, skip["owner"]):
        fails.append(f"{skip['owner']}: offered although {skip['reason']}")
    return fails


def pick(scan, p):
    """The scanned input that a case's parameter names: its owner's field (and value, if given)."""
    for m in members_of(scan, p["owner"]):
        if m["field"] == p["field"] and ("value" not in p or close(m["value"], p["value"])):
            return m
    raise ValueError(f"no scanned input {p['owner']}.{p['field']}")


def chosen(case, scan):
    """The apply params of the case: {"groups": [ids], "names": {id: name}}."""
    ids, names = [], {}
    for p in case.get("parameters", []):
        gid = pick(scan, p)["group"]
        if gid not in ids:
            ids.append(gid)
            names[gid] = p["name"]
    return {"groups": ids, "names": names}


def close(a, b, tol=TOLERANCE):
    return isinstance(a, (int, float)) and isinstance(b, (int, float)) and \
        abs(a - b) <= tol * max(abs(a), abs(b), 1.0)


def measure_steps(case):
    steps = [{"command": "inspect.measure", "params": {}}]
    if case.get("radii"):
        steps.append({"command": "model.faces", "params": {"body": case["radii"]}})
    return steps


def radii(faces):
    """The sorted radii of the cylindrical faces of a `model.faces` result."""
    out = []
    for f in faces.get("faces", []) if isinstance(faces, dict) else []:
        r = (f.get("cylinder") or {}).get("radius")
        if isinstance(r, (int, float)):
            out.append(round(r, 4))
    return sorted(out)


def bbox(measure):
    """The bounding box of all bodies of an `inspect.measure` result, [min x, y, z, max x, y, z]."""
    lo, hi = None, None
    for b in measure.get("bodies", []):
        box = b.get("bbox") or {}
        if "min" not in box or "max" not in box:
            continue
        lo = list(box["min"]) if lo is None else [min(a, c) for a, c in zip(lo, box["min"])]
        hi = list(box["max"]) if hi is None else [max(a, c) for a, c in zip(hi, box["max"])]
    return None if lo is None else lo + hi


def compare(got, want, what):
    """What differs between two measures (the results of `measure_steps`)."""
    fails = [f"{what}: {e}" for e in sequence_check.same_measure(got[0], want[0])]
    gb, wb = bbox(got[0]), bbox(want[0])
    if gb is None or wb is None:
        fails.append(f"{what}: no bounding box in inspect.measure")
    elif not all(close(a, b, BOX_TOLERANCE) for a, b in zip(gb, wb)):
        fails.append(f"{what}: bounding box {gb} != {wb}")
    if len(got) > 1 and radii(got[1]) != radii(want[1]):
        fails.append(f"{what}: cylinder radii {radii(got[1])} != {radii(want[1])}")
    return fails


def run_case(case, sc, installed, approval, scratch):
    """Runs one case. Returns (row, fails): its coverage row and what failed."""
    row = {"kind": case["kind"], "scanned": "no", "applied": "no", "follows": "no"}
    design = case["design"]
    m = measure_steps(case)
    first = design + [entry(installed, approval, "scan"),
                      {"command": "parameters.list", "params": {}}] + m
    res, err = run_script(sc, first, scratch, "scan")
    if err is not None:
        return row, [f"scan run: {err}"]
    n = len(design)
    scan, plist, before = res[n], res[n + 1], res[n + 2:]
    if "skip" in case:
        fails = check_skip(case, scan)
        row.update(scanned="skipped" if not fails else "no", applied="-", follows="-")
        return row, fails
    fails = check_scan(case, scan, plist)
    row["scanned"] = "yes" if not fails else "no"
    try:
        params = chosen(case, scan)
    except ValueError as e:
        return row, fails + [str(e)]
    changes = [{"command": "parameters.change", "params": {"name": p["name"], "expression": p["to"]}}
               for p in case["parameters"]]
    second = design + [entry(installed, approval, "apply", params)] + m + changes + m
    res, err = run_script(sc, second, scratch, "apply")
    if err is not None:
        return row, fails + [f"apply run: {err}"]
    applied, after_apply, after_change = res[n], res[n + 1:n + 1 + len(m)], res[n + 1 + len(m) + len(changes):]
    apply_fails = compare(after_apply, before, "after apply, unchanged")
    if applied.get("applied") is not True:
        apply_fails.append(f"apply: {applied}")
    row["applied"] = "yes" if not apply_fails else "no"
    ref, err = run_script(sc, case["reference"] + m, scratch, "reference")
    if err is not None:
        return row, fails + apply_fails + [f"reference run: {err}"]
    want = ref[len(case["reference"]):]
    follow_fails = compare(after_change, want, "after the change, like the reference")
    if not compare(after_change, before, "x"):
        follow_fails.append("the change changed nothing that is measured: the case tests nothing")
    row["follows"] = "yes" if not follow_fails else "no"
    row["evidence"] = evidence(case, scan, before, after_change, want)
    return row, fails + apply_fails + follow_fails


def evidence(case, scan, before, after, want):
    """One line of what was measured, for the log: the scanned inputs, the volume and the box
    before, after the change and of the reference."""
    def m(x):
        b = bbox(x[0]) or []
        size = "x".join(f"{hi - lo:g}" for lo, hi in zip(b[:3], b[3:]))
        return f"{(x[0].get('total') or {}).get('volume_mm3', 0):.3f} mm3 {size}" + (
            f" r{radii(x[1])}" if len(x) > 1 else "")
    found = ", ".join(f"{o}.{i['field']}={i['value']:g} {i['quantity']}"
                      for o in case.get("inputs", {}) for i in members_of(scan, o))
    return f"scanned [{found}]; before {m(before)}; after {m(after)}; reference {m(want)}"


def cases(folders):
    for folder in folders:
        for name in sorted(x for x in os.listdir(folder) if x.endswith(".json")):
            with open(os.path.join(folder, name), encoding="utf-8") as f:
                yield name[:-5], json.load(f)


def table(rows):
    lines = ["| case | kind | scanned | applied | follows | notes |", "|---|---|---|---|---|---|"]
    for r in rows:
        lines.append(f"| {r['case']} | {r['kind']} | {r['scanned']} | {r['applied']} | {r['follows']} | {r.get('notes', '')} |")
    return "\n".join(lines)


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--package", "--cases", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(f["--scratch"])
    zip_path = sequence_check.make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sequence_check.install(zip_path, f["--solidcraft"], scratch)
    rows = []
    for name, case in cases(f["--cases"].split(",")):
        try:
            row, got = run_case(case, sc, installed, approval, os.path.join(scratch, name))
        except (ValueError, KeyError, IndexError, TypeError, AttributeError) as e:
            row, got = {"kind": case.get("kind", "?"), "scanned": "?", "applied": "?", "follows": "?"}, [f"{type(e).__name__}: {e}"]
        row["case"] = name
        row["notes"] = case.get("skip", {}).get("reason", "") if not got else "FAILED"
        rows.append(row)
        print(f"{name}: {'ok' if not got else 'FAILED'} {row.get('evidence', '')}")
        fails += [f"{name}: {e}" for e in got]
    print(table(rows))
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as fh:
            fh.write("## Make Parametric coverage\n\n" + table(rows) + "\n")
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
