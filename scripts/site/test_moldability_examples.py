"""Tests of the moldability example reports and the page's place on the site (CamCraftLabs#428).

    python3 -I -m unittest discover -s scripts/site -p 'test_moldability_examples.py'

The page tests run the real `mold` program: MOLD_CLI names a built one, else the test builds it with
cargo (skipped when cargo is missing).
"""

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
import moldability_examples as mx  # noqa: E402
import sitelib as sl  # noqa: E402
from test_site import write_site  # noqa: E402

CASES = mx.cases()
WEB = ROOT / "crates" / "moldability-web" / "web" / "index.html"


def cli_path() -> str | None:
    given = os.environ.get("MOLD_CLI")
    if given:
        return given
    if not shutil.which("cargo"):
        return None
    subprocess.run(["cargo", "build", "-q", "-p", "mold", "--release", "--locked"], cwd=ROOT, check=True)
    return str(ROOT / "target" / "release" / "mold")


class CaseListTests(unittest.TestCase):
    def test_the_cases_are_those_of_expected_json(self):
        self.assertEqual([n for n, _ in mx.SHOWS], list(CASES))
        self.assertGreaterEqual(len(CASES), 16)

    def test_every_case_says_what_it_shows_and_has_its_part(self):
        for n, shows in mx.SHOWS:
            self.assertGreater(len(shows), 20, n)
            self.assertTrue(shows.endswith("."), n)
            part = CASES[n].get("part", n)
            for ending in ("step", "brep.json"):
                self.assertTrue((ROOT / mx.PARTS / f"{part}.{ending}").is_file(), part)

    def test_a_setting_with_no_flag_is_an_error(self):
        self.assertEqual(mx.flags({"texture_depth": 0.05}), ["--texture", "0.05"])
        with self.assertRaises(KeyError):
            mx.flags({"new_setting": 1})

    def test_the_source_hosts_of_the_mold_rules_are_known(self):
        rules = "".join(p.read_text(encoding="utf-8") for p in (ROOT / "data" / "mold" / "rules").glob("*.json"))
        hosts = {h.lower() for h in cs.URL.findall(rules)}
        self.assertTrue(hosts)
        self.assertLessEqual(hosts, cs.SOURCE_HOSTS)
        self.assertNotIn("example.org", cs.SOURCE_HOSTS)


    def test_only_the_exact_command_and_cad_files_are_no_host_names(self):
        self.assertEqual(cs.bare_hosts("boss.step part.stl solid.draft", ".html"), [])
        for name in ("other.draft", "solid.draft.example.net", "solid.example", "box.internal"):
            self.assertEqual(cs.bare_hosts(f"see {name} here", ".html"), [name])


class WebPageTests(unittest.TestCase):
    """What the issue asks of the page: the examples, the plugin box and its install steps."""

    def test_links_to_the_examples_and_the_plugin(self):
        html = WEB.read_text(encoding="utf-8")
        self.assertIn('href="examples/"', html)
        box = re.search(r'<section id="install".*?</section>', html, re.S)
        self.assertIsNotNone(box)
        self.assertIn("<h2>Install in SolidCraft</h2>", box.group(0))
        self.assertIn('href="https://github.com/mkinney/solidcraft-moldability"', box.group(0))
        self.assertIn("Preferences &gt; Plugins", box.group(0))
        # The buttons as SolidCraft names them (docs/plugins.md of tangency-labs/solidcraft, "Installing"), and as
        # the page of the plugins says them (CamCraftLabs#1615).
        for button in ("Install from URL…", "Review package"):
            self.assertIn(f"<strong>{button}</strong>", box.group(0))
            self.assertIn(f"<b>{button}</b>", (Path(__file__).resolve().parent / "plugins_page.py").read_text(encoding="utf-8"))


class BuiltPagesTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cli = cli_path()
        if cls.cli is None:
            raise unittest.SkipTest("no mold program and no cargo")
        cls._tmp = tempfile.TemporaryDirectory()
        cls.site = Path(cls._tmp.name) / "site"
        cls.site.mkdir()
        write_site(cls.site)
        (cls.site / "moldability").mkdir()
        (cls.site / "moldability" / "index.html").write_text(sl.page("m", "<p>m</p>", "abc1234", here="moldability"))
        cls.out = cls.site / "moldability" / "examples"
        cls.rows = mx.build(cls.out, cls.cli, "abc1234")

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def test_one_page_per_case_and_an_index(self):
        want = sorted([*(f"{n}.html" for n in CASES), "index.html"])
        self.assertEqual(sorted(p.name for p in self.out.iterdir()), want)

    def test_the_built_site_passes_the_output_check(self):
        self.assertEqual(cs.check(self.site), [])

    def test_pages_show_the_expected_findings_pictures_and_sources(self):
        for row in self.rows:
            n = row["name"]
            page = (self.out / f"{n}.html").read_text(encoding="utf-8")
            rules = CASES[n]["rules"]
            with self.subTest(case=n):
                self.assertIn(sl.banner("moldability/examples"), page)
                self.assertIn(f"<h1>Mold check of the example {n}</h1>", page)
                self.assertNotIn(".brep.json", page)
                for rule in rules:
                    self.assertIn(f", {rule})", page)
                if not rules:
                    self.assertEqual(row["summary"], "no findings")
                    continue
                m = re.fullmatch(r"(\d+) problems? in (\d+) places?", row["summary"])
                self.assertIsNotNone(m, row["summary"])
                self.assertEqual(int(m.group(2)), sum(rules.values()))
                # Two pictures of the part, then a close-up and a sketch on each card.
                self.assertEqual(page.count("<svg"), 2 + 2 * int(m.group(1)))
                self.assertIn("<strong>Sources</strong>", page)
                self.assertIn('<ul class="fix">', page)

    def test_the_index_lists_each_case_with_its_settings_and_link(self):
        index = (self.out / "index.html").read_text(encoding="utf-8")
        for row in self.rows:
            self.assertIn(f'<a href="{row["name"]}.html">{row["name"]}</a>', index)
            self.assertIn(f"<td>{row['summary']}</td></tr>", index)
        self.assertIn("--process gravity-sand --material aluminium-a356", index)
        self.assertIn("../../site.css", index)

    def test_a_changed_page_form_is_an_error_not_a_silent_page(self):
        with self.assertRaises(RuntimeError):
            mx.case_page("<title>x</title></head><h1>y</h1>", "clean", "s.", "clean", [], "abc1234")
        with self.assertRaises(RuntimeError):
            mx.summary_of("<h2>Other</h2>")


if __name__ == "__main__":
    unittest.main()
