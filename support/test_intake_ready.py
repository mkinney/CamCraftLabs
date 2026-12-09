"""Tests of support/intake_ready.py (CamCraftLabs#105): is the repository ready for the
support-intake workflow? `gh` is faked (no network, no token). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import contextlib
import io
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake_ready

REPO = "example/labs"
NOT_FOUND = (1, "", "gh: Not Found (HTTP 404)")


class FakeGh:
    """Answers `gh api <path>` from a table; anything else fails the test."""

    def __init__(self, workflow="active", label=True, can_open=False, permissions_rc=0):
        self.calls = []
        self.answers = {
            f"repos/{REPO}/actions/workflows/support-intake.yml":
                (0, json.dumps({"state": workflow}), "") if workflow else NOT_FOUND,
            f"repos/{REPO}/labels/support-accepted":
                (0, json.dumps({"name": "support-accepted"}), "") if label else NOT_FOUND,
            f"repos/{REPO}/actions/permissions/workflow":
                (0, json.dumps({"default_workflow_permissions": "read",
                                "can_approve_pull_request_reviews": can_open}), "")
                if permissions_rc == 0 else (1, "", "gh: Resource not accessible by integration (HTTP 403)"),
        }

    def __call__(self, cmd, cwd, stdin=None):
        self.calls.append(cmd)
        if cmd[:2] != ["gh", "api"] or len(cmd) != 3:
            raise AssertionError(f"unexpected call {cmd}")
        return self.answers.get(cmd[2], (1, "", f"no answer for {cmd[2]}"))


def check(fake, *argv):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        rc = intake_ready.main(["--repo", REPO, *argv], runner=fake)
    return rc, out.getvalue()


class ReadyTests(unittest.TestCase):
    def test_all_three_ready(self):
        rc, out = check(FakeGh(can_open=True))
        self.assertEqual(rc, 0)
        self.assertEqual(out.count("ready: "), 3)
        self.assertIn("The support-intake workflow is ready.", out)

    def test_the_repository_as_it_was_on_2026_12_09(self):
        # The label does not exist and Actions may not open pull requests
        # (docs/decisions/105-support-intake-pr.md, "Open").
        rc, out = check(FakeGh(label=False, can_open=False))
        self.assertEqual(rc, 1)
        self.assertIn("ready: the workflow `support-intake.yml` is enabled", out)
        self.assertIn("missing: the label `support-accepted` does not exist", out)
        self.assertIn("gh label create support-accepted", out)
        self.assertIn("gh workflow run support-intake -f issue=<N>", out)
        self.assertIn("missing: Actions may not open pull requests", out)
        self.assertIn("Allow GitHub Actions to create and approve pull requests", out)
        self.assertIn("not fully ready", out)

    def test_a_disabled_or_absent_workflow(self):
        rc, out = check(FakeGh(workflow="disabled_manually", can_open=True))
        self.assertEqual(rc, 1)
        self.assertIn("gh workflow enable support-intake.yml", out)
        rc, out = check(FakeGh(workflow=None, can_open=True))
        self.assertEqual(rc, 1)
        self.assertIn("not on the default branch", out)

    def test_no_admin_access_is_cannot_tell_not_ready(self):
        rc, out = check(FakeGh(permissions_rc=1))
        self.assertEqual(rc, 1)
        self.assertIn("cannot tell: could not read the Actions permissions", out)
        self.assertIn("HTTP 403", out)

    def test_it_only_reads(self):
        fake = FakeGh(label=False)
        check(fake)
        self.assertEqual(len(fake.calls), 3)
        for cmd in fake.calls:
            # A bare `gh api <path>` is a GET: no method, no field, no input.
            self.assertEqual(cmd[:2], ["gh", "api"])
            self.assertFalse(any(a.startswith("-") for a in cmd[2:]), cmd)

    def test_the_default_repo_is_the_checkouts(self):
        fake = FakeGh()
        with contextlib.redirect_stdout(io.StringIO()):
            intake_ready.main([], runner=fake)
        self.assertTrue(all(c[2].startswith("repos/{owner}/{repo}/") for c in fake.calls))

    def test_a_bad_repo_name_is_refused_before_any_call(self):
        fake = FakeGh()
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(intake_ready.main(["--repo", "../x"], runner=fake), 2)
        self.assertEqual(fake.calls, [])

    def test_the_names_match_the_workflow(self):
        text = (Path(__file__).resolve().parent.parent / ".github" / "workflows" / "support-intake.yml").read_text(
            encoding="utf-8")
        self.assertIn(f"github.event.label.name == '{intake_ready.LABEL}'", text)
        self.assertTrue((Path(__file__).resolve().parent.parent / ".github" / "workflows" / intake_ready.WORKFLOW)
                        .exists())


if __name__ == "__main__":
    unittest.main()
