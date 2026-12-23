"""Tests of the deploy order of the `pages` job (labs-site.yml since CamCraftLabs#860; CamCraftLabs#540): every waiting run is kept,
and only the commit at the head of main is deployed.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own tests. The order step's script runs in bash with a stub `gh`; no network.
"""

import json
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

ROOT = HERE.parent.parent

# A stub of `gh api <path> ...`: it notes the path. The ref lookup prints $STUB_HEAD; the
# comparison (review of PR #875) prints the file $STUB_COMPARE, and a git tree (CamCraftLabs#1148)
# prints the file <commit>.json of the folder $STUB_TREES (no such file: the lookup fails).
STUB_GH = """#!/bin/sh
printf '%s\\n' "$2" >> "$STUB_ASKED"
case "$2" in
  */compare/*)
    [ "$STUB_COMPARE_FAIL" = yes ] && { echo '{"message":"Not Found"}'; exit 1; }
    cat "$STUB_COMPARE" ;;
  */git/trees/*)
    commit=${2##*/}
    cat "$STUB_TREES/${commit%%\\?*}.json" ;;
  *)
    [ "$STUB_FAIL" = yes ] && { echo '{"message":"Not Found"}'; exit 1; }
    printf '%s\\n' "$STUB_HEAD" ;;
esac
"""


def compare(*files: str, status: str = "ahead") -> dict:
    """GitHub's answer to a comparison, with the files it lists."""
    return {"status": status, "files": [{"filename": f} for f in files]}


def tree(*files: str, truncated: bool = False) -> dict:
    """GitHub's recursive tree answer with these files."""
    entries = [{"path": f, "mode": "100644", "type": "blob", "sha": "1"} for f in files]
    return {"truncated": truncated, "tree": entries}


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

    def test_the_check_asks_for_the_head_of_main(self):
        step = order_step()
        self.assertIn("REF: heads/main\n", step)
        self.assertIn("COMMIT: ${{ github.sha }}\n", step)


