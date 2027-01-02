"""The design-changed listener within half its fixed fuel (CamCraftLabs#384), run by
`plugin_ci.py listener`. Split from plugin_ci.py to keep each file short. Original code.

SolidCraft runs a `design.changed` listener on a fixed budget that no setting raises: at most
1,000,000 fuel and 16 MiB of memory (its docs/plugins.md, "Design revisions and notifications"). `plugin test` and
`plugin.run` run an entry with the manifest's limits instead. So for each memory part (CamCraftLabs#315) this
  1. rates the design with the release zip, installed as Install installs it, with a user
     settings folder of its own (SOLIDCRAFT_SETTINGS_DIR), where SolidCraft keeps the plugin's
     rating and the listener's record (`plugin-user-data/machinability.json`);
  2. installs a copy of the zip whose manifest asks for half the listener's fuel and the
     listener's memory into another plugins folder, and runs its `changed` entry on the same
     design with the same settings and the event of a new revision of the rated design: the
     path that measures the design (src/listen.rs).
A run out of fuel or memory fails the call. The reply must say the rating is current, so a run that took a shorter
path (no rating found, another design) fails too.

Besides the memory parts, the same runs on a design of eight separate bodies (listener-parts/, made here with
`solidcraft-cli run`), with the listener's record holding the most rated designs the plugin keeps (rated.rs
KEEP_DESIGNS): the listener's largest record and the most bodies it fingerprints (review of CamCraftLabs#389: a mock
reply of 8 bodies measured over half). The rating's fingerprint must name each body the part's script makes, so a
SolidCraft that joined them into one body fails the step rather than check a smaller design (review of #404).

The first page and the eight-body design run in English and in Hungarian (CamCraftLabs#1504): a saved language makes
the listener read other tables, and one unpacked table costs more than the budget. The first page runs with saved
settings that are not the default too (CamCraftLabs#1515), and as the step into the workspace, which also draws the
newest rows of the saved log (CamCraftLabs#1505).

The plugin has a second listener, `intent`, with a budget of its own (src/lists.rs). On each part both run on
another design's id and on the rated one again (CamCraftLabs#1515), and so does the longest list that the
plugin keeps, which no part here has: all within the same half. The step into the workspace does the work of
both in one run, which must stay under `ENTERED_FUEL`. So does a very long list, in every language (long_lists.py).

Each listener run prints the fuel it used beside its budget, from the `usage` that a finished `plugin.run` reports
(SolidCraft docs/plugin-runtime.md; the field is documented since the v0.55.0 tag), so the log shows the headroom
under half the limit. A reply without it, or with another fuel limit than the capped copy's, fails the step.

The 500,000 cap is the Linux runner's check and passes there with room. On macOS arm64 the same component uses up to
about four times the fuel: the eight-body run is over the cap and under SolidCraft's fixed 1,000,000
(docs/decisions/384-listener-fuel-figures.md), so this step would fail there on that part alone.
"""
import json
import os
import re
import subprocess
import sys
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dialog  # noqa: E402
import drawn_rows  # noqa: E402
import long_lists  # noqa: E402
from plugin_ci import (DIRECTIONS, FIXED_DATE, MEMORY_PARTS, approve_folders,  # noqa: E402
                       contains, first_json, install_zip, run)

LISTENER_FUEL = 1_000_000
LISTENER_MEMORY_MIB = 16
# A revision the rating was not made at, so the listener measures the design.
REVISION = "listener-test:1"
EXPECT = {"rated": True, "stale": False}
# The parts made from listener-parts/<name>.json, and the most designs the plugin keeps a rating
# of (src/rated.rs KEEP_DESIGNS): their record lists that many.
LISTENER_PARTS = ["eight_bodies"]
PARTS_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "listener-parts")
KEEP_DESIGNS = 8
# The languages that the listener runs in: English, and Hungarian, whose texts cost it the most fuel
# of all the languages in the Moldability plugin (docs/decisions/1504-plugin-language.md).
LANGUAGES = ["en", "hu"]
# Settings that are not the default (CamCraftLabs#1515): the first page runs with the defaults and with
# these, so that a page that comes to name what the user chose stays within the fuel. Today it names none.
SAVED = {"material": "inconel-718", "coolant": "none", "directions": "6", "hardened": True,
         "tool_min_radius": 0.5, "stock": "given", "stock_x": 120.5, "stock_y": 80.25, "stock_z": 60.125,
         "travel": "custom", "travel_x": 400, "travel_y": 300, "travel_z": 250, "vise_width": 100}

