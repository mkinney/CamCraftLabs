"""The design-changed listener in real SolidCraft, within half its fixed fuel (CamCraftLabs#566).

    python3 -I listener_check.py --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR

Checks the design draft.sc with the installed release zip, then runs `changed` with a copy of
the zip that asks for half the listener's fuel and its memory: on the checked design under a new
revision the check is current; on the design boss.sc under the checked design's id (the shape an
edit leaves) it is out of date. On another design, with the panel of the check still there, the tab Fix
names the saved settings, and back on the checked design the check stands again (CamCraftLabs#1515).
On a design that no check has seen it draws the first page, and on one
whose check failed the page that says why (CamCraftLabs#1538), or the first page when the design changed
since (CamCraftLabs#1546). All of it runs in every language of the
dialog (CamCraftLabs#1512): a saved language makes the listener read other tables (CamCraftLabs#1504). The install steps and the fuel
check are the machinability plugin's (its ci/plugin_listener.py, which says why half).

The first page names the saved material, process and pull (CamCraftLabs#1515), so it runs with the
settings of the review, then with every material of the dialog in every language, then with every
process in every language with the slowest of those materials, and last with a free pull direction, also
after a failed check of another design, whose rows it must empty. The log names the slowest of each.
Each line of the page costs its own fuel whatever the others say, so the slowest material and the slowest
process, found one after the other, are the slowest page. Fuel counts instructions, not time, so these
runs go side by side, each with a settings folder of its own.

Then the way to another design and back (CamCraftLabs#1515): a check with the casting settings, and both
listeners, `changed` and `leave`, on another design's id and on the checked one again. The step into the
workspace does the work of both in one run, so it is measured with the release zip and must stay under
pl.ENTERED_FUEL. The longest list that the plugin keeps, which no part here has, must stay under
half as the others do. Last, the other design's own check left a list of long_lists.ROWS rows, more than any
part here has (CamCraftLabs#1600). Original code.
"""
import json
import os
import sys
import textwrap
import unicodedata
import zipfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import install_check  # noqa: E402
from dialog import of_entry  # noqa: E402
import drawn_rows  # noqa: E402
import long_lists  # noqa: E402
import plugin_ci  # noqa: E402
import plugin_listener as pl  # noqa: E402

HALF = pl.LISTENER_FUEL // 2
# The columns of a panel row (crates/plugin-panel/src/rows.rs).
WIDTH = 28
# The settings that the review of CamCraftLabs#1535 found: with them the first page used up even the
# listener's whole fuel.
REVIEW = {"material": "aluminium-a356", "process": "gravity-permanent", "pull": "-z"}
# A direction from a picked face, as src/pick.rs saves it: longer than the title of any axis.
FREE = {"pull": "xyz", "pull_xyz": "-0.707107,-0.408248,-0.57735"}


# The rows that the page without a reason has in each of the lists of src/kept.rs `LISTS`: the most that any
# language needs with the default settings.
FIRST = [10, 4, 25, 1, 1, 1, 3, 3]


