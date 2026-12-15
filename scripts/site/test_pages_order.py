"""Tests of the deploy order of ci.yml's `pages` job (CamCraftLabs#540): every waiting run is kept,
and only the commit at the head of main (or of the pull request) is deployed.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own tests. The order step's script runs in bash with a stub `gh`; no network.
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

from test_pages_token import CI, pages_steps, run_script  # noqa: E402

NEWER = "a" * 40
OLDER = "b" * 40
ONLY_NEWEST = "steps.newest.outputs.deploy == 'true'"

# A stub of `gh api <path> --jq .object.sha`: it notes the path and prints $STUB_HEAD.
STUB_GH = """#!/bin/sh
printf '%s\\n' "$2" >> "$STUB_ASKED"
[ "$STUB_FAIL" = yes ] && { echo '{"message":"Not Found"}'; exit 1; }
printf '%s\\n' "$STUB_HEAD"
"""


def order_step() -> str:
    (step,) = [s for s in pages_steps() if "id: newest" in s]
    return step


class OrderRuleTests(unittest.TestCase):
    def setUp(self):
        text = CI.read_text(encoding="utf-8")
        self.job = re.search(r"(?ms)^  pages:\n(.*?)(?=^  [a-z][\w-]*:\n|\Z)", text).group(1)

    def test_no_waiting_deploy_is_replaced_and_none_is_cancelled(self):
        # Without `queue: max` a later arrival replaces the waiting run, whatever its commit.
        self.assertRegex(
            self.job,
            r"(?m)^    concurrency:\n      group: labs-pages-.*\n      cancel-in-progress: false\n      queue: max\n",
        )

    def test_every_step_after_the_order_check_needs_its_yes(self):
        steps = pages_steps()
        at = steps.index(order_step())
        self.assertEqual(at, 1, "only the checkout comes before the check")
        self.assertIn("actions/checkout@", steps[0])
        for step in steps[at + 1 :]:
            self.assertRegex(step, rf"(?m)^        if: {re.escape(ONLY_NEWEST)}( && .*)?$", step.split("\n")[0])

    def test_the_check_runs_while_the_run_holds_the_group(self):
        # Review of PR #541: a check in an earlier job, outside the group, would read the head
        # before the wait, and an older run could then deploy after a newer one.
        self.assertIn("id: newest", self.job)
        self.assertEqual(CI.read_text(encoding="utf-8").count("git/ref/$REF"), 1, "only the pages job reads the head")

    def test_the_check_asks_for_main_or_the_pull_request_head(self):
        step = order_step()
        self.assertIn("github.event_name == 'push' && 'heads/main' || format('pull/{0}/head'", step)
        # A pull request run's github.sha is the merge commit, so its head commit is compared.
        self.assertIn("COMMIT: ${{ github.event.pull_request.head.sha || github.sha }}", step)


@unittest.skipUnless(shutil.which("bash"), "needs bash (as on the runner)")
class OrderRunTests(unittest.TestCase):
    """The order step's own script, run as GitHub runs it (`bash -e {0}`)."""

    def run_step(self, commit: str, head: str, ref: str = "heads/main", fail: str = "no"):
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            (tmp / "bin").mkdir()
            gh = tmp / "bin" / "gh"
            gh.write_text(STUB_GH, encoding="utf-8")
            gh.chmod(0o755)
            (tmp / "script.sh").write_text(run_script(order_step()), encoding="utf-8")
            env = {
                "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}",
                "GITHUB_REPOSITORY": "owner/repo",
                "GITHUB_OUTPUT": str(tmp / "output"),
                "GITHUB_STEP_SUMMARY": str(tmp / "summary"),
                "REF": ref,
                "COMMIT": commit,
                "STUB_HEAD": head,
                "STUB_FAIL": fail,
                "STUB_ASKED": str(tmp / "asked"),
            }
            r = subprocess.run(["bash", "--noprofile", "--norc", "-e", str(tmp / "script.sh")],
                               cwd=tmp, env=env, capture_output=True, text=True, timeout=60)
            output = (tmp / "output").read_text(encoding="utf-8") if (tmp / "output").exists() else ""
            self.summary = (tmp / "summary").read_text(encoding="utf-8") if (tmp / "summary").exists() else ""
            self.assertEqual((tmp / "asked").read_text(encoding="utf-8"), f"repos/owner/repo/git/ref/{ref}\n")
            return r.returncode, output, r.stdout + r.stderr

    def test_the_head_of_the_branch_is_deployed(self):
        for ref in ("heads/main", "pull/7/head"):
            with self.subTest(ref):
                code, output, log = self.run_step(NEWER, NEWER, ref)
                self.assertEqual((code, output), (0, "deploy=true\n"), log)
                self.assertEqual(self.summary, "")

    def test_an_older_commit_is_skipped_and_the_job_stays_green(self):
        code, output, log = self.run_step(OLDER, NEWER)
        self.assertEqual((code, output), (0, "deploy=false\n"), log)
        self.assertIn("not deployed", log)
        # Review of PR #541: the job still records a deployment of its environment, so its summary
        # says that this run deployed nothing, and which commit's run deploys.
        self.assertIn("### Not deployed", self.summary)
        self.assertIn(f"`heads/main` is at `{NEWER}`", self.summary)
        self.assertIn("deployed nothing", self.summary)

    def test_a_failed_lookup_deploys_nothing(self):
        for name, head, fail in (("error", NEWER, "yes"), ("empty", "", "no"), ("not a commit", "null", "no")):
            with self.subTest(name):
                code, output, log = self.run_step(NEWER, head, fail=fail)
                self.assertNotEqual(code, 0, log)
                self.assertEqual(output, "")


if __name__ == "__main__":
    unittest.main()