# The most rows of the log that the plugin keeps ready (src/runlog.rs NEWEST_ROWS, each of the panel's
# width), and the event of the step into the workspace, which draws them (CamCraftLabs#1505). That step
# has the listener's fixed fuel.
LOG_ROWS = "\n".join(f"{i:02} ".ljust(28, "x") for i in range(40))
ENTERED = {"workspace": "machinability"}


def plugin_id(zip_path):
    """The plugin id the zip's manifest names: Install puts the plugin in a folder of that name,
    and SolidCraft keeps its user settings in `<id>.json`."""
    with zipfile.ZipFile(zip_path) as z:
        return json.loads(z.read("plugin.json"))["id"]


def most_designs(data):
    """`data` with the listener's record listing [`KEEP_DESIGNS`] rated designs: the shown one
    and made-up others, as after rating that many open designs."""
    record = data["listener"]
    others = [f"listener-test-design-{i}" for i in range(KEEP_DESIGNS - 1)]
    record["rated"] = others + [record["shown"]]
    return data


# One body in a fingerprint (src/rated.rs `fingerprint`): its name as JSON (or null), a colon,
# whole numbers or `-` each followed by a comma, and a semicolon.
FINGERPRINT_BODY = re.compile(r'(null|"(?:[^"\\]|\\.)*"):(?:(?:-?\d+|-),)*;')


def fingerprint_bodies(fingerprint):
    """The body names a rating's fingerprint lists, in order (None for a body with no name), or
    None when the text is not a list of bodies."""
    bodies, at = [], 0
    for m in FINGERPRINT_BODY.finditer(fingerprint):
        if m.start() != at:
            return None
        bodies.append(json.loads(m.group(1)))
        at = m.end()
    return bodies if at == len(fingerprint) else None


def script_bodies(name):
    """The names of the bodies the script of listener part `name` makes."""
    with open(os.path.join(PARTS_DIR, f"{name}.json"), encoding="utf-8") as f:
        script = json.load(f)
    return [c["params"]["body_name"] for c in script["commands"]
            if c["params"].get("operation") == "new_body"]


def body_problem(name, data):
    """Why the rating of listener part `name` is not of every body its script makes, or None."""
    fingerprint = ((data.get("listener") or {}).get("current") or {}).get("fingerprint") or ""
    got, want = fingerprint_bodies(fingerprint), script_bodies(name)
    if got is None or sorted(got, key=str) != sorted(want):
        return f"the rating is of bodies {got}, the script makes {want}: {fingerprint[:300]}"
    return None


def usage_problem(reply, fuel):
    """The listener run's fuel as a line for the log, and why its `usage` is missing or not of a
    `fuel` budget (None when it is)."""
    usage = reply.get("usage") if isinstance(reply, dict) else None
    if not isinstance(usage, dict) or not isinstance(usage.get("fuel_consumed"), int):
        return None, f"the reply has no fuel usage: {json.dumps(reply)[:300]}"
    used, limit = usage["fuel_consumed"], usage.get("fuel_limit")
    line = f"used {used:,} of {limit:,} fuel" if isinstance(limit, int) else f"used {used:,} fuel"
    if limit != fuel:
        return line, f"the run's fuel limit is {limit}, not the capped copy's {fuel}"
    if used > fuel:
        return line, f"the run used {used} fuel, over {fuel}"
    return line, None


def make_parts(solidcraft, out_dir):
    """Saves each listener part as `part-<name>.sc` in `out_dir`."""
    os.makedirs(out_dir, exist_ok=True)
    for name in LISTENER_PARTS:
        run([solidcraft, "run", os.path.join(PARTS_DIR, f"{name}.json"),
             "--save", os.path.join(out_dir, f"part-{name}.sc")])


