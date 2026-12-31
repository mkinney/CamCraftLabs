"""Runs Make Parametric against SolidCraft's own example designs (CamCraftLabs#742).

    python3 -I corpus_check.py --config corpus.json --solidcraft-repo DIR --package DIR
        --solidcraft PROGRAM --scratch DIR --out DIR [--shard K/N]

DIR of --solidcraft-repo is a checkout of the config's repository at its pinned commit. It is only
read: each design is saved as a copy in the scratch folder first, and only results are written to
--out (corpus.json, corpus.md). For each design:
1. open it (a .json is a command script: SolidCraft runs it) and save a copy; measure it;
2. scan it with the installed plugin;
3. Apply as the button does (the ticked groups): the part must stay as it was;
4. Apply every group of the scan, ticked or not: the part must stay as it was. When it does not,
   the control: the same numbers typed again into the same inputs, without the plugin. If that
   changes the part in the same way, it is a limit of SolidCraft or the design, not a failure.
   Else the groups are added one at a time, so that the report names each one at fault, and the
   others go on;
5. for each new parameter: 10% more (a count: one more; a full turn: 10% less), rebuild, measure, set it back, measure.
   The same change is typed into the original design's inputs, without the plugin. The part must
   follow the parameter as it follows the typed numbers (corpus_compare.py `verdict`).
Exits 1 when the plugin fails on a design, when a design is not opened or not run to its end, except
the config's `expected` ones, or when the checkout does not have the designs that the config counts.
The report is written again after each design, and the whole run ends within `seconds_total`.
With --shard only part K of N runs (corpus_shards.py deals the designs out and proves the whole).
Commands run as argument lists, never through a shell. Original code.
"""
import concurrent.futures
import contextlib
import json
import os
import signal
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import corpus_compare as cmp  # noqa: E402
import corpus_memory  # noqa: E402
import corpus_report  # noqa: E402
import corpus_shards  # noqa: E402
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402
import sequence_check  # noqa: E402

LOOK = [{"command": "document.inspect", "params": {"timeline": "summary", "bodies": False}},
        {"command": "inspect.measure", "params": {}}]
AT_ONCE = 8
# The most groups one Apply makes (the plugin's MAX_APPLY): the others of a design are not run.
MAX_APPLY = 120
NO_ANSWER = "no answer"
# The most inputs that SolidCraft sets in one parameters.change.
MAX_CHANGES = 500
RETYPED = "the same numbers typed again by hand do this too: "


class OutOfTime(Exception):
    """The design's time, or the whole run's, is over."""


class Runner:
    """Runs command scripts on one design's copies, each in a SolidCraft of its own."""

    def __init__(self, sc, installed, approval, folder, seconds_per_run, until):
        self.sc, self.installed, self.approval = sc, installed, approval
        self.folder, self.seconds, self.n = folder, seconds_per_run, 0
        self.start, self.until = time.monotonic(), until
        self.stopped = False  # By the guard of corpus_memory.py, or by the system.
        os.makedirs(folder, exist_ok=True)

    def entry(self, name, params=None):
        return {"command": "plugin.run", "params": {
            "path": self.installed, "approval": self.approval, "entry": name,
            "params": params or {}}}

    def call(self, args, out=None):
        """Runs SolidCraft; (what it wrote to `out`, or None; its error, or None). Raises OutOfTime
        rather than go on after the design's time."""
        left = self.until - time.monotonic()
        if left <= 0:
            raise OutOfTime
        self.n += 1
        env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(self.folder, f"settings-{self.n}"))
        try:
            p = subprocess.run(self.sc + args, capture_output=True, text=True, check=False,
                               env=env, timeout=min(self.seconds, left))
        except subprocess.TimeoutExpired:
            if left < self.seconds:
                raise OutOfTime from None
            return None, f"{NO_ANSWER} in {self.seconds} s"
        reply = None
        if out and os.path.isfile(out):
            with open(out, encoding="utf-8") as f:
                reply = json.load(f)
        self.stopped = self.stopped or p.returncode == -signal.SIGKILL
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


