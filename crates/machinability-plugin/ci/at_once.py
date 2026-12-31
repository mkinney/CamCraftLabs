"""Ratings at the same time (CamCraftLabs#1631, #1632), for Linux, macOS and Windows. Original code.

  at_once.py --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR

Installs the release zip, rates each design alone, then rates the designs 40 times, 8 at a time, with one
settings folder and one work folder, as agents do. Every run must end with the rating that its design has
alone: another run must not stop it, and must not give it the part of another design. The settings that
the user saved must be the same bytes afterwards, and the work folder must have no file but the export.
Then the user saves settings from the dialog while such calls run, and two dialogs save at the same time:
what a run saved must stay, and a run that saved nothing must say so.
"""
import concurrent.futures
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dialog  # noqa: E402
from plugin_ci import first_json, flags, install_zip  # noqa: E402

RUNS, AT_ONCE = 40, 8
DESIGNS = ["clean", "sharp_corner", "slot_plate", "deep_hole", "deep_slot", "odd_hole", "thin_wall", "undercut"]
# The one file that a rating leaves: SolidCraft gives a plugin no way to delete it.
EXPORT = "machinability-plugin.step"
# A program's call with settings of its own, and one with none.
PARAMS = [{}, {"directions": "6", "tool_min_radius": 1}]
# What the user saved before.
SAVED = {"settings": {"directions": "6", "tool_min_radius": 2, "language": "en"}, "language": "en"}
# What SolidCraft says when another run saved first.
NOT_SAVED = "user settings changed"


def answer(reply):
    """What makes a rating the one of its part."""
    found = [(f.get("rule_id"), f.get("at")) for f in reply.get("findings", [])]
    return json.dumps([reply.get("score"), reply.get("faces"), reply.get("verdict"), found])


def jobs():
    """The runs: (design, params)."""
    return [(DESIGNS[i % len(DESIGNS)], PARAMS[i // len(DESIGNS) % 2]) for i in range(RUNS)]


def compare(alone, runs):
    """The problems of `runs` [(key, reply or None, error)] against the ratings `alone` {key: answer}."""
    fails = []
    for i, (key, reply, error) in enumerate(runs):
        if reply is None:
            fails.append(f"run {i + 1} ({key}): no rating: {error}")
        elif answer(reply) != alone[key]:
            fails.append(f"run {i + 1} ({key}): not the rating of its design")
    return fails


def left(work):
    """The files in the work folder that no run may leave."""
    return [f"left in the work folder: {n}" for n in sorted(os.listdir(work)) if n != EXPORT]


def saved_or_said(dialogs, radius):
    """The problems of `dialogs` [(the radius it saves, reply or None, error)] that ran at the same time,
    with `radius` in the settings afterwards."""
    fails = [f"the dialog with {r} mm: no rating, and not the reason: {error}"
             for r, reply, error in dialogs if reply is None and NOT_SAVED not in error]
    kept = [r for r, reply, _ in dialogs if reply is not None]
    if radius not in kept:
        fails.append(f"the settings have {radius} mm, and the runs that ended well saved {kept}")
    return fails


def rate(sc, installed, approval, design, params, settings):
    """(reply or None, error) of one rating in a SolidCraft of its own."""
    call = {"path": installed, "approval": approval, "entry": "rate", "params": params}
    p = subprocess.run(sc + ["exec", "--in", design, "plugin.run", json.dumps(call)], capture_output=True,
                       text=True, encoding="utf-8", check=False, timeout=600,
                       env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=settings))
    if p.returncode != 0:
        return None, (p.stderr or p.stdout).strip()[-400:]
    reply = first_json(p.stdout)
    return reply.get("result", reply), None


def main(argv):
    f = flags(argv[1:], ["--zip", "--designs", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(f["--scratch"])
    settings, work = os.path.join(scratch, "settings"), os.path.join(scratch, "work")
    os.makedirs(os.path.join(settings, "plugin-user-data"))
    record = os.path.join(settings, "plugin-user-data", "machinability.json")
    with open(record, "w", encoding="utf-8") as out:
        json.dump(SAVED, out)
    with open(record, "rb") as r:
        before = r.read()
    sc, installed, approval, fails = install_zip(f["--zip"], f["--solidcraft"], scratch)

    def one(job):
        design = os.path.abspath(os.path.join(f["--designs"], f"{job[0]}.sc"))
        return rate(sc, installed, approval, design, job[1], settings)

    def together(jobs_now):
        with concurrent.futures.ThreadPoolExecutor(AT_ONCE) as pool:
            return list(pool.map(one, jobs_now))

    def by_dialog(radius):
        return DESIGNS[1], dialog.of_entry(installed, "rate", {"tool_min_radius": radius})

    def saved_radius():
        with open(record, encoding="utf-8") as r:
            return json.load(r)["settings"]["tool_min_radius"]

    todo = jobs()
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
    fails += bad + left(work)
    with open(record, "rb") as r:
        if r.read() != before:
            fails.append("the settings of the user are not as they were")
    # The user saves while programs rate: nobody stops anybody.
    user, *programs = together([by_dialog(4)] + todo[:AT_ONCE - 1])
    bad = compare(alone, [(k, *d) for k, d in zip(keys, programs)]) + saved_or_said([(4, *user)], saved_radius())
    print(f"the dialog beside {AT_ONCE - 1} calls: {'ok' if not bad else 'FAILED'}")
    fails += bad
    # Two dialogs save at the same time.
    two = together([by_dialog(5), by_dialog(6)])
    bad = saved_or_said([(5, *two[0]), (6, *two[1])], saved_radius())
    print(f"two dialogs: {sum(d[0] is not None for d in two)} saved: {'ok' if not bad else 'FAILED'}")
    fails += bad
    for e in fails:
        print(e, file=sys.stderr)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