def capped_zip(zip_path, out_dir, fuel, memory_mib):
    """A copy of the release zip whose manifest asks for `fuel` and `memory_mib`."""
    with zipfile.ZipFile(zip_path) as z:
        names = z.namelist()
        data = {n: z.read(n) for n in names}
    manifest = json.loads(data["plugin.json"])
    manifest["runtime"]["limits"]["fuel"] = fuel
    manifest["runtime"]["limits"]["memory_mib"] = memory_mib
    data["plugin.json"] = json.dumps(manifest).encode()
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, f"{manifest['id']}-{manifest['version']}-listener.zip")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as z:
        for n in names:
            info = zipfile.ZipInfo(n, FIXED_DATE)
            info.external_attr = 0o644 << 16
            z.writestr(info, data[n])
    return path


def user_data_path(settings, pid):
    return os.path.join(settings, "plugin-user-data", f"{pid}.json")


def user_data(settings, pid):
    """The user settings that SolidCraft keeps under `settings` for plugin `pid`, as
    {key: value}."""
    path = user_data_path(settings, pid)
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def event(data):
    """The listener's parameters for a new revision of the design the rating is of, or a
    sentence saying why there is none."""
    if not isinstance(data, dict):
        return None, "the rating stored no user settings"
    record = data.get("listener")
    if not isinstance(record, dict) or not record.get("shown"):
        return None, f"the rating stored no listener record: {json.dumps(data)[:300]}"
    current = record.get("current") or {}
    if not current.get("fingerprint"):
        return None, f"the listener record has no fingerprint of the rated shape: {record}"
    return {"design": {"document_id": record["shown"], "revision": REVISION}}, None


def sc_run(argv, settings):
    """Runs SolidCraft headless with `settings` as its user settings folder."""
    env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.abspath(settings))
    p = subprocess.run(argv, capture_output=True, text=True, check=False, env=env)
    if p.returncode != 0:
        return None, f"exit {p.returncode}: {(p.stdout + p.stderr)[-2000:]}"
    try:
        return first_json(p.stdout), None
    except ValueError as e:
        return None, str(e)


def install_capped(zip_path, solidcraft, scratch):
    """Installs `zip_path` into `scratch` with the review's hashes and folder approvals, and no
    fuel or memory approval: its manifest's own smaller limits apply."""
    plugins, work = os.path.join(scratch, "plugins"), os.path.join(scratch, "work")
    os.makedirs(plugins, exist_ok=True)
    os.makedirs(work, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review, err = sc_run(sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})], scratch)
    if err:
        return None, None, None, [f"listener install review: {err}"]
    print("listener copy limits:", json.dumps(review.get("limits")))
    approve = {"command_groups": ["file"], "folders": approve_folders(review, work)}
    done, err = sc_run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": review["approval"], "archive": review["archive"], "approve": approve})], scratch)
    if err or done.get("installed") is not True:
        return None, None, None, [f"listener install: {err or done}"]
    return sc, os.path.join(plugins, plugin_id(zip_path)), review["approval"], []


def speak(settings, pid, language, saved=None, log=None):
    """Makes `settings` the folder of a user who chose `language`, and the dialog values `saved`, in plugin `pid`'s
    Settings (src/component/language.rs), with the newest rows `log` of the run log."""
    path = user_data_path(settings, pid)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"language": language} | ({"settings": dict(saved, language=language)} if saved else {})
                  | ({"log_rows": log} if log else {}), f)


def first_page(sc, installed, approval, fuel, design, settings, want, event_of=None):
    """The listener on a design that no check has seen, with the user settings that [`speak`] saved, if
    any: it draws the whole first page of the panel (CamCraftLabs#1498). `event_of` adds to its event. The fuel that it used, and why
    the run is not a good one (None when it is)."""
    os.makedirs(settings, exist_ok=True)
    params = {"design": {"document_id": "never-checked", "revision": REVISION}} | (event_of or {})
    reply, err = sc_run(sc + ["exec", "--in", os.path.abspath(design), "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": "changed", "params": params})], settings)
    if err:
        return None, f"the listener with {fuel} fuel: {err}"
    _, why = usage_problem(reply, fuel)
    if why:
        return None, why
    wrong = contains(reply.get("result", reply), want)
    return reply["usage"]["fuel_consumed"], "; ".join(wrong) or None


