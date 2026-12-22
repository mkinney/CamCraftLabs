"""Tests of support/intake_pr.py (CamCraftLabs#105): an accepted four-number report becomes
a support-row pull request. Real git against a throwaway bare remote; `gh` is faked (no
network, no token). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import contextlib
import io
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake_pr
import reportlib

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
LOADED = reportlib.load(DATA)
REAL = [1.251, 0.757, 0.371, 0.099]  # the owner's 770MX run, CamCraftLabs#107
URL = "https://github.com/example/labs/pull/900"


def report_body(numbers=REAL, notes="", nc_software="PathPilot v2.14.4", checked=True):
    """The issue body a person sends from the /report link: four numbers in, form body out."""
    machine = reportlib.find_machine(LOADED, "Tormach 770MX")
    name, _post = reportlib.find_post(LOADED, "Tormach PathPilot")
    g = reportlib.grade_all(LOADED, numbers)
    text = reportlib.notes_text(LOADED, name, machine["model"], g, notes)
    return reportlib.form_body(LOADED, name, machine, "labs-test", g, text, nc_software=nc_software, checked=checked)


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout


class FakeGh:
    """Real git, fake gh: records each gh call and answers it."""

    def __init__(self, body, state="OPEN", pr_rc=0):
        self.body, self.state, self.pr_rc = body, state, pr_rc
        self.calls, self.comments, self.pr_bodies = [], [], []

    def __call__(self, cmd, cwd, stdin=None):
        if cmd[0] != "gh":
            return intake_pr.run(cmd, cwd, stdin)
        self.calls.append(cmd)
        if cmd[1:3] == ["issue", "view"]:
            return 0, json.dumps({"body": self.body, "state": self.state}), ""
        if cmd[1:3] == ["issue", "comment"]:
            self.comments.append(stdin)
            return 0, "", ""
        if cmd[1:3] == ["pr", "create"]:
            self.pr_bodies.append(Path(cmd[cmd.index("--body-file") + 1]).read_text(encoding="utf-8"))
            if self.pr_rc:
                return 1, "", "GitHub Actions is not permitted to create or approve pull requests."
            return 0, URL + "\n", ""
        return 1, "", f"unexpected gh call {cmd}"

    def pr_creates(self):
        return [c for c in self.calls if c[1:3] == ["pr", "create"]]


class RepoCase(unittest.TestCase):
    """A checkout of main with the support data, and its bare origin."""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.remote = self.tmp / "origin.git"
        self.root = self.tmp / "work"
        git(self.tmp, "init", "-q", "--bare", "-b", "main", str(self.remote))
        (self.root / "data" / "ncfacts").mkdir(parents=True)
        shutil.copytree(DATA, self.root / "data" / "support")
        (self.root / "data" / "ncfacts" / ".keep").write_text("")
        git(self.root, "init", "-q", "-b", "main")
        git(self.root, "add", "-A")
        git(self.root, *intake_pr.BOT, "commit", "-q", "-m", "main")
        git(self.root, "remote", "add", "origin", str(self.remote))
        git(self.root, "push", "-q", "origin", "main")

    def run_intake(self, fake, issue=321, *extra):
        self.printed = io.StringIO()
        with contextlib.redirect_stdout(self.printed):
            return intake_pr.main(["--issue", str(issue), *extra], root=self.root, runner=fake)

    def remote_branches(self):
        return git(self.remote, "branch", "--format=%(refname:short)").split()


class ReportToPullRequestTests(RepoCase):
    def test_four_numbers_make_a_correct_support_row_pull_request(self):
        fake = FakeGh(report_body(notes="calipers, two measurers"))
        self.assertEqual(self.run_intake(fake), 0)
        self.assertIn("support-report/321", self.remote_branches())
        # The commit changes the row and the status row that follows it (CamCraftLabs#98); the row is the report's.
        changed = git(self.remote, "diff", "--name-only", "main", "support-report/321").split()
        self.assertEqual(changed, ["data/support/status.toml", "data/support/support.toml"])
        text = git(self.remote, "show", "support-report/321:data/support/support.toml")
        before = tomllib.loads((DATA / "support.toml").read_text(encoding="utf-8"))["report"]
        after = tomllib.loads(text)["report"]
        self.assertEqual(len(after), len(before) + 1)
        row = after[-1]
        pins = {p["name"]: p["sha256"] for p in tomllib.loads((DATA / "posts.toml").read_text())["post"]}
        self.assertEqual((row["post"], row["feature"], row["tier"], row["evidence"]),
                         ("Tormach PathPilot", "3-axis-contour", "Silver", "measured-part"))
        self.assertEqual(row["post_hash"], pins["Tormach PathPilot"])
        self.assertEqual(row["nc_software"], "PathPilot v2.14.4")
        for want in ("width Y 0.757", "OUT of band by 0.007", "calipers, two measurers", "report: CamCraftLabs#321"):
            self.assertIn(want, row["notes"])
        # The pull request: against main, from the branch, closes the report, shows the row.
        (create,) = fake.pr_creates()
        self.assertEqual(create[create.index("--base") + 1], "main")
        self.assertEqual(create[create.index("--head") + 1], "support-report/321")
        title = create[create.index("--title") + 1]
        self.assertIn("Tormach PathPilot / 3-axis-contour", title)
        self.assertIn("Silver", title)
        body = fake.pr_bodies[0]
        self.assertIn("Closes #321", body)
        self.assertIn('tier = "Silver"', body)
        self.assertIn("close and reopen it to run CI", body)
        # The reporter is told where the row is.
        self.assertEqual(len(fake.comments), 1)
        self.assertIn(URL, fake.comments[0])
        # The checkout is left on the branch with exactly what was pushed.
        self.assertEqual(git(self.root, "status", "--porcelain"), "")

    def test_gold_numbers_make_a_gold_row(self):
        fake = FakeGh(report_body(numbers=[1.250, 0.750, 0.375, 0.100]))
        self.assertEqual(self.run_intake(fake), 0)
        text = git(self.remote, "show", "support-report/321:data/support/support.toml")
        self.assertEqual(tomllib.loads(text)["report"][-1]["tier"], "Gold")

    def test_a_report_without_the_persons_fields_is_refused_on_the_issue(self):
        fake = FakeGh(report_body(nc_software="", checked=False))
        self.assertEqual(self.run_intake(fake), 1)
        self.assertNotIn("support-report/321", self.remote_branches())
        self.assertEqual(fake.pr_creates(), [])
        self.assertIn("Not accepted as a support row yet", fake.comments[0])

    def test_a_closed_issue_makes_no_row(self):
        fake = FakeGh(report_body(), state="CLOSED")
        self.assertEqual(self.run_intake(fake), 1)
        self.assertNotIn("support-report/321", self.remote_branches())
        self.assertIn("closed", fake.comments[0])

    def test_a_second_run_does_not_make_a_second_pull_request(self):
        fake = FakeGh(report_body())
        self.assertEqual(self.run_intake(fake), 0)
        git(self.root, "switch", "-q", "main")
        again = FakeGh(report_body())
        self.assertEqual(self.run_intake(again), 0)
        self.assertEqual(again.pr_creates(), [])
        self.assertIn("already exists", again.comments[0])
        # A first run whose PR was refused also leaves a branch: say how to finish it.
        self.assertIn("a person opens it from the branch", again.comments[0])

    def test_a_refused_pull_request_leaves_the_branch_and_says_what_to_do(self):
        fake = FakeGh(report_body(), pr_rc=1)
        self.assertEqual(self.run_intake(fake), 1)
        self.assertIn("support-report/321", self.remote_branches())
        self.assertIn("Allow GitHub Actions to create and approve pull requests", fake.comments[0])
        self.assertIn("support-report/321", fake.comments[0])

    def test_dry_run_pushes_nothing_and_says_nothing(self):
        fake = FakeGh(report_body())
        self.assertEqual(self.run_intake(fake, 321, "--dry-run"), 0)
        self.assertEqual(self.remote_branches(), ["main"])
        self.assertEqual(fake.comments, [])
        self.assertEqual(git(self.root, "status", "--porcelain"), "")
        self.assertIn("would open `support-report/321`", self.printed.getvalue())

    def test_the_issue_text_never_reaches_a_shell(self):
        hostile = "$(touch pwned) `touch pwned2`; touch pwned3 \" ' \\"
        fake = FakeGh(report_body(notes=hostile))
        self.assertEqual(self.run_intake(fake), 0)
        for name in ("pwned", "pwned2", "pwned3"):
            self.assertFalse((self.root / name).exists())
        text = git(self.remote, "show", "support-report/321:data/support/support.toml")
        self.assertIn(hostile, tomllib.loads(text)["report"][-1]["notes"])


class WorkflowTests(unittest.TestCase):
    """The workflow that runs the script: a person's label or a run by hand, no untrusted text."""

    TEXT = (ROOT / ".github" / "workflows" / "support-intake.yml").read_text(encoding="utf-8")

    def test_only_the_acceptance_label_or_a_run_by_hand_starts_it(self):
        self.assertIn("types: [labeled]", self.TEXT)
        self.assertIn("workflow_dispatch:", self.TEXT)
        self.assertIn("github.event.label.name == 'support-accepted'", self.TEXT)
        self.assertNotIn("issue_comment", self.TEXT)

    def test_no_issue_text_is_in_an_expression(self):
        for field in ("issue.body", "issue.title", "comment.body", "label.description"):
            self.assertNotIn(field, self.TEXT)
        self.assertIn("python3 -I support/intake_pr.py", self.TEXT)

    def test_the_token_is_scoped_to_the_job(self):
        # CamCraftLabs#169 Done means 3: every `permissions:` key in the file, with its grants.
        # The top level grants nothing; the one job grants exactly these three scopes.
        self.assertEqual(permission_blocks(self.TEXT), [
            ("permissions: {}", []),
            ("    permissions:", ["contents: write", "pull-requests: write", "issues: write"]),
        ])

    def test_the_permission_pin_sees_an_extra_or_moved_grant(self):
        good = self.TEXT
        extra = good.replace("      issues: write\n", "      issues: write\n      actions: write\n")
        moved = good.replace("permissions: {}\n", "permissions:\n  contents: write\n")
        self.assertNotEqual(extra, good)
        self.assertNotEqual(moved, good)
        for text in (extra, moved):
            self.assertNotEqual(permission_blocks(text), permission_blocks(good))


