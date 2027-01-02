"""Tests of the "Got suggestions?" button (CamCraftLabs#1256): suggest.py, and what glossary.js shares with the form.

Provenance: our own tests. glossary-test.mjs tests the button of the glossary page in a browser.
"""

import re
import sys
import unittest
from html import unescape
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_lib as dl  # noqa: E402
import sitelib as sl  # noqa: E402
import suggest  # noqa: E402

FORM = (dl.ROOT / ".github" / "ISSUE_TEMPLATE" / suggest.TEMPLATE).read_text(encoding="utf-8")
IDS = set(re.findall(r"^    id: (\w+)$", FORM, re.M))
HERE_DE = "docs/camcraft/de/work-origin"
COMMIT = "0123456789abcdef0123456789abcdef01234567"
PAGE = suggest.button(HERE_DE, "de", COMMIT) + sl.build_line(COMMIT)  # the button and the end of a page


class SuggestTests(unittest.TestCase):
    def test_the_link_names_fields_of_the_form_only(self):
        got = parse_qs(urlsplit(suggest.link(HERE_DE, "de")).query)
        self.assertEqual(got, {"template": [suggest.TEMPLATE], "title": ["translation feedback: German (de)"],
                               "language": ["German (de)"], "about": [f"page: {HERE_DE}/"]})
        self.assertLessEqual(set(got) - {"template", "title"}, IDS)
        self.assertNotIn("language", parse_qs(urlsplit(suggest.link("docs/glossary")).query))

    def test_the_script_of_the_glossary_uses_the_same_form(self):
        js = (HERE / "glossary.js").read_text(encoding="utf-8")
        block = re.search(r"Object\.entries\(\{(.*?)\}\)\.filter", js, re.S).group(1)
        names = set(re.findall(r"(?:^|[,{])\s*(\w+): ", block))
        self.assertEqual(names - {"template", "title"}, {"language", "about", "now", "native", "thanks", "marks"})
        self.assertLessEqual(names - {"template", "title"}, IDS)
        self.assertIn(f'template: "{suggest.TEMPLATE}"', block)
        self.assertIn(f"title: `{suggest.TITLE}", block)
        self.assertIn(f'title: "{suggest.TITLE}"', FORM)

    def test_every_language_of_the_guides_has_a_name(self):
        for lang in dl.LANGS:
            self.assertRegex(suggest.language(lang), rf"^[A-Z][a-z]+ \({lang}\)$")
        with self.assertRaises(dl.DocsError):
            suggest.language("xx")

    def test_a_button_that_is_missing_twice_or_for_another_page_is_found(self):
        good = PAGE
        self.assertIn("This page sends nothing", good)
        self.assertEqual(suggest.problems(HERE_DE, "de", good), [])
        for bad in ("", good * 2, good.replace(suggest.SAYS, ""), suggest.button(HERE_DE, "fr", COMMIT),
                    suggest.button("docs/camcraft/de/x", "de", COMMIT),
                    good.replace("https://github.com", "https://example.com")):
            self.assertTrue(suggest.problems(HERE_DE, "de", bad), bad)
        self.assertEqual(suggest.problems("docs", "", ""), [])
        self.assertEqual(len(suggest.problems("docs", "", good)), 1)

    def test_a_reader_can_say_that_a_translated_page_is_good(self):
        got = parse_qs(urlsplit(suggest.link(HERE_DE, "de", COMMIT)).query)
        self.assertEqual(got, {"template": [suggest.TEMPLATE], "title": ["translation feedback: German (de)"],
                               "text": ["page reviewed"], "language": ["German (de)"],
                               "about": [f"page: {HERE_DE}/ (version {COMMIT})"]})
        self.assertLessEqual(set(got) - {"template", "title"}, IDS)
        good = PAGE
        other = suggest.button("docs/camcraft/de/themes", "de", COMMIT)
        read, wrong = (suggest.READ_LINK.search(b).group(0) for b in (good, other))
        for bad in (good.replace(read, ""), good.replace(read, read * 2), good.replace(read, wrong),
                    good.replace(f"%20%28version%20{COMMIT}%29", ""), good.replace("page%20reviewed", "fine")):
            self.assertNotEqual(bad, good)
            self.assertEqual(len(suggest.problems(HERE_DE, "de", bad)), 1, bad)

    def test_the_version_is_the_build_commit_of_the_page(self):
        for version in ("deadbeef", COMMIT[:8], COMMIT[::-1]):
            bad = PAGE.replace(f"version%20{COMMIT}", f"version%20{version}")
            self.assertNotEqual(bad, PAGE)
            self.assertEqual(suggest.problems(HERE_DE, "de", bad),
                             [f'{HERE_DE}: "{suggest.READ_LABEL}" names another version than the build commit of the page'])
        self.assertEqual(len(suggest.problems(HERE_DE, "de", suggest.button(HERE_DE, "de", COMMIT))), 1)  # no build commit

    def test_the_contents_of_a_language_has_no_link_for_a_page_that_was_read(self):
        contents = suggest.button("docs/guide/de", "de", COMMIT)
        self.assertNotIn(suggest.READ_LABEL, contents)
        self.assertEqual(suggest.problems("docs/guide/de", "de", contents), [])

    def test_the_link_stays_a_link_in_html(self):
        href = re.search(r'href="([^"]*)"', suggest.button(HERE_DE, "de", COMMIT)).group(1)
        self.assertEqual(unescape(href), suggest.link(HERE_DE, "de"))
        self.assertNotRegex(href, r"&(?!amp;)")


if __name__ == "__main__":
    unittest.main()
