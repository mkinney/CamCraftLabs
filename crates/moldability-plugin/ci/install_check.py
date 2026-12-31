"""Installs the Moldability release zip and uses it, as a user does (CamCraftLabs#371).

    python3 -I install_check.py --zip FILE --design FILE --case FILE --solidcraft PROGRAM --scratch DIR

Installs the zip into a scratch plugins folder the way Install does (the review, then the install
with the reviewed hashes and approvals, the memory request included), checks that SolidCraft lists
it as `moldability`, runs `check` on the design with the installed copy and compares the reply with
the case's expected reply, checks that the STEP export landed in the approved folder, and then
clicks the first finding's row (`show`) with the row id the check gave, which must select faces.
The install steps and the reply comparison are the machinability plugin's (its ci/plugin_ci.py).
Commands run as argument lists, never through a shell. Original code.
"""
import json
import os
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402

PLUGIN_ID = "moldability"
STEP_FILE = "moldability-plugin.step"


def install_zip(zip_path, solidcraft, scratch):
    """Installs the zip into `scratch`. Returns the SolidCraft command prefix, the installed
    folder, the approval and the problems found."""
    plugins, work = os.path.join(scratch, "plugins"), os.path.join(scratch, "work")
    os.makedirs(plugins, exist_ok=True)
    os.makedirs(work, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review = plugin_ci.first_json(plugin_ci.run(
        sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})]))
    print("install review (what the install dialog shows):")
    print(json.dumps(plugin_ci.dialog_fields(review), indent=1))
    with zipfile.ZipFile(zip_path) as z:
        memory_mib = json.loads(z.read("plugin.json"))["runtime"]["limits"]["memory_mib"]
    fails = plugin_ci.memory_review(review, memory_mib)
    approve = {"command_groups": ["file"], "folders": plugin_ci.approve_folders(review, work),
               "memory_mib": memory_mib}
    done = plugin_ci.first_json(plugin_ci.run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": review["approval"], "archive": review["archive"],
         "approve": approve})]))
    print("plugin.install:", json.dumps(done)[:1000])
    if done.get("installed") is not True:
        fails.append(f"plugin.install: {done}")
    listed = plugin_ci.first_json(plugin_ci.run(sc + ["exec", "plugin.list"]))
    ids = [p.get("manifest", {}).get("id") for p in listed.get("plugins", [])]
    print("plugin.list:", ids)
    if PLUGIN_ID not in ids:
        fails.append(f"plugin.list: {ids}")
    return sc, os.path.join(plugins, PLUGIN_ID), review["approval"], fails


def result_of(reply):
    return reply.get("result", reply) if isinstance(reply, dict) else reply


def install_and_check(zip_path, design, case_file, solidcraft, scratch):
    work = os.path.join(scratch, "work")
    design = os.path.abspath(design)
    sc, installed, approval, fails = install_zip(zip_path, solidcraft, scratch)
    with open(case_file, encoding="utf-8") as f:
        case = json.load(f)
    want = case["expect"]["reply"]["result"]

    def entry(name, params):
        reply = plugin_ci.first_json(plugin_ci.run(sc + ["exec", "--in", design, "plugin.run", json.dumps(
            {"path": installed, "approval": approval, "entry": name, "params": params})]))
        print(f"{name}:", json.dumps(reply)[:2000])
        return result_of(reply)

    checked = entry("check", case.get("params", {}))
    fails += plugin_ci.contains(checked, want)
    if not os.path.isfile(os.path.join(work, STEP_FILE)):
        fails.append("no STEP file in the approved folder")
    findings = checked.get("findings") if isinstance(checked, dict) else None
    if not findings:
        fails.append("the check gave no finding to click")
        return fails
    row = findings[0].get("row")
    # A call, not a click: this second run opens the design again, under a new id, so its panel has no check
    # and a click there would only say so (CamCraftLabs#1597). The sequences have the clicks.
    shown = entry("show", {"row": row})
    if not isinstance(shown, dict) or not shown.get("selected"):
        fails.append(f"show {row!r} selected nothing: {shown}")
    return fails


def main(argv):
    names = ["--zip", "--design", "--case", "--solidcraft", "--scratch"]
    a = plugin_ci.flags(argv, names)
    fails = install_and_check(a["--zip"], a["--design"], a["--case"], a["--solidcraft"], a["--scratch"])
    for f in fails:
        print("FAIL:", f)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
