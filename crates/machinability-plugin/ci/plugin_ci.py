"""CI helpers of the machinability SolidCraft plugin (CamCraftLabs#220). Original code.

  zip <package dir> <out dir>
      The release zip `<id>-<version>.zip`: plugin.json first, then the component, no tests/
      (SolidCraft installs a zip with plugin.json at its top). Stored entries, fixed dates, so
      the same package gives the same bytes.
  cases --scripts DIR --expected FILE --cli PROGRAM --solidcraft PROGRAM --tests DIR
      For every test part of expected.json: SolidCraft headless makes the design from the
      part's command script (tests/part-<name>.sc), the machinability CLI rates that design
      (`analyze --format json`, which reads it through SolidCraft and the STEP reader container),
      the CLI's result is checked against expected.json, and a `plugin test` case is written
      whose expected reply is the CLI's result (tests/part-<name>.json).
  install --zip FILE --design FILE --case FILE --solidcraft PROGRAM --scratch DIR
      Installs the release zip into a scratch plugins folder the way Install does (review, then
      install with the reviewed hashes and approvals), checks that it is listed, rates the design
      with the installed plugin and compares the reply with the case's expected reply.
  sequences --zip FILE --sequences DIR --designs DIR --solidcraft PROGRAM --scratch DIR
      Installs the release zip the same way, then runs each sequence of DIR (CamCraftLabs#310):
      several plugin entries and commands on one open design, in one SolidCraft session, each
      step checked against its expected result (see `sequence`).

Commands run as argument lists, never through a shell.
"""
import json
import os
import subprocess
import sys
import zipfile

FIXED_DATE = (1980, 1, 1, 0, 0, 0)


def make_zip(package, out_dir):
    with open(os.path.join(package, "plugin.json"), encoding="utf-8") as f:
        manifest = json.load(f)
    module = manifest["runtime"]["module"]
    path = os.path.join(out_dir, f"{manifest['id']}-{manifest['version']}.zip")
    os.makedirs(out_dir, exist_ok=True)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as z:
        for name in ["plugin.json", module]:
            info = zipfile.ZipInfo(name, FIXED_DATE)
            info.external_attr = 0o644 << 16
            with open(os.path.join(package, name), "rb") as f:
                z.writestr(info, f.read())
    return path


def summary(analysis):
    """What the plugin's reply must hold, from the CLI's `--format json` analysis."""
    rules = {}
    for f in analysis["report"]["findings"]:
        rules[f["rule_id"]] = rules.get(f["rule_id"], 0) + 1
    return {
        "rules": dict(sorted(rules.items())),
        "finding_count": len(analysis["report"]["findings"]),
        "setups": analysis["setups"],
        "setup_directions": analysis["setup_directions"],
        "score": analysis["score"],
        "verdict": analysis["verdict"],
        "material": analysis["material"],
    }


def check_expected(name, s, want):
    """Differences between the CLI's summary and the part's entry in expected.json."""
    fails = []
    if s["rules"] != want["rules"]:
        fails.append(f"{name}: rules {s['rules']}, expected {want['rules']}")
    if s["setups"] != want["setups"]:
        fails.append(f"{name}: setups {s['setups']}, expected {want['setups']}")
    lo, hi = want["score"]
    if not lo <= s["score"] <= hi:
        fails.append(f"{name}: score {s['score']} not in {lo}..{hi}")
    return fails


# expected.json is made with the six sides allowed (its note); the default is the top only since
# CamCraftLabs#261, so the CLI and the plugin both get the six sides.
DIRECTIONS = "6"


def case(name, s):
    return {
        "entry": "rate",
        "description": f"Test part {name}: the reply is the machinability CLI's result on the same design",
        "design": f"part-{name}.sc",
        "params": {"directions": DIRECTIONS},
        "expect": {"reply": {"result": s}},
    }


def run(argv):
    p = subprocess.run(argv, capture_output=True, text=True, check=False)
    if p.returncode != 0:
        raise RuntimeError(f"{' '.join(argv[:3])} ...: exit {p.returncode}\n{p.stdout}\n{p.stderr}")
    return p.stdout


def first_json(text):
    """The JSON value a program printed, after any lines of text before it."""
    starts = [i for i in (text.find("{"), text.find("[")) if i >= 0]
    if not starts:
        raise ValueError(f"no JSON in: {text[:200]}")
    return json.JSONDecoder().raw_decode(text[min(starts):])[0]


def make_cases(scripts, expected, cli, solidcraft, tests):
    with open(expected, encoding="utf-8") as f:
        parts = json.load(f)["parts"]
    fails = []
    for name in sorted(parts):
        design = os.path.join(tests, f"part-{name}.sc")
        run([solidcraft, "run", os.path.join(scripts, f"{name}.json"), "--save", design])
        s = summary(first_json(run([cli, "analyze", design, "--format", "json", "--directions", DIRECTIONS])))
        fails += check_expected(name, s, parts[name])
        with open(os.path.join(tests, f"part-{name}.json"), "w", encoding="utf-8") as f:
            json.dump(case(name, s), f, indent=2)
        print(f"{name}: {s['rules']} setups {s['setups']} score {s['score']}")
    return fails