def applied(run, design, base, groups, save=None):
    """Applies `groups` (None: the ticked ones) on `design`; (why that is wrong, or None; the state
    after it, or None when it was refused)."""
    params = {} if groups is None else {"groups": [g["id"] for g in groups]}
    steps = [run.entry("apply", params), *LOOK]
    if save:
        steps.append({"command": "file.save_as", "params": {"path": save}})
    results, error = run.steps(design, steps)
    if error:
        return error, None
    after = cmp.state(results[1], results[2])
    broke = [f"{n}: {e}" for n, e in cmp.new_failures(base, after).items()]
    changed = broke + cmp.differs(base, after)
    return ("Apply changed the part: " + "; ".join(changed) if changed else None), after


def change(changes):
    """The steps that set `changes`, as many as SolidCraft takes at a time."""
    items = list(changes.items())
    return [{"command": "parameters.change", "params": {"changes": dict(items[k:k + MAX_CHANGES])}}
            for k in range(0, len(items), MAX_CHANGES)]


def by_hand_too(run, design, groups, after, save=None):
    """The control of an Apply that changed the part to `after`: True when the inputs of `groups`
    typed again with the values they have change it in the same way."""
    steps = change(cmp.retyped(groups))
    tail = [{"command": "file.save_as", "params": {"path": save}}] if save else []
    results, error = run.steps(design, [*steps, *LOOK, *tail])
    if error:
        return False
    return cmp.same_state(cmp.state(results[len(steps)], results[len(steps) + 1]), after)


def apply_all(run, design, base, groups, save, control):
    """Applies every group and saves the design. Returns {"good": the groups applied, "bad" and
    "limits": [(group, why)], "untried": the groups that the time did not allow, "base": the state
    of the saved design, "control": the design with the numbers typed again, when the saved design
    is to be compared with that one}. "limits" are the ones that change the part as their numbers
    typed again do."""
    out = {"good": [], "bad": [], "limits": [], "untried": [], "base": base, "control": None}
    why = "not run"
    try:
        why, after = applied(run, design, base, groups, save)
        if why is None:
            return {**out, "good": list(groups)}
        if after and by_hand_too(run, design, groups, after, control):
            return {**out, "good": list(groups), "limits": [(None, RETYPED + why)], "base": after,
                    "control": control}
        for k, g in enumerate(groups):
            out["untried"] = groups[k:]
            trial = [*out["good"], g]
            reason, after = applied(run, design, base, trial)
            if reason is None:
                out["good"].append(g)
            elif after and by_hand_too(run, design, trial, after):
                out["limits"].append((g, RETYPED + reason))
            else:
                out["bad"].append((g, reason))
        out["untried"] = []
        if not out["bad"] and not out["limits"]:
            # Together they fail, and one after the other they do not.
            out["bad"].append((None, why))
        if out["good"]:
            reason, _ = applied(run, design, base, out["good"], save)
            if reason:
                out["bad"].append((None, reason))
                out["good"] = []
    except OutOfTime:
        # The design with the good groups is not saved, so none of them can be changed.
        out["untried"] = [*out["good"], *(out["untried"] or ([] if out["good"] else groups))]
        out["good"] = []
        if why not in (None, "not run") and not out["bad"] and not out["limits"]:
            out["bad"].append((None, why))
    return out


def moves(run, design, base, groups, changes, at_once=AT_ONCE):
    """Moves each of `groups` up and back on `design`; {group id: {"up", "back", "error"}}.
    `changes(group, up)` are the parameters to set. After an error, or a part that did not come
    back, the groups that are left start from the design as saved. Groups that the time did not
    allow are absent."""
    done, queue, size = {}, list(groups), at_once
    while queue:
        chunk = queue[:size]
        steps, ends = [], []
        for g in chunk:
            at = []
            for up in (True, False):
                steps += [*change(changes(g, up)), *LOOK]
                at.append(len(steps))
            ends.append(at)
        try:
            results, error = run.steps(design, steps)
        except OutOfTime:
            break
        if error and error.startswith(NO_ANSWER) and len(chunk) > 1:
            size = 1  # Nothing says which one it was: one at a time from here.
            continue
        for g, at in zip(chunk, ends):
            whole = len(results) >= at[1]
            r = {} if whole else {"error": error}
            for name, end in zip(("up", "back"), at):
                if len(results) >= end:
                    r[name] = cmp.state(results[end - 2], results[end - 1])
            done[g["id"]] = r
            queue.pop(0)
            if not whole or cmp.back_problems(base, r):
                break
    return done


