"""The `site` job of CI starts without the output of an earlier run, which the Rust cache can bring back.

Provenance: our own workflow rule (CamCraftLabs#338, #860), checked on the text of ci.yml.
"""

import re
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml"


def job(name: str) -> str:
    """The text of one job, up to the next job."""
    text = WORKFLOW.read_text(encoding="utf-8")
    body = text[text.index(f"\n  {name}:\n") + 1 :]
    end = re.search(r"\n  [\w-]+:\n", body)
    return body[: end.start()] if end else body


class CiCleanTests(unittest.TestCase):
    def test_the_site_job_clears_both_folders_between_the_cache_and_the_build(self):
        site = job("site")
        order = [
            "uses: ./.github/actions/rust-cache",
            "rm -rf target/site target/pages",
            "sh scripts/site/build.sh target/site",
            "pages.py stage target/site target/pages",
        ]
        at = [site.find(step) for step in order]
        self.assertNotIn(-1, at, dict(zip(order, at)))
        self.assertEqual(at, sorted(at))


if __name__ == "__main__":
    unittest.main()
