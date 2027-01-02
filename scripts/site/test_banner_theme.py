"""The line at the top of a page (sitelib.LINES) follows the theme on every page of the site (CamCraftLabs#1513).

Provenance: our own test, with the small cascade of test_docs_contrast.py. The same pages in a real browser, with
their own Auto / Light / Dark switch, are in banner-theme-test.mjs.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import sitelib as sl  # noqa: E402
from test_docs_contrast import computed, contrast, luminance, rules  # noqa: E402

MODES = {  # name: (system dark, data-theme on <html>, dark in the end)
    "light": (False, None, False), "system dark": (True, None, True), "chosen dark": (False, "dark", True),
    "chosen light on a dark system": (True, "light", False),
}
# A page with no theme of its own has data-labs-page; machinability and moldability have not.
PAGES = {"shared palette": {"data-labs-page": ""}, "own theme switch": {}}


def banner(css: str, dark: bool, theme: str | None, attrs: dict) -> dict:
    root = {"tag": "html", "lang": "en"} | attrs | ({"data-theme": theme} if theme else {})
    chain = [root, {"tag": "body"}, {"tag": "main"}, {"tag": "p", "class": "labs-banner"}]
    return computed(rules(css, dark), chain)[-1]


class BannerThemeTests(unittest.TestCase):
    def test_the_banner_is_dark_when_the_page_is_dark(self):
        css = sl.BANNER_CSS + (HERE / "topbar.css").read_text(encoding="utf-8")
        for page, attrs in PAGES.items():
            for mode, (system, theme, dark) in MODES.items():
                with self.subTest(page=page, mode=mode):
                    got = banner(css, system, theme, attrs)
                    self.assertEqual(luminance(got["background-color"]) < 0.2, dark, got["background-color"])
                    self.assertGreaterEqual(contrast(got["color"], got["background-color"]), 4.5)

    def test_without_the_top_bar_the_banner_is_light_and_readable(self):
        got = banner(sl.BANNER_CSS, True, None, {})
        self.assertEqual((got["background-color"], got["color"]), ("#fff4dc", "#1b1b1b"))


if __name__ == "__main__":
    unittest.main()