def where(group):
    """A group as the report names it: its parameter and the inputs that use it."""
    if group is None:
        return {"parameter": None, "inputs": []}
    return {"parameter": group["name"], "value": group["display"],
            "inputs": [f"{m['owner']}: {m['field']}" for m in group["members"]]}


def check(run, source, row):
    """Fills one design's row of the report; what is in it stays when the time runs out."""
    design, error = run.open_copy(source)
    if error:
        row["not_opened"] = error
        return
    results, error = run.steps(design, [*LOOK, run.entry("scan")])
    if len(results) < 2:
        row["not_opened"] = error
        return
    base = cmp.state(results[0], results[1])
    row.update(features=base["features"], bodies=base["body_count"], failing_before=base["failing"])
    if error:
        row["failures"].append({**where(None), "step": "scan", "why": error})
        return
    groups = results[2]["groups"]
    row.update(inputs=results[2]["inputs"], groups=len(groups), ticked=results[2]["ticked"])
    row["skipped"] = results[2].get("skipped_counts", {})
    if not groups:
        return
    row["not_run"] = len(groups)
    if row["ticked"] and corpus_shards.unit_of(row)[1] == 1:  # Of a design in pieces, the first piece.
        why, after = applied(run, design, base, None)
        row["button_ok"] = why is None
        ticked = [g for g in groups if g["ticked"]][:MAX_APPLY]
        if why:
            hand = after and by_hand_too(run, design, ticked, after)
            row["limits" if hand else "failures"].append(
                {**where(None), "step": "apply the ticked groups", "why": RETYPED + why if hand else why})
    parametric, control = (os.path.join(run.folder, n) for n in ("parametric.sc", "control.sc"))
    a = apply_all(run, design, base, groups[:MAX_APPLY], parametric, control)
    base, design = a["base"], a["control"] or design
    row["applied"] = len(a["good"])
    row["failures"] += [{**where(g), "step": "apply", "why": w} for g, w in a["bad"]]
    row["limits"] += [{**where(g), "step": "apply", "why": w} for g, w in a["limits"]]
    row["not_run"] = len(groups[MAX_APPLY:]) + len(a["untried"])
    todo = corpus_shards.share(a["good"], corpus_shards.unit_of(row), row.get("sizes"))
    row["not_run"] += len(a["good"]) - len(todo)
    row["seconds_before_changes"] = round(time.monotonic() - run.start, 1)
    mine, hand = {}, {}
    size = max(AT_ONCE, len(todo) if "piece" in row else 0)  # A design in pieces is slow to open.
    for k in range(0, len(todo), size):  # In turn: when the time runs out, both have the same.
        some = todo[k:k + size]
        mine.update(moves(run, parametric, base, some, cmp.by_parameter, size))
        hand.update(moves(run, design, base, some, cmp.by_hand, size))
    tally = {"ok": 0, "no effect": 0, "limit": 0, "moves": 0, "fail": 0}
    row["returns"] = row["refused"] = 0
    names = cmp.names_of(a["good"])
    for g in todo:
        if g["id"] not in mine or g["id"] not in hand:
            row["not_run"] += 1
            continue
        sketch = any(m["sketch"] for m in g["members"])
        result, why = cmp.verdict(base, mine[g["id"]], hand[g["id"]], sketch, names)
        tally[result] += 1
        row["refused"] += "up" not in mine[g["id"]]
        row["returns"] += not cmp.back_problems(base, mine[g["id"]])
        key = {"fail": "failures", "limit": "limits", "moves": "moves"}.get(result)
        if key:
            row[key].append({**where(g), "step": "change", "why": "; ".join(why)})
    row["changed"] = tally
    if "piece" in row:  # For the proof of corpus_shards.py that the pieces are the whole.
        row["good"] = [g["id"] for g in a["good"]]
        row["tried"] = [g["id"] for g in todo if g["id"] in mine and g["id"] in hand]


