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
import topbar as tb  # noqa: E402
import versions  # noqa: E402

ROOT = HERE.parent.parent
COMMIT = "abc1234"
LIVE = {"nclint-web": "nclint-web", "postcheck-web": "postcheck-web", "formulas-web": "formulas-web",
        "machinability": "machinability-web", "moldability": "moldability-web"}
LOCAL = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"'#?:]+)["']""")
# The shell of an example report page (`machinability render --page`, crates/machinability/src/page.rs).
EXAMPLE = (
    '<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8">'
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">"
    '<meta name="color-scheme" content="light dark"><title>x</title><style>body{}</style></head><body>\n'
    f'{sl.banner(COMMIT)}\n<h1>Machinability of the example part p1</h1></body></html>\n'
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


def build(out: Path, tools=None) -> None:
    """The site as build.sh makes it: every page, then the bar, then the content hashes."""
    (out / "site.css").write_text(sl.SITE_CSS)
    shutil.copyfile(HERE / "htaccess", out / ".htaccess")
    (out / "index.html").write_text(sl.page("Index", "<p>tools</p>", COMMIT, depth=0))
    with tempfile.TemporaryDirectory() as t:
        for page_id, crate in LIVE.items():
            live = Path(t) / page_id
            live_copy(ROOT / "crates" / crate / "web", live)
            bs.add_live_page(live, out / page_id, COMMIT)
    (out / "support").mkdir()
    (out / "support" / "index.html").write_text(sl.page("support", "<p>tiers</p>", COMMIT))
    (out / "docs").mkdir()
    (out / "docs" / "index.html").write_text(sl.page("docs", "<p>translations</p>", COMMIT))
    (out / "docs" / "camcraft").mkdir()
    (out / "docs" / "camcraft" / "index.html").write_text(sl.page("docs", "<p>camcraft</p>", COMMIT, depth=2))
    for tool in ("machinability", "moldability"):
        ex = out / tool / "examples"
        ex.mkdir()
        (ex / "index.html").write_text(sl.page("examples", '<a href="p1.html">p1</a>', COMMIT, depth=2))
        (ex / "p1.html").write_text(EXAMPLE)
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
        for want in ("index.html", "support/index.html", "docs/index.html",
                     "machinability/examples/p1.html", "nclint-web/index.html"):
            self.assertIn(want, rel)

    def test_every_page_has_the_bar_exactly_once_with_every_tool(self):
        tools = tb.web_tools()
        self.assertEqual([t[0] for t in tools],
                         ["nclint-web", "postcheck-web", "formulas-web", "machinability", "moldability",
                          "nc2sc", "docs", "support"])
        for page in self.pages:
            rel = page.relative_to(self.out)
            html = page.read_text(encoding="utf-8")
            with self.subTest(page=rel.as_posix()):
                self.assertEqual(html.count('id="labs-bar"'), 1)
                self.assertEqual(html.count("<nav"), html.count("</nav>"))
                bar = tb.bar_of(html)
                up = "../" * (len(rel.parts) - 1)
                for tool_id, label, url in tools:
                    if url:
                        # CamCraftLabs#994: a tool with its own address links out to it.
                        self.assertIn(f'<a href="{url}" rel="noopener">{label}</a>', bar)
                    else:
                        self.assertIn(f'<a href="{up}{tool_id}/"', bar)
                        self.assertIn(f">{label}</a>", bar)
                self.assertIn(f'href="{up or "./"}"', bar)
                self.assertIn('href="https://github.com/mkinney/CamCraftLabs"', bar)
                # The bar comes first in the body, before the evaluation banner.
                self.assertLess(html.index('id="labs-bar"'), html.index(sl.BANNER))
        self.assertEqual(tb.problems(self.out), [])

    def test_the_menu_puts_the_two_new_links_after_the_tools_and_before_support(self):
        # CamCraftLabs#994: the order the issue asks for, in the registry and in the bar.
        labels = [label for _, label, _ in tb.web_tools()]
        self.assertEqual(labels[-3:], ["G-code to SolidCraft", "translations", "support"])
        bar = tb.bar_of((self.out / "index.html").read_text())
        at = [bar.index(f">{label}</a>")
              for label in ("moldability", "G-code to SolidCraft", "translations", "support")]
        self.assertEqual(at, sorted(at))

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
            return re.findall(r'<a href="[^"]*"([^>]*)>([^<]+)</a>', tb.bar_of((self.out / rel).read_text()))

        marks = {label: attrs for attrs, label in current("machinability/index.html")}
        self.assertEqual(marks["machinability"], ' aria-current="page"')
        self.assertEqual(marks["nc-lint"], "")
        marks = {label: attrs for attrs, label in current("machinability/examples/p1.html")}
        self.assertEqual(marks["machinability"], ' aria-current="true"')
        # CamCraftLabs#994: the docs pages are marked for the `translations` link.
        marks = {label: attrs for attrs, label in current("docs/index.html")}
        self.assertEqual(marks["translations"], ' aria-current="page"')
        marks = {label: attrs for attrs, label in current("docs/camcraft/index.html")}
        self.assertEqual(marks["translations"], ' aria-current="true"')
        index = tb.bar_of((self.out / "index.html").read_text())
        self.assertIn('href="./" aria-current="page"', index)
        self.assertNotIn("aria-current", tb.bar_of((self.out / "support/index.html").read_text()).split("labs-tools")[0])

    def test_only_the_page_with_its_own_theme_keeps_its_palette(self):
        for page in self.pages:
            html = page.read_text(encoding="utf-8")
            own = 'id="theme"' in html
            with self.subTest(page=page.relative_to(self.out).as_posix()):
                self.assertEqual("data-labs-page" in html[: html.index("<head")], not own)
        for own in ("machinability", "moldability"):
            self.assertIn('id="theme"', (self.out / own / "index.html").read_text())


class TopBarUnitTests(unittest.TestCase):
    def test_a_new_web_tool_shows_on_every_page(self):
        reg = {"tool": [
            {"id": "a", "row": "a", "web": True},
            {"id": "b", "row": "b"},
            {"id": "nc-sim", "row": "nc-sim", "label": "nc sim", "web": True},
            # CamCraftLabs#994: a tool with its own address, and no page on the site.
            {"id": "outside", "label": "outside", "web": True, "url": "https://example.org/tool/"},
        ]}
        tools = tb.web_tools(reg)
        self.assertEqual(tools, [("a", "a", ""), ("nc-sim", "nc sim", ""),
                                 ("outside", "outside", "https://example.org/tool/")])
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            build(out, tools)
            for page in out.rglob("*.html"):
                up = "../" * (len(page.relative_to(out).parts) - 1)
                bar = tb.bar_of(page.read_text())
                self.assertIn(f'<a href="{up}nc-sim/">nc sim</a>', bar)
                self.assertIn('<a href="https://example.org/tool/" rel="noopener">outside</a>', bar)
            self.assertEqual(tb.problems(out, tools), [])
            self.assertTrue(tb.problems(out, [*tools, ("run-sheet", "run sheet", "")]))

    def test_the_bar_wraps_so_no_label_is_cut_on_a_phone(self):
        # CamCraftLabs#994: at 360 px the bar and the tool list wrap; a label is never cut off.
        css = (HERE / "topbar.css").read_text(encoding="utf-8")
        self.assertRegex(css, r"\.labs-bar \{[^}]*flex-wrap: wrap")
        self.assertRegex(css, r"\.labs-tools \{[^}]*flex-wrap: wrap")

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
        once = tb.inject(page, Path("x/index.html"), [("x", "x", "")])
        with self.assertRaises(tb.TopbarError):
            tb.inject(once, Path("x/index.html"), [("x", "x", "")])
        with self.assertRaises(tb.TopbarError):
            tb.inject("<p>no head</p>", Path("x/index.html"), [("x", "x", "")])

    def test_widen_csp(self):
        self.assertEqual(
            tb.widen_csp("default-src 'none'; style-src 'self'; img-src 'self'"),
            "default-src 'none'; style-src 'self'; img-src 'self'; script-src 'self'",
        )
        self.assertEqual(
            tb.widen_csp("default-src 'none'; script-src 'wasm-unsafe-eval'; style-src 'unsafe-inline'"),
            "default-src 'none'; script-src 'wasm-unsafe-eval' 'self'; style-src 'unsafe-inline' 'self'",
        )

    def test_the_bar_is_accessible_and_never_covers_the_page(self):
        bar = tb.render(Path("index.html"), tb.web_tools())
        self.assertIn('<button id="labs-menu" class="labs-menu" type="button" aria-expanded="false" aria-controls="labs-tools">', bar)
        self.assertIn('id="labs-tools"', bar)
        self.assertIn('aria-label="Switch to dark theme"', bar)
        self.assertNotIn("$", bar)
        css = (HERE / "topbar.css").read_text(encoding="utf-8")
        self.assertNotRegex(css, r"position:\s*(fixed|sticky|absolute)")
        self.assertIn(":focus-visible", css)
        js = (HERE / "topbar.js").read_text(encoding="utf-8")
        for want in ("Switch to ${", "aria-expanded", "localStorage", "prefers-color-scheme"):
            self.assertIn(want, js)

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
