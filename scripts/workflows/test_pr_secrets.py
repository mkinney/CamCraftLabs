"""Tests of the Cloudflare secret check (CamCraftLabs#759). Our own code.

Run: python3 -I -m unittest discover -s scripts/workflows -p 'test_*.py'
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pr_secrets  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
HEAD = "on:\n  push:\n    branches: [main]\n  pull_request:\npermissions:\n  contents: read\n"
USE = "    steps:\n      - env:\n          T: ${{ secrets.CLOUDFLARE_API_TOKEN }}\n        run: x\n"
IF = f"    if: {pr_secrets.GUARD}\n"
ENV = "    environment: labs-pages\n"
OTHER = "  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: x\n"


def job(*parts: str) -> str:
    return HEAD + "jobs:\n" + OTHER + "  deploy:\n" + "".join(parts) + USE


class Problems(unittest.TestCase):
    def test_the_guarded_job_passes(self):
        self.assertEqual(pr_secrets.problems(job(IF, ENV)), [])
        long_form = "    environment:\n      url: https://example.org/\n      name: labs-pages\n"
        self.assertEqual(pr_secrets.problems(job(IF, long_form)), [])

    def test_a_job_without_the_exact_guard_is_found(self):
        guard = pr_secrets.GUARD
        cases = {
            "no guard": (ENV,),
            "no environment": (IF,),
            "preview environment": (IF, "    environment: labs-pages-preview\n"),
            "computed environment": (IF, "    environment:\n      name: ${{ 'labs-pages' }}\n"),
            "name of another key": (IF, "    environment:\n    env:\n      name: labs-pages\n"),
            "pull requests too": (f"    if: {guard} || github.event_name == 'pull_request'\n", ENV),
            "always": ("    if: always()\n", ENV),
            "any branch by hand": ("    if: github.event_name != 'pull_request'\n", ENV),
            "guard in a comment": (f"    # if: {guard}\n", ENV),
            "guard on a step only": (ENV, f"    defaults:\n      if: {guard}\n"),
        }
        for name, parts in cases.items():
            with self.subTest(name):
                found = pr_secrets.problems(job(*parts))
                self.assertEqual(len(found), 1, found)
                self.assertIn("Cloudflare secret outside", found[0][1])

    def test_the_guard_of_one_job_does_not_cover_the_next(self):
        text = job(IF, ENV) + "  after:\n    runs-on: ubuntu-latest\n" + USE
        self.assertEqual(len(pr_secrets.problems(text)), 1)

    def test_a_workflow_level_env_is_found(self):
        use = "env:\n  T: ${{ secrets.CLOUDFLARE_API_TOKEN }}\n"
        guarded = "jobs:\n  deploy:\n" + IF + ENV + "    steps:\n      - run: x\n"
        for name, text in (("before", HEAD + use + guarded), ("after", HEAD + guarded + use)):
            with self.subTest(name):
                self.assertEqual(len(pr_secrets.problems(text)), 1)

    def test_the_letter_case_does_not_matter(self):
        self.assertEqual(len(pr_secrets.problems(job().replace("CLOUDFLARE_API", "cloudflare_api"))), 1)

    def test_secrets_as_a_whole_are_found_in_any_job(self):
        for line in ("X: ${{ toJSON(secrets) }}", "X: ${{ secrets['CF'] }}",
                     "X: ${{ secrets[format('{0}', 'CF')] }}", "X: ${{\n  toJSON(secrets) }}",
                     "secrets: inherit"):
            with self.subTest(line):
                text = HEAD + "jobs:\n" + OTHER + f"    {line}\n"
                self.assertEqual(len(pr_secrets.problems(text)), 1)

    def test_pull_request_target_is_found(self):
        text = HEAD.replace("pull_request:", "pull_request_target:") + "jobs:\n" + OTHER
        self.assertEqual([n for n, _ in pr_secrets.problems(text)], [4])

    def test_other_secrets_and_comments_are_no_finding(self):
        text = HEAD + "jobs:\n" + OTHER + "        # CLOUDFLARE_API_TOKEN, pull_request_target\n" \
            "        env:\n          K: ${{ secrets.DEPLOY_KEY }}\n"
        self.assertEqual(pr_secrets.problems(text), [])


class Check(unittest.TestCase):
    def test_a_local_action_is_read(self):
        with tempfile.TemporaryDirectory() as tmp:
            action = Path(tmp) / ".github/actions/deploy"
            action.mkdir(parents=True)
            (action / "action.yml").write_text("runs:\n  steps:\n    - run: echo $CLOUDFLARE_API_TOKEN\n")
            count, report = pr_secrets.check(Path(tmp))
            self.assertEqual((count, len(report)), (1, 1))
            self.assertEqual(pr_secrets.main(["pr_secrets.py", tmp]), 1)

    def test_no_files_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(pr_secrets.main(["pr_secrets.py", tmp]), 1)

    def test_this_repository_is_clean_and_its_deploy_job_is_seen(self):
        count, report = pr_secrets.check(ROOT)
        self.assertGreater(count, 2)
        self.assertEqual(report, [])
        # The check does see the secrets of the deploy workflow: without the
        # guard they are findings. The Pages deploy lives in labs-site.yml since
        # CamCraftLabs#860 (it was the `pages` job of ci.yml).
        text = (ROOT / ".github/workflows/labs-site.yml").read_text(encoding="utf-8")
        self.assertIn(pr_secrets.GUARD, text)
        self.assertEqual(len(pr_secrets.problems(text.replace(pr_secrets.GUARD, "always()"))), 4)


if __name__ == "__main__":
    unittest.main()
