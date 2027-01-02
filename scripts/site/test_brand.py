"""Tests of the Labs fox (CamCraftLabs#1494): in the top bar, in the browser tab and on the home page. No network.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import home  # noqa: E402
import pages  # noqa: E402
import pages_check  # noqa: E402
import sitelib as sl  # noqa: E402
import smoke  # noqa: E402
import test_home  # noqa: E402
import test_topbar  # noqa: E402
import topbar as tb  # noqa: E402
import versions  # noqa: E402


class Fox(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.out = self.tmp / "site"
        self.out.mkdir()
        test_topbar.build(self.out)

    def test_every_page_names_both_pictures_with_their_version(self):
        logo, icon = (versions.file_token(self.out / n) for n in (tb.LOGO, tb.ICON))
        for page in self.out.rglob("*.html"):
            rel = page.relative_to(self.out)
            up = "../" * (len(rel.parts) - 1)
            html = page.read_text(encoding="utf-8")
            with self.subTest(page=rel.as_posix()):
                self.assertIn(f'<img class="labs-logo" src="{up}labs-fox.svg?v={logo}" width="28" height="28" alt="">'
                              '<span id="labs-name" translate="no">CamCraft Labs</span>', tb.bar_of(html))
                self.assertIn(f'<link rel="icon" href="{up}labs-icon.svg?v={icon}" type="image/svg+xml">', html)
                self.assertRegex(tb.CSP.search(html).group(2), r"img-src [^;]*'self'")
        self.assertEqual(tb.problems(self.out), [])

    def test_the_check_finds_a_page_without_them(self):
        page = self.out / "support/index.html"
        good = page.read_text(encoding="utf-8")
        for old, new, want in (
            (r'<img class="labs-logo"[^>]*>', "", "has no fox"),
            (r"\.\./labs-fox", "labs-fox", "has no fox"),
            (r'<link rel="icon"[^>]*>', "", "want one tab icon"),
            (r"</head>", '<link rel="icon" href="x.svg"></head>', "want one tab icon"),
            (r"img-src 'self'", "img-src data:", "does not let the pictures load"),
        ):
            with self.subTest(old=old):
                text, n = re.subn(old, new, good)
                self.assertEqual(n, 1)
                page.write_text(text, encoding="utf-8")
                self.assertTrue(any(want in b for b in tb.problems(self.out)), want)
        page.write_text(good, encoding="utf-8")
        (self.out / tb.ICON).unlink()
        self.assertIn("no labs-icon.svg", tb.problems(self.out))

    def test_the_icon_of_a_taken_page_goes_and_its_other_links_stay(self):
        head = '<link rel="icon" href="icon.svg" type="image/svg+xml">\n<link rel="canonical" href="https://github.com/a/b">'
        html = tb.inject(sl.page("x", "", "abc1234").replace("</head>", head + "</head>"), Path("nc2sc/index.html"), [])
        self.assertEqual(html.count('rel="icon"'), 1)
        self.assertNotIn("icon.svg\" type=\"image/svg+xml\">\n<link rel=\"canonical", html)
        self.assertIn('rel="canonical"', html)

    def test_the_policy_opens_for_pictures_of_the_site_only(self):
        for old, new in (("img-src data:", "img-src data: 'self'"), ("img-src 'none'", "img-src 'self'"),
                         ("img-src 'self'", "img-src 'self'"), ("", "img-src 'self'")):
            parts = [p.strip() for p in tb.widen_csp(f"default-src 'none'; {old}").split(";")]
            self.assertEqual([p for p in parts if p.startswith("img-src")], [new])
            self.assertEqual(parts[0], "default-src 'none'")

    def test_the_pictures_go_up_with_the_index_and_stay_in_the_cache(self):
        self.assertLessEqual({tb.LOGO, tb.ICON}, set(smoke.files_of(self.out, "index")))
        stage = self.tmp / "pages"
        pages.stage(self.out, stage)
        asked = [url for url, _ in pages_check.addresses("https://x.example/", stage)]
        for name in tb.PICTURES:
            self.assertIn(f"https://x.example/{name}?v={versions.file_token(self.out / name)}", asked)
        self.assertIn(f'href="/{tb.ICON}?v={versions.file_token(self.out / tb.ICON)}"', (stage / "404.html").read_text())
        rule = (HERE / "pages_headers").read_text(encoding="utf-8").split("/labs-*.svg\n")[1].split("\n\n")[0]
        self.assertEqual([line.strip() for line in rule.splitlines()],
                         ["! Cache-Control", "Cache-Control: public, max-age=31536000, immutable"])

    def test_the_home_page_has_the_big_picture_beside_the_introduction(self):
        html = test_home.build()
        top = html[html.index('<div class="home-top">'):html.index("<section>")]
        self.assertIn('<p class="lead">', top)
        self.assertRegex(top, r'<img src="labs-home\.svg" width="280" height="257" alt="[^"]{10,60}">')
        self.assertTrue(home.DRAWING.is_file())
        self.assertRegex(home.PICTURE, versions.PICTURE)

    def test_ci_looks_at_the_pictures_in_a_browser(self):
        ci = (HERE.parent.parent / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        self.assertIn("node scripts/site/brand-test.mjs target/site", ci)


if __name__ == "__main__":
    unittest.main()
