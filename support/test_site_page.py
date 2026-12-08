"""Tests of the evaluation-site form of the support page (CamCraftLabs#39, CamCraftLabs#88). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import supportlib as sl

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")


class SitePageTests(unittest.TestCase):
    def test_site_form_has_banner_commit_and_the_safety_notice(self):
        html = build_page.build([], POSTS, {}, COMMIT, site_commit="abc1234")
        self.assertIn("Labs evaluation build - not a released tool", html)
        self.assertIn("Build commit: <code>abc1234</code>", html)
        self.assertIn("A tier is not a safety certificate", html)
        self.assertIn('<a href="../">All tools</a>', html)
        self.assertEqual([], build_page.missing_names(html, POSTS))

    def test_site_form_has_no_inline_script_or_style(self):
        html = build_page.build([], POSTS, {}, COMMIT, site_commit="abc1234")
        self.assertNotIn("<style>", html)
        self.assertNotIn("unsafe-inline", html)
        self.assertNotIn('style="', html)
        self.assertEqual(re.findall(r"<script\b[^>]*>(.*?)</script>", html, re.S), [""])
        self.assertIn('<script src="filter.js"></script>', html)
        self.assertIn("script-src 'self'", html)

    def test_local_form_is_unchanged(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertNotIn("labs-banner", html)
        self.assertIn("script-src 'unsafe-inline'", html)
        self.assertIn("function filt()", html)

    def test_site_files_hold_the_style_and_both_filters(self):
        files = build_page.site_files()
        self.assertIn("labs-banner", files["style.css"])
        self.assertIn("function filt()", files["filter.js"])
        self.assertIn("function mfilt()", files["filter.js"])

    def test_cli_site_needs_a_commit_and_writes_three_files(self):
        script = str(Path(build_page.__file__))
        with tempfile.TemporaryDirectory() as t:
            r = subprocess.run([sys.executable, "-I", script, "--site", t], capture_output=True, text=True)
            self.assertEqual(r.returncode, 2, r.stderr)
            r = subprocess.run([sys.executable, "-I", script, "--site", t, "--commit", "abc1234"],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(sorted(p.name for p in Path(t).iterdir()), ["filter.js", "index.html", "style.css"])


if __name__ == "__main__":
    unittest.main()