def unchecked(sc, installed, approval, fuel, design, settings, want, name="unchecked", event_of=None):
    """[`first_page`] as a line in the log, and its problems."""
    used, why = first_page(sc, installed, approval, fuel, design, settings, want, event_of)
    if used is not None:
        print(f"{name}: listener used {used:,} of {fuel:,} fuel")
    return [f"{name}: listener: {why}"] if why else []


# The way to another design and back: the entry, whether the open design is the rated one, and the reply.
WAY = [("changed", False, {"state": "other_design"}), ("intent", False, {"lists": True}),
       ("changed", True, EXPECT), ("intent", True, {"lists": True})]
# The most rows that are kept, what stands between two (crates/plugin-panel/src/kept_rows.rs MOST and NEXT),
# and the columns of one.
MOST_ROWS, NEXT, WIDTH = 200, "\x7f", 28
# What the step into the workspace may use of its 1,000,000 fuel here: a run on macOS arm64 costs some 325,000
# more than on this runner (docs/decisions/384-listener-fuel-figures.md).
ENTERED_FUEL = 650_000


def longest_list(settings, pid):
    """Fills the kept rows of the tab All up to the most that the plugin keeps of all tables, each as wide as
    the panel, in letters of two bytes: the most that the second listener reads and draws."""
    data = user_data(settings, pid)
    tables = [t for t in data["list_rows"] if t[0] != "findings"]
    heads = next(t[1] for t in data["list_rows"] if t[0] == "findings")
    rows = MOST_ROWS - sum(len(t[2].split(NEXT)) for t in tables)
    data["list_rows"] = tables + [["findings", heads, NEXT.join(["\u0416" * WIDTH] * rows)]]
    data["list_counts"] = [[n, rows if n == "findings" else k] for n, k in data["list_counts"]]
    with open(user_data_path(settings, pid), "w", encoding="utf-8") as f:
        # In UTF-8, as the plugin writes it: SolidCraft counts the bytes of the user storage (64 KiB at most).
        json.dump(data, f, ensure_ascii=False)


def whole_budget(full, design, settings, entry, params, want, name, limit=ENTERED_FUEL):
    """A run with the release zip that must stay under `limit`: the fuel, and its problems."""
    sc, installed, approval = full
    reply, err = sc_run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": entry, "params": params})], settings)
    if err:
        return 0, [f"{name}: {err}"]
    used = (reply.get("usage") or {}).get("fuel_consumed")
    fails = [f"{name}: {e}" for e in contains(reply.get("result", reply), want)]
    if not isinstance(used, int) or used > limit:
        fails.append(f"{name}: the run used {used} fuel, over {limit}")
    return used or 0, fails


