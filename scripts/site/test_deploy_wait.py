"""The deploy waits on a page that holds the whole build commit (CamCraftLabs#1016)."""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
from test_home import build as build_home  # noqa: E402

WORKFLOW = HERE.parents[1] / ".github/workflows/labs-site.yml"
WAIT = re.compile(r'curl [^\n]*"\$\{?BASE\}?([^"]*)" \| grep -q "\$GITHUB_SHA"')
SHA = "0123456789abcdef0123456789abcdef01234567"


class DeployWaitTests(unittest.TestCase):
    def test_the_page_that_the_deploy_reads_shows_the_whole_commit(self):
        paths = WAIT.findall(WORKFLOW.read_text(encoding="utf-8"))
        self.assertEqual(len(paths), 1, "one wait step reads one page")
        pages = {"status/": bs.status_html([], "owner/labs", SHA)}
        self.assertIn(paths[0], pages, "the wait step must read a page that this test builds")
        self.assertIn(SHA, pages[paths[0]])

    def test_the_home_page_is_not_such_a_page(self):
        # It shows a short commit, so a wait on the root can never end (the fault of #1016).
        self.assertIsNone(re.search(r"\b[0-9a-f]{40}\b", build_home()))


if __name__ == "__main__":
    unittest.main()
