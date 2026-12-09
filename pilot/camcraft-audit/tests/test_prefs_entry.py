"""The prefs-entry helper's unit tests: the entry it prints has the fields of
the guide's example, the binary's real SHA-256 in the form CamCraft's
`prefs_mcp.rs` accepts (64 lower-case hex digits), absolute paths, and an id
CamCraft's `check_server_id` accepts; `--check` finds a stale hash."""

import hashlib
import io
import json
import os
import re
import stat
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import prefs_entry  # noqa: E402  (the helper's own directory)
from test_guide_entry import GUIDE, section  # noqa: E402  (the guide's example)


def run(argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = prefs_entry.main(argv)
    return code, out.getvalue(), err.getvalue()


class PrefsEntryTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.audit = os.path.join(self.dir, "camcraft-audit")
        with open(self.audit, "wb") as fh:
            fh.write(b"not a real binary, only bytes to hash\n")
        os.chmod(self.audit, os.stat(self.audit).st_mode | stat.S_IXUSR)
        self.root = os.path.join(self.dir, "projects")
        os.mkdir(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def test_entry_has_the_guides_fields_and_the_real_hash(self):
        code, out, _ = run(["--audit", self.audit, "--root", self.root])
        self.assertEqual(code, 0)
        got = json.loads(out)
        with open(GUIDE, encoding="utf-8") as fh:
            add = section(fh.read(), "## Add it to CamCraft")
        example = json.loads(re.findall(r"```json\n(.*?)```", add, re.S)[0])
        self.assertEqual(set(got), set(example))
        with open(self.audit, "rb") as fh:
            self.assertEqual(got["trustedHash"], hashlib.sha256(fh.read()).hexdigest())
        self.assertRegex(got["trustedHash"], r"\A[0-9a-f]{64}\Z")
        self.assertTrue(os.path.isabs(got["command"]))
        self.assertEqual(got["args"], ["mcp", "--root", os.path.abspath(self.root)])
        self.assertIs(got["enabled"], True)
        self.assertEqual(got["id"], "audit")

    def test_relative_inputs_become_absolute(self):
        cwd = os.getcwd()
        os.chdir(self.dir)
        try:
            got = prefs_entry.entry("camcraft-audit", "projects")
        finally:
            os.chdir(cwd)
        self.assertEqual(os.path.realpath(got["command"]), os.path.realpath(self.audit))
        self.assertTrue(os.path.isabs(got["args"][2]))

    def test_refusals(self):
        missing = os.path.join(self.dir, "nope")
        plain = os.path.join(self.dir, "plain")
        with open(plain, "w", encoding="utf-8") as fh:
            fh.write("x")
        os.chmod(plain, stat.S_IRUSR | stat.S_IWUSR)
        cases = [
            (missing, self.root, "audit", "no camcraft-audit binary"),
            (plain, self.root, "audit", "not executable"),
            (self.audit, missing, "audit", "no projects directory"),
            (self.audit, os.sep, "audit", "filesystem root"),
            (self.audit, self.root, "a__b", "server id"),
            (self.audit, self.root, "1audit", "server id"),
            (self.audit, self.root, "a" * 33, "server id"),
        ]
        for audit, root, server_id, why in cases:
            with self.subTest(why=why, server_id=server_id):
                code, out, err = run(["--audit", audit, "--root", root, "--id", server_id])
                self.assertEqual(code, 2)
                self.assertEqual(out, "")
                self.assertIn(why, err)

    def test_refuses_the_home_folder_and_a_symlink_to_it(self):
        home = os.path.realpath(os.path.join(self.dir, "home"))
        os.mkdir(home)
        link = os.path.join(self.dir, "link-to-home")
        os.symlink(home, link)
        old = os.environ.get("HOME")
        os.environ["HOME"] = home
        try:
            for root in (home, link):
                with self.subTest(root=root):
                    code, out, err = run(["--audit", self.audit, "--root", root])
                    self.assertEqual(code, 2)
                    self.assertEqual(out, "")
                    self.assertIn("home folder", err)
        finally:
            if old is None:
                del os.environ["HOME"]
            else:
                os.environ["HOME"] = old

    def test_ids_camcraft_accepts(self):
        for server_id in ("audit", "cam-audit-2", "a" * 32):
            with self.subTest(server_id=server_id):
                self.assertEqual(
                    prefs_entry.entry(self.audit, self.root, server_id)["id"], server_id)

    def write_prefs(self, servers):
        path = os.path.join(self.dir, "prefs.json")
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"externalMcpServers": servers}, fh)
        return path

    def test_check_passes_on_a_matching_entry(self):
        want = prefs_entry.entry(self.audit, self.root)
        prefs = self.write_prefs([{**want, "allowCloudData": False}])
        code, out, _ = run(["--audit", self.audit, "--root", self.root, "--check", prefs])
        self.assertEqual(code, 0)
        self.assertIn("matches", out)

    def test_check_finds_a_rebuild(self):
        prefs = self.write_prefs([prefs_entry.entry(self.audit, self.root)])
        with open(self.audit, "ab") as fh:
            fh.write(b"rebuilt\n")
        code, out, _ = run(["--audit", self.audit, "--root", self.root, "--check", prefs])
        self.assertEqual(code, 1)
        self.assertIn("trustedHash differs", out)

    def test_check_finds_a_missing_or_doubled_entry(self):
        want = prefs_entry.entry(self.audit, self.root)
        self.assertEqual(prefs_entry.check(self.write_prefs([]), want),
                         ["no entry with id 'audit'"])
        self.assertEqual(prefs_entry.check(self.write_prefs([want, want]), want),
                         ["2 entries with id 'audit'"])
        off = {**want, "enabled": False}
        self.assertEqual(len(prefs_entry.check(self.write_prefs([off]), want)), 1)

    def test_check_reports_a_broken_prefs_file(self):
        path = os.path.join(self.dir, "prefs.json")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("{not json")
        code, _, err = run(["--audit", self.audit, "--root", self.root, "--check", path])
        self.assertEqual(code, 2)
        self.assertIn("prefs.json", err)


if __name__ == "__main__":
    unittest.main()
