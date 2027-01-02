"""Tests of the shared Labs top bar (CamCraftLabs#427): one bar on every built page, from one source.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no built binary: the site is synthetic, made of the real page shells (sitelib, the
browser pages of crates/*-web/web/index.html as build_site.py copies them, the support page shell
and an example report page) with the bar added as build.sh adds it.
"""

import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import check_site as cs  # noqa: E402
import sitelib as sl  # noqa: E402
import tool_pages  # noqa: E402
import tool_registry  # noqa: E402
import topbar as tb  # noqa: E402
import versions  # noqa: E402

ROOT = HERE.parent.parent
COMMIT = "abc1234"
LIVE = {"nclint-web": "nclint-web", "postcheck-web": "postcheck-web", "formulas-web": "formulas-web",
        "machinability": "machinability-web", "moldability": "moldability-web"}
LOCAL = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"'#?:]+)["']""")
# The shell of an example report page (`machinability render --page`, crates/machinability/src/page.rs).
EXAMPLE = (  # its line and its build commit go in the two places
    '<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8">'
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">"
    '<meta name="color-scheme" content="light dark"><title>x</title><style>body{}</style></head><body>\n'
    '%s<h1>Machinability of the example part p1</h1>%s</body></html>\n'
)


def live_copy(src: Path, dest: Path) -> None:
    """The page and style of a browser page, with an empty file for each other local file it names."""
    dest.mkdir(parents=True)
    shutil.copyfile(src / "index.html", dest / "index.html")
    # The moldability page takes the machinability page's style (crates/moldability-web/build.sh).
    own = src / "style.css"
    shutil.copyfile(own if own.is_file() else ROOT / "crates/machinability-web/web/style.css", dest / "style.css")
    for link in LOCAL.findall((src / "index.html").read_text(encoding="utf-8")):
        if not link.endswith("/") and not (dest / link).exists():
            (dest / link).write_text("// stub\n", encoding="utf-8")


def stand_ins(out: Path) -> None:
    """A page for each tool of another repository (CamCraftLabs#1425)."""
    for tool in tool_registry.taken():
        tool_pages.stand_in(out, tool, "a synthetic site", COMMIT)


def build(out: Path, tools=None, take=stand_ins) -> None:
    """The site as build.sh makes it: every page, then the bar, then the content hashes."""
    (out / "site.css").write_text(sl.SITE_CSS)
    shutil.copyfile(HERE / "htaccess", out / ".htaccess")
    (out / "index.html").write_text(sl.page("Index", "<p>tools</p>", COMMIT, depth=0, here=""))
    with tempfile.TemporaryDirectory() as t:
        for page_id, crate in LIVE.items():
            live = Path(t) / page_id
            live_copy(ROOT / "crates" / crate / "web", live)
            bs.add_live_page(live, out / page_id, COMMIT)
    (out / "support").mkdir()
    (out / "support" / "index.html").write_text(sl.page("support", f"<p>{sl.OWN_WORDS['support']}</p>", COMMIT))
    for tool in ("machinability", "moldability"):
        ex = out / tool / "examples"
        ex.mkdir()
        (ex / "index.html").write_text(sl.page("examples", '<a href="p1.html">p1</a>', COMMIT, depth=2, here=f"{tool}/examples"))
        (ex / "p1.html").write_text(EXAMPLE % (sl.banner(f"{tool}/examples"), sl.build_line(COMMIT)))
    (out / "docs").mkdir()
    (out / "docs/index.html").write_text(sl.page("docs", "<p>translations</p>", COMMIT))
    (out / "docs/glossary").mkdir()
    (out / "docs/glossary/index.html").write_text(sl.page("glossary", "<p>words</p>", COMMIT, depth=2))
    (out / "plugins").mkdir()
    (out / "plugins/index.html").write_text(sl.page("plugins", "<p>plugins</p>", COMMIT))
    take(out)
    tb.inject_site(out, tools)
    versions.Versions(out).apply()


class TopBarSiteTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.out = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        build(self.out)
        self.pages = sorted(self.out.rglob("*.html"))

    def test_the_synthetic_site_has_every_kind_of_page(self):
        rel = {p.relative_to(self.out).as_posix() for p in self.pages}
        for want in ("index.html", "support/index.html", "machinability/examples/p1.html", "nclint-web/index.html"):
            self.assertIn(want, rel)

    def test_every_page_has_the_bar_exactly_once_with_every_tool(self):
        tools = tb.web_tools()
        self.assertEqual([t.id for t in tools],
                         ["nclint-web", "postcheck-web", "nc2sc", "machinability", "moldability", "pdf2sc", "plugins", "docs", "docs/glossary", "formulas-web", "support"])
        for page in self.pages:
            rel = page.relative_to(self.out)
            html = page.read_text(encoding="utf-8")
            with self.subTest(page=rel.as_posix()):
                self.assertEqual(html.count('id="labs-bar"'), 1)
                self.assertEqual(html.count("<nav"), html.count("</nav>"))
                bar = tb.bar_of(html)
                up = "../" * (len(rel.parts) - 1)
                for tool_id, label, _, _, words in tools:
                    href = tool_id if tool_id.startswith("https://") else f"{up}{tool_id}/"
                    self.assertIn(f'<a href="{href}"', bar)
                    self.assertIn(f">{tb.said(label, words)}</a>", bar)
                self.assertIn(f'href="{up or "./"}"', bar)
                self.assertIn('href="https://github.com/mkinney/CamCraftLabs"', bar)
                # The bar comes first in the body, before the line of the page, if it has one.
                if 'class="labs-banner"' in html:
                    self.assertLess(html.index('id="labs-bar"'), html.index('class="labs-banner"'))
        self.assertEqual(tb.problems(self.out), [])

    def test_the_built_site_passes_the_output_and_version_checks(self):
        self.assertEqual(cs.check(self.out), [])
        self.assertEqual(versions.Versions(self.out).problems(), [])
        self.assertTrue((self.out / "labs-bar.css").is_file() and (self.out / "labs-bar.js").is_file())

    def test_the_shared_files_load_in_the_head_with_a_content_hash(self):
        for page in self.pages:
            html = page.read_text(encoding="utf-8")
            head = html[: html.lower().index("</head>")]
            with self.subTest(page=page.name):
                self.assertRegex(head, r'<link rel="stylesheet" href="(\.\./)*labs-bar\.css\?v=[0-9a-f]{12}">')
                # A plain blocking script (no defer, no async): the theme is set before the first paint.
                self.assertRegex(head, r'<script src="(\.\./)*labs-bar\.js\?v=[0-9a-f]{12}"></script>')

    def test_the_csp_of_every_page_allows_the_shared_files(self):
        for page in self.pages:
            m = tb.CSP.search(page.read_text(encoding="utf-8"))
            self.assertIsNotNone(m, page)
            policy = {d.split()[0]: d.split()[1:] for d in m.group(2).split("; ")}
            with self.subTest(page=page.name):
                self.assertIn("'self'", policy["script-src"])
                self.assertIn("'self'", policy["style-src"])
                self.assertNotIn("'unsafe-inline'", policy["script-src"])

    def test_the_current_tool_is_marked(self):
        def current(rel):
            return re.findall(r'<a href="[^"]*"([^>]*)>(?:<span translate="no">)?([^<]+)(?:</span>)?</a>', tb.bar_of((self.out / rel).read_text()))

        marks = {label: attrs for attrs, label in current("machinability/index.html")}
        self.assertEqual(marks["machinability"], ' aria-current="page"')
        self.assertEqual(marks["nc-lint"], "")
        marks = {label: attrs for attrs, label in current("machinability/examples/p1.html")}
        self.assertEqual(marks["machinability"], ' aria-current="true"')
        marks = {label: attrs for attrs, label in current("docs/glossary/index.html")}
        self.assertEqual((marks["glossary"], marks["translations"]), (' aria-current="page"', ""))
        marks = {label: attrs for attrs, label in current("plugins/index.html")}
        self.assertIn(' aria-current="page"', marks["plugins"])
        index = tb.bar_of((self.out / "index.html").read_text())
        self.assertIn('href="./" aria-current="page"', index)
        self.assertNotIn("aria-current", tb.bar_of((self.out / "support/index.html").read_text()).split("labs-tools")[0])

    def test_only_the_page_with_its_own_theme_keeps_its_palette(self):
        for page in self.pages:
            html = page.read_text(encoding="utf-8")
            own = 'id="theme"' in html
            with self.subTest(page=page.relative_to(self.out).as_posix()):
                taken = page.relative_to(self.out).parts[0] in tool_registry.taken()
                self.assertEqual("data-labs-page" in html[: html.index("<head")], not own and not taken)
                self.assertEqual("data-labs-tool" in html[: html.index("<head")], taken)
        for own in ("machinability", "moldability"):
            self.assertIn('id="theme"', (self.out / own / "index.html").read_text())


