"""CI helpers of the machinability SolidCraft plugin (CamCraftLabs#220). Original code.

  zip <package dir> <out dir>
      The release zip `<id>-<version>.zip`: plugin.json first, then the component, then the icons
      of the buttons (`icons/`, CamCraftLabs#1505), no tests/ (SolidCraft installs a zip with
      plugin.json at its top and reads the icons from the installed package, `docs/plugins.md`,
      "Icons and pictures"). Stored entries, fixed dates, so the same package gives the same bytes.
  cases --scripts DIR --expected FILE --cli PROGRAM --solidcraft PROGRAM --tests DIR
      For every test part of expected.json: SolidCraft headless makes the design from the
      part's command script (tests/part-<name>.sc), the machinability CLI rates that design
      (`analyze --format json`, which reads it through SolidCraft and the STEP reader container),
      the CLI's result is checked against expected.json, and a `plugin test` case is written
      whose expected reply is the CLI's result (tests/part-<name>.json).
  memory --scripts DIR --solidcraft PROGRAM --tests DIR --steps DIR
      For every memory part (CamCraftLabs#315: the demo part of #267 and a part of about 500
      faces): SolidCraft headless makes the design from tools/solidcraft-parts/<name>.json and
      its STEP (in --steps), and a `plugin test` case `memory-<name>.json` rates it with the six
      sides.
  parity --scripts DIR --cli PROGRAM --solidcraft PROGRAM --tests DIR
      For the demo part and the slot plate (CamCraftLabs#309): SolidCraft headless makes the
      design, the CLI rates it with no flags, and a `plugin test` case `parity-<name>.json` rates
      it with no settings and expects the CLI's whole result (rules, findings in order with their
      severities, deductions, setups, score, verdict, material; plugin_parity.py).
  usage --out DIR --package DIR
      Reads the memory each rating of `plugin test --out DIR` logged, prints it per case, and
      fails when a memory part has no rating or any rating peaks above half of the manifest's
      `runtime.limits.memory_mib`: the request keeps twice the measured peak.
  install --zip FILE --design FILE --case FILE --solidcraft PROGRAM --scratch DIR
      Installs the release zip into a scratch plugins folder the way Install does (review, then
      install with the reviewed hashes and approvals, the memory request included), checks that
      it is listed and that the review shows the memory request, rates the design with the
      installed plugin and compares the reply with the case's expected reply.
  sequences --zip FILE --sequences DIR --designs DIR --solidcraft PROGRAM --scratch DIR
      Installs the release zip the same way, then runs each sequence of DIR (CamCraftLabs#310):
      several plugin entries and commands on one open design, in one SolidCraft session, each
      step checked against its expected result (plugin_sequences.py).
  listener --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR
      For each memory part (part-<name>.sc in DIR, made by `memory`): rates it with the installed
      zip, then runs the `changed` listener from a copy of the zip that asks for half of
      SolidCraft's fixed listener fuel, on a new revision of the rated design (CamCraftLabs#384,
      plugin_listener.py).

Commands run as argument lists, never through a shell.
"""
import json
import os
import re
import subprocess
import sys
import zipfile

FIXED_DATE = (1980, 1, 1, 0, 0, 0)


def make_zip(package, out_dir):
    with open(os.path.join(package, "plugin.json"), encoding="utf-8") as f:
        manifest = json.load(f)
    module = manifest["runtime"]["module"]
    # The icons the manifest names ship in the zip too: SolidCraft reads them from the installed
    # package, and a zip without them draws the generic plugin icon (CamCraftLabs#1505).
    icons = []
    icons_dir = os.path.join(package, "icons")
    if os.path.isdir(icons_dir):
        for root, _, files in os.walk(icons_dir):
            for name in files:
                icons.append(os.path.relpath(os.path.join(root, name), package))
    icons.sort()
    path = os.path.join(out_dir, f"{manifest['id']}-{manifest['version']}.zip")
    os.makedirs(out_dir, exist_ok=True)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as z:
        for name in ["plugin.json", module] + icons:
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


# The parts whose setup plan depends on the mesh (CamCraftLabs#336): the CLI's reader gives
# loft_overhang a coarse face 7, so its plan has a left setup that the plugin's STEP mesh does not
# need (loft_overhang_six_sides_plans_differ_only_by_the_left_setup_of_face_7 in
# crates/machinability-web/tests/parts.rs). Their case leaves out the setups; the rules, the
# count, the score and the verdict must still be the same.
PLAN_BY_MESH = {"loft_overhang"}


def case(name, s):
    if name in PLAN_BY_MESH:
        s = {k: v for k, v in s.items() if k not in ("setups", "setup_directions")}
    return {
        "entry": "rate",
        "description": f"Test part {name}: the reply is the machinability CLI's result on the same design",
        "design": f"part-{name}.sc",
        "params": {"directions": DIRECTIONS},
        "expect": {"reply": {"result": s}},
    }


