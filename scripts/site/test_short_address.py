"""Tests of the short addresses of external tools, <site>/pdf2sc/ (short_address.py). Our own synthetic site, no network."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import check_site as cs  # noqa: E402
import short_address as sa  # noqa: E402
import test_topbar  # noqa: E402
import topbar  # noqa: E402
import versions  # noqa: E402

COMMIT = test_topbar.COMMIT
URL = "https://mkinney.github.io/pdf2sc/"
REFRESH = f'<meta http-equiv="refresh" content="0; url={URL}">'


def files(out: Path) -> dict[str, bytes]:
    return {p.relative_to(out).as_posix(): p.read_bytes() for p in out.rglob("*") if p.is_file()}


class ShortAddress(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = Path(tmp.name) / "site"
        self.out.mkdir()
        test_topbar.build(self.out)
        self.before = files(self.out)
        sa.write(self.out, COMMIT)
        self.file = self.out / "pdf2sc" / "index.html"
        rel = self.file.relative_to(self.out)
        self.file.write_text(topbar.inject(self.file.read_text(), rel, topbar.web_tools()))
        versions.Versions(self.out).apply()

    def test_only_the_page_of_the_address_is_new(self):
        after = files(self.out)
        self.assertEqual(set(after) - set(self.before), {"pdf2sc/index.html"})
        self.assertEqual({k: after[k] for k in self.before}, self.before)

    def test_it_leads_there_without_a_script_and_has_a_link(self):
        html = self.file.read_text()
        self.assertEqual(html.count(REFRESH), 1)
        self.assertLess(html.index(REFRESH), html.index("</head>"))
        self.assertIn(f'<a href="{URL}">Go to pdf2sc</a>', html)
        self.assertIn("does not read the numbers by itself yet", html)
        self.assertEqual(sa.problems(self.out), [])

    def test_the_site_checks_pass(self):
        self.assertEqual(cs.check(self.out), [])
        self.assertEqual(topbar.problems(self.out), [])
        self.assertEqual(versions.Versions(self.out).problems(), [])

    def test_the_site_check_allows_that_tag_on_that_page_only(self):
        good = self.file.read_text()
        for bad in (good.replace(REFRESH, REFRESH.replace("/pdf2sc/", "/other/")),
                    good.replace(REFRESH, REFRESH + REFRESH),
                    good.replace("<h1>", f"{URL}<h1>")):
            self.file.write_text(bad)
            self.assertTrue(any("host name" in e for e in cs.check(self.out)))
        self.file.write_text(good)
        for rel in ("index.html", "support/index.html", "machinability/examples/index.html"):
            with self.subTest(rel=rel):
                page = self.out / rel
                text = page.read_text()
                page.write_text(text.replace("</head>", REFRESH + "</head>"))
                self.assertTrue(any(rel in e and "host name" in e for e in cs.check(self.out)))
                page.write_text(text)

    def test_the_check_finds_a_missing_or_wrong_address(self):
        good = self.file.read_text()
        for bad in (good.replace(REFRESH, ""), good.replace("Go to pdf2sc", "x")):
            self.file.write_text(bad)
            self.assertEqual(len(sa.problems(self.out)), 1)
        self.file.unlink()
        self.assertEqual(len(sa.problems(self.out)), 2)
        self.assertEqual(sa.main(["--check", str(self.out)]), 1)

    def test_only_an_external_web_tool_that_asks_for_it(self):
        self.assertEqual(list(sa.tools()), ["pdf2sc"])
        tool = {"id": "x", "row": "x", "label": "x", "web": True, "short": True, "url": "https://example.org/", "description": "d"}
        self.assertEqual(list(sa.tools({"tool": [tool]})), ["x"])
        for change in ({"id": "../x"}, {"web": False}, {"url": "http://example.org/"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                sa.tools({"tool": [tool | change]})
        with self.assertRaises(FileExistsError):  # never over a page of the site
            sa.write(self.out, COMMIT, {"tool": [tool | {"id": "support"}]})


class BuildSite(unittest.TestCase):
    def test_the_build_writes_the_address_and_build_sh_checks_it(self):
        with tempfile.TemporaryDirectory() as t:
            data = Path(t) / "gh.json"
            data.write_text(json.dumps({"repo": "mkinney/CamCraftLabs", "issues": [], "pulls": []}))
            self.assertEqual(bs.main(["--out", f"{t}/site", "--gh", str(data), "--commit", COMMIT]), 0)
            self.assertEqual(sa.problems(Path(t) / "site"), [])
        self.assertIn('short_address.py" --check "$out"', (HERE / "build.sh").read_text())


if __name__ == "__main__":
    unittest.main()