@unittest.skipUnless(shutil.which("bash"), "needs bash (as on the runner)")
class OrderRunTests(unittest.TestCase):
    """The order step's own script, run as GitHub runs it (`bash -e {0}`)."""

    def run_step(self, commit: str, head: str, ref: str = "heads/main", fail: str = "no",
                 answer: object = None, compare_fail: str = "no", trees: dict | None = None):
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            (tmp / "bin").mkdir()
            gh = tmp / "bin" / "gh"
            gh.write_text(STUB_GH, encoding="utf-8")
            gh.chmod(0o755)
            (tmp / "script.sh").write_text(run_script(order_step()), encoding="utf-8")
            (tmp / "compare-answer.json").write_text(json.dumps(answer), encoding="utf-8")
            (tmp / "runner").mkdir()
            (tmp / "trees").mkdir()
            for sha, answer_tree in (trees or {}).items():
                (tmp / "trees" / f"{sha}.json").write_text(json.dumps(answer_tree), encoding="utf-8")
            env = {
                "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}",
                "GITHUB_REPOSITORY": "owner/repo",
                "GITHUB_OUTPUT": str(tmp / "output"),
                "GITHUB_STEP_SUMMARY": str(tmp / "summary"),
                "RUNNER_TEMP": str(tmp / "runner"),
                "REF": ref,
                "COMMIT": commit,
                "STUB_HEAD": head,
                "STUB_FAIL": fail,
                "STUB_COMPARE": str(tmp / "compare-answer.json"),
                "STUB_COMPARE_FAIL": compare_fail,
                "STUB_TREES": str(tmp / "trees"),
                "STUB_ASKED": str(tmp / "asked"),
            }
            # The step runs in the checkout (it reads scripts/site and labs-site.yml from it).
            r = subprocess.run(["bash", "--noprofile", "--norc", "-e", str(tmp / "script.sh")],
                               cwd=ROOT, env=env, capture_output=True, text=True, timeout=60)
            output = (tmp / "output").read_text(encoding="utf-8") if (tmp / "output").exists() else ""
            self.summary = (tmp / "summary").read_text(encoding="utf-8") if (tmp / "summary").exists() else ""
            self.asked = (tmp / "asked").read_text(encoding="utf-8").splitlines()
            self.assertEqual(self.asked[0], f"repos/owner/repo/git/ref/{ref}")
            return r.returncode, output, r.stdout + r.stderr

    def test_the_head_of_the_branch_is_deployed(self):
        code, output, log = self.run_step(NEWER, NEWER)
        self.assertEqual((code, output), (0, "deploy=true\n"), log)
        self.assertEqual(self.summary, "")
        self.assertEqual(len(self.asked), 1, "the head needs no comparison")

    def test_an_older_commit_is_skipped_and_the_job_stays_green(self):
        # A newer push changed a site input, so it started its own run of this workflow.
        code, output, log = self.run_step(OLDER, NEWER, answer=compare("docs/fold-in.md", "crates/mold/src/lib.rs"))
        self.assertEqual(self.asked[1:], [f"repos/owner/repo/compare/{OLDER}...{NEWER}"])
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

    def test_two_pushes_the_second_without_a_site_input(self):
        # Review of PR #875: push A changes the site, push B changes only docs/fold-in.md. B
        # starts no run of labs-site.yml (its paths do not match), so A's run must deploy, or
        # A's update never reaches the site.
        code, output, log = self.run_step(OLDER, NEWER, answer=compare("docs/fold-in.md"))
        self.assertEqual(self.asked[1:], [f"repos/owner/repo/compare/{OLDER}...{NEWER}"])
        self.assertEqual((code, output), (0, "deploy=true\n"), log)
        self.assertIn("this run deploys", log)
        self.assertEqual(self.summary, "")

    def test_a_renamed_site_file_counts_as_a_site_input(self):
        answer = {"status": "ahead", "files": [{"filename": "docs/old-site.md", "previous_filename": "README.md"}]}
        code, output, log = self.run_step(OLDER, NEWER, answer=answer)
        self.assertEqual((code, output), (0, "deploy=false\n"), log)

    def test_a_cut_comparison_is_decided_from_the_trees(self):
        # CamCraftLabs#1148: 300 docs files fill GitHub's list, so what comes after them is not in it.
        docs = [f"docs/n{i}.md" for i in range(400)]
        cut = compare(*docs[:300])
        asked = [f"repos/owner/repo/compare/{OLDER}...{NEWER}",
                 f"repos/owner/repo/git/trees/{OLDER}?recursive=1",
                 f"repos/owner/repo/git/trees/{NEWER}?recursive=1"]
        for name, new, want in (("docs only", docs, "deploy=true\n"),
                                ("a site input too", [*docs, "scripts/site/new.py"], "deploy=false\n")):
            with self.subTest(name):
                trees = {OLDER: tree("README.md"), NEWER: tree("README.md", *new)}
                code, output, log = self.run_step(OLDER, NEWER, answer=cut, trees=trees)
                self.assertEqual((code, output), (0, want), log)
                self.assertEqual(self.asked[1:], asked)

    def test_a_cut_comparison_without_sure_trees_deploys_nothing(self):
        cut = compare(*[f"docs/n{i}.md" for i in range(300)])
        good = tree("README.md")
        for name, trees in (("no tree of this commit", {NEWER: good}), ("no tree of the head", {OLDER: good}),
                            ("a cut tree", {OLDER: good, NEWER: tree("README.md", truncated=True)})):
            with self.subTest(name):
                code, output, log = self.run_step(OLDER, NEWER, answer=cut, trees=trees)
                self.assertNotEqual(code, 0, log)
                self.assertEqual(output, "")

    def test_an_unsure_comparison_deploys_nothing(self):
        for name, answer, fail in (("lookup error", compare("docs/fold-in.md"), "yes"),
                                   ("diverged", compare("docs/fold-in.md", status="diverged"), "no"),
                                   ("no file list", {"status": "ahead"}, "no"),
                                   ("not JSON", None, "no")):
            with self.subTest(name):
                code, output, log = self.run_step(OLDER, NEWER, answer=answer, compare_fail=fail)
                self.assertNotEqual(code, 0, log)
                self.assertEqual(output, "")


if __name__ == "__main__":
    unittest.main()