def there_and_back(full, capped, fuel, design, settings, params, name):
    """The runs of [`WAY`] to a design that had a check before, each a line in the log, then the step into the workspace and the second listener
    with [`longest_list`]; gives the problems."""
    (sc2, installed2, approval2), fails = capped, drawn_rows.checked_before(settings, "machinability")
    other = {"design": {"document_id": "another-design", "revision": REVISION}}
    for entry, own, want in WAY:
        what = f"{name}, {'back' if own else 'to another design'}, {entry}"
        reply, err = sc_run(sc2 + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": installed2, "approval": approval2, "entry": entry, "params": params if own else other})], settings)
        if err:
            fails.append(f"{what}: {err}")
            continue
        used, why = usage_problem(reply, fuel)
        print(f"{what}: {used}")
        fails += [f"{what}: {e}" for e in contains(reply.get("result", reply), want)]
        if why:
            fails.append(f"{what}: {why}")
    # The step into the workspace does the work of both listeners in one run.
    for own, want in ((False, {"state": "other_design"}), (True, EXPECT)):
        what = f"{name}, {'the rated design' if own else 'another design'} entered"
        entered = dict(params if own else other, workspace="machinability")
        used, more = whole_budget(full, design, settings, "changed", entered, want, what)
        print(f"{what}: used {used:,} of {ENTERED_FUEL:,} fuel")
        fails += more
    longest_list(settings, "machinability")
    for own in (False, True):
        what = f"{name}, {'back' if own else 'to another design'}, a list of {MOST_ROWS} rows"
        used, more = whole_budget(full, design, settings, "intent", params if own else other, {"lists": True}, what, fuel)
        print(f"{what}: used {used:,} of {fuel:,} fuel")
        fails += more
    what = f"{name}, another design entered, a list of {MOST_ROWS} rows"
    entered = dict(other, workspace="machinability")
    used, more = whole_budget(full, design, settings, "changed", entered, {"state": "other_design"}, what)
    print(f"{what}: used {used:,} of {ENTERED_FUEL:,} fuel")
    return fails + more + long_lists.machinability(whole_budget, full, design, settings, name, fuel, ENTERED_FUEL)


def listener(zip_path, designs, solidcraft, scratch):
    sc, installed, approval, fails = install_zip(zip_path, solidcraft, os.path.join(scratch, "full"))
    half = LISTENER_FUEL // 2
    capped = capped_zip(zip_path, os.path.join(scratch, "dist"), half, LISTENER_MEMORY_MIB)
    sc2, installed2, approval2, more = install_capped(capped, solidcraft, os.path.join(scratch, "capped"))
    fails += more
    if fails:
        return fails
    pid = plugin_id(zip_path)
    own = os.path.join(scratch, "parts")
    make_parts(solidcraft, own)
    parts = [(n, designs, "en") for n in MEMORY_PARTS] + [(n, own, lang) for n in LISTENER_PARTS for lang in LANGUAGES]
    log = LOG_ROWS if pid == "machinability" else None  # Moldability keeps no log.
    pages = [("defaults", None, None, None), ("saved", SAVED, None, None), ("entered", None, log, ENTERED)]
    for lang, what, saved, lines, event_of in [(lang, *x) for lang in LANGUAGES for x in pages]:
        settings = os.path.join(scratch, f"settings-unchecked-{lang}-{what}")
        speak(settings, pid, lang, saved, lines)
        fails += unchecked(sc2, installed2, approval2, half, os.path.join(own, f"part-{LISTENER_PARTS[0]}.sc"),
                           settings, {"rated": False, "state": "not_rated"}, f"unchecked ({lang}, {what})", event_of)
    for part, folder, lang in parts:
        name = f"{part} ({lang})"
        design = os.path.abspath(os.path.join(folder, f"part-{part}.sc"))
        settings = os.path.join(scratch, f"settings-{part}-{lang}")
        speak(settings, pid, lang)
        _, err = sc_run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": installed, "approval": approval, "entry": "rate",
             "params": dialog.of_entry(installed, "rate", {"directions": DIRECTIONS, "language": lang})})], settings)
        if err:
            fails.append(f"{name}: rate: {err}")
            continue
        data = user_data(settings, pid)
        params, why = event(data)
        if why:
            fails.append(f"{name}: {why}")
            continue
        if part in LISTENER_PARTS:
            why = body_problem(part, data)
            if why:
                fails.append(f"{name}: {why}")
                continue
            with open(user_data_path(settings, pid), "w", encoding="utf-8") as f:
                json.dump(most_designs(data), f)
        reply, err = sc_run(sc2 + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": installed2, "approval": approval2, "entry": "changed", "params": params})], settings)
        if err:
            fails.append(f"{name}: the listener with {half} fuel and {LISTENER_MEMORY_MIB} MiB: {err}")
            continue
        result = reply.get("result", reply) if isinstance(reply, dict) else reply
        used, why = usage_problem(reply, half)
        print(f"{name}: listener with {half} fuel and {LISTENER_MEMORY_MIB} MiB: {json.dumps(result)}"
              + (f", {used}" if used else ""))
        fails += [f"{name}: listener: {e}" for e in contains(result, EXPECT)]
        if why:
            fails.append(f"{name}: listener: {why}")
        fails += there_and_back((sc, installed, approval), (sc2, installed2, approval2), half, design, settings,
                                params, name)
    return fails + long_lists.every_language(zip_path, (sc, installed, approval), own, scratch)
