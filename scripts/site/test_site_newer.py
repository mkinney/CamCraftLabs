"""Tests of scripts/site/site_newer.py (CamCraftLabs#860, review of PR #875).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own tests; no network.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from site_newer import Unsure, decide, push_paths  # noqa: E402

WORKFLOW = HERE.parent.parent / ".github" / "workflows" / "labs-site.yml"


def globs() -> list[str]:
    return push_paths(WORKFLOW.read_text(encoding="utf-8"))


class PushPaths(unittest.TestCase):
    def test_reads_the_push_paths_of_labs_site(self):
        found = globs()
        self.assertIn(".github/workflows/labs-site.yml", found)
        self.assertIn("scripts/site/**", found)
        self.assertNotIn("docs/fold-in.md", found)

    def test_a_workflow_without_push_paths_is_unsure(self):
        for text in ("name: x\n", "on:\n  workflow_dispatch:\n", "on:\n  push:\n    branches: [main]\n"):
            with self.subTest(text=text):
                with self.assertRaises(Unsure):
                    push_paths(text)


class Decide(unittest.TestCase):
    def answer(self, *files, status="ahead"):
        return {"status": status, "files": [{"filename": f} for f in files]}

    def test_a_site_input_in_the_range_means_a_newer_run(self):
        self.assertEqual(decide(globs(), self.answer("docs/fold-in.md", "Cargo.lock")), "newer")
        self.assertEqual(decide(globs(), self.answer("crates/machinability-web/web/x.mjs")), "newer")

    def test_no_site_input_means_the_same_site(self):
        self.assertEqual(decide(globs(), self.answer("docs/fold-in.md")), "same")
        # `*` stays within one path part, as in GitHub's filter.
        self.assertEqual(decide(globs(), self.answer("sub/Cargo.lock")), "same")

    def test_unsure_answers(self):
        for answer in (None, [], self.answer("x", status="diverged"), self.answer("x", status="behind"),
                       {"status": "ahead"}, {"status": "ahead", "files": ["x"]},
                       self.answer(*[f"docs/n{i}.md" for i in range(300)])):
            with self.subTest(answer=str(answer)[:60]):
                with self.assertRaises(Unsure):
                    decide(globs(), answer)

    def test_a_long_list_with_a_site_input_is_still_sure(self):
        files = [f"docs/n{i}.md" for i in range(299)] + ["README.md"]
        self.assertEqual(decide(globs(), self.answer(*files)), "newer")


if __name__ == "__main__":
    unittest.main()
