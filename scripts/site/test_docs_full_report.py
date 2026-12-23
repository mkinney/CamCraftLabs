"""Tests of the language switch, "Report a wrong translation" and the reviewers' table of the full guide, /docs/guide/
(CamCraftLabs#1108): docs_report.py in docs_full.py, and what docs_full_check.py says about them.

Provenance: our own tests, on the sample of docs_full_sample.py.
"""

import json
import re
import sys
import tempfile
import unittest
from html import unescape
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "workflows"))

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_site as ds  # noqa: E402
import site_newer  # noqa: E402
from test_docs_report import issue  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
G = "docs/guide"
TOOLS = f"{G}/de/site/guide/set-up/tools"
# English text -> (German text in the memory, reviewed): segments of the sample's guide/set-up/tools.md
MEMORY = {
    "Tools and tool libraries": ("Werkzeuge und Werkzeugbibliotheken", "yes"),
    "Create a tool": ("Ein Werkzeug anlegen", "no"),
    'Open {{ <icon name="tools" /> }} **Tools**. See [above](#create-a-tool).':
        ('Öffnen Sie {{ <icon name="tools" /> }} **Tools**. Siehe [oben](#create-a-tool).', "no"),
}


def reported(html: str) -> list[dict]:
    """The filled-in fields of each flag."""
    return [{k: v[0] for k, v in parse_qs(urlsplit(unescape(u)).query).items()}
            for page, u in dc.REPORT.findall(html) if not page]


class GuideReportTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.out, root = Path(cls.tmp.name) / "out", Path(cls.tmp.name) / "root"
        sample.write(root)
        with (root / fl.MEMORY / "de" / "guide--set-up--tools.jsonl").open("w", encoding="utf-8") as fh:
            fh.writelines(json.dumps({"source": s, "text": t, "reviewed": r}) + "\n" for s, (t, r) in MEMORY.items())
        gh = Path(cls.tmp.name) / "gh.json"
        website = {**issue(21, "de"), "body": issue(21, "de")["body"].replace("docs/user-guide/", "site/content/guide/")}
        gh.write_text(json.dumps({"issues": [website, issue(20, "de"), issue(22, "ja", state="CLOSED")]}))
        ds.build(cls.out, COMMIT, gh=gh)
        (cls.out / "site.css").write_text("")
        cls.written = df.build(cls.out, COMMIT, root, gh)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def html(self, site: str) -> str:
        return (self.out / site / "index.html").read_text(encoding="utf-8")

    def test_each_page_has_the_switch_and_the_link_beside_its_notice(self):
        for site in (w for w in self.written if w.count("/") > 2):
            with self.subTest(site=site):
                html, lang = self.html(site), site.split("/")[2]
                nav = dc.SWITCH.search(html).group(1)
                self.assertIn(f'<strong lang="{lang}" aria-current="page">', nav)
                self.assertRegex(nav, r'<a href="https://github\.com/NeoTech/Camcraft/blob/main/[^"]+" hreflang="en"')
                self.assertRegex(html, r'<p class="docs-full-review"[^>]*>[^<]*</p><p><a class="docs-report-page"')
        self.assertIn('<a href="../../../ja/site/guide/" hreflang="ja" lang="ja">', self.html(f"{G}/de/site/guide"))
        self.assertNotIn('hreflang="ja"', dc.SWITCH.search(self.html(TOOLS)).group(1))  # there is no such page

    def test_a_flag_has_the_page_of_its_part_and_the_segment(self):
        html = self.html(TOOLS)
        got = reported(html)
        self.assertEqual([f["segment"] for f in got], [dr.key(s) for s in MEMORY])  # also the text with an icon
        self.assertEqual({f["page"] for f in got}, {"camcraft: site/content/guide/set-up/tools.md"})
        self.assertRegex(html, r'<div class="docs-heading"><h1>Werkzeuge und Werkzeugbibliotheken</h1><a class="docs-report" [^>]*>⚑</a></div>')

    def test_the_review_page_has_the_guide(self):
        html = self.html(dr.REVIEW)
        guide = html[html.index('<h2 id="guide">'):]
        self.assertIn('<a href="../guide/de/" lang="de" hreflang="de">Deutsch</a> (de)</td><td class="al-right">7</td>', guide)
        self.assertRegex(guide, r'<td class="al-right">1 of \d+</td>')
        both = f'2 (<a href="{dl.LABS}/issues/20">#20</a> <a href="{dl.LABS}/issues/21">#21</a>)'
        self.assertIn(f"<td>{both}</td>", guide)
        pilot = html[html.index('<h2 id="camcraft">'):html.index('<h2 id="solidcraft">')]
        self.assertIn(f'<td>1 (<a href="{dl.LABS}/issues/20">#20</a>)</td>', pilot)  # not the page of the website
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])

    def test_the_check_finds_a_lost_switch_or_a_wrong_link(self):
        page = self.out / TOOLS / "index.html"
        good = page.read_text(encoding="utf-8")
        self.addCleanup(page.write_text, good, encoding="utf-8")
        flag = re.search(r'<a class="docs-report" .*?</a>', good).group(0)
        for what, bad in (("no language switch", good.replace("docs-langs", "x")),
                          ("not one link", good.replace("docs-report-page", "x")),
                          ("a report link that is not for", good.replace(flag, flag.replace("tools.md", "setups.md"))),
                          ("a report link that is not for", good.replace(flag, flag.replace("language=de", "language=ja"))),
                          ("a report link that is not for", good.replace(flag, flag.replace("&amp;segment=", "&amp;x=1&amp;segment=")))):
            with self.subTest(what=what):
                self.assertNotEqual(bad, good)
                page.write_text(bad, encoding="utf-8")
                self.assertTrue(any(what in e for e in dfc.check(self.out)))


class LanguageNameTests(unittest.TestCase):
    def test_a_report_has_the_language_of_the_page_not_the_one_of_the_tool(self):
        pg = fl.FullPage("pt-BR", "site", "a.md", "")
        self.assertEqual(parse_qs(urlsplit(unescape(re.search('href="([^"]*)"', dr.page_link(pg)).group(1))).query)["language"],
                         ["pt-BR"])
        found = [("camcraft", "site/content/a.md", lang, n) for n, lang in enumerate(("pt-BR", "pt-PT", "pt", "no"), 1)]
        self.assertEqual([dr.reports_of(found, fl.PARTS.values(), lang) for lang in ("pt-BR", "pt-PT", "nb", "de")],
                         [[1, 3], [2, 3], [4], []])

    def test_the_site_and_the_tool_have_the_same_names(self):
        self.assertEqual({lang: dl.tool_tag(lang) for lang in dl.LANGS if dl.tool_tag(lang) != lang}, dr.report.TAGS)


class DeployTests(unittest.TestCase):
    def test_a_change_of_what_the_docs_are_made_of_deploys_the_site(self):
        globs = site_newer.push_paths((dl.ROOT / ".github/workflows/labs-site.yml").read_text(encoding="utf-8"))
        for name in ("tools/docs-i18n/report.d/de.txt", "tools/docs-i18n/segment.py", "pilot/docs-i18n/memory/de/a.jsonl",
                     "pilot/scbook/memory/de/a.jsonl", "pilot/docs-full/de/site/de/_index.md"):
            with self.subTest(name=name):
                self.assertEqual(site_newer.decide(globs, {"status": "ahead", "files": [{"filename": name}]}), "newer")


if __name__ == "__main__":
    unittest.main()
