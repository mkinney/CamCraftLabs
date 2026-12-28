"""The design-changed listener in real SolidCraft, within half its fixed fuel (CamCraftLabs#566).

    python3 -I listener_check.py --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR

Checks the design draft.sc with the installed release zip, then runs `changed` with a copy of
the zip that asks for half the listener's fuel and its memory: on the checked design under a new
revision the check is current; on the design boss.sc under the checked design's id (the shape an
edit leaves) it is out of date. On a design that no check has seen it draws the first page, and on one
whose check failed the page that says why (CamCraftLabs#1538). All of it runs in English
and in Hungarian (CamCraftLabs#1504): a saved language makes the listener read other tables. The install steps and the fuel check are the machinability
plugin's (its ci/plugin_listener.py, which says why half). Original code.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import install_check  # noqa: E402
import plugin_ci  # noqa: E402
import plugin_listener as pl  # noqa: E402

HALF = pl.LISTENER_FUEL // 2


def failed(language, design):
    """The record that a check of `design` leaves when the part is too large (src/kept.rs `Failed`), the
    longest usual reason, in the words of `language`."""
    with open(os.path.join(HERE, "..", "locales", f"{language}.json"), encoding="utf-8") as f:
        texts = json.load(f)

    def text(key):
        t = texts[key]
        return t if isinstance(t, str) else t["text"]

    why = text("error.memory").format(need=2000, free=900, limit=1024)
    return {"language": language, "design": design, "problem": why, "todo": text("failure.limit.todo")}


def listener(zip_path, designs, solidcraft, scratch):
    sc, installed, approval, fails = install_check.install_zip(zip_path, solidcraft, os.path.join(scratch, "full"))
    capped = pl.capped_zip(zip_path, os.path.join(scratch, "dist"), HALF, pl.LISTENER_MEMORY_MIB)
    sc2, installed2, approval2, more = pl.install_capped(capped, solidcraft, os.path.join(scratch, "capped"))
    fails += more
    if fails:
        return fails
    for language in pl.LANGUAGES:
        fails += in_language(language, (sc, installed, approval), (sc2, installed2, approval2),
                             designs, os.path.join(scratch, language), pl.plugin_id(zip_path))
    return fails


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
        with open(pl.user_data_path(why, pid), "w", encoding="utf-8") as f:
            json.dump({"language": language, "failed": failed(language, of)}, f)
        print(f"after a failed check of {of} ({language}):")
        fails += pl.unchecked(sc2, installed2, approval2, HALF, design("draft"), why, {"checked": False})
    _, err = pl.sc_run(sc + ["exec", "--in", design("draft"), "plugin.run", json.dumps(
        {"path": installed, "approval": approval, "entry": "check", "params": {"language": language}})], settings)
    if err:
        return fails + [f"{language}: check: {err}"]
    data = pl.user_data(settings, pid) or {}
    record = data.get("listener") or {}
    if not record.get("document_id") or not record.get("fingerprint"):
        return [f"the check stored no record of the design and its shape: {json.dumps(data)[:300]}"]
    event = {"design": {"document_id": record["document_id"], "revision": pl.REVISION}}
    for name, stale in (("draft", False), ("boss", True)):
        reply, err = pl.sc_run(sc2 + ["exec", "--in", design(name), "plugin.run", json.dumps(
            {"path": installed2, "approval": approval2, "entry": "changed", "params": event})], settings)
        if err:
            fails.append(f"{name} ({language}): the listener with {HALF} fuel: {err}")
            continue
        result = reply.get("result", reply) if isinstance(reply, dict) else reply
        used, why = pl.usage_problem(reply, HALF)
        print(f"{name} ({language}): listener: {json.dumps(result)}" + (f", {used}" if used else ""))
        fails += [f"{name} ({language}): {e}" for e in plugin_ci.contains(result, {"checked": True, "stale": stale})]
        if why:
            fails.append(f"{name} ({language}): {why}")
    return fails


def main(argv):
    a = plugin_ci.flags(argv, ["--zip", "--designs", "--solidcraft", "--scratch"])
    fails = listener(a["--zip"], a["--designs"], a["--solidcraft"], a["--scratch"])
    for f in fails:
        print("FAIL:", f)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
