"""Ratings at the same time (CamCraftLabs#1631, #1632), for Linux, macOS and Windows. Original code.

  at_once.py --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR [--pairs N]

Installs the release zip, rates each design alone, then rates the designs 40 times, 8 at a time, with one
settings folder and one work folder, as agents do. Every run must end with the rating that its design has
alone: another run must not stop it, and must not give it the part of another design. The settings that
the user saved must be the same bytes afterwards, and the work folder must have no file but the export.
Then the user saves settings from the dialog while such calls run, and N times two dialogs save at the same
time: what a run saved must stay, and a run that saved nothing must say so. SolidCraft saves after the plugin
has ended and asks for the whole run again when another run was first, so no plugin can try again by itself:
a refused dialog is no fault, and it must save when it alone is run again. A lost setting, a message that does
not end with SolidCraft's words for that, a reply that is not the rating which the dialog has alone, and a
second try with no result are faults. The Moldability plugin has the same check with its own [`Plugin`]
(crates/moldability-plugin/ci/at_once_check.py).
"""
import collections
import concurrent.futures
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dialog  # noqa: E402
from plugin_ci import first_json, flags, install_zip  # noqa: E402

RUNS, AT_ONCE, PAIRS = 40, 8, 40
# entry: what rates; designs: the parts; params: two calls of a program; saved: the user data before;
# number: a field of the dialog, and three values that the user saves; export: the one file that a call
# leaves, because SolidCraft gives a plugin no way to delete it.
Plugin = collections.namedtuple("Plugin", "id entry designs params saved number export")
DESIGNS = ["clean", "sharp_corner", "slot_plate", "deep_hole", "deep_slot", "odd_hole", "thin_wall", "undercut"]
MACHINABILITY = Plugin(
    "machinability", "rate", DESIGNS, [{}, {"directions": "6", "tool_min_radius": 1}],
    {"settings": {"directions": "6", "tool_min_radius": 2, "language": "en"}, "language": "en"},
    ("tool_min_radius", [4, 5, 6]), "machinability-plugin.step")
# What SolidCraft 0.78.0 says when another run saved first, for the plugin `{id}`: when it sees that before
# it writes the run's files, and when it sees it after them. The error must end with the whole sentence: with
# another text, or with more text after it (the log of a plugin that stopped), something else went wrong too.
BEFORE_FILES = ("its user settings changed or are being written by another run. "
                "Retry the plugin run to load the latest settings.")
AFTER_FILES = ("user-storage: the approved files were published but the settings were not saved: "
               "user settings for {id} changed or are being written; retry the plugin run")


def answer(reply):
    """What makes a rating the one of its part."""
    found = [(f.get("rule_id"), f.get("at")) for f in reply.get("findings", [])]
    return json.dumps([reply.get("score"), reply.get("faces"), reply.get("verdict"), reply.get("rules"), found])


