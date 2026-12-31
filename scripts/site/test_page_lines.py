"""What each page of the site says about itself is true (CamCraftLabs#1614). Provenance: our own tests.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import home  # noqa: E402
import sitelib as sl  # noqa: E402
import tool_registry  # noqa: E402


class PageLineTests(unittest.TestCase):
    def test_every_web_tool_of_this_repository_says_to_check_its_results(self):
        tools = [t["id"] for t in tool_registry.load()["tool"] if t.get("web") and t["id"] not in tool_registry.taken()]
        self.assertIn("nclint-web", tools)
        for tool in tools:
            with self.subTest(tool=tool):
                self.assertTrue(sl.LINES[tool].endswith(sl.CHECK) or sl.OWN_WORDS.get(tool))

    def test_a_line_calls_released_only_a_plugin_that_is_published(self):
        published = {f"https://github.com/{repo}/releases/latest" for repo in home.plugin_repos()}
        for here, line in sl.LINES.items():
            with self.subTest(page=here):
                links = re.findall(r'href="([^"]+)"', line)
                self.assertEqual(bool(links), "is released" in line)
                self.assertLessEqual(set(links), published)

    def test_no_line_has_a_version_that_gets_old(self):
        for here, line in sl.LINES.items():
            self.assertNotRegex(line, r"[0-9]", here)

    def test_a_folder_takes_the_nearest_entry_and_never_the_home_page(self):
        for here, want in (("", ""), ("machinability", "machinability"), ("docs/guide/de", "docs"),
                           ("machinability/examples", "machinability/examples"), ("new", None), ("new/docs", None),
                           ("plugins/new", None), ("support/new", None)):
            self.assertEqual(sl.folder_of(here), want, here)


if __name__ == "__main__":
    unittest.main()
