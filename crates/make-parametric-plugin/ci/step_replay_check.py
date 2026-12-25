"""Replay-and-compare check of the STEP fixtures (CamCraftLabs#952). Original code.

    python3 -I step_replay_check.py --pairs FILE --solidcraft PROGRAM --scratch DIR
    python3 -I step_replay_check.py --step FILE --script FILE --solidcraft PROGRAM --scratch DIR

FILE (--pairs) is a JSON list of {"step": ..., "script": ...} pairs; the paths are relative to
the pairs file, so ci/step-fixtures.json points at the committed coverage fixtures. A script is
a command script: {"commands": [{command, params}, ...]}, or a coverage case whose same list is
under "design". For each pair the script replays the commands on a fresh design (as the package
builds its designs), renames the replayed bodies, imports the STEP with file.insert_step and
runs inspect.compare on every body pair, replayed against imported, matched by name. It reports
the volume and bounding-box difference of each part; a part passes when the kernel calls it
identical within its own 0.01 mm tolerance. Before comparing, the check inventories the imported
bodies and requires a complete one-to-one correspondence with the replayed bodies: a STEP that
carries bodies the script does not rebuild, or misses bodies it does, fails the pair. The command
exits 1 when a pair fails. Commands run as argument lists, never through a shell.
A pair can also name trial edits of the replayed design, or say that its tree is wrong on purpose
and must fail ("edits" and "expect", described in trial_edit.py; CamCraftLabs#1116).
"""
import json
import os
import subprocess
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import trial_edit  # noqa: E402

REPLAY_PREFIX = "replay__"


def free_prefix(names, step):
    """A prefix for the replayed bodies that no replayed body and no text of the STEP uses, so a
    part that is itself called `replay__...` keeps its name through the import."""
    try:
        with open(step, encoding="latin-1") as fh:
            text = fh.read()
    except OSError as e:
        raise CheckError(f"{step}: {e}") from e
    prefix, n = REPLAY_PREFIX, 1
    while prefix in text or any(prefix in name for name in names):
        n += 1
        prefix = f"replay{n}__"
    return prefix


class CheckError(Exception):
    """A pair could not be replayed, compared or read; the message says which and why."""


def parse_args(argv):
    """--pairs FILE | (--step FILE --script FILE), plus --solidcraft and --scratch."""
    opts = ("--pairs", "--step", "--script", "--solidcraft", "--scratch")
    f = {}
    i = 0
    while i < len(argv):
        if argv[i] in opts and i + 1 < len(argv):
            f[argv[i]] = argv[i + 1]
            i += 2
        else:
            raise SystemExit(f"unknown or incomplete argument {argv[i]}")
    if "--solidcraft" not in f or "--scratch" not in f:
        raise SystemExit("missing --solidcraft or --scratch")
    if "--pairs" in f:
        if "--step" in f or "--script" in f:
            raise SystemExit("give --pairs or --step and --script, not both")
    elif "--step" not in f or "--script" not in f:
        raise SystemExit("missing --step and --script, or --pairs")
    return f


def load_pairs(path):
    """The (step, script, entry) of each pair of a pairs file, the two paths resolved against the
    file's own folder. `entry` holds the pair's "expect" and "edits", if any."""
    try:
        with open(path, encoding="utf-8") as fh:
            data = json.load(fh)
    except (OSError, ValueError) as e:
        raise CheckError(f"{path}: {e}") from e
    if not isinstance(data, list) or not data:
        raise CheckError(f"{path}: expected a non-empty JSON list of {{step, script}} pairs")
    base = os.path.dirname(os.path.abspath(path))
    pairs = []
    for i, entry in enumerate(data):
        if not isinstance(entry, dict) or "step" not in entry or "script" not in entry:
            raise CheckError(f"{path}: pair {i} is not an object with \"step\" and \"script\"")
        problem = trial_edit.pair_problem(entry)
        if problem:
            raise CheckError(f"{path}: pair {i}: {problem}")
        pairs.append((os.path.normpath(os.path.join(base, entry["step"])),
                      os.path.normpath(os.path.join(base, entry["script"])), entry))
    return pairs


def commands_of(script):
    """The command list of a script: \"commands\" as it is, or a coverage case's \"design\"."""
    try:
        with open(script, encoding="utf-8") as fh:
            data = json.load(fh)
    except (OSError, ValueError) as e:
        raise CheckError(f"{script}: {e}") from e
    if not isinstance(data, dict):
        raise CheckError(f"{script}: expected a JSON object with a command list")
    for key in ("commands", "design"):
        if isinstance(data.get(key), list) and data[key]:
            if not all(isinstance(command, dict) for command in data[key]):
                raise CheckError(f'{script}: "{key}" must be a list of command objects')
            return data[key]
    raise CheckError(f"{script}: no \"commands\" or \"design\" list of commands")


