"""Tests of scripts/site/deploy.sh (CamCraftLabs#88): the target and item limits, and no delete.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network. rsync copies between folders of a temporary directory.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import sitelib as sl  # noqa: E402
import versions  # noqa: E402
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
        self.refused("host:/srv/camcraft/labs/nclint-web", "status", str(self.site))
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
        self.assertFalse((labs / "status").exists())
        self.assertEqual((labs / "old-tool" / "keep.txt").read_text(), "keep")
        self.assertEqual((labs / "stale.txt").read_text(), "stale")
        self.assertEqual((status / "index.html").read_text(), "status")
        # the index is its own item: two files, no tool folder, no delete
        r = deploy(str(labs) + "/", "index", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((labs / "index.html").is_file() and (labs / "site.css").is_file())
        self.assertFalse((labs / "status").exists(), "the index item must not copy the whole site")
        self.assertTrue((labs / "nclint-web" / "index.html").is_file())
        self.assertEqual((labs / "stale.txt").read_text(), "stale")
        self.assertEqual((labs / "nclint-web" / "stale.js").read_text(), "stale")
        # a tool target works with the matching item
        r = deploy(str(labs / "status"), "status", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((labs / "status" / "index.html").is_file())

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_assets_go_before_the_pages_that_name_them(self):
        # CamCraftLabs#329: the assets pass copies every file but the pages, the pages pass the rest.
        (self.site / "nclint-web" / "sub").mkdir()
        (self.site / "nclint-web" / "sub" / "a.html").write_text(sl.page("a", "<p>a</p>", "abc1234", depth=2, here="nclint-web"))
        (self.site / "nclint-web" / "app.js").write_text("let a = 1;")
        versions.Versions(self.site).apply()
        labs = self.tmp / "www" / "camcraft" / "labs"
        labs.mkdir(parents=True)
        r = deploy(str(labs), "nclint-web", str(self.site), env={"SITE_DEPLOY_PART": "assets"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual((labs / "nclint-web" / "app.js").read_text(), "let a = 1;")
        self.assertEqual(sorted(p.name for p in (labs / "nclint-web").rglob("*.html")), [])
        r = deploy(str(labs), "index", str(self.site), env={"SITE_DEPLOY_PART": "assets"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(sorted(p.name for p in labs.iterdir()), [".htaccess", "nclint-web", "site.css"])
        # A file that the assets pass did not send is not sent by the pages pass either.
        (self.site / "nclint-web" / "late.txt").write_text("late")
        r = deploy(str(labs), "nclint-web", str(self.site), env={"SITE_DEPLOY_PART": "pages"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(sorted(p.name for p in (labs / "nclint-web").rglob("*.html")), ["a.html", "index.html"])
        self.assertFalse((labs / "nclint-web" / "late.txt").exists(), "the pages pass sends only pages")
        self.assertEqual((labs / "nclint-web" / "index.html").read_text(), (self.site / "nclint-web" / "index.html").read_text())

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_the_redirect_item_replaces_only_the_htaccess(self):
        # CamCraftLabs#338: the labs folder's .htaccess becomes the 301 to labs.craftydevs.org;
        # every other file stays (no delete), and a tool folder target is refused.
        labs = self.tmp / "www" / "camcraft" / "labs"
        (labs / "nclint-web").mkdir(parents=True)
        (labs / "nclint-web" / "index.html").write_text("old")
        (labs / ".htaccess").write_text("cache rules")
        r = deploy(str(labs), "redirect", str(self.tmp / "no-site"))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual((labs / ".htaccess").read_text(), (HERE / "htaccess-redirect").read_text())
        self.assertEqual((labs / "nclint-web" / "index.html").read_text(), "old")
        self.assertEqual(sorted(p.name for p in labs.iterdir()), [".htaccess", "nclint-web"])
        r = deploy(str(labs / "redirect"), "redirect", str(self.site))
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertIn("refused", r.stderr)
        # The way back: "cache-rules" puts the cache rules (the .htaccess that build.sh writes) back.
        r = deploy(str(labs), "cache-rules", str(self.tmp / "no-site"))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual((labs / ".htaccess").read_text(), (HERE / "htaccess").read_text())
        self.assertEqual((labs / "nclint-web" / "index.html").read_text(), "old")
        self.assertEqual(sorted(p.name for p in labs.iterdir()), [".htaccess", "nclint-web"])
        r = deploy(str(labs / "cache-rules"), "cache-rules", str(self.site))
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertIn("refused", r.stderr)

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_dry_run_writes_nothing(self):
        labs = self.tmp / "www" / "camcraft" / "labs"
        labs.mkdir(parents=True)
        r = deploy(str(labs), "index", str(self.site), env={"SITE_DRY_RUN": "1"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(list(labs.iterdir()), [])

    def test_a_site_that_fails_the_check_is_not_copied(self):
        (self.site / "status" / "index.html").write_text(sl.page("status", "<pre>/Users/x/y</pre>", "abc1234"))
        labs = self.tmp / "www" / "camcraft" / "labs"
        labs.mkdir(parents=True)
        r = deploy(str(labs), "status", str(self.site))
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(list(labs.iterdir()), [])


class RrsyncModeTests(unittest.TestCase):
    """deploy.sh --rrsync (CamCraftLabs#89): the key is limited to rrsync, so the remote root is the labs folder.

    A stub `rsync` in front of PATH records its arguments, so no ssh and no network are needed.
    """

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        self.site = self.tmp / "site"
        self.site.mkdir()
        write_site(self.site)
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        self.log = self.tmp / "rsync.log"
        stub = self.bin / "rsync"
        # Each call: its arguments, one a line, then the files of each folder argument ("FILE <path>",
        # the staged copies are gone after the run), then "--END--" (so the order of the calls shows).
        stub.write_text(
            '#!/bin/sh\nprintf "%s\\n" "$@" >> "$RSYNC_LOG"\n'
            'for a in "$@"; do if [ -d "$a" ]; then (cd "$a" && find . -type f | sort | sed "s/^/FILE /") >> "$RSYNC_LOG"; fi; done\n'
            'echo --END-- >> "$RSYNC_LOG"\n'
        )
        stub.chmod(0o755)
        self.env = {"PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}", "RSYNC_LOG": str(self.log)}

    def run_deploy(self, *args, env=None):
        self.log.unlink(missing_ok=True)
        return deploy("--rrsync", *args, env={**self.env, **(env or {})})

    def calls_of_rsync(self):
        calls = self.log.read_text().split("--END--\n")[:-1]
        return [[a for a in c.split("\n")[:-1] if not a.startswith("FILE ")] for c in calls]

    def files_of_rsync(self):
        """For each call, the files that its folder arguments held."""
        calls = self.log.read_text().split("--END--\n")[:-1]
        return [sorted(a[len("FILE ./"):] for a in c.split("\n") if a.startswith("FILE ")) for c in calls]

    def args_of_rsync(self):
        """The arguments of the last rsync call."""
        return self.calls_of_rsync()[-1]

    def refused(self, *args):
        self.log.unlink(missing_ok=True)
        r = self.run_deploy(*args)
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertIn("refused", r.stderr)
        self.assertFalse(self.log.exists(), "rsync must not run")

    def test_index_goes_to_the_remote_root(self):
        # CamCraftLabs#329: the style sheet and the cache rules first, then the page.
        r = self.run_deploy("deploy@host:", "index", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        first, last = self.calls_of_rsync()
        for got in (first, last):
            self.assertEqual(got[0], "-t")
            self.assertEqual(got[-1], "deploy@host:./")
        self.assertEqual(first[-3:-1], [str(self.site / "site.css"), str(self.site / ".htaccess")])
        self.assertEqual(last[-2], str(self.site / "index.html"))

    def test_tool_goes_to_its_relative_folder(self):
        r = self.run_deploy("deploy@host:", "nclint-web", str(self.site))
        self.assertEqual(r.returncode, 0, r.stderr)
        for got in self.calls_of_rsync():
            self.assertEqual(got[0], "-rt")
            self.assertEqual(got[-1], "deploy@host:nclint-web/")
        built = sorted(p.relative_to(self.site / "nclint-web").as_posix() for p in (self.site / "nclint-web").rglob("*") if p.is_file())
        self.assertEqual(sorted(sum(self.files_of_rsync(), [])), built, "the two passes send every file once")

    def test_the_parts_go_alone_and_the_assets_first(self):
        # CamCraftLabs#329: "assets" sends a copy of the folder without pages; "pages" a copy with
        # only the pages, so no asset goes up in the same pass as the pages that name it.
        (self.site / "nclint-web" / "sub").mkdir(exist_ok=True)
        (self.site / "nclint-web" / "sub" / "x.wasm").write_bytes(b"\0asm")
        r = self.run_deploy("h:", "nclint-web", str(self.site), env={"SITE_DEPLOY_PART": "assets"})
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertEqual(only[-1], "h:nclint-web/")
        self.assertNotEqual(only[-2], f"{self.site / 'nclint-web'}/", "the assets come from a copy")
        (files,) = self.files_of_rsync()
        self.assertIn("sub/x.wasm", files)
        self.assertFalse([f for f in files if f.endswith(".html")], files)
        r = self.run_deploy("h:", "nclint-web", str(self.site), env={"SITE_DEPLOY_PART": "pages"})
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertEqual(only[-1], "h:nclint-web/")
        self.assertNotEqual(only[-2], f"{self.site / 'nclint-web'}/", "the pages come from a copy")
        (files,) = self.files_of_rsync()
        self.assertIn("index.html", files)
        self.assertEqual([f for f in files if not f.endswith(".html")], [], "the pages pass sends only pages")
        r = self.run_deploy("h:", "index", str(self.site), env={"SITE_DEPLOY_PART": "pages"})
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertEqual(only[-2:], [str(self.site / "index.html"), "h:./"])
        r = self.run_deploy("h:", "index", str(self.site), env={"SITE_DEPLOY_PART": "assets"})
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertNotIn(str(self.site / "index.html"), only)

    def test_a_bad_part_is_refused(self):
        for part in ("both", "html", "", "assets "):
            with self.subTest(part=part):
                self.log.unlink(missing_ok=True)
                r = deploy("--rrsync", "h:", "index", str(self.site), env={**self.env, "SITE_DEPLOY_PART": part or "x"})
                self.assertEqual(r.returncode, 2, r.stderr)
                self.assertIn("refused", r.stderr)
                self.assertFalse(self.log.exists())

    def test_an_unversioned_link_is_not_deployed(self):
        # CamCraftLabs#329: a page that names style.css without its hash would keep the old file.
        page = self.site / "status" / "index.html"
        page.write_text(re.sub(r"\?v=[0-9a-f]+", "", page.read_text()))
        r = self.run_deploy("h:", "status", str(self.site))
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("no version", r.stderr)
        self.assertFalse(self.log.exists())

    def test_the_index_needs_its_cache_rules(self):
        (self.site / ".htaccess").unlink()
        r = self.run_deploy("h:", "index", str(self.site))
        self.assertEqual(r.returncode, 2)
        self.assertIn(".htaccess", r.stderr)
        self.assertFalse(self.log.exists())

    def test_the_redirect_item_sends_only_the_redirect_htaccess(self):
        # CamCraftLabs#338: no built site is needed; one file, to the labs folder (the remote root).
        r = self.run_deploy("deploy@host:", "redirect", str(self.tmp / "no-site"))
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertEqual(only[0], "-t")
        self.assertEqual(only[-1], "deploy@host:./")
        self.assertEqual(Path(only[-2]).name, ".htaccess")
        self.assertNotEqual(only[-2], str(self.site / ".htaccess"), "not the cache rules of the site")
        self.assertEqual(only[:2], ["-t", "--"], only)
        self.assertEqual(len(only), 4, only)

    def test_the_cache_rules_item_sends_only_the_cache_rules(self):
        # CamCraftLabs#338, the way back from "redirect": scripts/site/htaccess as the labs folder's
        # .htaccess, one file, no built site needed.
        self.stage_copy = self.tmp / "sent"
        stub = self.bin / "rsync"
        stub.write_text(stub.read_text().replace('echo --END--', f'cp "$3" "{self.stage_copy}"; echo --END--'))
        r = self.run_deploy("deploy@host:", "cache-rules", str(self.tmp / "no-site"))
        self.assertEqual(r.returncode, 0, r.stderr)
        (only,) = self.calls_of_rsync()
        self.assertEqual(only[:2], ["-t", "--"], only)
        self.assertEqual(len(only), 4, only)
        self.assertEqual(Path(only[2]).name, ".htaccess")
        self.assertEqual(only[-1], "deploy@host:./")
        self.assertEqual(self.stage_copy.read_text(), (HERE / "htaccess").read_text())

    def test_alias_and_environment_target(self):
        r = self.run_deploy("-", "status", str(self.site), env={"SITE_DEPLOY_TARGET": "labs-alias:"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.args_of_rsync()[-1], "labs-alias:status/")

    def test_dry_run_passes_the_flag_and_no_delete_is_passed(self):
        self.run_deploy("h:", "index", str(self.site), env={"SITE_DRY_RUN": "1"})
        got = self.args_of_rsync()
        self.assertIn("--dry-run", got)
        self.assertFalse([a for a in got if a.startswith("--del") or a == "--remove-source-files"])

    def test_targets_with_a_path_are_refused(self):
        for target in (
            "host:/srv/www/camcraft/labs",  # a path: the key fixes the folder
            "host:/",
            "host:/camcraft/labs",
            "host:.",
            "host:./",
            "host:..",
            "host:../status",
            "host:nclint-web",
            "host:relative/path",
            "host",  # no colon: a local folder
            "/srv/camcraft/labs",
            "host:host:",
            "a@b@host:",
            "@host:",
            "user@:",
            ":",
            "",
            "-e:",
            "--rsh=x:",
            "host :",
            "ho$st:",
            "ho;st:",
            "[::1]:",
        ):
            with self.subTest(target=target):
                self.refused(target, "index", str(self.site))

    def test_items_other_than_index_or_a_tool_name_are_refused(self):
        for item in ("..", "../status", "/abs", "a/b", ".", "./", "NCLINT", "-r", "--delete", "a b", "a..b", ""):
            with self.subTest(item=item):
                self.refused("host:", item, str(self.site))

    def test_a_site_that_fails_the_check_is_not_copied(self):
        (self.site / "status" / "index.html").write_text(sl.page("status", "<pre>/Users/x/y</pre>", "abc1234"))
        r = self.run_deploy("host:", "status", str(self.site))
        self.assertNotEqual(r.returncode, 0)
        self.assertFalse(self.log.exists())

    def test_the_path_mode_still_refuses_what_it_refused_and_takes_its_targets(self):
        r = deploy("host:/srv/www/camcraft/status", "index", str(self.site), env=self.env)
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertFalse(self.log.exists())
        r = deploy("alias:/srv/www/camcraft/labs", "nclint-web", str(self.site), env=self.env)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.args_of_rsync()[-1], "alias:/srv/www/camcraft/labs/nclint-web/")
        # the bare "host:" target is only for --rrsync
        r = deploy("host:", "index", str(self.site), env=self.env)
        self.assertEqual(r.returncode, 2, r.stderr)


if __name__ == "__main__":
    unittest.main()
