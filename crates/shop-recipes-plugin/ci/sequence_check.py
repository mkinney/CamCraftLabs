"""Click-through sequences of the Shop Recipes SolidCraft plugin (CamCraftLabs#1297).

    python3 -I sequence_check.py --package DIR --sequences DIR --solidcraft PROGRAM --scratch DIR

Zips the package folder (plugin.json, the component and the icon, without tests/), installs the zip
the way Install does with a folder approved for the pages, and runs each sequence: entries and
plain commands one after the other on one open design. The script, run and check steps are the
machinability plugin's (its ci/plugin_sequences.py). A sequence's "page" is what the page that it
leaves in the folder must have: {"name": file, "in_order": [texts]}.
Commands run as argument lists, never through a shell. Original code.
"""
import concurrent.futures
import json
import os
import shutil
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402

PLUGIN_ID = "shop-recipes"
WORKERS = 3


def make_zip(package, out_dir):
    """The package's files in a zip, as a release has them."""
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, f"{PLUGIN_ID}.zip")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name in ("plugin.json", f"{PLUGIN_ID}.wasm", f"icons/{PLUGIN_ID}.svg"):
            z.write(os.path.join(package, name), name)
    return path


def install(zip_path, solidcraft, scratch, pages):
    """Installs the zip into `scratch` with the folder `pages` approved. Returns the command
    prefix, the installed folder, the approval and the problems."""
    plugins = os.path.join(scratch, "plugins")
    os.makedirs(plugins, exist_ok=True)
    os.makedirs(pages, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review = plugin_ci.first_json(plugin_ci.run(
        sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})]))
    fields = plugin_ci.dialog_fields(review)
    fails = []
    # What the user is asked to approve is one folder to write to, and nothing else.
    if fields["command_groups"] or len(fields["folders"]) != 1 or "(write)" not in fields["folders"][0]:
        fails.append(f"install asks for {fields['command_groups']} and {fields['folders']}")
    approve = {"command_groups": [], "folders": plugin_ci.approve_folders(review, pages)}
    done = plugin_ci.first_json(plugin_ci.run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": review["approval"], "archive": review["archive"],
         "approve": approve})]))
    if done.get("installed") is not True:
        fails.append(f"plugin.install: {done}")
    return sc, os.path.join(plugins, PLUGIN_ID), review["approval"], fails


def page_faults(want, pages):
    """What is wrong with the page that a sequence leaves."""
    path = os.path.join(pages, want["name"])
    if not os.path.isfile(path):
        return [f"no page {want['name']}"]
    with open(path, encoding="utf-8") as f:
        text = f.read()
    at, fails = 0, []
    for words in want["in_order"]:
        found = text.find(words, at)
        if found < 0:
            fails.append(f"the page has no {words!r} after character {at}")
        else:
            at = found
    # The page must work with no network: links are for the reader, nothing is loaded.
    fails += [f"the page has {x!r}" for x in ("<script", "src=", "@import", "url(") if x in text]
    return fails


def one(name, args, scratch, zip_path):
    """One sequence with an installation and a folder of its own."""
    own = os.path.join(scratch, name[:-5])
    # What an earlier run left there would be refused as "already installed".
    shutil.rmtree(own, ignore_errors=True)
    pages = os.path.join(own, "pages")
    with open(os.path.join(args["--sequences"], name), encoding="utf-8") as f:
        seq = json.load(f)
    sc, installed, approval, fails = install(zip_path, args["--solidcraft"], own, pages)
    if not fails:
        designs = os.path.join(args["--package"], "tests")
        fails = plugin_sequences.sequence(seq, sc, installed, approval, designs, own)
    if not fails and "page" in seq:
        fails = page_faults(seq["page"], pages)
    return seq.get("description", ""), fails


def main(argv):
    args = plugin_ci.flags(argv[1:], ["--package", "--sequences", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(args["--scratch"])
    zip_path = make_zip(args["--package"], os.path.join(scratch, "dist"))
    names = sorted(x for x in os.listdir(args["--sequences"]) if x.endswith(".json"))
    failed = not names
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        jobs = [(n, pool.submit(one, n, args, scratch, zip_path)) for n in names]
        for name, job in jobs:
            about, fails = job.result()
            print(f"{'FAIL' if fails else 'ok  '} {name}: {about}")
            for e in fails:
                print(f"     {str(e)[:1500]}")
            failed = failed or bool(fails)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
