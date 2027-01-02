"""Click-through sequences of the machinability SolidCraft plugin (CamCraftLabs#310), run by
`plugin_ci.py sequences`. Split from plugin_ci.py to keep each file short. Original code.
"""
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dialog  # noqa: E402
from plugin_ci import contains, first_json, install_zip  # noqa: E402


# Sequences (CamCraftLabs#310): `plugin test` runs one entry per case, on a fresh design. A
# sequence runs several entries and commands one after the other on the same open design, with
# its undo history and the plugin's stored rating, the way a person clicks through the panel:
# one `solidcraft-cli run` script of `plugin.run` steps and plain commands (`edit.undo`,
# `inspect.measure`). A step's params may name a finding row of an earlier step's rating,
# {"$row": {"step": k, "rule": "MACH-SHARP-CORNER"}}: the first finding of that rule in the
# reply of step k (from 1), as the panel's row id; with "near": [x, y, z], the finding of that
# rule whose point `at` is nearest; with "in": "rating", from the rating a fix replied with;
# with "kind": "group" or "rule", the list's group or rule row of that rule (CamCraftLabs#309).
# A step's "fillets": n counts the fillet rows of its `document.inspect` timeline. "$SCRATCH" in a
# step's text is the run's own folder, where a step may save the design and open it again
# (`file.save_as`, `doc.open`; CamCraftLabs#396). A step's "absent": [keys] are keys its result must
# not have. "as_step": k on an `inspect.measure` step asks for the bodies of step k (from 1): as many, with the
# same volumes in the same places (CamCraftLabs#1669). A sequence's "user_data" is what the plugin's user storage holds before the first step,
# {key: value}, for example what an older version left there (CamCraftLabs#462). A step with
# "dialog": true is the user's run from the entry's dialog, which sends its other fields too; without
# it, a step with an entry and no "panel" is the call of a script, which keeps nothing (CamCraftLabs#1631).
# A step {"$call": {"step": k}} is the first fix call in the reply of step k, unchanged, as an agent sends
# it; with "in": "rating", of the rating a fix replied with; with "entry", the first call of that entry.

SCRATCH = "$SCRATCH"


def in_scratch(value, folder):
    """`value` with "$SCRATCH" in each string replaced by `folder`."""
    if isinstance(value, dict):
        return {k: in_scratch(v, folder) for k, v in value.items()}
    if isinstance(value, list):
        return [in_scratch(v, folder) for v in value]
    if isinstance(value, str):
        return value.replace(SCRATCH, folder)
    return value


def step_result(raw):
    """What a step's expectations are matched with: an entry's own reply, a command's result."""
    if isinstance(raw, dict) and "result" in raw:
        return raw["result"]
    return raw


def row_of(ref, results):
    """The row id that a {"$row": ...} reference names, or None while step k has not run."""
    k, rule, near = ref["step"], ref.get("rule"), ref.get("near")
    if len(results) < k:
        return None
    reply = step_result(results[k - 1])
    kind = ref.get("kind")
    if kind in ("group", "rule"):
        # The list's group or rule row (CamCraftLabs#309), from the reply's `groups`.
        for g in reply.get("groups", []):
            if rule is None or g.get("rule_id") == rule:
                return g["row" if kind == "group" else "rule_row"]
        raise ValueError(f"step {k} has no {kind} row of {rule}")
    findings = [f for f in (reply.get(ref["in"], {}) if "in" in ref else reply).get("findings", [])
                if rule is None or f.get("rule_id") == rule]
    if near is not None:
        findings.sort(key=lambda f: sum((a - b) ** 2 for a, b in zip(f.get("at", []), near)))
        if findings and sum((a - b) ** 2 for a, b in zip(findings[0].get("at", []), near)) > 1e-6:
            findings = []
    if findings:
        return findings[0]["row"]
    raise ValueError(f"step {k} has no finding of {rule} at {near}")


def call_of(ref, results):
    """The entry and the parameters of the fix call that a {"$call": ...} step names, or None while step k
    has not run."""
    k = ref["step"]
    if len(results) < k:
        return None
    reply = step_result(results[k - 1])
    for f in (reply.get(ref["in"], {}) if "in" in ref else reply).get("findings", []):
        for call in f.get("fix_calls", []):
            if ref.get("entry") in (None, call["entry"]):
                return call
    raise ValueError(f"step {k} has no fix call for {ref}")


def fillets(result):
    """The fillet features in the timeline of a `document.inspect` result."""
    rows = result.get("timeline", []) if isinstance(result, dict) else []
    return sum(1 for r in rows if "fillet" in str(r.get("type", "")).lower())


def resolve(value, results):
    """`value` with each row reference replaced; None when one needs a step not yet run."""
    if isinstance(value, dict):
        if set(value) == {"$row"}:
            return row_of(value["$row"], results)
        if "$call" in value:
            call = call_of(value["$call"], results)
            return call and {**{k: v for k, v in value.items() if k != "$call"}, **call}
        out = {}
        for k, v in value.items():
            r = resolve(v, results)
            if r is None and v is not None:
                return None
            out[k] = r
        return out
    if isinstance(value, list):
        out = [resolve(v, results) for v in value]
        return None if any(r is None and v is not None for r, v in zip(out, value)) else out
    return value