def failed(language, design, shape=None):
    """The record that a check of `design` leaves when the part is too large (src/kept.rs `Failed`), the
    longest usual reason, in the words of `language`. With `shape`, the fingerprint of the design that
    failed, the listener measures the design and compares the two (CamCraftLabs#1546)."""
    with open(os.path.join(HERE, "..", "locales", f"{language}.json"), encoding="utf-8") as f:
        texts = json.load(f)

    def text(key):
        t = texts[key]
        return t if isinstance(t, str) else t["text"]

    def rows(line):
        """About the rows that `line` takes in the panel (crates/plugin-panel/src/rows.rs `row_count`)."""
        wide = sum(1 + (unicodedata.east_asian_width(c) in "WF") for c in line)
        return max(len(textwrap.wrap(line, WIDTH)), -(-wide // WIDTH))

    why, todo = text("error.memory").format(need=2000, free=900, limit=1024), text("failure.limit.todo")
    # The rows of the problem, of what to do, of the status and of the tab Pour, as `counted` in
    # src/kept.rs counts them: the tab Pour shows the reason's and the doing's rows together
    # (CamCraftLabs#1512), so its count is the two together.
    rows_why, rows_todo = rows(why), rows(todo)
    record = {"language": language, "design": design, "problem": why, "todo": todo,
              "rows": [rows_why, rows_todo, rows(text("status.not_checked")), rows_why + rows_todo]}
    return record if shape is None else dict(record, shape=shape, first=FIRST)


def listener(zip_path, designs, solidcraft, scratch):
    sc, installed, approval, fails = install_check.install_zip(zip_path, solidcraft, os.path.join(scratch, "full"))
    capped = pl.capped_zip(zip_path, os.path.join(scratch, "dist"), HALF, pl.LISTENER_MEMORY_MIB)
    sc2, installed2, approval2, more = pl.install_capped(capped, solidcraft, os.path.join(scratch, "capped"))
    fails += more
    if fails:
        return fails
    for language in dialog(zip_path)["language"]:
        fails += in_language(language, (sc, installed, approval), (sc2, installed2, approval2),
                             designs, os.path.join(scratch, language), pl.plugin_id(zip_path))
    fails += saved_settings(zip_path, (sc2, installed2, approval2), os.path.join(designs, "draft.sc"),
                            os.path.join(scratch, "saved"))
    return fails + other_design(zip_path, (sc, installed, approval), (sc2, installed2, approval2),
                                os.path.join(designs, "boss.sc"), os.path.join(scratch, "other"))


def dialog(zip_path):
    """The ids that the zip's `check` dialog offers: {field: [id]} for each field with a list."""
    with zipfile.ZipFile(zip_path) as z:
        manifest = json.loads(z.read("plugin.json"))
    return lists_of(manifest)


def lists_of(manifest):
    for entry in manifest["runtime"]["entries"]:
        if entry["name"] == "check":
            fields = entry["input_schema"]["properties"]
            return {k: [c["const"] for c in v["oneOf"]] for k, v in fields.items() if "oneOf" in v}
    raise ValueError("plugin.json has no entry check")


def saved_settings(zip_path, capped, design, scratch):
    """The first page with saved settings that are not the default (see the top of this file)."""
    (sc, installed, approval), pid, lists, fails = capped, pl.plugin_id(zip_path), dialog(zip_path), []

    def page(folder, language, saved, after):
        """One run in the settings folder `folder`, `after` a failed check of another design or not."""
        pl.speak(folder, pid, language, saved)
        if after:
            keep_failed(folder, pid, language, "another-design")
        return pl.first_page(sc, installed, approval, HALF, design, folder, {"checked": False})

    def slowest(what, choices, after=False):
        """Runs each (language, settings) of `choices`; prints and gives the settings with the most fuel."""
        folders = [os.path.join(scratch, what.replace(" ", "-"), str(n)) for n in range(len(choices))]
        with ThreadPoolExecutor(os.cpu_count() or 1) as pool:
            done = list(pool.map(lambda f, c: page(f, *c, after), folders, choices))
        most = (0, None, None)
        for (language, saved), (used, why) in zip(choices, done):
            if why:
                fails.append(f"unchecked, {what} ({language}, {json.dumps(saved)}): {why}")
            elif used > most[0]:
                most = (used, language, saved)
        print(f"unchecked, {what}: {len(choices)} runs, the most fuel {most[0]:,} of {HALF:,}: "
              f"{most[1]}, {json.dumps(most[2])}")
        return most[2] or REVIEW

    languages = lists["language"]
    slowest("the settings of the review", [(x, REVIEW) for x in languages])
    worst = slowest("every material", [(x, dict(REVIEW, material=m)) for x in languages for m in lists["material"]])
    worst = slowest("every process", [(x, dict(worst, process=p)) for x in languages for p in lists["process"]])
    free = [(x, dict(worst, **FREE)) for x in languages]
    slowest("a free direction", free)
    slowest("a free direction after a failed check", free, after=True)
    return fails


# Each run of [`there_and_back`]: its name, the entry, whether the open design is the checked one, whether the
# user enters the workspace, and the reply.
WAY = [("to another design", "changed", False, False, {"checked": False}),
       ("to another design, the lists", "leave", False, False, {"lists_of_the_check": False}),
       ("and back", "changed", True, False, {"checked": True, "stale": False}),
       ("and back, the lists", "leave", True, False, {"lists_of_the_check": True}),
       ("another design entered", "changed", False, True, {"checked": False}),
       ("the checked design entered", "changed", True, True, {"checked": True, "stale": False})]

LONGEST = "back to the longest list"
OVER_LONGEST = "another design entered over the longest list"
# The runs of long_lists.py beside a check of another design, and with no check kept.
LONG = [("to a long list", "changed", False, {"checked": False}),
        ("to a long list, the lists", "leave", False, {"lists_of_the_check": False}),
        ("a long list entered", "changed", True, {"checked": False})]
LONG_ALONE = [("a long list without a check", "changed", False, {"checked": False}),
              ("a long list without a check, the lists", "leave", False, {"lists_of_the_check": None})]


def other_design(zip_path, full, capped, design, scratch):
    """[`there_and_back`] in every language, side by side; prints the most fuel of each run."""
    pid, languages = pl.plugin_id(zip_path), dialog(zip_path)["language"]
    with ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        done = list(pool.map(lambda x: there_and_back(full, capped, design, os.path.join(scratch, x), pid, x),
                             languages))
    fails = [f"{x}, {f}" for x, (_, found) in zip(languages, done) for f in found]
    for name, entered in [(w[0], w[3]) for w in WAY] + [(LONGEST, False), (OVER_LONGEST, True)] + [
            (r[0], r[2]) for r in LONG + LONG_ALONE]:
        most = max(((used.get(name, 0), x) for x, (used, _) in zip(languages, done)), default=(0, None))
        limit = pl.ENTERED_FUEL if entered else HALF
        print(f"{name}: {len(languages)} runs, the most fuel {most[0]:,} of {limit:,}: {most[1]}")
    return fails


def there_and_back(full, capped, design, settings, pid, language):
    """The runs of [`WAY`] after a check of `design` with the casting settings: the fuel of each by its
    name, and the problems."""
    sc, installed, approval = full
    pl.speak(settings, pid, language)
    _, err = pl.sc_run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": "check",
         "params": of_entry(installed, "check", dict(REVIEW, language=language))})], settings)
    if err:
        return {}, [f"check: {err}"]
    data = pl.user_data(settings, pid) or {}
    record = data.get("listener") or {}
    if not record.get("document_id"):
        return {}, ["the check stored no record of the design"]
    if not data.get("list_rows"):
        return {}, ["the check kept no tables: they are longer than kept_rows.rs MOST"]
    # The other design had a check of its own before (CamCraftLabs#1597).
    used, fails = {}, drawn_rows.checked_before(settings, pid)
    for name, entry, own, entered, want in WAY:
        params = {"design": {"document_id": record["document_id"] if own else "another-design",
                             "revision": pl.REVISION}}
        if entered:
            used[name], more = pl.whole_budget(full, design, settings, entry, dict(params, workspace=pid), want, name)
            fails += more
            continue
        run, folder, ok = capped
        reply, err = pl.sc_run(run + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": folder, "approval": ok, "entry": entry, "params": params})], settings)
        if err:
            fails.append(f"{name}: {err}")
            continue
        _, why = pl.usage_problem(reply, HALF)
        fails += [f"{name}: {e}" for e in plugin_ci.contains(reply.get("result", reply), want)]
        if why:
            fails.append(f"{name}: {why}")
            continue
        used[name] = reply["usage"]["fuel_consumed"]
    pl.longest_list(settings, pid)
    back = {"design": {"document_id": record["document_id"], "revision": pl.REVISION}}
    used[LONGEST], more = pl.whole_budget(full, design, settings, "leave", back, {"lists_of_the_check": True}, LONGEST,
                                          HALF)
    other = {"design": {"document_id": "another-design", "revision": pl.REVISION}, "workspace": pid}
    used[OVER_LONGEST], last = pl.whole_budget(full, design, settings, "changed", other, {"checked": False}, OVER_LONGEST)

    def call(name, entry, params, entered, want):
        return pl.whole_budget(full, design, settings, entry, params, want, name, pl.ENTERED_FUEL if entered else HALF)

    long, bad = long_lists.runs(call, settings, pid, LONG, LONG_ALONE)
    return used | long, fails + more + last + bad


def keep_failed(settings, pid, language, of, shape=None):
    """Adds the record of a failed check of the design `of`, whose shape is `shape`, to the user settings in
    `settings`."""
    data = pl.user_data(settings, pid)
    with open(pl.user_data_path(settings, pid), "w", encoding="utf-8") as f:
        json.dump(dict(data, failed=failed(language, of, shape)), f)


def in_language(language, full, capped, designs, scratch, pid):
    """The runs of [`listener`] for a user who chose `language`; `full` and `capped` are the installed
    zip and its copy with half the fuel, each as (SolidCraft command, folder, approval)."""
    (sc, installed, approval), (sc2, installed2, approval2), fails = full, capped, []
    settings, new = os.path.join(scratch, "settings"), os.path.join(scratch, "unchecked")
    pl.speak(settings, pid, language)
    pl.speak(new, pid, language)

    def design(name):
        return os.path.abspath(os.path.join(designs, f"{name}.sc"))

    fails += pl.unchecked(sc2, installed2, approval2, HALF, design("draft"), new, {"checked": False})
    # pl.unchecked runs on the design "never-checked": its own check failed, then that of another design.
    for of in ("never-checked", "another-design"):
        why = os.path.join(scratch, f"failed-{of}")
        pl.speak(why, pid, language)
        keep_failed(why, pid, language, of)
        print(f"after a failed check of {of} ({language}):")
        fails += pl.unchecked(sc2, installed2, approval2, HALF, design("draft"), why, {"checked": False})
    _, err = pl.sc_run(sc + ["exec", "--in", design("draft"), "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": "check",
         "params": of_entry(installed, "check", {"language": language})})], settings)
    if err:
        return fails + [f"{language}: check: {err}"]
    data = pl.user_data(settings, pid) or {}
    record = data.get("listener") or {}
    if not record.get("document_id") or not record.get("fingerprint"):
        return [f"the check stored no record of the design and its shape: {json.dumps(data)[:300]}"]
    # A failed check of this very design, as it was then and changed since (CamCraftLabs#1546).
    for what, shape in (("unchanged", record["fingerprint"]), ("changed", "another shape")):
        why = os.path.join(scratch, f"failed-{what}")
        pl.speak(why, pid, language)
        keep_failed(why, pid, language, "never-checked", shape)
        print(f"after a failed check of the design, {what} since ({language}):")
        fails += pl.unchecked(sc2, installed2, approval2, HALF, design("draft"), why, {"checked": False})
    # Another design opens while the workspace stays open, with settings that are not the default; then the
    # checked one is back. `changed` reads the whole record of the check in both.
    with open(pl.user_data_path(settings, pid), "w", encoding="utf-8") as f:
        json.dump(dict(data, settings={**REVIEW, **FREE, "language": language}), f)
    own = record["document_id"]
    for name, what, of, want in (("draft", "draft", own, {"checked": True, "stale": False}),
                                 ("boss", "boss", own, {"checked": True, "stale": True}),
                                 ("boss", "another design", "another-design", {"checked": False}),
                                 ("draft", "back on draft", own, {"checked": True, "stale": False})):
        event = {"design": {"document_id": of, "revision": pl.REVISION}}
        reply, err = pl.sc_run(sc2 + ["exec", "--in", design(name), "plugin.run", json.dumps(
            {"path": installed2, "approval": approval2, "entry": "changed", "params": event})], settings)
        if err:
            fails.append(f"{what} ({language}): the listener with {HALF} fuel: {err}")
            continue
        result = reply.get("result", reply) if isinstance(reply, dict) else reply
        used, why = pl.usage_problem(reply, HALF)
        print(f"{what} ({language}): listener: {json.dumps(result)}" + (f", {used}" if used else ""))
        fails += [f"{what} ({language}): {e}" for e in plugin_ci.contains(result, want)]
        if why:
            fails.append(f"{what} ({language}): {why}")
    return fails


def main(argv):
    a = plugin_ci.flags(argv, ["--zip", "--designs", "--solidcraft", "--scratch"])
    fails = listener(a["--zip"], a["--designs"], a["--solidcraft"], a["--scratch"])
    for f in fails:
        print("FAIL:", f)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
