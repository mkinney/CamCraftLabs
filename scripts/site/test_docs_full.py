"""Tests of the full translated CamCraft guide on the Labs site (CamCraftLabs#1114): docs_full.py, docs_full_lib.py,
docs_full_check.py.

Provenance: our own tests, from the "Done means" of CamCraftLabs#1114 and the owner's rules for the previews in
CamCraftLabs#768 (banner first, "Suggest a change" last, noindex, no broken link).
"""

import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import sitelib as sl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
G = "docs/guide"
ORDER = [  # the sample in the order of CamCraft's site (weight, then name), then the user guide
    (("site", "_index.md"), 0), (("site", "guide/_index.md"), 1), (("site", "guide/model-to-machine.md"), 2),
    (("site", "guide/reference/glossary.md"), 3), (("site", "guide/set-up/_index.md"), 2),
    (("site", "guide/set-up/setups.md"), 3), (("site", "guide/set-up/tools.md"), 3),
    (("user-guide", "work-origin.md"), 0)]


def site(out: Path, root: Path) -> list[str]:
    """The docs part of a site: the pilots (docs_site.py), the style and the full guide from ROOT."""
    ds.build(out, COMMIT)
    (out / "site.css").write_text(sl.SITE_CSS)
    return df.build(out, COMMIT, root)


class SampleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.root, cls.out = Path(cls.tmp.name) / "root", Path(cls.tmp.name) / "out"
        sample.write(cls.root)
        cls.written = site(cls.out, cls.root)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def page(self, rel: str) -> str:
        return (self.out / rel / "index.html").read_text(encoding="utf-8")

    def test_the_addresses(self):
        self.assertEqual(sorted(self.written), sorted([
            G, f"{G}/de", f"{G}/ja", f"{G}/de/site", f"{G}/de/site/guide", f"{G}/de/site/guide/model-to-machine",
            f"{G}/de/site/guide/set-up", f"{G}/de/site/guide/set-up/setups", f"{G}/de/site/guide/set-up/tools",
            f"{G}/de/user-guide/work-origin", f"{G}/ja/site/guide", f"{G}/ja/site/guide/reference/glossary"]))

    def test_the_link_check_over_all_built_pages_passes(self):
        self.assertEqual(dc.check(self.out), [])
        self.assertEqual(dfc.check(self.out), [])

    def test_the_contents_follow_the_original(self):
        pages = fl.collect(self.root)
        fl.parse_all(pages, self.root)
        self.assertEqual(fl.order(pages), ORDER)
        toc = self.page(f"{G}/de")
        titles = re.findall(r'<li[^>]*><a href="[^"]*"[^>]*>([^<]+)</a>', toc)
        self.assertEqual(titles, ["CamCraft", "Handbuch", "Vom Modell zur Maschine", "guide/reference/glossary",
                                  "Den Auftrag einrichten", "Aufspannungen", "Werkzeuge und Werkzeugbibliotheken",
                                  "Wo der Werkstück-Nullpunkt liegt"])

    def test_the_start_page_names_each_language_in_its_own_language(self):
        start = self.page(G)
        self.assertIn('<a href="de/" hreflang="de" lang="de">Deutsch</a>', start)
        self.assertIn('<a href="ja/" hreflang="ja" lang="ja">日本語</a>', start)
        self.assertIn("partly translated: 7 of 8 pages", start)
        self.assertIn("partly translated: 2 of 8 pages", start)
        self.assertIn(f"/tree/{sample.SOURCE_COMMIT}", start)
        self.assertIn('<a href="guide/">', (self.out / "docs/index.html").read_text(encoding="utf-8"))

    def test_a_partial_language_shows_what_it_has_and_says_so(self):
        toc = self.page(f"{G}/ja")
        self.assertIn("<strong>Partly translated:</strong> 2 of 8 pages", toc)
        self.assertIn('<a href="site/guide/reference/glossary/">用語集</a>', toc)
        missing = re.findall(r'<li[^>]* lang="en"><a href="([^"]+)" hreflang="en">([^<]+)</a> <span class="en">'
                             r"\(English, not translated yet\)", toc)
        self.assertEqual(len(missing), 6)
        self.assertIn(("https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md",
                       "guide/set-up/tools"), missing)  # its place in CamCraft's docs, not a German title
        self.assertIn(("https://github.com/NeoTech/Camcraft/blob/main/site/content/_index.md", "start page"), missing)
        self.assertNotIn("Werkzeuge", toc)

    def test_each_page_has_its_title_once(self):
        for rel in self.written:
            self.assertEqual(self.page(rel).count("<h1"), 1, rel)
        self.assertIn('<h1 id="wo-der-werkstück-nullpunkt-liegt">', self.page(f"{G}/de/user-guide/work-origin"))
        self.assertIn("<h1>Aufspannungen</h1>", self.page(f"{G}/de/site/guide/set-up/setups"))

    def test_the_docs_page_says_how_much_each_language_has(self):
        docs = self.page("docs")
        for lang, name, n in (("de", "Deutsch", 7), ("ja", "日本語", 2)):
            self.assertIn(f'lang="{lang}">{name}</a><span class="docs-note" lang="en">{n} of 8 pages</span>', docs)
        self.assertNotIn("all pages", docs)

    def test_each_page_has_notice_english_original_commit_and_lang(self):
        for rel in (f"{G}/de/site/guide/set-up/tools", f"{G}/ja/site/guide", f"{G}/de/user-guide/work-origin"):
            lang = rel.split("/")[2]
            text = self.page(rel)
            self.assertIn(f'<html lang="{lang}">', text)
            notice = sample.NATIVE[lang][sample.projects.CAMCRAFT.notice]
            self.assertIn(f'<p class="docs-full-review" lang="{lang}">{notice}</p>', text)
            self.assertIn(f'<a href="https://github.com/NeoTech/Camcraft/tree/{sample.SOURCE_COMMIT}">', text)
            self.assertRegex(text, r'<a href="https://github.com/NeoTech/Camcraft/blob/main/[^"]+\.md" hreflang="en">'
                                   r"English original</a>")
            self.assertIn("not a page of the CamCraft project", text)
            self.assertIn('The CamCraft project: <a href="https://github.com/NeoTech/Camcraft">', text)
            self.assertEqual(text.count(notice), 1)  # out of the article: once, in the head

    def test_links_go_to_the_translation_or_the_english_page(self):
        guide = self.page(f"{G}/de/site/guide")
        self.assertIn('href="set-up/tools/"', guide)
        self.assertIn('href="set-up/setups/#work-offset"', guide)
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md"',
                      guide)  # no German page: English
        tools = self.page(f"{G}/de/site/guide/set-up/tools")
        self.assertIn('href="./#create-a-tool"', tools)
        self.assertIn('id="create-a-tool"', tools)
        self.assertIn('href="../../model-to-machine/"', tools)
        self.assertNotIn("icon", tools)
        self.assertIn('href="tools/"', self.page(f"{G}/de/site/guide/set-up"))
        origin = self.page(f"{G}/de/user-guide/work-origin")
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md"', origin)
        self.assertIn('href="../../site/guide/set-up/tools/#create-a-tool"', origin)  # into the other part
        self.assertIn("<blockquote>", origin)  # a quote of the text is not taken for the notice
        glossary = self.page(f"{G}/ja/site/guide/reference/glossary")
        self.assertIn("<blockquote>", glossary)
        self.assertIn('href="../../"', glossary)

    def test_pictures_link_to_the_original_and_are_not_shown(self):
        tools = self.page(f"{G}/de/site/guide/set-up/tools")
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/site/static/guide-pictures/tool-holder.svg"',
                      tools)
        self.assertNotIn("<img", tools)

    def test_previous_and_next_in_the_order_of_the_contents(self):
        setups = self.page(f"{G}/de/site/guide/set-up/setups")
        self.assertIn('<a rel="prev" href="../">‹ Den Auftrag einrichten</a>', setups)
        self.assertIn('<a rel="next" href="../tools/">Werkzeuge und Werkzeugbibliotheken ›</a>', setups)
        self.assertIn('<a href="../../../../">☰ Deutsch</a>', setups)
        home = self.page(f"{G}/de/site")
        self.assertNotIn('rel="prev"', home)
        self.assertNotIn('rel="next"', self.page(f"{G}/de/user-guide/work-origin"))

    def test_phone_fonts_and_no_script(self):
        css = (self.out / G / "guide.css").read_text(encoding="utf-8")
        self.assertIn("@media (max-width:40rem)", css)
        self.assertIn('html:lang(ja) body,.docs [lang="ja"]{font-family:"Hiragino Sans"', css)
        self.assertIn('"Noto Sans CJK JP"', css)
        self.assertIn('html:lang(zh-CN) body,.docs [lang="zh-CN"]{font-family:"PingFang SC"', css)
        for rel in self.written:
            text = self.page(rel)
            scripts = [f'src="../../{dl.SITE}/{dl.LANG_SCRIPT}"'] if rel == G else []  # the start page: CamCraftLabs#1336
            self.assertEqual(re.findall(r"<script ([^>]*)>", text), scripts)
            self.assertIn('<meta name="viewport" content="width=device-width, initial-scale=1">', text)
            self.assertIn("guide.css", text)

    def test_the_place_for_1108(self):
        try:
            df.EXTRAS.append(lambda pg, same: f'<p class="x1108">{pg.lang}:{",".join(p.lang for p in same)}</p>')
            out = Path(self.tmp.name) / "out1108"
            site(out, self.root)
        finally:
            df.EXTRAS.clear()
        text = (out / G / "de/site/guide/index.html").read_text(encoding="utf-8")
        self.assertRegex(text, r'<div class="docs-full-head">.*<p class="x1108">de:de,ja</p></div>')


class RefusalTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def build(self) -> list[str]:
        return df.build(self.root / "out", COMMIT, self.root)

    def one(self, text: str, lang: str = "de", part: str = "site", path: str = "a.md") -> None:
        if lang in sample.NATIVE:
            sample.write_memory(self.root, lang)
        f = self.root / fl.SOURCE / lang / part / lang / path
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(text, encoding="utf-8")

    def test_no_pages_no_guide(self):
        self.assertEqual(self.build(), [])
        self.assertFalse((self.root / "out" / G).exists())

    def test_a_page_without_banner_fails(self):
        self.one(sample.page("de", "site", "a.md", "Text.\n").replace("> **In Arbeit.**", "**In Arbeit.**", 1))
        with self.assertRaisesRegex(dl.DocsError, "banner"):
            self.build()

    def test_a_banner_to_another_page_fails(self):
        self.one(sample.page("de", "site", "b.md", "Text.\n"))
        with self.assertRaisesRegex(dl.DocsError, "banner"):
            self.build()

    def test_a_footer_for_another_page_or_language_or_without_commit_fails(self):
        for bad in (sample.page("de", "site", "b.md", "Text.\n").replace("b.md", "a.md", 1),  # the banner only
                    sample.page("ja", "site", "a.md", "Text.\n"),
                    sample.page("de", "site", "a.md", "Text.\n", commit="main")):
            self.one(bad)
            with self.assertRaises(dl.DocsError):
                self.build()

    def test_an_unknown_language_or_folder_fails(self):
        self.one(sample.page("de", "site", "a.md", "Text.\n"), lang="xx")
        with self.assertRaisesRegex(dl.DocsError, "no language name for xx"):
            self.build()
        shutil.rmtree(self.root / fl.SOURCE / "xx")
        self.one(sample.page("de", "site", "a.md", "Text.\n"), part="other")
        with self.assertRaisesRegex(dl.DocsError, "not a part of the guide"):
            self.build()

    def test_a_reviewed_page_has_no_notice_and_keeps_its_quote(self):
        sample.write(self.root, {("de", "user-guide", "a.md"): "# A\n\nText.\n",
                                 ("de", "user-guide", "b.md"): "# B\n\nText.\n"})
        self.one(sample.page("de", "user-guide", "c.md", "# C\n\n> Ein Zitat.\n\nText.\n", notice=False),
                 part="user-guide", path="c.md")
        self.build()
        c = (self.root / "out" / G / "de/user-guide/c/index.html").read_text(encoding="utf-8")
        self.assertNotIn("docs-full-review", c)
        self.assertIn("<blockquote>\n<p>Ein Zitat.</p>", c)

    def html(self, rel: str) -> str:
        return (self.root / "out" / G / rel / "index.html").read_text(encoding="utf-8")

    def test_a_quote_at_the_start_of_a_page_in_a_reviewed_language_stays(self):
        self.one(sample.page("de", "user-guide", "a.md", "# A\n\n> Achtung: Spindel aus.\n\nText.\n", notice=False),
                 part="user-guide", path="a.md")
        self.one(sample.page("de", "user-guide", "b.md", "# B\n\nText.\n", notice=False),
                 part="user-guide", path="b.md")
        self.build()
        self.assertIn("<blockquote>\n<p>Achtung: Spindel aus.</p>", self.html("de/user-guide/a"))
        self.assertNotIn("docs-full-review", self.html("de/user-guide/a"))
        for rel in ("", "de"):  # no page has the notice: nothing calls the language unreviewed
            self.assertNotIn("No native speaker has reviewed it", self.html(rel))
            self.assertIn("A page that no native speaker has reviewed says so at its start.", self.html(rel))

    def test_a_language_that_is_partly_reviewed_says_how_much(self):
        sample.write(self.root, {("de", "user-guide", n): "# T\n\nText.\n" for n in ("a.md", "b.md")})
        self.one(sample.page("de", "user-guide", "c.md", "# C\n\nText.\n", notice=False),
                 part="user-guide", path="c.md")
        self.build()
        self.assertIn("2 of 3 pages are not reviewed yet.", self.html("de"))

    def test_the_notice_of_a_language_with_one_page_is_the_one_of_the_memory(self):
        self.assertEqual(fl.NOTICE_EN, sample.projects.CAMCRAFT.notice)
        notice = sample.NATIVE["de"][fl.NOTICE_EN]
        sample.write(self.root, {("de", "user-guide", "a.md"): "# A\n\nText.\n"})
        self.build()
        self.assertIn(f'<p class="docs-full-review" lang="de">{notice}</p>', self.html("de/user-guide/a"))
        self.assertIn("No native speaker has reviewed it.", self.html("de"))

    def test_a_relative_link_to_a_page_that_no_language_has_goes_to_the_english_file(self):
        body = ("[a](../../operations/operations-2d/#typed-text) [b](../../operations/) [c](../../../app)\n\n"
                "![d](../../../images/x.png)\n")
        sample.write(self.root, {("de", "site", "guide/set-up/setups.md"): body,
                                 ("de", "site", "guide/operations/operations-3d.md"): "Text.\n"})
        self.build()
        text, blob = self.html("de/site/guide/set-up/setups"), "https://github.com/NeoTech/Camcraft/blob/main/site/"
        for target in ("content/guide/operations/operations-2d.md#typed-text", "content/guide/operations/_index.md",
                       "content/app.md", "static/images/x.png"):
            self.assertIn(f'href="{blob}{target}"', text)

    def test_a_guide_without_the_website_is_not_all_pages(self):
        sample.write(self.root, {("de", "user-guide", "a.md"): "# A\n\nText.\n",
                                 ("de", "user-guide", "b.md"): "# B\n\nText.\n",
                                 ("ja", "user-guide", "a.md"): "# あ\n\nText.\n"})
        site(self.root / "out", self.root)
        docs = (self.root / "out/docs/index.html").read_text(encoding="utf-8")
        for note in ("2 pages, nothing of the website yet", "1 of 2 pages, nothing of the website yet"):
            self.assertIn(f'</a><span class="docs-note" lang="en">{note}</span>', docs)
        for text in (docs, self.html(""), self.html("de")):
            self.assertNotIn("all pages", text)
            self.assertNotIn("All 2 pages", text)

    def test_the_output_check_finds_what_a_page_lacks(self):
        sample.write(self.root)
        out = self.root / "out"
        site(out, self.root)
        f = out / G / "de/site/guide/index.html"
        good = f.read_text(encoding="utf-8")
        for old, new, what in (
                ('class="docs-full-source"', 'class="x"', "English original"),
                ("not a page of the CamCraft project", "a page", "not a page of the CamCraft project"),
                ('<html lang="de">', '<html lang="ja">', "lang"),
                ("<article>\n", "<article>\n<h1>Handbuch</h1>\n", "titles"),
                ("guide%2F_index.md", "guide%2Fother.md", "Suggest a change"),
                ("<article>\n", "<article>\n<p>**Fett** &lt;div&gt;</p>\n", "3 mark(s) shown as text: **, <div"),
                ('<nav class="docs-pager"', '<nav class="x"', "previous and next")):
            f.write_text(good.replace(old, new), encoding="utf-8")
            errs = dfc.check(out)
            self.assertTrue(any(what in e for e in errs), (what, errs))
        f.write_text(good, encoding="utf-8")
        self.assertEqual(dfc.check(out), [])