def script(steps, installed, approval):
    """The `solidcraft-cli run` script of resolved steps."""
    commands = []
    for s in steps:
        if "entry" in s:
            params = s.get("params", {})
            if s.get("dialog"):
                params = dialog.of_entry(installed, s["entry"], params)
            commands.append({"command": "plugin.run", "params": {
                "path": installed, "approval": approval, "entry": s["entry"], "params": params}})
        else:
            commands.append({"command": s["command"], "params": s.get("params", {})})
    return {"commands": commands}


def seed(settings, pid, user_data):
    """Writes `user_data` where SolidCraft keeps plugin `pid`'s user storage under `settings`."""
    folder = os.path.join(settings, "plugin-user-data")
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, f"{pid}.json"), "w", encoding="utf-8") as f:
        json.dump(user_data, f)


def run_steps(sc, steps, design, scratch, n, user_data=None, pid="machinability"):
    """Runs the steps on a fresh copy of the design with fresh user settings (the plugin's
    stored rating starts empty, or with `user_data`). Returns (results, error)."""
    d = os.path.join(scratch, f"run-{n}")
    os.makedirs(os.path.join(d, "settings"), exist_ok=True)
    if user_data is not None:
        seed(os.path.join(d, "settings"), pid, user_data)
    path = os.path.join(d, "script.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(in_scratch(steps, os.path.abspath(d)), f)
    env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(d, "settings"))
    p = subprocess.run(sc + ["run", path, "--in", design, "--results"],
                       capture_output=True, text=True, check=False, env=env)
    try:
        out = first_json(p.stdout)
    except ValueError:
        out = {}
    if p.returncode == 0 and isinstance(out, list):
        return out, None
    results = out.get("results", []) if isinstance(out, dict) else []
    error = (out.get("error") if isinstance(out, dict) else None) or p.stderr[-2000:] or f"exit {p.returncode}"
    return results, json.dumps(error) if not isinstance(error, str) else error


# What "as_step" compares of two `inspect.measure` results.
MEASURED = ("body_count", "total", "bodies")


def differs(got, first):
    """Where the measurement `got` is not `first`, which must be one of at least one body."""
    if not isinstance(first, dict) or not first.get("bodies"):
        return ["that step measured no body"]
    return contains(got, {k: first[k] for k in MEASURED if k in first}, "result")


def check_steps(steps, results, error):
    """Each step's expectations against its result; the last step may expect an error."""
    fails = []
    for i, s in enumerate(steps):
        label = f"step {i + 1} ({s.get('entry') or s.get('command') or 'a returned call'})"
        if "expect_error" in s:
            if i != len(steps) - 1:
                fails.append(f"{label}: only the last step may expect an error")
            elif error is None or s["expect_error"] not in error:
                fails.append(f"{label}: expected an error with {s['expect_error']!r}, got {error!r}")
            continue
        if i >= len(results):
            fails.append(f"{label}: did not run: {error}")
            break
        got = step_result(results[i])
        wrong = [f"{label}: {e}" for e in contains(got, s.get("expect", {}), "result")]
        # A fix that was refused says why.
        if wrong and isinstance(got, dict) and got.get("applied") is False:
            wrong.append(f"{label}: the plugin says: {got.get('why') or got.get('status')}")
        fails += wrong
        fails += [f"{label}: result.{k} is there: {got[k]!r}" for k in s.get("absent", [])
                  if isinstance(got, dict) and k in got]
        if "as_step" in s:
            first = step_result(results[s["as_step"] - 1])
            fails += [f"{label}: not as in step {s['as_step']}: {e}" for e in differs(got, first)]
        if "fillets" in s and fillets(got) != s["fillets"]:
            fails.append(f"{label}: {fillets(got)} fillet(s) in the timeline, expected {s['fillets']}")
    if error is not None and not (steps and "expect_error" in steps[-1]):
        fails.append(f"the run failed: {error}")
    return fails


def sequence(seq, sc, installed, approval, designs, scratch):
    design = os.path.abspath(os.path.join(designs, seq["design"]))
    steps, results, n = seq["steps"], [], 0
    before, pid = seq.get("user_data"), os.path.basename(installed)
    while True:
        resolved = [resolve(s, results) for s in steps]
        todo = next((i for i, s in enumerate(resolved) if s is None), None)
        n += 1
        if todo is None:
            results, error = run_steps(sc, script(resolved, installed, approval), design, scratch, n, before, pid)
            return check_steps(steps, results, error)
        # Run the steps before the first one that needs a row, to read that row.
        results, error = run_steps(sc, script(resolved[:todo], installed, approval), design, scratch, n, before, pid)
        if error is not None:
            return check_steps(steps[:todo], results, error)


def sequences(zip_path, folder, designs, solidcraft, scratch, plugin_id="machinability"):
    sc, installed, approval, fails = install_zip(zip_path, solidcraft, scratch, plugin_id)
    names = sorted(f for f in os.listdir(folder) if f.endswith(".json"))
    if not names:
        fails.append(f"no sequence in {folder}")
    for name in names:
        with open(os.path.join(folder, name), encoding="utf-8") as f:
            seq = json.load(f)
        got = sequence(seq, sc, installed, approval, designs, os.path.join(scratch, name[:-5]))
        print(f"{name}: {'ok' if not got else 'FAILED'} ({len(seq['steps'])} steps) {seq.get('description', '')}")
        fails += [f"{name}: {e}" for e in got]
    return fails
