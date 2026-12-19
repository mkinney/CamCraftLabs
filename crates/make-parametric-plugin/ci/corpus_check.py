"""Runs Make Parametric against SolidCraft's own example designs (CamCraftLabs#742).

    python3 -I corpus_check.py --config corpus.json --solidcraft-repo DIR --package DIR
        --solidcraft PROGRAM --scratch DIR --out DIR

DIR of --solidcraft-repo is a checkout of the config's repository at its pinned commit. It is only
read: each design is saved as a copy in the scratch folder first, and only results are written to
--out (corpus.json, corpus.md). For each design:
1. open it (a .json is a command script: SolidCraft runs it) and save a copy; measure it;
2. scan it with the installed plugin;
3. Apply as the button does (the ticked groups): the part must stay as it was;
4. Apply every group of the scan, ticked or not: the part must stay as it was. When that fails,
   each group is applied alone to name the ones at fault, and the others go on;
5. for each new parameter: 10% more (a count: one more), rebuild, measure, set it back, measure.
   The same change is typed into the original design's inputs, without the plugin. The part must
   follow the parameter as it follows the typed numbers (corpus_compare.py `verdict`).
Exits 1 when the plugin fails on a design, or when the checkout does not have the designs that the
config counts. Commands run as argument lists, never through a shell. Original code.
"""
import concurrent.futures
import glob
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import corpus_compare as cmp  # noqa: E402
import corpus_report  # noqa: E402
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402
import sequence_check  # noqa: E402

LOOK = [{"command": "document.inspect", "params": {"timeline": "summary", "bodies": False}},
        {"command": "inspect.measure", "params": {}}]
AT_ONCE = 8
# The most groups one Apply makes (the plugin's MAX_APPLY): the others of a design are not run.
MAX_APPLY = 120
MAX_CHANGES = 500
RETYPED = "the same numbers typed again by hand do this too. "
NO_ANSWER = "no answer"


class Runner:
    """Runs command scripts on one design's copies, each in a SolidCraft of its own."""

    def __init__(self, sc, installed, approval, folder, seconds_per_run, seconds):
        self.sc, self.installed, self.approval = sc, installed, approval
        self.folder, self.seconds, self.n = folder, seconds_per_run, 0
        self.until = time.monotonic() + seconds
        os.makedirs(folder, exist_ok=True)

    def late(self):
        return time.monotonic() > self.until

    def entry(self, name, params=None):
        return {"command": "plugin.run", "params": {
            "path": self.installed, "approval": self.approval, "entry": name,
            "params": params or {}}}

    def call(self, args, out=None):
        """Runs SolidCraft; (what it wrote to `out`, or None; its error, or None)."""
        self.n += 1
        env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(self.folder, f"settings-{self.n}"))
        try:
            p = subprocess.run(self.sc + args, capture_output=True, text=True, check=False,
                               env=env, timeout=self.seconds)
        except subprocess.TimeoutExpired:
            return None, f"{NO_ANSWER} in {self.seconds} s"
        reply = None
        if out and os.path.isfile(out):
            with open(out, encoding="utf-8") as f:
                reply = json.load(f)
        if p.returncode == 0:
            return reply, None
        error = reply.get("error") if isinstance(reply, dict) else None
        if isinstance(error, dict):
            error = error.get("message") or json.dumps(error)
        return reply, self.clean(error or p.stderr.strip()[-600:] or f"exit {p.returncode}")

    def clean(self, text):
        """`text` without this run's folder, so that a report names no path of the machine."""
        return str(text).replace(self.folder + os.sep, "").replace(self.folder, "")

    def steps(self, design, steps):
        """Runs `steps` on `design`; (the results as far as they came, the error or None). A
        feature that fails is no error here: the states show it."""
        script = os.path.join(self.folder, f"script-{self.n + 1}.json")
        out = os.path.join(self.folder, f"results-{self.n + 1}.json")
        with open(script, "w", encoding="utf-8") as f:
            json.dump({"commands": steps}, f)
        reply, error = self.call(["run", script, "--in", design, "--results", "--allow-errors",
                                  "--json-out", out], out)
        results = reply.get("results", []) if isinstance(reply, dict) else reply or []
        return [plugin_sequences.step_result(r) for r in results], error

    def open_copy(self, source):
        """Saves a copy of `source` (a design, or a script to run); (its path, error)."""
        copy = os.path.join(self.folder, "original.sc")
        args = [source, "--script-relative"] if is_script(source) else ["--in", source]
        _, error = self.call(["run", *args, "--allow-errors", "--quiet", "--save", copy])
        return copy, error


