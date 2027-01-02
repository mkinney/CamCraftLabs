"""The fuel of the listeners on a design whose own earlier check left a very long list (CamCraftLabs#1600), for
both plugins (plugin_listener.py here, listener_check.py of the Moldability plugin). Each row that is emptied
costs fuel, so each plugin empties a fixed number of cells in one run (its src/lists.rs `LISTENER_CELLS`), and
the fuel must not grow with the list. The runs use the release zip, so that the log has the fuel also of a run
that is over its limit. Original code.
"""
import json
import os
import zipfile
from concurrent.futures import ThreadPoolExecutor

import dialog
import drawn_rows

ROWS = 1500
# What stays in the user storage when no check is kept, as after a failed check of the last design.
STAYS = ("language", "settings", drawn_rows.KEY)
# The runs of the Machinability plugin beside a rating of another design, and with no rating kept.
RATED = [("to a long list, changed", "changed", False, {"state": "other_design"}),
         ("to a long list, intent", "intent", False, {"lists": True}),
         ("a long list entered", "changed", True, {"state": "other_design"})]
NONE_RATED = [("a long list, nothing rated", "changed", False, {"rated": False, "state": "not_rated"})]


def forget_check(settings, pid):
    """Takes the last check out of the user settings, and leaves the note of the rows."""
    path = os.path.join(settings, "plugin-user-data", f"{pid}.json")
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    with open(path, "w", encoding="utf-8") as f:
        json.dump({k: v for k, v in data.items() if k in STAYS}, f, ensure_ascii=False)


def runs(call, settings, pid, beside, alone):
    """The runs on "another-design", which has a list of ROWS rows: those of `beside` with the check of the
    first design kept, then those of `alone` with no check kept. Each is (name, entry, step into the workspace
    or not, reply), and `call(name, entry, params, entered, reply)` gives its fuel and its problems. Gives the
    fuel of each run by its name, and all the problems."""
    used, fails = {}, drawn_rows.checked_before(settings, pid, longest=ROWS)
    if fails:
        return used, fails
    for kept, cases in ((True, beside), (False, alone)):
        if not kept:
            forget_check(settings, pid)
        for name, entry, entered, want in cases:
            params = {"design": {"document_id": "another-design", "revision": "listener-test:1"}}
            if entered:
                params["workspace"] = pid
            used[name], more = call(name, entry, params, entered, want)
            fails += more
    return used, fails


def machinability(whole_budget, full, design, settings, part, fuel, entered_fuel):
    """[`runs`] of the Machinability plugin on `part`, each a line in the log; `whole_budget` is
    plugin_listener.py's. Gives the problems."""
    def call(name, entry, params, entered, want):
        what, limit = f"{part}, {name}, {ROWS} rows", entered_fuel if entered else fuel
        used, bad = whole_budget(full, design, settings, entry, params, want, what, limit)
        print(f"{what}: used {used:,} of {limit:,} fuel")
        return used, bad

    return runs(call, settings, "machinability", RATED, NONE_RATED)[1]


def languages(zip_path):
    """The languages that the Settings of the plugin in `zip_path` offer."""
    with zipfile.ZipFile(zip_path) as z:
        entries = json.loads(z.read("plugin.json"))["runtime"]["entries"]
    rate = next(e for e in entries if e["name"] == "rate")
    return [c["const"] for c in rate["input_schema"]["properties"]["language"]["oneOf"]]


def every_language(zip_path, full, parts, scratch):
    """The runs of [`machinability`] in every language, side by side, on the part of eight bodies in `parts`, which
    costs the second listener the most; prints the most fuel of each run. Gives the problems."""
    import plugin_listener as pl  # Not at the top: it imports this module.
    (sc, installed, approval), pid = full, "machinability"
    design = os.path.abspath(os.path.join(parts, f"part-{pl.LISTENER_PARTS[0]}.sc"))
    half, known = pl.LISTENER_FUEL // 2, languages(zip_path)

    def limit(entered):
        return pl.ENTERED_FUEL if entered else half

    def one(language):
        settings = os.path.join(scratch, f"settings-long-{language}")
        pl.speak(settings, pid, language)
        _, err = pl.sc_run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": installed, "approval": approval, "entry": "rate",
             "params": dialog.of_entry(installed, "rate", {"directions": pl.DIRECTIONS, "language": language})})],
            settings)
        if err:
            return {}, [f"rate: {err}"]
        data = pl.user_data(settings, pid)
        _, why = pl.event(data)
        if why:
            return {}, [why]
        with open(pl.user_data_path(settings, pid), "w", encoding="utf-8") as f:
            json.dump(pl.most_designs(data), f, ensure_ascii=False)
        return runs(lambda name, entry, params, entered, want: pl.whole_budget(
            full, design, settings, entry, params, want, name, limit(entered)), settings, pid, RATED, NONE_RATED)

    with ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        done = list(pool.map(one, known))
    for name, _, entered, _ in RATED + NONE_RATED:
        most, language = max((used.get(name, 0), x) for x, (used, _) in zip(known, done))
        print(f"{name}, {ROWS} rows: {len(known)} languages, the most fuel {most:,} of {limit(entered):,}: {language}")
    return [f"{x}, {f}" for x, (_, found) in zip(known, done) for f in found]