def jobs(plugin=MACHINABILITY):
    """The runs: (design, params)."""
    n = len(plugin.designs)
    return [(plugin.designs[i % n], plugin.params[i // n % 2]) for i in range(RUNS)]


def compare(alone, runs):
    """The problems of `runs` [(key, reply or None, error)] against the ratings `alone` {key: answer}."""
    fails = []
    for i, (key, reply, error) in enumerate(runs):
        if reply is None:
            fails.append(f"run {i + 1} ({key}): no rating: {error}")
        elif answer(reply) != alone[key]:
            fails.append(f"run {i + 1} ({key}): not the rating of its design")
    return fails


def left(work, export=MACHINABILITY.export):
    """The files in the work folder that no run may leave."""
    return [f"left in the work folder: {n}" for n in sorted(os.listdir(work)) if n != export]


def refusal(error, plugin_id):
    """Which of SolidCraft's two sentences `error` ends with, or None: "before" or "after" the run's files."""
    if error.endswith(BEFORE_FILES):
        return "before"
    return "after" if error.endswith(AFTER_FILES.format(id=plugin_id)) else None


def unclear(dialogs, plugin_id):
    """The `dialogs` [(the value it saves, reply or None, error)] that failed and do not say that nothing was
    saved."""
    return [f"the dialog with {v}: no rating, and not the reason: {error}"
            for v, reply, error in dialogs if reply is None and refusal(error, plugin_id) is None]


def lost(dialogs, value):
    """The problem of `dialogs` that ran at the same time, with `value` in the settings afterwards. All of them
    save the same field, so when two ended well this cannot tell a run that read the settings of the first
    from one that wrote over them unread."""
    kept = [v for v, reply, _ in dialogs if reply is not None]
    return [] if value in kept else [f"the settings have {value}, and the runs that ended well saved {kept}"]


def wrong(dialogs, alone):
    """The `dialogs` that ended well without the rating that they have alone: `alone` {value: answer}."""
    return [f"the dialog with {v}: not the rating that it has alone"
            for v, reply, _ in dialogs if reply is not None and answer(reply) != alone[v]]


def saved_or_said(dialogs, value, plugin_id=MACHINABILITY.id):
    return unclear(dialogs, plugin_id) + lost(dialogs, value)


def pairs(count, together, saved_value, reset, alone, plugin_id):
    """Two dialogs at the same time, `count` times, each time from the settings that `reset` writes.
    `alone` {value: answer} has the two values that they save, and `together` runs the dialogs with the values
    it is given. Returns (counts, problems)."""
    n, fails, values = collections.Counter(), [], list(alone)
    for i in range(count):
        reset()
        two = [(v, *d) for v, d in zip(values, together(values))]
        found = {"unclear messages": unclear(two, plugin_id), "lost settings": lost(two, saved_value()),
                 "wrong ratings": wrong(two, alone)}
        said = [(v, refusal(error, plugin_id)) for v, reply, error in two if reply is None]
        n["both saved"] += not said
        # What SolidCraft asks for: the refused run again, now alone. It must save.
        again = []
        for v, when in said:
            n[f"refused {when} the files"] += when is not None
            (reply, error), = together([v])
            if reply is None:
                again.append(f"the dialog with {v}, again and alone: no rating: {error}")
            elif saved_value() != v:
                again.append(f"the dialog with {v}, again and alone: the settings have {saved_value()}")
            again += wrong([(v, reply, error)], alone)
        found["not saved on the second try"] = again
        for kind, problems in found.items():
            n[kind] += len(problems)
            fails += [f"pair {i + 1}: {p}" for p in problems]
    return n, fails


def rate(sc, installed, approval, entry, design, params, settings):
    """(reply or None, error) of one rating in a SolidCraft of its own."""
    call = {"path": installed, "approval": approval, "entry": entry, "params": params}
    p = subprocess.run(sc + ["exec", "--in", design, "plugin.run", json.dumps(call)], capture_output=True,
                       text=True, encoding="utf-8", check=False, timeout=600,
                       env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=settings))
    if p.returncode != 0:
        return None, (p.stderr or p.stdout).strip()[-400:]
    reply = first_json(p.stdout)
    return reply.get("result", reply), None


def main(argv, plugin=MACHINABILITY, install=install_zip):
    f = flags(["--pairs", str(PAIRS)] + argv[1:], ["--zip", "--designs", "--solidcraft", "--scratch", "--pairs"])
    count = int(f["--pairs"])
    scratch = os.path.abspath(f["--scratch"])
    settings, work = os.path.join(scratch, "settings"), os.path.join(scratch, "work")
    os.makedirs(os.path.join(settings, "plugin-user-data"))
    record = os.path.join(settings, "plugin-user-data", f"{plugin.id}.json")
    with open(record, "w", encoding="utf-8") as out:
        json.dump(plugin.saved, out)
    with open(record, "rb") as r:
        before = r.read()
    sc, installed, approval, fails = install(f["--zip"], f["--solidcraft"], scratch)

    def one(job):
        design = os.path.abspath(os.path.join(f["--designs"], f"{job[0]}.sc"))
        return rate(sc, installed, approval, plugin.entry, design, job[1], settings)

    def together(jobs_now):
        with concurrent.futures.ThreadPoolExecutor(AT_ONCE) as pool:
            return list(pool.map(one, jobs_now))

    field, (first, second, third) = plugin.number

    def by_dialog(value):
        return plugin.designs[1], dialog.of_entry(installed, plugin.entry, {field: value})

    def saved_value():
        with open(record, encoding="utf-8") as r:
            return json.load(r)["settings"].get(field)

    todo = jobs(plugin)
    alone = {}
    for job in {json.dumps(j): j for j in todo}.values():
        reply, error = one(job)
        if reply is None:
            fails.append(f"{job} alone: no rating: {error}")
            reply = {}
        alone[json.dumps(job)] = answer(reply)
    keys = [json.dumps(j) for j in todo]
    bad = compare(alone, [(k, *d) for k, d in zip(keys, together(todo))])
    print(f"{RUNS} ratings, {AT_ONCE} at a time: {RUNS - len(bad)} right")
    fails += bad + left(work, plugin.export)
    with open(record, "rb") as r:
        if r.read() != before:
            fails.append("the settings of the user are not as they were")

    def reset():
        with open(record, "wb") as out:
            out.write(before)

    # What each dialog replies when nothing runs beside it.
    by_value = {}
    for value in (first, second, third):
        reply, error = one(by_dialog(value))
        by_value[value] = answer(reply or {})
        if by_value[value] == answer({}):
            fails.append(f"the dialog with {value} alone: no rating: {error or reply}")
        reset()
    # The user saves while programs rate: nobody stops anybody.
    user, *programs = together([by_dialog(first)] + todo[:AT_ONCE - 1])
    bad = compare(alone, [(k, *d) for k, d in zip(keys, programs)]) + saved_or_said(
        [(first, *user)], saved_value(), plugin.id) + wrong([(first, *user)], by_value)
    print(f"the dialog beside {AT_ONCE - 1} calls: {'ok' if not bad else 'FAILED'}")
    fails += bad
    # Two dialogs save at the same time.
    n, bad = pairs(count, lambda values: together([by_dialog(v) for v in values]), saved_value, reset,
                   {v: by_value[v] for v in (second, third)}, plugin.id)
    kinds = ["both saved", "refused before the files", "refused after the files", "lost settings",
             "unclear messages", "wrong ratings", "not saved on the second try"]
    print(f"{count} pairs of dialogs: " + ", ".join(f"{k} {n[k]}" for k in kinds))
    fails += bad
    for e in fails:
        print(e, file=sys.stderr)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
