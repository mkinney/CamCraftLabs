"""CamCraftLabs#98 item 2, the day it happens: the first report of any post that cuts LABS-TP1.

Every number here is made up and stays in a temporary folder: no row of these tests is evidence, and
none is written to data/support. They show that an accepted report leaves data that every rule
passes, so the row pull request is green and the page shows the second post.

Provenance: our own tests of support/status_row.py and the intake. Standard library only.

    python3 -I -m unittest discover -s support
"""

import contextlib
import io
import subprocess
import sys
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import intake
import intake_pr
import report_row
import status_row
import statuslib as st
import supportlib as sl
from formlib import IntakeError
from test_intake import body
from test_intake_pr import FakeGh, RepoCase, git

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
HASH = {p["name"]: p["sha256"] for p in POSTS}
CHECKS = sl.load_checks(DATA / "software-checks.toml")
STATUS_TEXT = (DATA / "status.toml").read_text(encoding="utf-8")
CUTTABLE = [p["name"] for p in tomllib.loads(
    (ROOT / "support" / "testpart" / "reference" / "manifest.toml").read_text(encoding="utf-8"))["post"]
    if p["status"] == "posted"]
DAY = "2031-02-03"


def report(post, **kw):
    """A form body for `post` from a machine that is not on the list (some posts have no machine file)."""
    v = {"Post": post, "Machine vendor": st.OTHER, "Machine model": st.OTHER,
         "Vendor and model not on the lists": "Acme Rehearsal 1", "Machine type": "mill (VMC)",
         "Capabilities": "- [x] 3-axis", "Control": post, "Tier": "Gold", "Evidence": "measured-part",
         "Post file hash (SHA-256)": HASH[post]}
    return body(**{**v, **kw})


def problems(support_text, status_text):
    """Every rule of the rows and the status, as build_page.py runs them."""
    rows = tomllib.loads(support_text)["report"]
    status = tomllib.loads(status_text)
    _t, caps = st.load_capabilities(DATA / "capabilities.toml")
    _m, machines = st.load_machines(DATA / "machines.toml")
    found = sl.check_rows(rows, POSTS) + st.check_status(
        status["status"], status["ask"], POSTS, machines, rows, CHECKS, caps, st.load_materials(DATA / "materials.toml"))
    return [str(p) for p in found]


class FirstReportOfAPost(unittest.TestCase):
    def test_a_report_of_every_post_that_cuts_the_test_part_passes_every_rule(self):
        self.assertGreater(len(CUTTABLE), 1)
        for post in CUTTABLE:
            with self.subTest(post=post):
                new, _c, row, _n = intake.accept(report(post), 999999, False, DATA / "support.toml", DATA)
                status = intake.status_text(new, post, DATA, DAY) or STATUS_TEXT
                self.assertEqual([], problems(new, status))
                rows = tomllib.loads(new)["report"]
                page = build_page.build(rows, POSTS, CHECKS, COMMIT)
                self.assertIn(post, build_page.shown_above_pending(page))
                self.assertEqual([], sl.posts_above_pending_without_a_report(rows))
                self.assertEqual(HASH[post], row["post_hash"])

    def test_without_the_status_row_the_rules_refuse_the_report(self):
        # What every first report met before CamCraftLabs#98: the row alone is not enough.
        post = self.pending_post()
        new, *_ = intake.accept(report(post), 999999, False, DATA / "support.toml", DATA)
        self.assertTrue(any("stage-mismatch" in p for p in problems(new, STATUS_TEXT)))

    @staticmethod
    def pending_post():
        """A post that cuts the part and has no report yet, whatever rows merge later."""
        done = sl.posts_above_pending(sl.load_rows(DATA / "support.toml"))
        return next(p for p in CUTTABLE if p not in done)