class TopBarUnitTests(unittest.TestCase):
    def test_a_new_web_tool_shows_on_every_page(self):
        reg = {"tool": [{"id": "a", "row": "a", "web": True}, {"id": "b", "row": "b"}, {"id": "nc-sim", "row": "nc-sim", "label": "nc sim", "web": True}]}
        tools = tb.web_tools(reg)
        self.assertEqual(tools, [("a", "a", "help", "", False), ("nc-sim", "nc sim", "help", "", False)])
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            build(out, tools)
            for page in out.rglob("*.html"):
                up = "../" * (len(page.relative_to(out).parts) - 1)
                self.assertIn(f'<a href="{up}nc-sim/"><span translate="no">nc sim</span></a>', tb.bar_of(page.read_text()))
            self.assertEqual(tb.problems(out, tools), [])
            self.assertTrue(tb.problems(out, [*tools, tb.Entry("run-sheet", "run sheet")]))

    def test_a_page_with_two_bars_or_none_fails_the_check(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            build(out)
            p = out / "support" / "index.html"
            html = p.read_text()
            p.write_text(html.replace("<body>", "<body>" + tb.bar_of(html) + "</nav>", 1))
            (out / "index.html").write_text(sl.page("Index", "<p>x</p>", COMMIT, depth=0))
            bad = tb.problems(out)
            self.assertTrue(any("support/index.html: the top bar 2 times" in b for b in bad), bad)
            self.assertTrue(any(b.startswith("index.html: the top bar 0 times") for b in bad), bad)
            self.assertEqual(tb.main(["--check", str(out)]), 1)

    def test_inject_refuses_a_second_bar_and_a_page_without_body(self):
        page = sl.page("x", "<p>x</p>", COMMIT)
        x = [tb.Entry("x", "x")]
        once = tb.inject(page, Path("x/index.html"), x)
        with self.assertRaises(tb.TopbarError):
            tb.inject(once, Path("x/index.html"), x)
        with self.assertRaises(tb.TopbarError):
            tb.inject("<p>no head</p>", Path("x/index.html"), x)

    def test_the_menu_has_groups_and_nc2sc_under_its_name(self):
        """CamCraftLabs#1258: named groups, and the longer text of nc2sc as the title of its link."""
        bar = tb.render(Path("index.html"), tb.web_tools())
        groups = re.findall(r'<li class="labs-group"><span class="labs-group-name" id="([^"]+)">(?:<span translate="no">)?([^<]+)(?:</span>)?</span>\n'
                            r'<ul aria-labelledby="([^"]+)">(.*?)</ul></li>', bar, re.S)
        self.assertEqual([(name, re.findall(r">([^<]+)(?:</span>)?</a>", links)) for _, name, _, links in groups], [
            ("Check a program", ["nc-lint", "post checker", "nc2sc"]), ("Check a part", ["machinability", "moldability"]),
            ("Shop drawings", ["pdf2sc"]), ("SolidCraft", ["plugins"]), ("Language", ["translations", "glossary"]), ("Help", ["formulas", "support"])])
        self.assertTrue(all(own == by for own, _, by, _ in groups))
        self.assertIn('<a href="nc2sc/" title="G-code to SolidCraft"><span translate="no">nc2sc</span></a>', bar)
        self.assertIn('<a href="pdf2sc/" title="Mark the dimensions of a shop drawing"><span translate="no">pdf2sc</span></a>', bar)
        with self.assertRaises(tb.TopbarError):
            tb.web_tools({"tool": [{"id": "a", "row": "a", "web": True, "menu": "x"}]})

    def test_widen_csp(self):
        self.assertEqual(
            tb.widen_csp("default-src 'none'; style-src 'self'; img-src 'self'"),
            "default-src 'none'; style-src 'self'; img-src 'self'; script-src 'self'",
        )
        self.assertEqual(
            tb.widen_csp("default-src 'none'; script-src 'wasm-unsafe-eval'; style-src 'unsafe-inline'"),
            "default-src 'none'; script-src 'wasm-unsafe-eval' 'self'; style-src 'unsafe-inline' 'self'; img-src 'self'",
        )

    def test_the_bar_is_accessible_and_never_covers_the_page(self):
        bar = tb.render(Path("index.html"), tb.web_tools())
        self.assertIn('<button id="labs-menu" class="labs-menu" type="button" aria-expanded="false" aria-controls="labs-tools">', bar)
        self.assertIn('id="labs-tools"', bar)
        self.assertIn('aria-label="Switch to dark theme"', bar)
        self.assertIn('data-to-dark="Switch to dark theme" data-to-light="Switch to light theme"', bar)
        self.assertNotIn("$", bar)
        css = (HERE / "topbar.css").read_text(encoding="utf-8")
        self.assertNotRegex(css, r"position:\s*(fixed|sticky|absolute)")
        self.assertIn(":focus-visible", css)
        js = (HERE / "topbar.js").read_text(encoding="utf-8")
        for want in ("dataset.toLight : b.dataset.toDark", "aria-expanded", "localStorage", "prefers-color-scheme"):
            self.assertIn(want, js)

    def test_the_links_fold_by_measure_and_the_open_tool_stands_beside_the_button(self):
        """CamCraftLabs#1457: no width in the style folds them; topbar-test.mjs looks at the result in a browser."""
        tools = tb.web_tools()
        index = tb.render(Path("index.html"), tools)
        self.assertRegex(index, r'aria-controls="labs-tools">All tools<svg [^>]*aria-hidden="true"')
        self.assertNotIn("labs-here", index)
        for page, name in (("pdf2sc/index.html", "pdf2sc"), ("machinability/examples/p1.html", "machinability"),
                           ("docs/glossary/index.html", "glossary"), ("docs/guide/index.html", "translations")):
            pick = tb.render(Path(page), tools).split('<div class="labs-pick">')[1].split("</div>")[0]
            self.assertIn('id="labs-menu"', pick)
            self.assertIn(f'<span class="labs-here"><span class="labs-unseen">Open now:</span> <span translate="no">{name}</span></span>', pick)
        for name in ("topbar.css", "tool_pages.css"):
            css = (HERE / name).read_text(encoding="utf-8")
            for block in re.findall(r"@media[^{]*width[^{]*\{(.*?)\n\}", css, re.S):
                self.assertNotRegex(block, r"labs-(tools|fold|group)|display:", name)
        self.assertIn("node scripts/site/topbar-test.mjs target/site", (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8"))

    def test_build_script_adds_the_bar_before_the_versions_and_checks_it(self):
        script = (HERE / "build.sh").read_text(encoding="utf-8")
        add = script.index('topbar.py" "$out"')
        self.assertLess(script.index("support/build_page.py"), add)
        self.assertLess(script.index("machinability_examples.py"), add)
        self.assertLess(script.index("moldability_examples.py"), add)
        self.assertLess(add, script.index('versions.py" "$out"'))
        self.assertIn('topbar.py" --check "$out"', script)

    def test_the_bar_files_stay_short(self):
        for name in ("topbar.py", "topbar.css", "topbar.js", "topbar.html", "test_topbar.py"):
            self.assertLess(len((HERE / name).read_text(encoding="utf-8").splitlines()), 400, name)


if __name__ == "__main__":
    unittest.main()
