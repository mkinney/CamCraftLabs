"""Tests of the hosts and the home path that check_site.py allows in CamCraft's own guide only (CamCraftLabs#1150).

Provenance: our own tests, from the "Done means" of CamCraftLabs#1150. The guide is built from the committed
pilot/docs-full, so a new host or a language with no name fails in the pull request that brings it.
"""

import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import sitelib as sl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
STUB = f"{sl.build_line(COMMIT)}\n"
MAC_FILE = "~/Library/Application Support/Claude/claude_desktop_config.json"
OWN = ("index.html", "nclint-web/index.html", "docs/index.html", "docs/camcraft/index.html", "docs/guidebook/index.html")
GUIDE_PAGE = "docs/guide/index.html"


def link(host: str) -> str:
    return f'<a href="https://{host}/x">x</a>'


class CommittedGuideTests(unittest.TestCase):
    def test_the_site_check_accepts_the_committed_guide(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            ds.build(out, COMMIT)
            (out / "site.css").write_text(sl.SITE_CSS)
            self.assertGreater(len(df.build(out, COMMIT)), 1)
            for site in (out, out / "nclint-web"):
                site.mkdir(exist_ok=True)
                (site / "index.html").write_text(sl.banner("" if site == out else site.name) + STUB)
            for check in (cs.check, dc.check, dfc.check):
                self.assertEqual(check(out), [], check.__module__)

    def test_docs_check_knows_each_language_that_has_a_name(self):
        self.assertEqual(dc.LANGS, {"en", *dl.LANGS})


class GuideOnlyTests(unittest.TestCase):
    def errors(self, rel: str, text: str) -> list[str]:
        """What check_site.py says about page REL with TEXT in it, in a site that is good without it."""
        with tempfile.TemporaryDirectory() as tmp:
            for name in {*OWN, GUIDE_PAGE}:
                page = Path(tmp) / name
                page.parent.mkdir(parents=True, exist_ok=True)
                page.write_text(sl.banner(sl.folder_of(name.rpartition("/")[0])) + STUB + (text if name == rel else ""), encoding="utf-8")
            return cs.check(Path(tmp))

    def test_the_guide_may_have_them(self):
        text = "".join(map(link, cs.GUIDE_LINK_HOSTS)) + f"http://127.0.0.1:8080/v1 <code>{MAC_FILE}</code>"
        self.assertEqual(self.errors(GUIDE_PAGE, text), [])

    def test_no_other_page_may_have_them(self):
        for rel in OWN:
            for host in cs.GUIDE_LINK_HOSTS:
                with self.subTest(rel=rel, host=host):
                    self.assertIn(f"{rel}: external link not allowed: https://{host}/x", self.errors(rel, link(host)))
                    if host not in cs.SOURCE_HOSTS:  # a cited source of a rule may be in text everywhere, as before
                        self.assertIn(f"{rel}: host name {host!r}", self.errors(rel, f"https://{host}/x"))
            self.assertIn(f"{rel}: host name '127.0.0.1'", self.errors(rel, "http://127.0.0.1:8080/v1"))
            self.assertIn(f"{rel}: home path: '~/L'", self.errors(rel, MAC_FILE))

    def test_the_guide_may_have_nothing_else(self):
        for text, what in (
                (link("other.example"), "external link not allowed: https://other.example/x"),
                (link("sub.claude.com"), "external link not allowed: https://sub.claude.com/x"),
                (link("claude.com.other.example"), "external link not allowed: https://claude.com.other.example/x"),
                ('<a href="http://claude.com/">x</a>', "external link not allowed: http://claude.com/"),
                ('<a href="https://127.0.0.1/">x</a>', "external link not allowed: https://127.0.0.1/"),
                ('<script src="https://claude.com/x.js"></script>', "external script not allowed: https://claude.com/x.js"),
                ("https://other.example/", "host name 'other.example'"),
                ("http://127.0.0.2/", "host name '127.0.0.2'"),
                ("~/Library/Other/x", "home path: '~/L'"),
                (MAC_FILE + ".bak", "home path: '~/L'"),
                (MAC_FILE + " ~/Library/Other/x", "home path: '~/L'"),
                ("/Users/someone/x", "home path: '/Users/someone'")):
            with self.subTest(text=text):
                self.assertIn(f"{GUIDE_PAGE}: {what}", self.errors(GUIDE_PAGE, text))


if __name__ == "__main__":
    unittest.main()