def compare_script(cmds, names, step, prefix=REPLAY_PREFIX):
    """The compare run: the design's commands, the replayed bodies renamed out of the way, the
    STEP imported, then one inspect.compare per body, replayed against imported."""
    steps = [dict(c) for c in cmds]
    for name in names:
        steps.append({"command": "body.rename",
                      "params": {"bodies": [name], "name": prefix + name}})
    steps.append({"command": "file.insert_step", "params": {"path": step}})
    for name in names:
        steps.append({"command": "inspect.compare",
                      "params": {"a": prefix + name, "b": name}})
    return {"commands": steps}


def summarize(results, names):
    """(lines, failures) of one pair's inspect.compare results: one line per body, in the order
    of `names`; a body with no result, or not identical within the kernel's tolerance, fails."""
    by_name = {r["b"]["name"]: r for r in results if isinstance(r, dict) and "verdict" in r}
    lines, fails = [], []
    for name in names:
        r = by_name.get(name)
        if r is None:
            fails.append(f"{name}: no inspect.compare result")
            continue
        a, b, d = r["a"], r["b"], r["difference"]
        va, vb = a.get("volume_mm3", 0.0), b.get("volume_mm3", 0.0)
        lines.append(f"  {name}: volume {va:.3f} / {vb:.3f} mm3 (difference {d['volume_mm3']:+.6f}"
                     f" mm3, {d['volume_percent']:+.4f}%), bbox difference min {d['bbox_min']} max"
                     f" {d['bbox_max']}: {r['verdict']}")
        if not r.get("identical"):
            fails.append(f"{name}: {r['verdict']}")
    return lines, fails


def run_quiet(cmd, what):
    """Runs one solidcraft-cli argument list; raises CheckError with its words on failure."""
    p = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if p.returncode != 0:
        detail = p.stderr.strip()[-2000:] or p.stdout.strip()[-2000:] or f"exit {p.returncode}"
        raise CheckError(f"{what}: {detail}")
    return p


def replayed_bodies(sc, cmds, work):
    """Replays the commands on a fresh design and measures it: the final body names, in order."""
    os.makedirs(work, exist_ok=True)
    script = os.path.join(work, "script.json")
    with open(script, "w", encoding="utf-8") as f:
        json.dump({"commands": cmds}, f)
    design = os.path.join(work, "design.json")
    run_quiet(sc + ["run", script, "--save", design, "--quiet"], "replay")
    measured = os.path.join(work, "measured.json")
    run_quiet(sc + ["eval", design, "--json-out", measured, "--quiet"], "measure")
    with open(measured, encoding="utf-8") as f:
        data = json.load(f)
    names = [b["name"] for b in data.get("bodies", [])]
    if not names:
        raise CheckError("replay: the design has no body to compare")
    return names


def imported_bodies(sc, cmds, names, step, work, prefix=REPLAY_PREFIX):
    """Replays, renames and imports like the compare run, then measures the design: every body
    name the STEP import adds to it, in order. The design also holds the renamed replayed bodies;
    each of those is left out once."""
    steps = [dict(c) for c in cmds]
    for name in names:
        steps.append({"command": "body.rename",
                      "params": {"bodies": [name], "name": prefix + name}})
    steps.append({"command": "file.insert_step", "params": {"path": step}})
    os.makedirs(work, exist_ok=True)
    script = os.path.join(work, "import.json")
    with open(script, "w", encoding="utf-8") as f:
        json.dump({"commands": steps}, f)
    design = os.path.join(work, "imported.json")
    run_quiet(sc + ["run", script, "--save", design, "--quiet"], "import")
    measured = os.path.join(work, "imported-measured.json")
    run_quiet(sc + ["eval", design, "--json-out", measured, "--quiet"], "measure-imported")
    with open(measured, encoding="utf-8") as f:
        data = json.load(f)
    return imported_only([b["name"] for b in data.get("bodies", [])], names, prefix)


def imported_only(found, names, prefix=REPLAY_PREFIX):
    """`found` without the replayed bodies, which stand in the design under their replay name."""
    left = Counter(prefix + name for name in names)
    imported = []
    for name in found:
        if left[name] > 0:
            left[name] -= 1
        else:
            imported.append(name)
    missing = sorted(left.elements())
    if missing:
        raise CheckError(f"import: the replayed bodies {missing} are no longer in the design")
    return imported