def run(argv):
    p = subprocess.run(argv, capture_output=True, text=True, encoding="utf-8", check=False)
    if p.returncode != 0:
        raise RuntimeError(f"{' '.join(argv[:3])} ...: exit {p.returncode}\n{p.stdout}\n{p.stderr}")
    return p.stdout


def first_json(text):
    """The JSON value a program printed, after any lines of text before it."""
    starts = [i for i in (text.find("{"), text.find("[")) if i >= 0]
    if not starts:
        raise ValueError(f"no JSON in: {text[:200]}")
    return json.JSONDecoder().raw_decode(text[min(starts):])[0]


def make_cases(scripts, expected, cli, solidcraft, tests, steps):
    with open(expected, encoding="utf-8") as f:
        parts = json.load(f)["parts"]
    os.makedirs(steps, exist_ok=True)
    fails = []
    for name in sorted(parts):
        design = os.path.join(tests, f"part-{name}.sc")
        script = os.path.join(scripts, f"{name}.json")
        run([solidcraft, "run", script, "--save", design])
        # The STEP the plugin reads of this part, kept in the CI artifact to find a difference
        # between the plugin's reply and the CLI's result natively.
        run([solidcraft, "run", script, "--out", os.path.join(steps, f"{name}.step")])
        s = summary(first_json(run([cli, "analyze", design, "--format", "json", "--directions", DIRECTIONS])))
        fails += check_expected(name, s, parts[name])
        with open(os.path.join(tests, f"part-{name}.json"), "w", encoding="utf-8") as f:
            json.dump(case(name, s), f, indent=2)
        print(f"{name}: {s['rules']} setups {s['setups']} score {s['score']}")
    return fails


# The parts whose ratings measure the plugin's memory (CamCraftLabs#315).
MEMORY_PARTS = ["machinability_demo", "many_faces"]


def memory_case(name):
    # `verbose`: the memory line goes to SolidCraft's log only with the Debug setting
    # (CamCraftLabs#309), and `usage` reads it from there.
    return {
        "entry": "rate",
        "description": f"Memory part {name} (CamCraftLabs#315): it rates within the plugin's memory limit",
        "design": f"part-{name}.sc",
        "params": {"directions": DIRECTIONS, "verbose": True},
        "expect": {"reply": {"result": {"material": "aluminum-6061"}}},
    }


def make_memory_cases(scripts, solidcraft, tests, steps):
    os.makedirs(steps, exist_ok=True)
    for name in MEMORY_PARTS:
        design = os.path.join(tests, f"part-{name}.sc")
        script = os.path.join(scripts, f"{name}.json")
        run([solidcraft, "run", script, "--save", design])
        # The STEP SolidCraft exports, kept in the CI artifact to measure the analysis natively.
        run([solidcraft, "run", script, "--out", os.path.join(steps, f"{name}.step")])
        with open(os.path.join(tests, f"memory-{name}.json"), "w", encoding="utf-8") as f:
            json.dump(memory_case(name), f, indent=2)
        print(f"{name}: design and case written")
    return []


USAGE = re.compile(r"machinability: (\d+) faces, usage (\{[^}]*\})")


def usages(out_dir):
    """(case, faces, memory bytes) of each rating that `plugin test --out` logged."""
    found = []
    for root, _, files in os.walk(out_dir):
        for name in sorted(files):
            if not name.endswith(".log"):
                continue
            with open(os.path.join(root, name), encoding="utf-8", errors="replace") as f:
                for m in USAGE.finditer(f.read()):
                    found.append((name[:-4], int(m.group(1)), json.loads(m.group(2))["memory_bytes"]))
    return found


def check_usage(found, limit_mib):
    """Fails a memory part with no rating, and any rating above half of the limit."""
    fails = []
    half = (limit_mib << 20) // 2
    for case, faces, used in sorted(found, key=lambda u: -u[2]):
        print(f"{case}: {faces} faces, {used / (1 << 20):.1f} MiB of {limit_mib} MiB")
        if used > half:
            fails.append(f"{case}: {used / (1 << 20):.1f} MiB is over half of the {limit_mib} MiB limit")
    cases = {c for c, _, _ in found}
    for name in MEMORY_PARTS:
        if f"memory-{name}" not in cases:
            fails.append(f"memory-{name}: no rating logged its memory")
    return fails


def manifest_memory(package):
    with open(os.path.join(package, "plugin.json"), encoding="utf-8") as f:
        return json.load(f)["runtime"]["limits"]["memory_mib"]