def timed(run, name, source, piece=None):
    start = time.monotonic()
    row = {"design": name, "failures": [], "limits": [], "moves": [], "not_run": 0,
           **(piece or {})}
    try:
        check(run, source, row)
    except OutOfTime:
        row["out_of_time"] = True
    except Exception as e:  # Any reply of another shape is this design's failure, not the run's end.
        why = f"{type(e).__name__}: {run.clean(e)}"
        row["failures"].append({**where(None), "step": "this script", "why": why})
    if run.stopped and not row.get("not_opened"):
        # Stopped with the parameter and also by hand, it would look like a limit of SolidCraft.
        row["failures"].append({**where(None), "step": "memory", "why": "SolidCraft was stopped"})
    row["result"] = cmp.design_result(row)
    row["seconds"] = round(time.monotonic() - start, 1)
    part = " piece {} of {}".format(*row["piece"]) if "piece" in row else ""
    print(f"{name}{part}: {row['result']} in {row['seconds']} s", flush=True)
    return row


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--config", "--solidcraft-repo", "--package", "--solidcraft",
                                   "--scratch", "--out", *(["--shard"] if "--shard" in argv else [])])
    shard = corpus_shards.parse(f.get("--shard", "1/1"))
    with open(f["--config"], encoding="utf-8") as fh:
        config = json.load(fh)
    end = time.monotonic() + config["seconds_total"]
    scratch, repo = os.path.abspath(f["--scratch"]), os.path.abspath(f["--solidcraft-repo"])
    os.makedirs(scratch, exist_ok=True)
    os.makedirs(f["--out"], exist_ok=True)
    zip_path = sequence_check.make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sequence_check.install(zip_path, f["--solidcraft"], scratch)
    cli = plugin_ci.run([f["--solidcraft"], "--version"]).strip()
    names = corpus_shards.designs(config, repo)
    if len(names) != config["expected_count"]:
        fails.append(f"{len(names)} designs in the checkout, not {config['expected_count']}")
    found = corpus_shards.units(config, names)
    units = corpus_shards.mine(found, shard)

    def one(job):
        k, (name, *piece) = job
        whole = piece[1] == 1
        with large if name in config.get("one_at_a_time", []) else contextlib.nullcontext():
            until = min(end, time.monotonic() + config["seconds_per_design"])
            run = Runner(sc, installed, approval, os.path.join(scratch, f"design-{k}"),
                         config["seconds_per_run" if whole else "seconds_per_piece_run"], until)
            return timed(run, name, os.path.join(repo, name), None if whole else {
                "piece": piece, "sizes": config["in_pieces"][name]})

    rows, listed, large = [], [], threading.Lock()
    used = corpus_memory.guard()
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        for done in concurrent.futures.as_completed([pool.submit(one, j) for j in enumerate(units)]):
            row = done.result()
            rows.append(row)
            listed = [r for u in units for r in rows if corpus_shards.unit_of(r) == u]
            corpus_report.write({"repository": config["repository"], "commit": config["commit"],
                                 "solidcraft_cli": cli, "expected_count": len(units),
                                 "shard": shard[0], "shards": shard[1], "count": len(names),
                                 "found": found,
                                 "totals": corpus_report.totals(listed), "designs": listed}, f["--out"])
    print(f"MEMORY {used()}")
    expected = config["expected"]
    for row in listed:
        fails += cmp.unexpected(row, expected)
    for e in expected:
        if e["design"] not in names or any(r["design"] == e["design"] and r["result"] == "pass" for r in rows):
            print(f"NOTE {e['design']} passes or is gone: take it out of `expected`")
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