def coverage_fails(imported, names):
    """Failures when the STEP's imported bodies are not exactly the replayed bodies, name by
    name: a body in the STEP that the script does not rebuild, or a body the script rebuilds that
    the STEP does not carry, both fail."""
    have, want = Counter(imported), Counter(names)
    fails = [f"{name}: in the STEP but the script does not rebuild it"
             for name in (have - want).elements()]
    fails += [f"{name}: the script rebuilds it but the STEP does not carry it"
              for name in (want - have).elements()]
    return fails


def run_results(sc, script, work, name, what):
    """Runs a command script in `work` and gives the result of each of its steps."""
    path, out = os.path.join(work, f"{name}.json"), os.path.join(work, f"{name}-out.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(script, f)
    run_quiet(sc + ["run", path, "--results", "--json-out", out, "--quiet"], what)
    with open(out, encoding="utf-8") as f:
        data = json.load(f)
    return data if isinstance(data, list) else data.get("results", [])


def check_edits(sc, cmds, names, edits, work):
    """The trial edits of a tree that rebuilds its STEP: (lines, broken). Each edit starts from
    the design as the script draws it."""
    lines, broken = [], []
    for i, edit in enumerate(edits):
        what = f"edit {trial_edit.label(edit['edit'])}"
        results = run_results(sc, trial_edit.edit_script(cmds, names, edit["edit"]), work,
                              f"edit-{i}", what)
        try:
            measured = trial_edit.split_results(results, len(cmds), len(names))
            moved, spec = trial_edit.edit_fails(edit, *measured)
        except (AttributeError, KeyError, TypeError, ValueError) as e:
            raise CheckError(f"{what}: unexpected answer: {type(e).__name__}: {e}") from e
        if spec:
            raise CheckError(f"{what}: {'; '.join(spec)}")
        lines.append(f"  {what}: {'; '.join(moved) or 'what must stay fixed did'}")
        broken += [f"{what}: {m}" for m in moved]
    return lines, broken


def check_pair(sc, step, script, work, entry=None):
    """One pair: (lines, failures). Lines say what each part measured; failures are empty when
    the STEP's bodies correspond one-to-one with the replayed bodies and the replay matches the
    STEP within the kernel's tolerance, and each trial edit of `entry` holds what it must. For a
    tree that is wrong on purpose, failures are empty when the check finds that it is wrong."""
    entry = entry or {}
    expect = entry.get("expect", "right")
    cmds = commands_of(script)
    names = replayed_bodies(sc, cmds, work)
    step = os.path.abspath(step)
    prefix = free_prefix(names, step)
    uncovered = coverage_fails(imported_bodies(sc, cmds, names, step, work, prefix), names)
    if uncovered:
        return [], uncovered
    results = run_results(sc, compare_script(cmds, names, step, prefix), work, "compare", "compare")
    lines, fails = summarize(results, names)
    if expect == "wrong_shape":
        return lines, trial_edit.wrong_shape_fails(results, names, fails)
    if fails:
        return lines, fails
    edit_lines, broken = check_edits(sc, cmds, names, entry.get("edits", []), work)
    if expect == "wrong_on_edit":
        broken = [] if broken else ["wrong on purpose, but every trial edit passed it"]
    return lines + edit_lines, broken


def all_ok(pairs):
    """The summary line of a run with no failure."""
    wrong = sum(entry.get("expect", "right") != "right" for _, _, entry in pairs)
    text = f"All {len(pairs) - wrong} fixtures replay to the same part as their STEP."
    return text + (f" All {wrong} trees that are wrong on purpose are found.\n" if wrong else "\n")


def main(argv):
    f = parse_args(argv[1:])
    sc = [f["--solidcraft"]]
    scratch = os.path.abspath(f["--scratch"])
    if "--pairs" in f:
        try:
            pairs = load_pairs(f["--pairs"])
        except CheckError as e:
            print("FAIL", e)
            return 1
    else:
        pairs = [(os.path.abspath(f["--step"]), os.path.abspath(f["--script"]), {})]
    fails = []
    for i, (step, script, entry) in enumerate(pairs):
        tag = f"{i:02d}-{os.path.splitext(os.path.basename(script))[0]}"
        try:
            lines, pair_fails = check_pair(sc, step, script, os.path.join(scratch, tag), entry)
            wrong = entry.get("expect", "right") != "right"
            ok = "ok, the wrong tree is found" if wrong else "ok"
            print(f"{tag}: {ok if not pair_fails else 'FAILED'}")
            for line in lines:
                print(line)
        except CheckError as e:
            pair_fails = [str(e)]
            print(f"{tag}: FAILED {e}")
        fails += [f"{tag}: {e}" for e in pair_fails]
    for e in fails:
        print("FAIL", e)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as fh:
            fh.write("## STEP fixtures, replay and compare\n\n" +
                     ("\n".join(f"- {e}" for e in fails) if fails else
                      all_ok(pairs)))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
