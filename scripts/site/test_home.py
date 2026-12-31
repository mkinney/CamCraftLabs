"""Tests of the Labs home page for visitors (CamCraftLabs#997).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network: the release tags are given, the registry and the plugin folders are the repository's own
or synthetic.
"""

import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import check_site as cs  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import home  # noqa: E402
import tool_registry  # noqa: E402
from test_site import write_site  # noqa: E402

ROOT = HERE.parent.parent
REPO = "mkinney/CamCraftLabs"
COMMIT = "0123456789abcdef0123456789abcdef01234567"
RELEASES = {"mkinney/solidcraft-machinability": "v0.4.2", "mkinney/solidcraft-moldability": "v0.3.3"}
DOCS = home.Docs(32, [("zh-CN", "简体中文"), ("de", "Deutsch")])


def build(releases=RELEASES, docs=DOCS, statuses=None) -> str:
    return home.render(home.entries(), tool_registry.load(), statuses or {}, releases, docs, REPO, COMMIT)


def items(html: str) -> list[str]:
    return re.findall(r"<li>.*?</li>", html)


class HomeTests(unittest.TestCase):
    def test_groups_in_the_order_of_the_issue(self):
        html = build()
        heads = re.findall(r"<h2>([^<]*)</h2>", html)
        self.assertEqual(heads, ["Check G-code", "G-code to a model", "Check a part", "Shop drawings", "SolidCraft plugins",
                                 "Formulas", "Docs in your language", "Support for your machine"])

    def test_plain_names_and_no_crate_names(self):
        html = build()
        for raw in ("nclint-web", "postcheck-web", "support-tiers", "formulas-web"):
            self.assertNotIn(f">{raw}<", html)
        self.assertIn('<a class="tool" href="nclint-web/">nc-lint</a>', html)
        self.assertIn('<a class="tool" href="nc2sc/">nc2sc</a>', html)
        self.assertIn('<a class="tool" href="pdf2sc/">pdf2sc</a>', html)
        self.assertIn("G-code to SolidCraft: simulate", html)  # CamCraftLabs#1258: the longer text is the description
        for li in items(html):
            self.assertRegex(li, r'<span class="what">[^<]{20,}', li)

    def test_plugins_link_their_repository_with_the_release_tag(self):
        html = build()
        self.assertIn('<a class="tool" href="https://github.com/mkinney/solidcraft-machinability">'
                      'Machinability for SolidCraft</a> <span class="ver">v0.4.2</span>', html)
        self.assertIn('href="https://github.com/mkinney/solidcraft-make-parametric">', html)
        mp = next(li for li in items(html) if "Make Parametric" in li)
        self.assertNotIn('class="ver"', mp)  # no tag in the data: no version, never one typed by hand
        odd = build({"mkinney/solidcraft-machinability": '<b>"x'})
        self.assertNotIn("<b>", odd)

    def test_plugin_repository_comes_from_the_readme(self):
        self.assertEqual(home.plugin_names(ROOT), ["machinability", "make-parametric", "moldability", "nc2sc", "pdf2sc"])
        self.assertEqual(home.plugin_repo("moldability"), "mkinney/solidcraft-moldability")
        with tempfile.TemporaryDirectory() as t:
            readme = Path(t) / "release" / "solidcraft-x" / "repo" / "README.md"
            readme.parent.mkdir(parents=True)
            readme.write_text("no download link\n")
            with self.assertRaises(home.HomeError):
                home.plugin_repos(Path(t))

    def test_a_plugin_that_is_not_published_is_not_linked(self):
        with tempfile.TemporaryDirectory() as t:
            folder = Path(t) / "release" / "solidcraft-x"
            (folder / "repo").mkdir(parents=True)
            (folder / "repo" / "README.md").write_text("no download link\n")
            self.assertEqual(home.plugin_names(Path(t)), ["x"])
            (folder / "NOT-PUBLISHED.md").write_text("")
            self.assertEqual(home.plugin_names(Path(t)), [])

    def test_the_guide_is_the_first_docs_line_and_the_book_the_second(self):
        """CamCraftLabs#1336; the number and the languages come from the data."""
        html = build()
        guide, book, glossary = items(html[html.index("<h2>Docs in your language</h2>"):])[:3]
        self.assertIn('<a class="tool" href="docs/guide/">The CamCraft guide in 32 languages</a>', guide)
        self.assertIn('<a class="tool" href="docs/#solidcraft">The SolidCraft book</a>', book)
        for line in (guide, book):
            self.assertIn("not natively reviewed", line)
            self.assertNotIn("plugin", line.lower())  # no claim that a plugin is translated
        for code, name in DOCS.book:
            self.assertIn(f'<span lang="{code}">{name}</span> ({code})', book)
        self.assertNotIn("Français", book)
        self.assertIn('href="docs/glossary/"', glossary)
        self.assertNotIn("<h2>Docs in your language</h2>", build(docs=home.Docs()))
        self.assertNotIn('href="docs/guide/"', build(docs=home.Docs(0, DOCS.book)))
        real = home.docs(ROOT)
        self.assertEqual(real.guide, len({p.lang for p in fl.collect(ROOT)}))
        self.assertEqual({c for c, _ in real.book}, {p.lang for p in dl.collect(ROOT, (dl.SOLIDCRAFT,))})

    def test_short_notice_short_commit_at_the_bottom_and_no_evidence(self):
        html = build({}, statuses={"nclint-web": "partial"})
        self.assertEqual(html.count('class="labs-banner"'), 1)
        self.assertNotIn(COMMIT, html)
        self.assertGreater(html.index("Build commit: <code>0123456789ab</code>"), html.index("<footer"))
        self.assertIn('<a class="st st-pilot" href="status/#nclint-web">pilot</a>', html)
        nc2sc = next(li for li in items(html) if "nc2sc" in li)
        self.assertNotIn('class="st', nc2sc)  # tracks no issue in this repository: no status to show
        support = next(li for li in items(html) if 'href="support/"' in li)
        self.assertIn('<a class="st st-prototype" href="status/#support">prototype</a>', support)
        plugin = next(li for li in items(html) if "pdf2sc for SolidCraft" in li)
        self.assertIn("An alpha, not ready for real work", plugin)
        pdf2sc = next(li for li in items(html) if "pdf2sc" in li)
        self.assertNotIn('class="st', pdf2sc)
        for words in ("early version", "reads its sizes", "can misread", "stays in your browser"):
            self.assertIn(words, pdf2sc)
        self.assertNotRegex(html, r">#\d+<")
        self.assertNotIn("<table", html)
        self.assertIn('<a href="status/">', html)

    def test_built_home_and_status_pages_pass_the_checks(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out, COMMIT)
            registry = tool_registry.load()
            for tool in registry["tool"]:
                if tool.get("web") and "url" not in tool:
                    (out / tool["id"]).mkdir(exist_ok=True)
                    (out / tool["id"] / "index.html").write_text(f"{cs.BANNER} Build commit: <code>{COMMIT}</code>")
            (out / "docs").mkdir(exist_ok=True)
            (out / "docs" / "index.html").write_text(f"{cs.BANNER} Build commit: <code>{COMMIT}</code>")
            (out / "docs" / "glossary").mkdir()
            (out / "docs" / "guide").mkdir()
            (out / "docs" / "guide" / "index.html").write_text(f"{cs.BANNER} Build commit: <code>{COMMIT}</code>")
            (out / "plugins").mkdir()
            (out / "plugins" / "index.html").write_text(f"{cs.BANNER} Build commit: <code>{COMMIT}</code>")
            (out / "docs" / "glossary" / "index.html").write_text(f"{cs.BANNER} Build commit: <code>{COMMIT}</code>")
            (out / "status").mkdir()
            (out / "status" / "index.html").write_text(bs.status_html([], REPO, COMMIT))
            (out / "index.html").write_text(build(docs=home.docs(ROOT)))
            (out / home.PICTURE).write_bytes(home.DRAWING.read_bytes())
            self.assertEqual([e for e in cs.check(out) if "commit" in e or "index.html" in e.split(":")[0]], [])
            self.assertEqual(home.problems(out), [])
            # A live tool, plugin or language that is missing from the home page fails the check.
            page = (out / "index.html").read_text()
            cut = re.sub(r'<li><a class="tool" href="(nclint-web/|https://github.com/mkinney/solidcraft-moldability'
                         r'|(?:nc2sc|pdf2sc)/)".*?</li>', "", page)
            cut = cut.replace('<span lang="fr">', "<span>").replace('href="docs/glossary/"', "")
            cut = cut.replace("The CamCraft guide in ", "")
            (out / "index.html").write_text(cut)
            bad = home.problems(out)
            self.assertEqual(len(bad), 7, bad)
            for what in ("web tool nclint-web", "web tool nc2sc", "web tool pdf2sc", "plugin moldability", "name fr", "the CamCraft guide in",
                         "the glossary"):
                self.assertTrue(any(what in b for b in bad), (what, bad))

    def test_a_different_short_commit_fails_the_output_check(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out)
            page = (out / "index.html").read_text()
            m = cs.COMMIT.search(page)
            self.assertIsNotNone(m)
            full = m.group(1)
            for short, ok in ((full[:7], True), (full[:6], False), ("f" * 7 if full[0] != "f" else "e" * 7, False)):
                with self.subTest(short=short):
                    (out / "extra.html").write_text(f"{cs.BANNER} Build commit: <code>{short}</code>")
                    errs = [e for e in cs.check(out) if "different build commits" in e]
                    self.assertEqual(errs == [], ok, errs)

    def test_a_bad_entry_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            for text in ('group = "x"\nname = "a"\nline = "b"\ntool = "c"\n',
                         'group = "check"\nname = "a"\nline = ""\ntool = "c"\n',
                         'group = "check"\nname = "a"\nline = "b"\ntool = "c"\nplugin = "d"\n'):
                with self.subTest(text=text):
                    (Path(t) / "a.toml").write_text(text)
                    with self.assertRaises(home.HomeError):
                        home.entries(Path(t))
            (Path(t) / "a.toml").write_text('group = "check"\nname = "a"\nline = "b"\ntool = "none"\n')
            with self.assertRaises(home.HomeError):
                home.render(home.entries(Path(t)), tool_registry.load(), {}, {}, home.Docs(), REPO, COMMIT)

    def test_no_sideways_scroll_rules_for_a_phone(self):
        css = bs.sl.SITE_CSS
        self.assertIn(".home-page{max-width:48rem;overflow-wrap:break-word}", css)
        html = build()
        self.assertIn('<meta name="viewport" content="width=device-width, initial-scale=1">', html)
        self.assertNotIn("<pre", html)


if __name__ == "__main__":
    unittest.main()
