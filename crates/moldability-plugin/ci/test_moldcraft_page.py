"""Tests of the Moldability/MoldCraft page's recipe and its geometric claims (CamCraftLabs#959).

Provenance: our own tests. The facts the page states are ours: the install approvals and the
design save follow SolidCraft v0.68.0's docs/plugins.md and the CLI's own usage, and the window's
faces are those of tools/mold-parts/undercut.json.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PAGE = ROOT / "docs" / "moldability-moldcraft.md"


def recipe(text: str) -> str:
    """The headless recipe block: the sh block after 'Headless, with the two release zips'."""
    found = re.search(r"Headless, with the two release zips[^\n]*\n\n```sh\n(.*?)```", text, re.S)
    assert found, "the page has no headless recipe"
    return found.group(1)


def commands(block: str) -> list[str]:
    """The solidcraft-cli command lines of the recipe, continuations joined into one line each."""
    joined: list[str] = []
    for line in block.splitlines():
        if joined and joined[-1].endswith("\\"):
            joined[-1] = joined[-1][:-1] + " " + line.strip()
        else:
            joined.append(line)
    return [line for line in joined if line.startswith("solidcraft-cli")]


def flat(text: str) -> str:
    return " ".join(text.split())


class ApprovalsKept(unittest.TestCase):
    def setUp(self):
        self.text = PAGE.read_text(encoding="utf-8")
        self.block = recipe(self.text)

    def test_the_approving_installs_keep_the_approvals(self):
        installs = [c for c in commands(self.block)
                    if "plugin.install" in c and '"approval":"' in c]
        self.assertEqual(len(installs), 2, "both plugins are installed with their approvals")
        for command in installs:
            self.assertIn("--keep-plugin-approvals", command)

    def test_every_run_keeps_the_approvals(self):
        runs = [c for c in commands(self.block) if "plugin.run" in c]
        self.assertGreaterEqual(len(runs), 2)
        for command in runs:
            self.assertIn("--keep-plugin-approvals", command)

    def test_the_page_says_where_the_approval_hashes_come_from(self):
        block = flat(self.block)
        self.assertRegex(block, r"dry_run.*`approval`.*`archive`")
        self.assertRegex(block, r"[Kk]eep the `approval`.*mold-approval and craft-approval")
        self.assertLess(self.block.index("mold-approval"),
                        self.block.index("MOLD=$(cat mold-approval)"),
                        "the hashes are explained before the files are read")


class RecipeCompleteness(unittest.TestCase):
    def test_fix_draft_is_run_and_its_design_saved(self):
        block = recipe(PAGE.read_text(encoding="utf-8"))
        self.assertIn('"entry":"fix-draft"', block)
        fixes = [c for c in commands(block) if '"entry":"fix-draft"' in c]
        self.assertEqual(len(fixes), 1)
        self.assertIn("--save", fixes[0])

    def test_the_fixed_design_is_rechecked_and_built(self):
        block = recipe(PAGE.read_text(encoding="utf-8"))
        self.assertIn('"entry":"fix-draft"', block)
        cmds = commands(block)
        done = next(c for c in cmds if '"entry":"fix-draft"' in c)
        name = re.search(r"--save (\S+)", done).group(1)
        rest = cmds[cmds.index(done) + 1:]
        self.assertTrue(any(f"--in {name}" in c and '"entry":"check"' in c for c in rest),
                        "the saved design is checked again")
        self.assertTrue(any(f"--in {name}" in c and "solidcraft-mold" in c
                            and '"entry":"injection-mold"' in c for c in rest),
                        "MoldCraft builds from the saved design")


class PartingConversion(unittest.TestCase):
    def test_the_mapping_converts_the_coordinate(self):
        text = PAGE.read_text(encoding="utf-8")
        row = next(line for line in text.splitlines() if line.startswith("| parting,"))
        row = flat(row)
        self.assertRegex(row, r"minus the part's lowest point along the pull")
        self.assertRegex(row, r"z 10 with the plane at z 15 takes 5, not 15")
        self.assertRegex(row, r"untested")

    def test_the_app_instructions_qualify_the_height(self):
        text = PAGE.read_text(encoding="utf-8")
        step = re.search(r"4\. On the \*\*Mold\*\* tab.*?undercuts left\.", text, re.S)
        self.assertIsNotNone(step, "the page has no step 4")
        self.assertIn("base", step.group(0))


class TunnelFaces(unittest.TestCase):
    def test_the_window_faces_are_described_as_the_fixture_makes_them(self):
        text = PAGE.read_text(encoding="utf-8")
        self.assertNotIn("four side faces run parallel", text)
        para = re.search(r"\*\*The undercut\.\*\*(.*?)\*\*The draft\.\*\*", text, re.S)
        self.assertIsNotNone(para, "the page has no undercut paragraph")
        para = flat(para.group(1))
        self.assertRegex(para, r"vertical ones \(normals ±X\) run parallel to the pull")
        self.assertRegex(para, r"top and bottom ones \(normals ±Z\) face across")
        self.assertRegex(para, r"cannot release the window")


if __name__ == "__main__":
    unittest.main()
