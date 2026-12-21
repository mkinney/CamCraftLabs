"""Tests of the translated docs previews of the Labs site (CamCraftLabs#768): docs_site.py, docs_md.py, docs_check.py.

Provenance: our own tests. The owner's rules: a work-in-progress banner first on each page, a "Suggest a change"
footer last, robots noindex, a canonical link to the official page, no broken internal link, everything escaped.
"""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path
from urllib.parse import quote

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import check_site as cs  # noqa: E402
import docs_check as dc  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402
import docs_site as ds  # noqa: E402
import sitelib as sl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
LANGS = ("zh-CN", "de", "fr")  # both pilots
CAMCRAFT_LANGS = LANGS + ("ro",) + ("ja",)  # the user guide also in Romanian and Japanese (CamCraftLabs#883, #922)
CAMCRAFT_PAGES = ("agie-wire-edm", "brother-hs70a-first-test", "contour-whole-model", "solidcraft-camcraft-mcp",
                  "start-options", "themes", "vendor-fixtures", "work-origin")
SOLIDCRAFT_PAGES = ("introduction", "guide/getting-started", "guide/design-approach", "guide/parameters")


def built(out: Path) -> None:
    ds.build(out, COMMIT)
    (out / "site.css").write_text(sl.SITE_CSS)  # build_site.py writes it in a real build
    # The two pages that check_site.py needs before it accepts a site; build.sh makes the real ones.
    for site in (out, out / "nclint-web"):
        site.mkdir(exist_ok=True)
        (site / "index.html").write_text(f"<p>{cs.BANNER}</p>\n<p>Build commit: <code>{COMMIT}</code></p>\n")


