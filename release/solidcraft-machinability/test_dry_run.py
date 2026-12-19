"""Tests of dry_run.py over a stub solidcraft-cli (CamCraftLabs#222).

The stub answers plugin.install (review and install) and plugin.list as the
SolidCraft docs describe them, keeping its state in the scratch plugins folder.
The real dry run needs the published releases. Original tests.
"""

import contextlib
import io
import json
import os
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dry_run  # noqa: E402

STUB = r'''
import json, os, sys
args = sys.argv[1:]
plugins = args[args.index("--plugins-dir") + 1]
cmd, params = args[args.index("exec") + 1], json.loads(args[args.index("exec") + 2])
assert os.environ.get("SOLIDCRAFT_SETTINGS_DIR"), "no scratch settings folder"
os.makedirs(plugins, exist_ok=True)
state_path = os.path.join(plugins, "state.json")
state = json.load(open(state_path)) if os.path.exists(state_path) else {}
latest = os.environ.get("STUB_LATEST", "1.0.1")
plugin_id = os.environ.get("STUB_ID", "machinability")
def version_of(url):
    if "/releases/tag/" not in url:
        return latest
    tag = url.rsplit("/releases/tag/", 1)[1]
    return tag[1:] if tag.startswith("v") else tag
if cmd == "plugin.install":
    v = version_of(params["url"])
    if params.get("dry_run"):
        print(json.dumps({"result": {"id": plugin_id, "version": v, "approval": "a" + v, "archive": "z" + v, "installed": False}}))
        sys.exit(0)
    if params.get("approval") != "a" + v or params.get("archive") != "z" + v:
        sys.exit("hash changed")
    if "version" in state and not params.get("replace"):
        sys.exit("already installed; replace needed")
    if not (os.environ.get("STUB_BROKEN_UPDATE") and "version" in state):
        state["version"] = v
    json.dump(state, open(state_path, "w"))
    print(json.dumps({"result": {"installed": True}}))
elif cmd == "plugin.list":
    plugins_list = [{"manifest": {"id": plugin_id, "version": state["version"]}}] if "version" in state else []
    print(json.dumps({"plugins": plugins_list}))
else:
    sys.exit("unknown command " + cmd)
'''

STUB_KEYS = ("STUB_LATEST", "STUB_BROKEN_UPDATE", "STUB_ID")


class DryRunTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        stub = os.path.join(self.tmp.name, "stub.py")
        with open(stub, "w") as f:
            f.write(STUB)
        self.cli = os.path.join(self.tmp.name, "solidcraft-cli")
        with open(self.cli, "w") as f:
            f.write(f'#!/bin/sh\nexec "{sys.executable}" -I "{stub}" "$@"\n')
        os.chmod(self.cli, os.stat(self.cli).st_mode | stat.S_IEXEC)
        self.work = os.path.join(self.tmp.name, "work")
        os.makedirs(self.work)
        for key in STUB_KEYS:
            os.environ.pop(key, None)

    def tearDown(self):
        self.tmp.cleanup()
        for key in STUB_KEYS:
            os.environ.pop(key, None)
        dry_run.PLUGIN_ID = "machinability"

    def run_it(self, old="v1.0.0", new="v1.0.1"):
        return dry_run.dry_run(self.cli, "owner/solidcraft-machinability", old, new, self.work)

    def test_install_then_update(self):
        steps = self.run_it()
        self.assertEqual(len(steps), 3)
        self.assertIn("1.0.1", steps[0])
        self.assertIn("installed v1.0.0", steps[1])
        self.assertIn("updated v1.0.0 -> v1.0.1", steps[2])

    def test_tags_without_v(self):
        steps = self.run_it(old="1.0.0", new="1.0.1")
        self.assertIn("updated 1.0.0 -> 1.0.1 from its URL: 1.0.1", steps[2])

    def test_latest_must_be_the_new_release(self):
        os.environ["STUB_LATEST"] = "1.0.0"
        with self.assertRaisesRegex(SystemExit, "latest release"):
            self.run_it()

    def test_an_update_that_keeps_the_old_version_fails(self):
        os.environ["STUB_BROKEN_UPDATE"] = "1"
        with self.assertRaisesRegex(SystemExit, "after updating"):
            self.run_it()

    def test_bad_arguments_are_refused(self):
        with self.assertRaisesRegex(SystemExit, "release tag"):
            self.run_it(old="v1.0")
        with self.assertRaisesRegex(SystemExit, "repository"):
            dry_run.dry_run(self.cli, "not a repo", "v1.0.0", "v1.0.1", self.work)

    def test_the_command_line_checks_the_moldability_plugin_with_its_option(self):
        # CamCraftLabs#371: the update check of the moldability release runs on its own.
        os.environ["STUB_ID"], os.environ["STUB_LATEST"] = "moldability", "0.1.1"
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            dry_run.main(["owner/solidcraft-moldability", "v0.1.0", "v0.1.1", "--plugin", "moldability",
                          "--cli", self.cli])
        self.assertIn("updated v0.1.0 -> v0.1.1 from its URL: 0.1.1", out.getvalue())
        self.assertIn("dry run passed", out.getvalue())

    def test_without_the_option_the_moldability_plugin_is_not_found(self):
        os.environ["STUB_ID"], os.environ["STUB_LATEST"] = "moldability", "0.1.1"
        with contextlib.redirect_stdout(io.StringIO()), self.assertRaisesRegex(SystemExit, "installed version is None"):
            dry_run.main(["owner/solidcraft-moldability", "v0.1.0", "v0.1.1", "--cli", self.cli])

    def test_an_unknown_plugin_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "must be one of machinability, make-parametric, moldability"):
            dry_run.use("mold-maker")
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            dry_run.main(["owner/x", "v0.1.0", "v0.1.1", "--plugin", "mold-maker", "--cli", self.cli])

    def test_the_reviewed_version_is_the_top_level_one(self):
        # SolidCraft docs/plugins.md, Installing: the reply holds the version
        # beside "replacement information", which can name another version.
        nested = {"result": {"replacement": {"version": "1.0.0"}, "version": "1.0.1"}}
        self.assertEqual(dry_run.reviewed_version(nested), "1.0.1")
        replaced_first = {"replacement": {"version": "1.0.0"}, "version": "1.0.1"}
        self.assertEqual(dry_run.reviewed_version(replaced_first), "1.0.1")
        for bad in ({"result": {"replacement": {"version": "1.0.0"}}}, {}, [], {"result": {"version": 1}}):
            with self.assertRaisesRegex(SystemExit, "top-level version"):
                dry_run.reviewed_version(bad)

    def test_find_searches_nested_replies(self):
        self.assertEqual(dry_run.find({"a": [{"b": {"approval": "x"}}]}, "approval"), "x")
        self.assertIsNone(dry_run.find({"a": 1}, "approval"))
        self.assertIs(dry_run.find({"r": {"installed": False}}, "installed"), False)


if __name__ == "__main__":
    unittest.main()