def is_script(path):
    """A .json that is a command script; one with a `format` is a saved design."""
    if not path.endswith(".json"):
        return False
    with open(path, encoding="utf-8") as f:
        return "format" not in json.load(f)


def after_steps(run, design, steps, save):
    """Runs `steps` and looks; (the state after them, None) or (None, the error)."""
    tail = [{"command": "file.save_as", "params": {"path": save}}] if save else []
    results, error = run.steps(design, [*steps, *LOOK, *tail])
    if error:
        return None, error
    return cmp.state(results[len(steps)], results[len(steps) + 1]), None


def applied(run, design, base, groups, save=None):
    """Applies `groups` (None: the ticked ones) on `design`. Returns (the state after it, why that
    is wrong or None)."""
    params = {} if groups is None else {"groups": [g["id"] for g in groups]}
    after, error = after_steps(run, design, [run.entry("apply", params)], save)
    if error:
        return None, error
    changed = changes_of(base, after)
    return after, "Apply changed the part: " + "; ".join(changed) if changed else None


def changes_of(base, after):
    return [f"{n}: {e}" for n, e in cmp.new_failures(base, after).items()] + cmp.differs(base, after)


def retyped(run, design, base, groups, after, save):
    """The control of an Apply that changed the part to `after`: the same numbers typed again into
    the same inputs, with no plugin. True when that changes the part in the same way, so that the
    design, and not Apply, is what does not stand still."""
    changes = {p: e for g in groups for p, e in cmp.same_again(g).items()}
    state, error = after_steps(run, design, change_steps(changes), save)
    return error is None and not changes_of(after, state) and not changes_of(state, after)


def apply_all(run, design, base, groups, save, control):
    """Applies every group and saves the design. Returns (the groups applied, [(group, why)], the
    state they leave, what the retyped numbers change as well or None)."""
    after, why = applied(run, design, base, groups, save)
    if why is None:
        return groups, [], base, None
    if after and retyped(run, design, base, groups, after, control):
        return groups, [], after, why
    alone = [(g, applied(run, design, base, [g])[1]) for g in groups if not run.late()]
    bad = [(g, w) for g, w in alone if w]
    good = [g for g, w in alone if not w]
    if good and bad and not applied(run, design, base, good, save)[1]:
        return good, bad, base, None
    return [], bad or [(None, why)], base, None


def change_steps(changes):
    """The `parameters.change` commands for `changes`, as many as SolidCraft needs."""
    pairs = list(changes.items())
    return [{"command": "parameters.change", "params": {"changes": dict(pairs[k:k + MAX_CHANGES])}}
            for k in range(0, len(pairs), MAX_CHANGES)]


def moves(run, design, base, groups, changes):
    """Moves each of `groups` up and back on `design`; {group id: {"up", "back", "error"}}.
    `changes(group, up)` are the parameters to set. After an error, or a part that did not come
    back, the groups that are left start from the design as saved."""
    done, queue, size = {}, list(groups), AT_ONCE
    while queue and not run.late():
        chunk = queue[:size]
        steps, looks = [], []
        for g in chunk:
            at = []
            for up in (True, False):
                steps += change_steps(changes(g, up))
                at.append(len(steps))
                steps += LOOK
            looks.append(at)
        results, error = run.steps(design, steps)
        if error and error.startswith(NO_ANSWER) and len(chunk) > 1:
            size = 1  # Nothing says which one it was: one at a time from here.
            continue
        for g, at in zip(chunk, looks):
            r = {name: cmp.state(results[k], results[k + 1])
                 for name, k in zip(("up", "back"), at) if len(results) > k + 1}
            if "back" not in r:
                r["error"] = error
            done[g["id"]] = r
            queue.pop(0)
            if "back" not in r or cmp.back_problems(base, r):
                break
    return done


def where(group):
    """A group as the report names it: its parameter and the inputs that use it."""
    if group is None:
        return {"parameter": None, "inputs": []}
    return {"parameter": group["name"], "value": group["display"],
            "inputs": [f"{m['owner']}: {m['field']}" for m in group["members"]]}