class PilotSiteTests(unittest.TestCase):
    """The site built from the committed pilot pages."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.out = Path(cls.tmp.name)
        built(cls.out)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def page(self, site: str) -> str:
        return (self.out / site / "index.html").read_text(encoding="utf-8")

    def translated(self):
        for lang in CAMCRAFT_LANGS:
            for name in CAMCRAFT_PAGES:
                yield "camcraft", lang, name, dl.CAMCRAFT.official(name + ".md")
        for lang in LANGS:
            for name in SOLIDCRAFT_PAGES:
                yield "solidcraft", lang, name, dl.SOLIDCRAFT.official(name + ".md")

    def test_the_addresses(self):
        got = sorted(p.parent.relative_to(self.out).as_posix() for p in (self.out / "docs").rglob("index.html"))
        want = ["docs", "docs/camcraft", "docs/solidcraft", "docs/solidcraft/licence"]
        want += [f"docs/camcraft/{lang}" for lang in CAMCRAFT_LANGS] + [f"docs/solidcraft/{lang}" for lang in LANGS]
        want += [f"docs/{p}/{lang}/{name}" for p, lang, name, _ in self.translated()]
        self.assertEqual(got, sorted(want))
        self.assertEqual(len(list(self.translated())), 52)

    def test_the_output_check_passes(self):
        self.assertEqual(dc.check(self.out), [])

    def test_each_page_starts_with_the_banner_to_the_same_official_page(self):
        for project, lang, name, official in self.translated():
            with self.subTest(page=f"{project}/{lang}/{name}"):
                html = self.page(f"docs/{project}/{lang}/{name}")
                main = html[html.index('<main class="docs">\n') + 20:]
                self.assertTrue(main.startswith('<div class="docs-wip" role="note">'))
                banner = main[: main.index("</div>")]
                self.assertIn(f'<p lang="{lang}">', banner)
                self.assertIn('<p lang="en"><strong>Work in progress.</strong>', banner)
                self.assertEqual(banner.count(f'href="{official}"'), 2)

    def test_each_page_ends_with_suggest_a_change_to_labs(self):
        for project, lang, name, _ in self.translated():
            with self.subTest(page=f"{project}/{lang}/{name}"):
                html = self.page(f"docs/{project}/{lang}/{name}")
                foot = re.search(r'<footer class="docs-suggest"><p>(.*)</p></footer>\n</main>', html)
                self.assertIsNotNone(foot)
                links = re.findall(r'href="([^"]*)"', foot.group(1))
                self.assertEqual(len(links), 2)
                for link in links:
                    self.assertTrue(link.startswith(dl.FORM + "template=docs-feedback.yml&amp;"), link)
                    self.assertIn(f"language={quote(lang)}", link)

    def test_noindex_canonical_lang_and_the_unofficial_notice(self):
        for project, lang, name, official in self.translated():
            with self.subTest(page=f"{project}/{lang}/{name}"):
                html = self.page(f"docs/{project}/{lang}/{name}")
                self.assertIn(f'<html lang="{lang}">', html)
                self.assertIn('<meta name="robots" content="noindex">', html)
                self.assertIn(f'<link rel="canonical" href="{official}">', html)
                self.assertIn("<strong>Unofficial.</strong> A machine translation", html)
                self.assertIn("no one has reviewed it", html)
                if project == "solidcraft":
                    self.assertIn("not affiliated with Tangency Labs", html)
                    self.assertIn('href="' + "../" * (name.count("/") + 4) + 'docs/solidcraft/licence/"', html)
        for site in ("docs", "docs/camcraft", "docs/solidcraft/de", "docs/solidcraft/licence"):
            html = self.page(site)
            self.assertIn('<meta name="robots" content="noindex">', html)
            self.assertIn('<div class="docs-wip" role="note">', html)
            self.assertEqual(html.count('class="docs-suggest"'), 1)

    def test_the_index_names_the_projects_and_languages(self):
        html = self.page("docs")
        self.assertIn('<html lang="en">', html)
        self.assertNotIn('rel="canonical"', html)  # two projects: no one official page
        for lang in LANGS:
            self.assertIn(f'<p lang="{lang}">', html)
            self.assertIn(f'<a href="camcraft/{lang}/">', html)
            self.assertIn(f'<a href="solidcraft/{lang}/">', html)
        # A language of one pilot only: listed under that project; the joint banner has the languages of both.
        self.assertIn('<a href="camcraft/ro/">', html)
        self.assertNotIn('<a href="solidcraft/ro/">', html)
        self.assertIn('<a href="camcraft/ja/">', html)
        self.assertNotIn('<a href="solidcraft/ja/">', html)
        for home in (dl.CAMCRAFT.home, dl.SOLIDCRAFT.home):
            self.assertIn(f'href="{home}"', html)
        self.assertIn("not affiliated with Tangency Labs", html)
        self.assertIn('href="solidcraft/licence/"', html)

    def test_links_go_to_the_translation_or_the_official_page(self):
        mcp = self.page("docs/camcraft/de/solidcraft-camcraft-mcp")
        self.assertIn('href="../start-options/"', mcp)
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/docs/agents/mcp-tools.md"', mcp)
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/crates/app/src/mcp/tools.rs"', mcp)
        intro = self.page("docs/solidcraft/fr/introduction")
        design = self.page("docs/solidcraft/fr/guide/design-approach")
        self.assertIn('href="../getting-started/#cli"', design)  # the anchor that tools/docs-i18n kept
        self.assertIn('href="../parameters/"', design)
        self.assertIn('href="https://docs.solidcraft.io/guide/sketching.html"', design)  # not translated
        self.assertIn('href="https://docs.solidcraft.io/app/"', intro)

    def test_pictures_are_links_to_the_official_files(self):
        for p in (self.out / "docs").rglob("*.html"):
            self.assertNotRegex(p.read_text(encoding="utf-8"), r"<(img|video)\b")
        html = self.page("docs/solidcraft/de/guide/getting-started")
        self.assertIn('<a href="https://docs.solidcraft.io/media/getting-started/start.png">', html)
        self.assertIn('<a href="https://docs.solidcraft.io/generated/bracket.png">', html)
        self.assertIn("Video not shown here", html)

    def test_licences_and_notice_are_reachable(self):
        html = self.page("docs/solidcraft/licence")
        for name in dl.LICENCE_FILES:
            self.assertIn(f'<h2 id="{name.lower()}">{name}</h2>', html)
        self.assertIn("SolidCraft Brand Licence", html)
        self.assertIn("Copyright (c) 2026 SolidCraft contributors.", html)

    def test_system_fonts_only_and_readable_on_a_phone(self):
        css = (self.out / "docs" / "docs.css").read_text()
        self.assertNotIn("@font-face", css)
        self.assertNotIn("url(", css)
        self.assertIn('"PingFang SC"', css)
        self.assertIn("@media (max-width:40rem)", css)
        html = self.page("docs/camcraft/zh-CN/themes")
        self.assertIn('name="viewport" content="width=device-width, initial-scale=1"', html)
        self.assertIn('<div class="docs-table">', self.page("docs/camcraft/de/start-options"))

    def test_the_site_check_accepts_the_docs(self):
        self.assertEqual(cs.check(self.out), [])  # no filter: check() reads no page when the root index is missing

    def test_the_site_check_finds_a_defect_in_the_docs(self):
        page = self.out / "docs/index.html"
        good = page.read_text(encoding="utf-8")
        self.addCleanup(page.write_text, good, encoding="utf-8")
        cases = {
            "link does not resolve inside the output: missing/": '<a href="missing/">x</a>',
            "external link not allowed: https://other.example/": '<a href="https://other.example/">x</a>',
            "external script not allowed": '<script src="https://other.example/x.js"></script>',
            "host name 'other.example'": "https://other.example/",
            "home path: '/home/someone'": "/home/someone/x",
            "e-mail address": "someone@other.example",
        }
        for what, text in cases.items():
            with self.subTest(what=what):
                page.write_text(good.replace("</main>", f"{text}</main>"), encoding="utf-8")
                errs = cs.check(self.out)
                self.assertTrue(any(e.startswith("docs/index.html: ") and what in e for e in errs), errs)
        for what, text in (("no evaluation banner", cs.BANNER), ("no build commit", "Build commit: ")):
            with self.subTest(what=what):
                page.write_text(good.replace(text, ""), encoding="utf-8")
                self.assertIn(f"docs/index.html: {what}", cs.check(self.out))

    def test_the_front_page_links_the_docs(self):
        html = bs.index_html([], "owner/labs", COMMIT)
        self.assertIn('<a href="docs/">Translated docs (unofficial preview)</a>', html)


DE_BANNER = "**In Arbeit.** Die offizielle Dokumentation finden Sie unter <{url}>."


DE_FOOTER = "**Vorschlag:** [die Übersetzung]({t}) oder [den englischen Text]({c})."
SRC = "fedcba9876543210fedcba9876543210fedcba98"  # the commit of the English pages of the test pilot (check.json)


def form(what: str, name: str = "a.md", **change: str) -> str:
    """The link that tools/docs-i18n writes for the German page NAME; CHANGE replaces single fields."""
    fields = {"template": "docs-feedback.yml", "title": f"docs {what}: camcraft {name} (de)", "what": what,
              "page": f"camcraft: docs/user-guide/{name}", "language": "de", "commit": SRC, **change}
    return dl.FORM + "&".join(f"{k}={quote(v, safe='')}" for k, v in fields.items())


def pilot(root: Path, page: str = "", index: str = "") -> None:
    """A CamCraft pilot with one German page `a.md` (PAGE replaces it), its index.md, its memory and check.json."""
    folder = root / dl.CAMCRAFT.pages
    (folder / "de").mkdir(parents=True)
    (root / dl.CAMCRAFT.check).write_text(json.dumps({"commit": SRC}) + "\n")
    url, home = dl.CAMCRAFT.official("a.md"), dl.CAMCRAFT.home
    memory = root / dl.CAMCRAFT.memory / "de"
    memory.mkdir(parents=True)
    marks = {"t": "{{translation}}", "c": "{{content}}"}
    (memory / "a.jsonl").write_text("".join(json.dumps({"source": s, "text": t}) + "\n" for s, t in (
        (dl.BANNER_EN.format(url="{{url}}"), DE_BANNER.format(url="{{url}}")),
        (dl.FOOTER_EN.format(**marks), DE_FOOTER.format(**marks)))))
    (folder / "de" / "a.md").write_text(page or (
        f"> {DE_BANNER.format(url=url)}\n>\n> "
        f"{dl.BANNER_EN.format(url=url)}\n\n"
        "# Titel\n\nText.\n\n---\n\n"
        f"{DE_FOOTER.format(t=form('translation'), c=form('English text'))}\n"))
    (folder / "index.md").write_text(index or (
        f"> {DE_BANNER.format(url=home)}\n>\n> "
        f"{dl.BANNER_EN.format(url=home)}\n\n# CamCraft docs: translation preview\n\n## de\n\n- [Titel](de/a.md)\n"))


class BuildRefusesTests(unittest.TestCase):
    def build(self, **kw):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            pilot(root, **kw)
            out = root / "out"
            ds.build(out, COMMIT, root, (dl.CAMCRAFT,))
            (out / "site.css").write_text("")
            return dc.check(out)

    def test_a_good_page_passes(self):
        self.assertEqual(self.build(), [])

    def page(self, **change) -> str:
        url = dl.CAMCRAFT.official("a.md")
        parts = {"banner": f"> {DE_BANNER.format(url=url)}\n>\n> {dl.BANNER_EN.format(url=url)}\n\n",
                 "body": "# Titel\n\nText.\n",
                 "footer": f"\n---\n\n{DE_FOOTER.format(t=form('translation'), c=form('English text'))}\n"}
        parts.update(change)
        return "".join(parts.values())

    def test_a_page_without_banner_fails_the_build(self):
        with self.assertRaisesRegex(dl.DocsError, "does not start with its work-in-progress banner"):
            self.build(page=self.page(banner=""))

    def test_a_banner_to_another_page_or_without_english_fails_the_build(self):
        other = dl.CAMCRAFT.official("b.md")
        native, english = DE_BANNER.format(url=other), dl.BANNER_EN.format(url=other)
        with self.assertRaisesRegex(dl.DocsError, "its English line does not send the reader to"):
            self.build(page=self.page(banner=f"> {native}\n>\n> {english}\n\n"))
        right = dl.CAMCRAFT.official("a.md")
        with self.assertRaisesRegex(dl.DocsError, "the de line of the banner is not"):
            self.build(page=self.page(banner=f"> {native}\n>\n> {dl.BANNER_EN.format(url=right)}\n\n"))
        with self.assertRaisesRegex(dl.DocsError, "is not in de, en"):
            self.build(page=self.page(banner=f"> {DE_BANNER.format(url=right)}\n\n"))

    def test_a_page_without_footer_or_with_another_page_in_it_fails_the_build(self):
        with self.assertRaisesRegex(dl.DocsError, "does not end with its"):
            self.build(page=self.page(footer=""))
        # Only the page value differs (the title, language, commit and form stay right), so the page value is tested.
        for page in ("camcraft: docs/user-guide/b.md", "camcraft: docs/user-guide/a.md.bak"):
            other = (f"\n---\n\n**Vorschlag:** [a]({form('translation', page=page)}) oder "
                     f"[b]({form('English text', page=page)}).\n")
            self.assertEqual(other.count(quote(page, safe="")), 2)
            with self.subTest(page=page), self.assertRaisesRegex(dl.DocsError, "does not have two links to the Labs"):
                self.build(page=self.page(footer=other))
        # The source commit: the one of the pilot's check.json, not just any commit.
        other = (f"\n---\n\n**Vorschlag:** [a]({form('translation', commit=COMMIT)}) oder "
                 f"[b]({form('English text', commit=COMMIT)}).\n")
        with self.assertRaisesRegex(dl.DocsError, f"at the source commit {SRC}"):
            self.build(page=self.page(footer=other))
        with self.assertRaisesRegex(dl.DocsError, "does not have two links to the Labs form"):
            self.build(page=self.page(footer="\n---\n\n**Vorschlag:** [a](https://example.org/) oder [b](x).\n"))

    def test_an_index_without_banner_fails_the_build(self):
        with self.assertRaisesRegex(dl.DocsError, "index.md: the page does not start"):
            self.build(index="# CamCraft docs\n\n## de\n\n- [Titel](de/a.md)\n")

    def test_the_check_finds_what_a_page_lacks(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            pilot(root)
            out = root / "out"
            ds.build(out, COMMIT, root, (dl.CAMCRAFT,))
            (out / "site.css").write_text("")
            page = out / "docs/camcraft/de/a/index.html"
            good = page.read_text()
            cases = {
                "work-in-progress banner": re.sub(r'<div class="docs-wip".*?</div>\n', "", good, flags=re.S),
                "Suggest a change": re.sub(r'<footer class="docs-suggest">.*</footer>', "", good, flags=re.S),
                "robots noindex": good.replace('<meta name="robots" content="noindex">', ""),
                "canonical": good.replace('rel="canonical"', 'rel="x"'),
                "broken link": good.replace("<article>", '<article><a href="../nope/">x</a>'),
                "part that is not on its page": good.replace("<article>", '<article><a href="#nope">x</a>'),
                "not allowed": good.replace("<article>", '<article><img src="x.png">'),
                "not the shared top bar": good.replace("</head>", '<script src="https://cdn.example/x.js"></script>'
                                                                  "</head>"),
            }
            for what, html in cases.items():
                with self.subTest(what=what):
                    page.write_text(html)
                    self.assertTrue(any(what in e for e in dc.check(out)), dc.check(out))
            page.write_text(good)
            self.assertEqual(dc.check(out), [])


class EscapingTests(unittest.TestCase):
    def render(self, text: str) -> str:
        page = dl.Page(dl.CAMCRAFT, "de", "a.md", "docs/camcraft/de/a")
        return dl.render(page, text, {}, page.site)[0]

    def test_raw_html_is_text(self):
        html = self.render('<script>alert(1)</script>\n\nA <b onclick="x">b</b> <iframe src="x"></iframe>.\n')
        self.assertNotIn("<script", html)
        self.assertNotIn("<b ", html)
        self.assertNotIn("<iframe", html)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt;", html)
        self.assertIn("&lt;b onclick=", html)

    def test_pictures_in_html_lose_their_attributes(self):
        html = self.render('<img src="x.png" alt="a &quot;b&quot; &lt;c&gt;" onerror="alert(1)">\n')
        self.assertNotIn("<img", html)
        self.assertNotIn("onerror", html)
        self.assertIn('href="https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/x.png"', html)
        self.assertIn('a "b" &lt;c&gt; (x.png)</a>', html)
        # A tag that the picture rule cannot read whole stays text.
        html = self.render('<img src="x.png" alt="<c>" onerror="alert(1)">\n')
        self.assertNotIn("<img", html)
        self.assertIn("&lt;img src=", html)

    def test_relative_links_to_folders_and_files_outside_the_docs(self):
        def link(p, page, url):
            return dl.official_link(p, "de", page, url, {})
        self.assertEqual(link(dl.CAMCRAFT, "a.md", "../app/"), "https://github.com/NeoTech/Camcraft/tree/main/docs/app")
        self.assertEqual(link(dl.SOLIDCRAFT, "introduction.md", "app/"), "https://docs.solidcraft.io/app/")
        self.assertEqual(link(dl.SOLIDCRAFT, "guide/a.md", "../../../../crates/x.rs#L1"),
                         "https://github.com/tangency-labs/solidcraft/blob/main/crates/x.rs#L1")
        self.assertIsNone(link(dl.CAMCRAFT, "a.md", "../../../../outside.md"))
        self.assertIsNone(link(dl.CAMCRAFT, "a.md", "mailto:someone"))

    def test_only_https_links_and_anchors_without_attributes(self):
        html = self.render('[a](javascript:alert(1)) [b](http://x.example/) [c](https://x.example/"onmouseover=y)\n\n'
                           '<a id="ok"></a>\n\n<a id="x" onclick="y"></a>\n')
        self.assertNotIn("javascript:", html.replace("&lt;", ""))
        self.assertNotIn('href="http://', html)
        self.assertNotIn('"onmouseover', html)
        self.assertIn('<span id="ok"></span>', html)
        self.assertIn("&lt;a id=&quot;x&quot; onclick=", html.replace('"', "&quot;"))

    def test_code_tables_and_headings_are_escaped(self):
        html = self.render('# a"b<c\n\n```html\n</code></pre><script>x</script>\n```\n\n| a | b |\n|---|---|\n'
                           '| <i>x</i> | `<y>` |\n')
        self.assertIn('<h1 id="abc">a&quot;b&lt;c</h1>', html.replace("a\"b", "a&quot;b"))
        self.assertIn("&lt;/code&gt;&lt;/pre&gt;&lt;script&gt;", html)
        self.assertIn("<td>&lt;i&gt;x&lt;/i&gt;</td><td><code>&lt;y&gt;</code></td>", html)


class MarkdownTests(unittest.TestCase):
    def render(self, text: str) -> str:
        return docs_md.Renderer(lambda u: u, lambda s, a: a).render(text)

    def test_lists(self):
        html = self.render("3. one\n   - a\n   - b\n4. two\n\n- x\n\n- y\n")
        self.assertIn('<ol start="3">\n<li>one\n<ul>\n<li>a</li>\n<li>b</li>\n</ul></li>\n<li>two</li>\n</ol>', html)
        self.assertIn("<ul>\n<li><p>x</p></li>\n<li><p>y</p></li>\n</ul>", html)

    def test_inline(self):
        html = self.render("**bold** *em* _em_ snake_case_name `a*b*c` [t](u) <https://x.example/> a\\*b\n")
        self.assertEqual(html, '<p><strong>bold</strong> <em>em</em> <em>em</em> snake_case_name <code>a*b*c</code> '
                               '<a href="u">t</a> <a href="https://x.example/">https://x.example/</a> a*b</p>')

    def test_table_alignment_and_pipes_in_code(self):
        html = self.render("| a | b |\n|:--|--:|\n| `x|y` | 2 |\n")
        self.assertIn('<td class="al-left"><code>x|y</code></td><td class="al-right">2</td>', html)

    def test_heading_ids_like_github(self):
        r = docs_md.Renderer(lambda u: u, lambda s, a: a)
        r.render("# Part\n\n## Part\n\n## 起始页\n")
        self.assertEqual(r.ids, ["part", "part-1", "起始页"])
        self.assertEqual(r.title, "Part")


if __name__ == "__main__":
    unittest.main()
