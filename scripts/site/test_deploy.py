"""Tests of scripts/site/deploy.sh (CamCraftLabs#88): the target and item limits, and no delete.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network. rsync copies between folders of a temporary directory.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import sitelib as sl  # noqa: E402
from test_site import write_site  # noqa: E402

DEPLOY = HERE / "deploy.sh"


def deploy(*args, env=None):
    return subprocess.run(
        ["sh", str(DEPLOY), *args], capture_output=True, text=True, env={**os.environ, **(env or {})}
    )


class DeployTests(unittest.TestCase):
    """deploy.sh: the target and item are checked before anything is read or written."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        self.site = self.tmp / "site"
        self.site.mkdir()
        write_site(self.site)

    def refused(self, *args, env=None):
        r = deploy(*args, env=env)
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertIn("refused", r.stderr)

    def test_targets_outside_camcraft_labs_are_refused(self):
        for target in (
            "host:/srv/www/camcraft",
            "host:/srv/www",
            "host:/srv/www/camcraft/status",
            "host:/srv/www/camcraft/labs/a/b",
            "host:/srv/www/camcraft/labs/../status",
            "host:/srv/www/camcraft/labs/../../",
            "host:/srv/x/../camcraft/labs",  # '..' before a good suffix
            "host:/srv/x/../camcraft/labs/nclint-web",
            "host:/srv/www/camcraft/labs ",
            "host:/srv/www/notcamcraft/labs",
            "host:camcraft/labs",
            "--rsh=x/camcraft/labs",  # would read as an rsync option
            "-e/camcraft/labs",
            "/camcraft/labs/BAD",
            "",
        ):
            with self.subTest(target=target):
                self.refused(target, "index", str(self.site))

    def test_missing_or_bad_item_is_refused(self):
        self.refused("host:/srv/camcraft/labs")
        self.refused("host:/srv/camcraft/labs", "../x", str(self.site))
        self.refused("host:/srv/camcraft/labs", "a/b", str(self.site))
        self.refused("host:/srv/camcraft/labs", "Nclint", str(self.site))
        self.refused("host:/srv/camcraft/labs", "NCLINT", str(self.site))
        self.refused("host:/srv/camcraft/labs", "-r", str(self.site))

    def test_names_are_case_exact_in_a_utf8_locale(self):
        # With a bracket range and en_US.UTF-8, some shells let a-z match upper case letters.
        env = {"LC_ALL": "en_US.UTF-8", "LANG": "en_US.UTF-8"}
        self.refused("host:/srv/camcraft/labs", "Nclint", str(self.site), env=env)
        self.refused("host:/srv/camcraft/labs", "NCLINT", str(self.site), env=env)
        self.refused("host:/srv/camcraft/labs/Nclint", "Nclint", str(self.site), env=env)

    def test_tool_target_needs_the_same_item(self):
        self.refused("host:/srv/camcraft/labs/nclint-web", "r1", str(self.site))
        self.refused("host:/srv/camcraft/labs/index", "index", str(self.site))

    def test_script_never_deletes(self):
        text = DEPLOY.read_text(encoding="utf-8")
        # --del and --delete-* are rsync delete options; so are --remove-source-files and -R ones
        for word in ("--del", "--remove", "--prune", "--force", "--exclude"):
            self.assertNotIn(word, text)

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_copies_one_folder_and_leaves_everything_else(self):
        labs = self.tmp / "www" / "camcraft" / "labs"
        (labs / "old-tool").mkdir(parents=True)
        (labs / "old-tool" / "keep.txt").write_text("keep")
        (labs / "stale.txt").write_text("stale")
        (labs / "nclint-web").mkdir()
        (labs / "nclint-web" / "stale.js").write_text("stale")  # inside the copied folder: must stay
        status = self.tmp / "www" / "camcraft" / "status"
        status.mkdir()
        (status / "index.html").write_text("status")
        r = deploy(str(labs), "nclint-web", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((labs / "nclint-web" / "index.html").is_file())
        self.assertEqual((labs / "nclint-web" / "stale.js").read_text(), "stale")
        self.assertFalse((labs / "index.html").exists(), "one item at a time: no index yet")
        self.assertFalse((labs / "r1").exists())
        self.assertEqual((labs / "old-tool" / "keep.txt").read_text(), "keep")
        self.assertEqual((labs / "stale.txt").read_text(), "stale")
        self.assertEqual((status / "index.html").read_text(), "status")
        # the index is its own item: two files, no tool folder, no delete
        r = deploy(str(labs) + "/", "index", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((labs / "index.html").is_file() and (labs / "site.css").is_file())
        self.assertFalse((labs / "r1").exists(), "the index item must not copy the whole site")
        self.assertTrue((labs / "nclint-web" / "index.html").is_file())
        self.assertEqual((labs / "stale.txt").read_text(), "stale")
        self.assertEqual((labs / "nclint-web" / "stale.js").read_text(), "stale")
        # a tool target works with the matching item
        r = deploy(str(labs / "r1"), "r1", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((labs / "r1" / "index.html").is_file())

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_dry_run_writes_nothing(self):
        labs = self.tmp / "www" / "camcraft" / "labs"
        labs.mkdir(parents=True)
        r = deploy(str(labs), "index", str(self.site), env={"SITE_DRY_RUN": "1"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(list(labs.iterdir()), [])

    def test_a_site_that_fails_the_check_is_not_copied(self):
        (self.site / "r1" / "index.html").write_text(sl.page("r1", "<pre>/Users/x/y</pre>", "abc1234"))
        labs = self.tmp / "www" / "camcraft" / "labs"
        labs.mkdir(parents=True)
        r = deploy(str(labs), "r1", str(self.site))
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(list(labs.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