def check(run, name, source):
    """One design's row of the report."""
    row = {"design": name, "failures": [], "limits": [], "moves": [], "not_run": 0}
    design, error = run.open_copy(source)
    if error:
        return {**row, "not_opened": error}
    results, error = run.steps(design, [*LOOK, run.entry("scan")])
    if len(results) < 2:
        return {**row, "not_opened": error}
    base = cmp.state(results[0], results[1])
    row.update(features=base["features"], bodies=base["body_count"], failing_before=base["failing"])
    if error:
        row["failures"].append({**where(None), "step": "scan", "why": error})
        return row
    groups = results[2]["groups"]
    row.update(inputs=results[2]["inputs"], groups=len(groups), ticked=results[2]["ticked"])
    row["skipped"] = results[2].get("skipped_counts", {})
    if not groups:
        return row
    if row["ticked"]:
        after, why = applied(run, design, base, None)
        ticked = [g for g in groups if g["ticked"]][:MAX_APPLY]
        row["button_ok"] = why is None
        if after and why and retyped(run, design, base, ticked, after, None):
            row["limits"].append({**where(None), "step": "apply the ticked groups", "why": RETYPED + why})
        elif why:
            row["failures"].append({**where(None), "step": "apply the ticked groups", "why": why})
    parametric, control = (os.path.join(run.folder, n) for n in ("parametric.sc", "control.sc"))
    row["not_run"] = len(groups[MAX_APPLY:])
    good, bad, base, same = apply_all(run, design, base, groups[:MAX_APPLY], parametric, control)
    if same:
        row["limits"].append({**where(None), "step": "apply", "why": RETYPED + same})
        design = control
    row["applied"] = len(good)
    row["failures"] += [{**where(g), "step": "apply", "why": w} for g, w in bad]
    mine, hand = {}, {}
    for k in range(0, len(good), AT_ONCE):  # In turn: when the time runs out, both have the same.
        some = good[k:k + AT_ONCE]
        mine.update(moves(run, parametric, base, some, cmp.by_parameter))
        hand.update(moves(run, design, base, some, cmp.by_hand))
    tally = {"ok": 0, "no effect": 0, "limit": 0, "moves": 0, "fail": 0}
    row["returns"] = 0
    for g in good:
        if g["id"] not in mine or g["id"] not in hand:
            row["not_run"] += 1
            continue
        result, why = cmp.verdict(base, mine[g["id"]], hand[g["id"]])
        tally[result] += 1
        row["returns"] += not cmp.back_problems(base, mine[g["id"]])
        key = {"fail": "failures", "limit": "limits", "moves": "moves"}.get(result)
        if key:
            row[key].append({**where(g), "step": "change", "why": "; ".join(why)})
    row["changed"] = tally
    return row


def timed(run, name, source):
    start = time.monotonic()
    try:
        row = check(run, name, source)
    except (ValueError, KeyError, IndexError, TypeError) as e:
        row = {"design": name, "limits": [], "moves": [], "not_run": 0, "failures": [
            {**where(None), "step": "this script", "why": f"{type(e).__name__}: {run.clean(e)}"}]}
    row["result"] = cmp.design_result(row)
    row["seconds"] = round(time.monotonic() - start, 1)
    print(f"{name}: {row['result']} in {row['seconds']} s", flush=True)
    return row


def designs(config, repo):
    """The config's designs in the checkout, as paths from its top."""
    found = [os.path.relpath(p, repo) for g in config["designs"]
             for p in sorted(glob.glob(os.path.join(repo, g)))]
    return list(dict.fromkeys(found))


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--config", "--solidcraft-repo", "--package", "--solidcraft",
                                   "--scratch", "--out"])
    with open(f["--config"], encoding="utf-8") as fh:
        config = json.load(fh)
    scratch, repo = os.path.abspath(f["--scratch"]), os.path.abspath(f["--solidcraft-repo"])
    os.makedirs(scratch, exist_ok=True)
    os.makedirs(f["--out"], exist_ok=True)
    zip_path = sequence_check.make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sequence_check.install(zip_path, f["--solidcraft"], scratch)
    names = designs(config, repo)
    if len(names) != config["expected_count"]:
        fails.append(f"{len(names)} designs in the checkout, not {config['expected_count']}")

    def one(job):
        k, name = job
        run = Runner(sc, installed, approval, os.path.join(scratch, f"design-{k}"),
                     config["seconds_per_run"], config["seconds_per_design"])
        return timed(run, name, os.path.join(repo, name))

    with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        rows = list(pool.map(one, enumerate(names)))
    report = {"repository": config["repository"], "commit": config["commit"],
              "solidcraft_cli": plugin_ci.run([f["--solidcraft"], "--version"]).strip(),
              "totals": corpus_report.totals(rows), "designs": rows}
    corpus_report.write(report, f["--out"])
    fails += [f"{r['design']}: {x['step']}: {x['parameter'] or ''} {x['why']}"
              for r in rows for x in r["failures"]]
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
