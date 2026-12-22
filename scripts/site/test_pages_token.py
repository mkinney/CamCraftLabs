"""Tests of the two token steps of the `pages` job (in labs-site.yml since CamCraftLabs#860; it was in ci.yml) (CamCraftLabs#338, review of PR #406): they
run outside the checkout, and a bad wrangler project list stops with its own message.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own tests. The project-list step's script runs in bash with a stub `npx`; no network.
"""

import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
CI = HERE.parent.parent / ".github" / "workflows" / "labs-site.yml"


def pages_steps() -> list[str]:
    """The steps of the `pages` job, comment lines left out."""
    text = CI.read_text(encoding="utf-8")
    m = re.search(r"(?ms)^  pages:\n(.*?)(?=^  [a-z][\w-]*:\n|\Z)", text)
    if not m:
        raise AssertionError("labs-site.yml has no pages job")
    job = "\n".join(line for line in m.group(1).splitlines() if not line.lstrip().startswith("#"))
    return re.split(r"(?m)^      - ", job)[1:]


def run_script(step: str) -> str:
    """The `run: |` block of a step, unindented."""
    m = re.search(r"(?ms)^        run: \|\n(.*)", step)
    if not m:
        raise AssertionError("the step has no run block")
    return "\n".join(line[10:] for line in m.group(1).splitlines()) + "\n"


# A stub of `npx --yes wrangler@X pages project ...`: `list` prints $STUB_LIST (the file that a
# test wrote), `create` writes a mark and fails as wrangler does for a project that exists.
STUB_NPX = """#!/bin/sh
case "$*" in
  *"pages project list --json"*) cat "$STUB_LIST" ;;
  *"pages project create"*) echo create >> "$STUB_MARK"; echo "A project with this name already exists" >&2; exit 1 ;;
  *) echo "stub npx: unexpected $*" >&2; exit 9 ;;
esac
"""


class TokenStepTests(unittest.TestCase):
    def setUp(self):
        steps = pages_steps()
        self.token = [s for s in steps if "secrets.CLOUDFLARE_API_TOKEN" in s]
        self.others = [s for s in steps if s not in self.token]
        self.assertEqual(len(self.token), 2)

    def test_the_token_steps_run_outside_the_checkout(self):
        # In the checkout's folder, npm reads the branch's .npmrc, npx runs a node_modules/.bin/wrangler
        # of the branch, and wrangler reads a wrangler.toml there.
        for step in self.token:
            self.assertRegex(step, r"(?m)^        working-directory: \$\{\{ runner\.temp \}\}\n")
            # No path relative to the working folder: only $RUNNER_TEMP and $GITHUB_WORKSPACE paths.
            self.assertNotRegex(step, r'(?<![\w/$"{}])target/')
        self.assertIn('pages deploy "$GITHUB_WORKSPACE/target/pages"', self.token[1])
        self.assertFalse(any("working-directory: ${{ runner.temp }}" in s for s in self.others))

    def test_the_list_is_checked_before_the_project_test_and_create(self):
        step = self.token[0]
        at = [step.index(s) for s in ("jq -e 'type == \"array\"'", "has(\"Project Name\")", "any(.[];", "pages project create")]
        self.assertEqual(at, sorted(at))


@unittest.skipUnless(shutil.which("jq") and shutil.which("bash"), "needs jq and bash (as on the runner)")
class ProjectListRunTests(unittest.TestCase):
    """The project-list step's own script, run as GitHub runs it: the `pages` job sets no
    `shell:`, so the runner uses `bash -e {0}` (no pipefail; the step's log shows it)."""

    def run_step(self, listing: str) -> tuple[int, str, bool]:
        (step,) = [s for s in pages_steps() if "pages project create" in s]
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            (tmp / "bin").mkdir()
            npx = tmp / "bin" / "npx"
            npx.write_text(STUB_NPX, encoding="utf-8")
            npx.chmod(0o755)
            (tmp / "list.txt").write_text(listing, encoding="utf-8")
            (tmp / "script.sh").write_text(run_script(step), encoding="utf-8")
            (tmp / "runner").mkdir()
            env = {
                "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}",
                "RUNNER_TEMP": str(tmp / "runner"),
                "STUB_LIST": str(tmp / "list.txt"),
                "STUB_MARK": str(tmp / "created"),
                "PROJECT": "camcraftlabs",
                "WRANGLER": "wrangler@0.0.0",
            }
            r = subprocess.run(["bash", "--noprofile", "--norc", "-e", str(tmp / "script.sh")],
                               cwd=tmp / "runner", env=env, capture_output=True, text=True, timeout=60)
            return r.returncode, r.stdout + r.stderr, (tmp / "created").exists()

    def test_an_existing_project_is_not_made_again(self):
        listing = '[\n{"Project Name": "camcraftlabs", "Project Domains": "camcraftlabs.pages.dev"}\n]\n'
        code, out, created = self.run_step("wrangler 4\n" + listing)
        self.assertEqual(code, 0, out)
        self.assertFalse(created)

    def test_a_missing_project_is_made(self):
        code, out, created = self.run_step('[\n{"Project Name": "other"}\n]\n')
        self.assertTrue(created)
        self.assertIn("making the Pages project camcraftlabs", out)
        self.assertNotEqual(code, 0)  # the stub's create fails; a real one would list again

    def test_a_bad_list_stops_before_create_with_its_own_message(self):
        for name, listing, words in (
            ("error text", "X [ERROR] Authentication error [code: 10000]\n", "gave no JSON list"),
            ("empty", "", "gave no JSON list"),
            ("not a list", '{"Project Name": "camcraftlabs"}\n', "gave no JSON list"),
            ("renamed field", '[\n{"Name": "camcraftlabs"}\n]\n', 'without "Project Name"'),
        ):
            with self.subTest(name):
                code, out, created = self.run_step(listing)
                self.assertEqual(code, 1, out)
                self.assertIn(words, out)
                self.assertFalse(created, out)
                self.assertNotIn("already exists", out)


if __name__ == "__main__":
    unittest.main()