class StatusRow(unittest.TestCase):
    TEXT = ('# a comment\nschema = 1\n\n[[status]]\npost = "A"\nstage = "post exists"\n'
            f'missing = ["{st.M_NO_REPORT}", "a person wrote this"]\nopen_issues = []\n'
            'last_update = "2026-12-06"\nrelease = "r1"\n\n'
            f'[[status]]\npost = "B"\nstage = "post exists"\nmissing = ["{st.M_NO_REPORT}"]\nopen_issues = []\n'
            'last_update = "2026-12-06"\nrelease = "r1"\n\n[[ask]]\nid = "a"\npost = "A"\n')

    def rows(self, post="A", **kw):
        return [{"post": post, "tier": "Silver", "evidence": "measured-part", **kw}]

    def test_only_the_stage_the_item_and_the_date_of_that_post_change(self):
        new = status_row.refresh(self.TEXT, "A", self.rows(), {}, DAY)
        want = (self.TEXT.replace('stage = "post exists"', 'stage = "measured part"', 1)
                .replace(f'["{st.M_NO_REPORT}", "a person wrote this"]', '["a person wrote this"]')
                .replace("2026-12-06", DAY, 1))
        self.assertEqual(want, new)

    def test_the_last_block_of_the_file_is_edited_too(self):
        text = self.TEXT.split("\n[[ask]]")[0]
        new = status_row.refresh(text, "B", self.rows("B", evidence="air-cut"), {}, DAY)
        self.assertEqual(["post exists", "air cut"], [s["stage"] for s in tomllib.loads(new)["status"]])

    def test_a_second_report_that_moves_nothing_writes_nothing(self):
        new = status_row.refresh(self.TEXT, "A", self.rows(), {}, DAY)
        self.assertIsNone(status_row.refresh(new, "A", self.rows() * 2, {}, "2032-01-01"))

    def test_an_older_post_row_moves_nothing(self):
        self.assertIsNone(status_row.refresh(self.TEXT, "A", self.rows(older_post=True), {}, DAY))

    def test_a_post_with_no_row_or_two_rows_is_refused(self):
        twice = self.TEXT.replace('post = "B"', 'post = "A"')
        for text, post in ((self.TEXT, "C"), (twice, "A")):
            with self.assertRaises(IntakeError):
                status_row.refresh(text, post, self.rows(post), {}, DAY)

    def test_a_row_that_is_not_one_line_for_each_key_is_refused(self):
        for text in (self.TEXT.replace('post = "A"\nstage = "post exists"', 'stage = "post exists"\npost = "A"', 1),
                     self.TEXT.replace('", "a person', '",\n  "a person').replace("missing = [", "missing  = [", 1)):
            with self.assertRaises(IntakeError):
                status_row.refresh(text, "A", self.rows(), {}, DAY)


class EveryRouteWritesBothFiles(RepoCase):
    """The workflow, intake.py --write and report_row.py --write: the same two files."""

    def check_folder(self, d, post):
        self.assertEqual([], problems((d / "support.toml").read_text(encoding="utf-8"),
                                      (d / "status.toml").read_text(encoding="utf-8")))
        row = next(s for s in st.load_status(d / "status.toml")[0] if s["post"] == post)
        self.assertEqual("measured part", row["stage"])
        self.assertNotIn(st.M_NO_REPORT, row["missing"])

    def test_the_workflow_pull_request_carries_the_status_row(self):
        post = FirstReportOfAPost.pending_post()
        fake = FakeGh(report(post))
        self.assertEqual(0, self.run_intake(fake))
        changed = git(self.remote, "diff", "--name-only", "main", "support-report/321").split()
        self.assertIn(intake_pr.STATUS.as_posix(), changed)
        self.assertIn(f"the status row of {post}", fake.pr_bodies[0])
        self.check_folder(self.root / "data" / "support", post)

    def test_intake_write_updates_the_status_row_and_a_print_does_not(self):
        post = FirstReportOfAPost.pending_post()
        d = self.root / "data" / "support"
        cmd = [sys.executable, "-I", str(ROOT / "support" / "intake.py"), "--issue", "321", "--data", str(d)]
        for extra in ([], ["--write"]):
            r = subprocess.run(cmd + extra, input=report(post), capture_output=True, text=True, check=False)
            self.assertEqual(0, r.returncode, r.stderr)
            if not extra:
                self.assertEqual("", git(self.root, "status", "--porcelain"))
        self.check_folder(d, post)

    def test_report_row_write_updates_the_status_row(self):
        d = self.root / "data" / "support"
        done = sl.posts_above_pending(sl.load_rows(d / "support.toml"))
        _c, machines = st.load_machines(d / "machines.toml")
        m = next(m for m in machines if m.get("post") in CUTTABLE and m["post"] not in done)
        argv = ["--post", m["post"], "--machine", m["model"], "--issue", "321", "--tester", "labs-test",
                "--nc-software", "v1", "--agree", "--write", "1.25", "0.75", "0.375", "0.1"]
        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.assertEqual(0, report_row.main(argv, d))
        self.assertIn("updated the status row of", said.getvalue())
        self.check_folder(d, m["post"])


if __name__ == "__main__":
    unittest.main()
