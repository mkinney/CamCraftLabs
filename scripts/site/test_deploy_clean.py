"""A job starts without the site output of an earlier one, which the Rust cache brings back (CamCraftLabs#338)."""

import re
import unittest
from pathlib import Path

GITHUB = Path(__file__).resolve().parents[2] / ".github"
ACTION = GITHUB / "actions/rust-cache/action.yml"
CLEAR = "rm -rf target/site target/pages"
CACHE = "uses: ./.github/actions/rust-cache"
STAGE = "pages.py stage target/site target/pages"


class DeployCleanTests(unittest.TestCase):
    def test_the_cache_action_clears_both_folders_after_the_restore(self):
        text = ACTION.read_text(encoding="utf-8")
        self.assertIn(CLEAR, text)
        self.assertLess(text.index("uses: actions/cache/restore@"), text.index(CLEAR))

    def test_each_job_that_stages_the_site_restores_the_cache_first(self):
        found = 0
        for path in sorted((GITHUB / "workflows").glob("*.yml")):
            for job in re.split(r"\n(?=  [\w-]+:\n)", path.read_text(encoding="utf-8")):
                if STAGE in job and CACHE in job:
                    found += 1
                    self.assertLess(job.index(CACHE), job.index(STAGE), path.name)
        self.assertGreaterEqual(found, 2, "the deploy and the CI check stage the site")


if __name__ == "__main__":
    unittest.main()
