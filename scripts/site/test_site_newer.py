"""Tests of scripts/site/site_newer.py (CamCraftLabs#860, review of PR #875).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own tests; no network.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from site_newer import Unsure, changed_files, decide, push_paths  # noqa: E402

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
                       {"status": "ahead"}, {"status": "ahead", "files": ["x"]}):
            with self.subTest(answer=str(answer)[:60]):
                with self.assertRaises(Unsure):
                    decide(globs(), answer)

    def test_a_long_list_with_a_site_input_is_still_sure(self):
        files = [f"docs/n{i}.md" for i in range(299)] + ["README.md"]
        self.assertEqual(decide(globs(), self.answer(*files)), "newer")


def tree(files: dict[str, str], truncated: object = False) -> dict:
    """GitHub's recursive tree answer: a folder entry, then path to object id."""
    entries = [{"path": "docs", "mode": "040000", "type": "tree", "sha": str(sorted(files.items()))}]
    entries += [{"path": p, "mode": "100644", "type": "blob", "sha": s} for p, s in files.items()]
    return {"truncated": truncated, "tree": entries}


class CutComparison(unittest.TestCase):
    """CamCraftLabs#1148: GitHub lists at most 300 files of a comparison."""

    CUT = {"status": "ahead", "files": [{"filename": f"docs/n{i}.md"} for i in range(300)]}
    OLD = {"README.md": "1", "docs/a.md": "1"}

    def test_a_full_list_without_a_site_input_asks_for_the_trees(self):
        self.assertEqual(decide(globs(), self.CUT), "cut")
        short = {"status": "ahead", "files": self.CUT["files"][:299]}
        self.assertEqual(decide(globs(), short), "same")

    def test_the_trees_give_the_changed_files(self):
        new = {"docs/a.md": "2", "docs/b.md": "1", "docs/old-readme.md": "1"}
        self.assertEqual(changed_files(tree(self.OLD), tree(new)),
                         ["README.md", "docs/a.md", "docs/b.md", "docs/old-readme.md"])
        self.assertEqual(changed_files(tree(self.OLD), tree(self.OLD)), [])

    def test_a_new_file_mode_is_a_change(self):
        new = tree(self.OLD)
        new["tree"][1]["mode"] = "100755"
        self.assertEqual(changed_files(tree(self.OLD), new), ["README.md"])

    def test_the_trees_decide(self):
        for name, new, want in (("docs only", {**self.OLD, "docs/b.md": "1"}, "same"),
                                ("site file changed", {**self.OLD, "README.md": "2"}, "newer"),
                                ("site file added", {**self.OLD, "crates/mold/src/x.rs": "1"}, "newer"),
                                ("site file removed", {"docs/a.md": "1"}, "newer")):
            with self.subTest(name):
                self.assertEqual(decide(globs(), self.CUT, (tree(self.OLD), tree(new))), want)

    def test_unsure_trees(self):
        good = tree(self.OLD)
        for bad in (None, {}, {"tree": good["tree"]}, tree(self.OLD, truncated=True), tree({}),
                    {"truncated": False, "tree": ["x"]}, {"truncated": False, "tree": [{"path": "README.md"}]}):
            for pair in ((good, bad), (bad, good)):
                with self.subTest(bad=str(bad)[:60]):
                    with self.assertRaises(Unsure):
                        decide(globs(), self.CUT, pair)


if __name__ == "__main__":
    unittest.main()