def contains(got, want, path="reply"):
    """`plugin test`'s rule: every key of an expected object, every item of an expected list."""
    if isinstance(want, dict):
        if not isinstance(got, dict):
            return [f"{path}: {got!r} is not an object"]
        out = []
        for k, v in want.items():
            out += contains(got.get(k), v, f"{path}.{k}") if k in got else [f"{path}.{k} missing"]
        return out
    if isinstance(want, list):
        if not isinstance(got, list) or len(got) != len(want):
            return [f"{path}: {got!r} is not {want!r}"]
        return [e for g, w in zip(got, want) for e in contains(g, w, path)]
    if isinstance(want, (int, float)) and not isinstance(want, bool):
        ok = isinstance(got, (int, float)) and abs(got - want) <= 1e-6 * max(1.0, abs(want))
        return [] if ok else [f"{path}: {got!r} is not {want!r}"]
    return [] if got == want else [f"{path}: {got!r} is not {want!r}"]


def approve_folders(review, folder):
    """The folder approvals for a dry-run review: each folder the manifest asks for, by its own
    name and access, at `folder`. The name is the manifest's (CamCraftLabs#307 renamed it)."""
    files = review.get("permissions", {}).get("files", [])
    return [{"name": f["name"], "path": os.path.abspath(folder),
             "read": bool(f.get("read")), "write": bool(f.get("write"))} for f in files]


def access(folder):
    """A folder request's access, in the install dialog's words."""
    if folder.get("read") and folder.get("write"):
        return "read and write"
    return "write" if folder.get("write") else "read"


def dialog_fields(review):
    """The parts of a dry-run review that SolidCraft 0.60.2's install dialog draws: the summary,
    the command groups, the folders, the number of commands and each entry with its slots."""
    perms = review.get("permissions", {})
    return {
        "name": review.get("name"), "version": review.get("version"),
        "summary": review.get("description"),
        "command_groups": perms.get("command_groups", []),
        "folders": [f"{f.get('name')} ({access(f)})" for f in perms.get("files", [])],
        "commands": len(review.get("commands", [])),
        "entries": [{"name": e.get("name"), "title": e.get("input_schema", {}).get("title"),
                     "slots": e.get("slots", [])} for e in review.get("entry_points", [])],
    }