class PilotPagesTests(unittest.TestCase):
    """The committed pilot pages (CamCraft's user guide, 7 languages), put in the layout of pilot/docs-full."""

    def test_the_pilot_pages_build_and_pass_both_checks(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, out = Path(tmp) / "root", Path(tmp) / "out"
            src = dl.ROOT / dl.CAMCRAFT.pages
            for lang in (d for d in src.iterdir() if d.is_dir()):
                shutil.copytree(lang, root / fl.SOURCE / lang.name / "user-guide" / lang.name)
            shutil.copytree(dl.ROOT / dl.CAMCRAFT.memory, root / fl.MEMORY)
            written = site(out, root)
            self.assertEqual(len(written), 1 + 7 + 7 * 8)
            self.assertEqual(dc.check(out), [])
            self.assertEqual(dfc.check(out), [])
            zh = (out / G / "zh-CN/user-guide/work-origin/index.html").read_text(encoding="utf-8")
            self.assertIn('<p class="docs-full-review" lang="zh-CN">', zh)
            for rel in written:
                text = (out / rel / "index.html").read_text(encoding="utf-8")
                self.assertEqual(text.count("<h1"), 1, rel)

    def test_a_missing_page_is_not_named_in_another_language(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, out = Path(tmp) / "root", Path(tmp) / "out"
            for lang in ("zh-CN", "sv"):
                shutil.copytree(dl.ROOT / dl.CAMCRAFT.pages / lang, root / fl.SOURCE / lang / "user-guide" / lang)
            shutil.copytree(dl.ROOT / dl.CAMCRAFT.memory, root / fl.MEMORY)
            (root / fl.SOURCE / "sv/user-guide/sv/themes.md").unlink()
            site(out, root)
            toc = (out / G / "sv/index.html").read_text(encoding="utf-8")
            self.assertRegex(toc, r'<li lang="en"><a href="[^"]*/docs/user-guide/themes\.md" hreflang="en">themes</a>')
            self.assertNotIn("制作主题", toc)


if __name__ == "__main__":
    unittest.main()
