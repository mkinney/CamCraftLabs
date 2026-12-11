"""Tests of install_check.py over a stub `solidcraft-cli` (CamCraftLabs#371). Original tests."""

import json
import os
import stat
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import install_check  # noqa: E402

# A stand-in for SolidCraft's command line: answers the calls install_check makes. STUB_* in the
# environment make it go wrong in one way each.
STUB = r'''
import json, os, sys
a = sys.argv[1:]
plugins = a[a.index("--plugins-dir") + 1]
at = next(i for i, x in enumerate(a) if x.startswith("plugin."))
call = a[at]
params = json.loads(a[at + 1]) if at + 1 < len(a) else {}
def out(v):
    print("log line")
    print(json.dumps(v))
if call == "plugin.install" and params.get("dry_run"):
    out({"approval": "a1", "archive": "z1", "name": "Moldability", "version": "0.1.0",
         "permissions": {"files": [{"name": "work-folder-for-step-export", "read": True, "write": True}]},
         "limits": {"memory_mib": 512}, "host_limits": {"memory_mib": 128}})
elif call == "plugin.install":
    work = params["approve"]["folders"][0]["path"]
    with open(os.path.join(plugins, "work"), "w") as f:
        f.write(work)
    out({"installed": True})
elif call == "plugin.list":
    out({"plugins": [{"manifest": {"id": os.environ.get("STUB_ID", "moldability")}}]})
elif call == "plugin.run" and params["entry"] == "check":
    with open(os.path.join(plugins, "work")) as f:
        work = f.read()
    if not os.environ.get("STUB_NO_STEP"):
        open(os.path.join(work, "moldability-plugin.step"), "w").close()
    out({"result": {"finding_count": 3, "rules": {"MOLD-DRAFT": 2, "MOLD-CORNER": 1},
                    "findings": [{"rule_id": "MOLD-DRAFT", "row": "1|0.1,0.2"}]}})
elif call == "plugin.run" and params["entry"] == "show":
    ok = params["params"]["row"] == "1|0.1,0.2" and not os.environ.get("STUB_NO_SELECT")
    out({"result": {"selected": 2 if ok else None}})
else:
    sys.exit(f"unexpected call {call}")
'''


class InstallCheckTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = self.tmp.name
        self.cli = os.path.join(t, "solidcraft-cli")
        with open(self.cli, "w") as f:
            f.write(f"#!{sys.executable}\n{STUB}")
        os.chmod(self.cli, os.stat(self.cli).st_mode | stat.S_IEXEC)
        self.zip = os.path.join(t, "moldability-0.1.0.zip")
        with zipfile.ZipFile(self.zip, "w") as z:
            z.writestr("plugin.json", json.dumps({"runtime": {"limits": {"memory_mib": 512}}}))
        self.design = os.path.join(t, "draft.sc")
        open(self.design, "w").close()
        self.case = os.path.join(t, "case.json")
        with open(self.case, "w") as f:
            json.dump({"entry": "check", "params": {},
                       "expect": {"reply": {"result": {"rules": {"MOLD-DRAFT": 2}}}}}, f)
        self.saved = {k: os.environ.pop(k, None) for k in ("STUB_ID", "STUB_NO_STEP", "STUB_NO_SELECT")}

    def tearDown(self):
        for k, v in self.saved.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v
        self.tmp.cleanup()

    def fails(self):
        scratch = os.path.join(self.tmp.name, "scratch")
        return install_check.install_and_check(self.zip, self.design, self.case, self.cli, scratch)

    def test_an_installed_zip_that_checks_and_selects_passes(self):
        self.assertEqual(self.fails(), [])

    def test_another_plugin_id_fails(self):
        os.environ["STUB_ID"] = "machinability"
        self.assertTrue(any("plugin.list" in f for f in self.fails()))

    def test_no_step_export_fails(self):
        os.environ["STUB_NO_STEP"] = "1"
        self.assertIn("no STEP file in the approved folder", self.fails())

    def test_a_click_that_selects_nothing_fails(self):
        os.environ["STUB_NO_SELECT"] = "1"
        self.assertTrue(any(f.startswith("show '1|0.1,0.2' selected nothing") for f in self.fails()))

    def test_a_reply_unlike_the_case_fails(self):
        with open(self.case, "w") as f:
            json.dump({"entry": "check", "expect": {"reply": {"result": {"rules": {"MOLD-DRAFT": 1}}}}}, f)
        self.assertTrue(any("MOLD-DRAFT" in f for f in self.fails()))


if __name__ == "__main__":
    unittest.main()