def install_zip(zip_path, solidcraft, scratch):
    """Installs the release zip into `scratch` the way Install does. Returns the SolidCraft
    command prefix, the installed folder, the approval and the problems found."""
    plugins, work = os.path.join(scratch, "plugins"), os.path.join(scratch, "work")
    os.makedirs(plugins, exist_ok=True)
    os.makedirs(work, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review = first_json(run(sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})]))
    print("install review (what the install dialog shows):")
    print(json.dumps(dialog_fields(review), indent=1))
    approval, archive = review["approval"], review["archive"]
    approve = {"command_groups": ["file"], "folders": approve_folders(review, work)}
    done = first_json(run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": approval, "archive": archive, "approve": approve})]))
    print("plugin.install:", json.dumps(done)[:1000])
    fails = [] if done.get("installed") is True else [f"plugin.install: {done}"]
    listed = first_json(run(sc + ["exec", "plugin.list"]))
    ids = [p.get("manifest", {}).get("id") for p in listed.get("plugins", [])]
    print("plugin.list:", ids)
    if "machinability" not in ids:
        fails.append(f"plugin.list: {ids}")
    return sc, os.path.join(plugins, "machinability"), approval, fails


def install(zip_path, design, case_file, solidcraft, scratch):
    work = os.path.join(scratch, "work")
    design = os.path.abspath(design)
    sc, installed, approval, fails = install_zip(zip_path, solidcraft, scratch)
    # The installed copy, run the way the app runs a plugin entry (`plugin.run`).
    with open(case_file, encoding="utf-8") as f:
        test_case = json.load(f)
    want = test_case["expect"]["reply"]["result"]
    reply = first_json(run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": "rate", "params": test_case.get("params", {})})]))
    print(json.dumps(reply)[:2000])
    result = reply.get("result", reply) if isinstance(reply, dict) else reply
    fails += contains(result, want)
    if not os.path.isfile(os.path.join(work, "machinability-plugin.step")):
        fails.append("no STEP file in the approved folder")
    return fails


# Sequences (CamCraftLabs#310): `plugin test` runs one entry per case, on a fresh design. A
# sequence runs several entries and commands one after the other on the same open design, with
# its undo history and the plugin's stored rating, the way a person clicks through the panel:
# one `solidcraft-cli run` script of `plugin.run` steps and plain commands (`edit.undo`,
# `inspect.measure`). A step's params may name a finding row of an earlier step's rating,
# {"$row": {"step": k, "rule": "MACH-SHARP-CORNER"}}: the first finding of that rule in the
# reply of step k (from 1), as the panel's row id; with "near": [x, y, z], the finding of that
# rule whose point `at` is nearest; with "in": "rating", from the rating a fix replied with.
# A step's "fillets": n counts the fillet rows of its `document.inspect` timeline.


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
    findings = [f for f in (reply.get(ref["in"], {}) if "in" in ref else reply).get("findings", [])
                if rule is None or f.get("rule_id") == rule]
    if near is not None:
        findings.sort(key=lambda f: sum((a - b) ** 2 for a, b in zip(f.get("at", []), near)))
        if findings and sum((a - b) ** 2 for a, b in zip(findings[0].get("at", []), near)) > 1e-6:
            findings = []
    if findings:
        return findings[0]["row"]
    raise ValueError(f"step {k} has no finding of {rule} at {near}")


def fillets(result):
    """The fillet features in the timeline of a `document.inspect` result."""
    rows = result.get("timeline", []) if isinstance(result, dict) else []
    return sum(1 for r in rows if "fillet" in str(r.get("type", "")).lower())


def resolve(value, results):
    """`value` with each row reference replaced; None when one needs a step not yet run."""
    if isinstance(value, dict):
        if set(value) == {"$row"}:
            return row_of(value["$row"], results)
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
            commands.append({"command": "plugin.run", "params": {
                "path": installed, "approval": approval, "entry": s["entry"], "params": s.get("params", {})}})
        else:
            commands.append({"command": s["command"], "params": s.get("params", {})})
    return {"commands": commands}


def run_steps(sc, steps, design, scratch, n):
    """Runs the steps on a fresh copy of the design with fresh user settings (the plugin's
    stored rating starts empty). Returns (results, error)."""
    d = os.path.join(scratch, f"run-{n}")
    os.makedirs(os.path.join(d, "settings"), exist_ok=True)
    path = os.path.join(d, "script.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(steps, f)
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


def check_steps(steps, results, error):
    """Each step's expectations against its result; the last step may expect an error."""
    fails = []
    for i, s in enumerate(steps):
        label = f"step {i + 1} ({s.get('entry') or s.get('command')})"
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
        fails += [f"{label}: {e}" for e in contains(got, s.get("expect", {}), "result")]
        if "fillets" in s and fillets(got) != s["fillets"]:
            fails.append(f"{label}: {fillets(got)} fillet(s) in the timeline, expected {s['fillets']}")
    if error is not None and not (steps and "expect_error" in steps[-1]):
        fails.append(f"the run failed: {error}")
    return fails


def sequence(seq, sc, installed, approval, designs, scratch):
    design = os.path.abspath(os.path.join(designs, seq["design"]))
    steps, results, n = seq["steps"], [], 0
    while True:
        resolved = [resolve(s, results) for s in steps]
        todo = next((i for i, s in enumerate(resolved) if s is None), None)
        n += 1
        if todo is None:
            results, error = run_steps(sc, script(resolved, installed, approval), design, scratch, n)
            return check_steps(steps, results, error)
        # Run the steps before the first one that needs a row, to read that row.
        results, error = run_steps(sc, script(resolved[:todo], installed, approval), design, scratch, n)
        if error is not None:
            return check_steps(steps[:todo], results, error)


def sequences(zip_path, folder, designs, solidcraft, scratch):
    sc, installed, approval, fails = install_zip(zip_path, solidcraft, scratch)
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


def flags(argv, names):
    out = {}
    for i in range(0, len(argv), 2):
        if argv[i] not in names or i + 1 >= len(argv):
            raise SystemExit(f"unknown or incomplete argument {argv[i]}")
        out[argv[i]] = argv[i + 1]
    missing = [n for n in names if n not in out]
    if missing:
        raise SystemExit(f"missing {', '.join(missing)}")
    return out


def main(argv):
    if len(argv) == 4 and argv[1] == "zip":
        print(make_zip(argv[2], argv[3]))
        return 0
    if len(argv) > 1 and argv[1] == "cases":
        f = flags(argv[2:], ["--scripts", "--expected", "--cli", "--solidcraft", "--tests"])
        fails = make_cases(f["--scripts"], f["--expected"], f["--cli"], f["--solidcraft"], f["--tests"])
    elif len(argv) > 1 and argv[1] == "install":
        f = flags(argv[2:], ["--zip", "--design", "--case", "--solidcraft", "--scratch"])
        fails = install(f["--zip"], f["--design"], f["--case"], f["--solidcraft"], f["--scratch"])
    elif len(argv) > 1 and argv[1] == "sequences":
        f = flags(argv[2:], ["--zip", "--sequences", "--designs", "--solidcraft", "--scratch"])
        fails = sequences(f["--zip"], f["--sequences"], f["--designs"], f["--solidcraft"], f["--scratch"])
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for e in fails:
        print(e, file=sys.stderr)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