def permission_blocks(text):
    """Each `permissions:` line (with its indent) and the grant lines nested under it."""
    lines = text.splitlines()
    blocks = []
    for i, line in enumerate(lines):
        if line.strip().startswith("permissions:"):
            indent = len(line) - len(line.lstrip())
            grants = []
            for nxt in lines[i + 1:]:
                if nxt.strip() and len(nxt) - len(nxt.lstrip()) <= indent:
                    break
                if nxt.strip():
                    grants.append(nxt.strip())
            blocks.append((line.rstrip(), grants))
    return blocks


class PlanTests(unittest.TestCase):
    def test_the_branch_is_one_per_issue(self):
        self.assertEqual(intake_pr.branch_name(42), "support-report/42")

    def test_the_plan_writes_into_the_data_dir_only(self):
        with tempfile.TemporaryDirectory() as t:
            shutil.copytree(DATA, Path(t) / "data" / "support")
            (Path(t) / "data" / "ncfacts").mkdir()
            p = intake_pr.plan(77, report_body(), t)
            # The data dir only: the row, and the status row that follows it (CamCraftLabs#98).
            self.assertEqual(sorted(str(f) for f in p["files"]),
                             [str(intake_pr.STATUS), str(intake_pr.SUPPORT)])
            self.assertIn("report #77", p["message"])


if __name__ == "__main__":
    unittest.main()
