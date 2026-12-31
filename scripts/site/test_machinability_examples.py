"""Tests of the machinability example reports (CamCraftLabs#256).

    python3 -I -m unittest discover -s scripts/site -p 'test_machinability_examples.py'

The page tests run the real `machinability` program: MACHINABILITY_CLI names a built one, else the test
builds it with cargo (skipped when cargo is missing). MACHINABILITY_SOLIDCRAFT_TESTS=1 also builds the
pages from the SolidCraft designs (needs SolidCraft headless and the STEP reader) and compares them.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import machinability_examples as mx  # noqa: E402
import sitelib as sl  # noqa: E402
from test_site import write_site  # noqa: E402

EXPECTED = json.loads((ROOT / "data" / "machinability" / "expected.json").read_text(encoding="utf-8"))["parts"]
WEB = ROOT / "crates" / "machinability-web" / "web" / "index.html"
DOCS = ROOT / "docs" / "machinability.md"
NAMES = [n for n, _ in mx.PARTS]


def cli_path() -> str | None:
    given = os.environ.get("MACHINABILITY_CLI")
    if given:
        return given
    if not shutil.which("cargo"):
        return None
    subprocess.run(["cargo", "build", "-q", "-p", "machinability", "--release", "--locked"], cwd=ROOT, check=True)
    return str(ROOT / "target" / "release" / "machinability")


def score_part(page: str) -> str:
    """The part of a page that comes from the analysis (from the score on), the same for both inputs."""
    at = page.index('<p><span class="score">')
    return page[at:]


class PartListTests(unittest.TestCase):
    def test_the_parts_are_the_designs(self):
        # Ten when #256 was written; slot_plate (CamCraftLabs#264) made it eleven, the three
        # B-spline parts (CamCraftLabs#258) fourteen, machinability_demo (CamCraftLabs#267)
        # fifteen, edge_round (CamCraftLabs#291) sixteen and drafted_rib (CamCraftLabs#308)
        # seventeen.
        self.assertEqual(sorted(NAMES), mx.design_names())
        self.assertEqual(len(NAMES), 17)
        for n in ("slot_plate", "loft_boss", "loft_overhang", "spline_logo", "machinability_demo", "edge_round", "drafted_rib"):
            self.assertIn(n, NAMES)

    def test_the_page_and_docs_give_no_fixed_part_count(self):
        # A fixed count went stale when a design was added; the index counts its rows.
        self.assertNotIn("10 SolidCraft", WEB.read_text(encoding="utf-8"))
        self.assertNotIn("ten SolidCraft", DOCS.read_text(encoding="utf-8"))

    def test_every_part_has_stored_output_and_expected_findings(self):
        for n in NAMES:
            self.assertTrue((ROOT / mx.source(n, False)).is_file(), n)
            self.assertIn(n, EXPECTED)
            self.assertTrue((ROOT / mx.source(n, True)).is_file(), n)

    def test_every_part_says_what_it_shows(self):
        for n, shows in mx.PARTS:
            self.assertGreater(len(shows), 20, n)
            self.assertTrue(shows.endswith("."), n)


class PagePostProcessTests(unittest.TestCase):
    RAW = (
        '<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8"><title>machinability: data/x.brep.json</title>'
        "<style>a{}</style></head><body>\n<h1>Machinability of data/x.brep.json</h1>\n"
        '<p><span class="score">90</span></p></body></html>\n'
    )

    def test_banner_title_links_and_what_it_shows(self):
        page = mx.part_page(self.RAW, "x", "Shows a thing.", "data/x.brep.json", "abc1234", False)
        self.assertIn(sl.banner("machinability/examples"), page)
        self.assertTrue(page.endswith(sl.build_line("abc1234") + "\n</body></html>\n"), page[-300:])
        self.assertIn("<title>machinability example: x - CamCraft Labs</title>", page)
        self.assertIn("<h1>Machinability of the example part x</h1>", page)
        self.assertIn("Shows a thing.", page)
        self.assertIn("labs-banner", page)  # the banner style is inline: the page's policy allows no style file
        for link in ('href="./"', 'href="../"', 'href="../../"', "designs/x.sc"):
            self.assertIn(link, page)
        self.assertNotIn("data/x.brep.json</h1>", page)

    def test_a_changed_page_form_is_an_error_not_a_silent_page(self):
        for broken in (self.RAW.replace("<title>", "<title>z"), self.RAW.replace("<h1>", "<h2>")):
            with self.assertRaises(RuntimeError):
                mx.part_page(broken, "x", "s.", "data/x.brep.json", "abc1234", False)


class SourceHostTests(unittest.TestCase):
    def test_source_hosts_come_from_the_machinability_data_only(self):
        self.assertIn("www.sandvik.coromant.com", cs.SOURCE_HOSTS)
        self.assertNotIn("example.org", cs.SOURCE_HOSTS)

    def test_a_source_host_is_allowed_in_text_and_as_a_noopener_anchor_only(self):
        host = sorted(cs.SOURCE_HOSTS)[0]
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out)
            (out / "status" / "index.html").write_text(sl.page("status", f"<p>Source: https://{host}/a</p>", "abc1234"))
            self.assertEqual(cs.check(out), [])
            # CamCraftLabs#269: a source link of a finding card, new tab and rel="noopener".
            card = f'<a href="https://{host}/a" target="_blank" rel="noopener">https://{host}/a</a>'
            (out / "status" / "index.html").write_text(sl.page("status", card, "abc1234"))
            self.assertEqual(cs.check(out), [])
            # Anything else to that host is still refused: no noopener, plain http, src, a stylesheet.
            for bad in (
                f'<a href="https://{host}/a">s</a>',
                f'<a href="http://{host}/a" rel="noopener">s</a>',
                f'<img src="https://{host}/a.png" alt="">',
                f'<link rel="stylesheet noopener" href="https://{host}/a.css">',
            ):
                with self.subTest(bad=bad):
                    (out / "status" / "index.html").write_text(sl.page("status", bad, "abc1234"))
                    self.assertTrue(any("external link" in e for e in cs.check(out)), cs.check(out))
            (out / "status" / "index.html").write_text(sl.page("status", "<p>see https://other.example.net/a</p>", "abc1234"))
            self.assertTrue(any("other.example.net" in e for e in cs.check(out)))


class WebPageNoteTests(unittest.TestCase):
    """The machinability page links the examples and has the note on SolidCraft designs (owner, 2026-12-10)."""

    def setUp(self):
        self.html = WEB.read_text(encoding="utf-8")
        self.docs = DOCS.read_text(encoding="utf-8")
        m = re.search(r'<p id="sc-note"[^>]*>(.*?)</p>', self.html, re.S)
        self.assertIsNotNone(m, "no note next to the file input")
        self.note = m.group(1)

    def test_links_to_the_examples(self):
        self.assertIn('href="examples/"', self.html)
        self.assertIn("https://labs.craftydevs.org/machinability/examples/", self.docs)

    def test_note_is_next_to_the_file_input_and_short(self):
        self.assertLess(self.html.index('id="file"'), self.html.index('id="sc-note"'))
        self.assertLess(self.html.index('id="sc-note"'), self.html.index('<div class="settings">'))
        self.assertLessEqual(len([ln for ln in self.note.splitlines() if ln.strip()]), 3)

    def test_more_link_goes_to_the_docs_section(self):
        m = re.search(r'href="https://github\.com/mkinney/CamCraftLabs/blob/main/docs/machinability\.md#([a-z-]+)"', self.note)
        self.assertIsNotNone(m)
        headings = re.findall(r"(?m)^#+ (.+)$", self.docs)
        slugs = {re.sub(r"[^a-z0-9 -]", "", h.lower()).replace(" ", "-") for h in headings}
        self.assertIn(m.group(1), slugs)

    def test_thread_data_is_coming_until_it_works(self):
        # Owner: state (1) and (3) as working only once CamCraftLabs#264 and the design reader do them.
        # CamCraftLabs#264 (PR #287) does (1) in the CLI and MCP; (3) is still coming.
        coming = self.note[self.note.index("Coming:"):]
        works = self.note[: self.note.index("Coming:")]
        self.assertIn("thread and hole data", coming)
        self.assertNotIn("rounding sharp corners", coming)
        self.assertIn("keeps its parameters", works)
        self.assertIn("rounding sharp corners", works)
        self.assertIn("**Fixes as real features (works now).**", self.docs)
        self.assertNotIn("CamCraftLabs#264 is in review", self.docs)
        self.assertIn("**Thread and hole data from the design (coming).**", self.docs)
        self.assertIn("**Parameters (works now).**", self.docs)


class BuiltPagesTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cli = cli_path()
        if cls.cli is None:
            raise unittest.SkipTest("no machinability program and no cargo")
        cls._tmp = tempfile.TemporaryDirectory()
        cls.site = Path(cls._tmp.name) / "site"
        cls.site.mkdir()
        write_site(cls.site)
        (cls.site / "machinability").mkdir()
        (cls.site / "machinability" / "index.html").write_text(sl.page("m", "<p>m</p>", "abc1234", here="machinability"))
        cls.out = cls.site / "machinability" / "examples"
        cls.rows = mx.build(cls.out, cls.cli, "abc1234")

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def test_one_page_per_part_and_an_index(self):
        self.assertEqual(sorted(p.name for p in self.out.iterdir()), sorted([*(f"{n}.html" for n in NAMES), "index.html"]))

    def test_the_built_site_passes_the_output_check(self):
        self.assertEqual(cs.check(self.site), [])

    def test_pages_show_the_expected_findings_score_pictures_and_sources(self):
        for row in self.rows:
            n = row["name"]
            exp = EXPECTED[n]
            page = (self.out / f"{n}.html").read_text(encoding="utf-8")
            with self.subTest(part=n):
                self.assertEqual(row["findings"], sum(exp["rules"].values()))
                lo, hi = exp["score"]
                self.assertTrue(lo <= row["score"] <= hi, row["score"])
                # Repeated findings are grouped (CamCraftLabs#263): the heading counts problems and places.
                if row["findings"]:
                    self.assertIn(f"<h2>Findings: {row['summary']}</h2>", page)
                    m = re.fullmatch(r"(\d+) problems? in (\d+) places?", row["summary"])
                    problems, places = int(m.group(1)), int(m.group(2))
                    self.assertEqual(places, row["findings"])
                else:
                    self.assertEqual(row["summary"], "no findings")
                    # CamCraftLabs#337: the one-line headline, the checks in a closed list, no dot legend.
                    self.assertIn('<h2>Findings</h2>\n<p class="clean"><strong>No problems found.</strong></p>\n', page)
                    self.assertRegex(page, r'<details class="checks"><summary>What was checked \(\d+ checks\)</summary><ul><li>')
                    self.assertNotIn("A numbered dot", page)
                    self.assertIn("<h2>The part</h2>", page)
                    problems = 0
                # Two pictures of the part (one plain one with no findings, CamCraftLabs#337), a
                # close-up on each card (CamCraftLabs#269): one card per problem, not per place; and
                # each rule's sketch once on the page, on its first card (CamCraftLabs#426).
                sketches = sum(1 for k in exp["rules"].values() if k)
                self.assertEqual(page.count("<svg"), (2 if problems else 1) + problems + sketches)
                self.assertNotIn(mx.source(n, False), score_part(page))  # the pictures are labelled with the part name
                # The setups line of CamCraftLabs#261 ("1 setup: top", "3 setups: top, front, right"),
                # with the six sides allowed as expected.json (three_setups needs three).
                n_setups = exp["setups"]
                self.assertIn(f"{n_setups} setup{'' if n_setups == 1 else 's'}: ", page)
                self.assertIn("<code>--directions 6</code>", page)
                for rule in exp["rules"]:
                    self.assertIn(f", {rule})", page)
                if exp["rules"]:
                    self.assertIn("<strong>Sources</strong>", page)
                    self.assertIn('<ul class="fix">', page)

    def test_index_lists_each_part_with_score_findings_and_link(self):
        index = (self.out / "index.html").read_text(encoding="utf-8")
        for row in self.rows:
            self.assertIn(f'<a href="{row["name"]}.html">{row["name"]}</a>', index)
            self.assertIn(f"<td>{row['score']:.0f}</td>", index)
            self.assertIn(row["shows"], index)
            self.assertIn(f"<td>{row['summary']}</td></tr>", index)
        self.assertIn("../../site.css", index)

    def test_the_slot_plate_corners_are_one_problem(self):
        # CamCraftLabs#263: the 72 equal slot corners are one problem, not 72 cards.
        row = next(r for r in self.rows if r["name"] == "slot_plate")
        self.assertEqual(row["summary"], "2 problems in 73 places")
        page = (self.out / "slot_plate.html").read_text(encoding="utf-8")
        self.assertIn("<h2>Findings: 2 problems in 73 places</h2>", page)
        self.assertIn(": 72 places", page)

    @unittest.skipUnless(os.environ.get("MACHINABILITY_SOLIDCRAFT_TESTS") == "1", "needs SolidCraft headless")
    def test_the_designs_give_the_same_pages(self):
        with tempfile.TemporaryDirectory() as t:
            rows = mx.build(Path(t), self.cli, "abc1234", from_designs=True)
            self.assertEqual(rows, self.rows)
            for n in NAMES:
                with self.subTest(part=n):
                    a = (Path(t) / f"{n}.html").read_text(encoding="utf-8")
                    b = (self.out / f"{n}.html").read_text(encoding="utf-8")
                    self.assertEqual(score_part(a), score_part(b))
                    self.assertNotIn(mx.source(n, True), score_part(a))


if __name__ == "__main__":
    unittest.main()
