"""A deploy starts without the output of an earlier one, which the Rust cache can bring back (CamCraftLabs#338)."""

import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[2] / ".github/workflows/labs-site.yml"


class DeployCleanTests(unittest.TestCase):
    def test_a_job_with_the_rust_cache_clears_both_folders_before_the_build(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        pages = text[text.index("\n  pages:\n") :]
        order = [
            "uses: ./.github/actions/rust-cache",
            "rm -rf target/site target/pages",
            "sh scripts/site/build.sh target/site",
            "pages.py stage target/site target/pages",
        ]
        at = [pages.find(step) for step in order]
        self.assertNotIn(-1, at, dict(zip(order, at)))
        self.assertEqual(at, sorted(at))

    def test_no_other_job_restores_the_cache(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        self.assertNotIn("actions/rust-cache", text[: text.index("\n  pages:\n")])


if __name__ == "__main__":
    unittest.main()