def find_key(value, key):
    """Every value of `key` anywhere in a JSON value."""
    if isinstance(value, dict):
        return ([value[key]] if key in value else []) + [x for v in value.values() for x in find_key(v, key)]
    if isinstance(value, list):
        return [x for v in value for x in find_key(v, key)]
    return []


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


def install_zip(zip_path, solidcraft, scratch, plugin_id="machinability"):
    """Installs the release zip into `scratch` the way Install does. `plugin_id` is the plugin the
    zip installs (CamCraftLabs#1305: the Moldability plugin runs the same sequences). Returns the
    SolidCraft command prefix, the installed folder, the approval and the problems found."""
    plugins, work = os.path.join(scratch, "plugins"), os.path.join(scratch, "work")
    os.makedirs(plugins, exist_ok=True)
    os.makedirs(work, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review = first_json(run(sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})]))
    print("install review (what the install dialog shows):")
    print(json.dumps(dialog_fields(review), indent=1))
    approval, archive = review["approval"], review["archive"]
    # The memory request above the default ceiling (CamCraftLabs#315): the review the Install
    # screen shows names it, and Install approves exactly the manifest's number.
    with zipfile.ZipFile(zip_path) as z:
        memory_mib = json.loads(z.read("plugin.json"))["runtime"]["limits"]["memory_mib"]
    print("review limits:", json.dumps(review.get("limits")), "host limits:", json.dumps(review.get("host_limits")))
    fails = memory_review(review, memory_mib)
    approve = {"command_groups": ["file"], "folders": approve_folders(review, work),
               "memory_mib": memory_mib}
    done = first_json(run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": approval, "archive": archive, "approve": approve})]))
    print("plugin.install:", json.dumps(done)[:1000])
    if done.get("installed") is not True:
        fails.append(f"plugin.install: {done}")
    listed = first_json(run(sc + ["exec", "plugin.list"]))
    ids = [p.get("manifest", {}).get("id") for p in listed.get("plugins", [])]
    print("plugin.list:", ids)
    if plugin_id not in ids:
        fails.append(f"plugin.list: {ids}")
    return sc, os.path.join(plugins, plugin_id), approval, fails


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


def memory_review(review, memory_mib):
    """The install review asks for `memory_mib`, above the host's default ceiling."""
    asked = find_key(review.get("limits", {}), "memory_mib")
    if asked != [memory_mib]:
        return [f"install review: limits ask for memory {asked}, not [{memory_mib}]"]
    ceiling = find_key(review.get("host_limits", {}), "memory_mib") + find_key(review.get("host_limits", {}), "max_memory_mib")
    if ceiling and not all(memory_mib > c for c in ceiling):
        return [f"install review: memory {memory_mib} MiB is not above the host ceiling {ceiling}"]
    return []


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
        f = flags(argv[2:], ["--scripts", "--expected", "--cli", "--solidcraft", "--tests", "--steps"])
        fails = make_cases(
            f["--scripts"], f["--expected"], f["--cli"], f["--solidcraft"], f["--tests"], f["--steps"]
        )
    elif len(argv) > 1 and argv[1] == "memory":
        f = flags(argv[2:], ["--scripts", "--solidcraft", "--tests", "--steps"])
        fails = make_memory_cases(f["--scripts"], f["--solidcraft"], f["--tests"], f["--steps"])
    elif len(argv) > 1 and argv[1] == "parity":
        f = flags(argv[2:], ["--scripts", "--cli", "--solidcraft", "--tests"])
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import plugin_parity
        fails = plugin_parity.make_parity_cases(f["--scripts"], f["--cli"], f["--solidcraft"], f["--tests"])
    elif len(argv) > 1 and argv[1] == "usage":
        f = flags(argv[2:], ["--out", "--package"])
        fails = check_usage(usages(f["--out"]), manifest_memory(f["--package"]))
    elif len(argv) > 1 and argv[1] == "install":
        f = flags(argv[2:], ["--zip", "--design", "--case", "--solidcraft", "--scratch"])
        fails = install(f["--zip"], f["--design"], f["--case"], f["--solidcraft"], f["--scratch"])
    elif len(argv) > 1 and argv[1] == "sequences":
        f = flags(argv[2:], ["--zip", "--sequences", "--designs", "--solidcraft", "--scratch"])
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import plugin_sequences
        fails = plugin_sequences.sequences(f["--zip"], f["--sequences"], f["--designs"], f["--solidcraft"], f["--scratch"])
    elif len(argv) > 1 and argv[1] == "listener":
        f = flags(argv[2:], ["--zip", "--designs", "--solidcraft", "--scratch"])
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import plugin_listener
        fails = plugin_listener.listener(f["--zip"], f["--designs"], f["--solidcraft"], f["--scratch"])
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for e in fails:
        print(e, file=sys.stderr)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
