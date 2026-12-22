"""Tests of the evaluation-site form of the support page (CamCraftLabs#39, CamCraftLabs#88). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import supportlib as sl

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")


class SitePageTests(unittest.TestCase):
    def test_site_form_has_banner_commit_and_the_safety_notice(self):
        html = build_page.build([], POSTS, {}, COMMIT, site_commit="abc1234")
        self.assertIn("Labs evaluation build - not a released tool", html)
        self.assertIn("Build commit: <code>abc1234</code>", html)
        self.assertIn("A tier is not a safety certificate", html)
        self.assertIn('<a href="../">All tools</a>', html)
        self.assertEqual([], build_page.missing_names(html, POSTS))

    def test_site_form_has_no_inline_script_or_style(self):
        html = build_page.build([], POSTS, {}, COMMIT, site_commit="abc1234")
        self.assertNotIn("<style>", html)
        self.assertNotIn("unsafe-inline", html)
        self.assertNotIn('style="', html)
        self.assertEqual(re.findall(r"<script\b[^>]*>(.*?)</script>", html, re.S), [""])
        self.assertIn('<script src="filter.js"></script>', html)
        self.assertIn("script-src 'self'", html)

    def test_local_form_is_unchanged(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertNotIn("labs-banner", html)
        self.assertIn("script-src 'unsafe-inline'", html)
        self.assertIn("function filt()", html)

    def test_site_files_hold_the_style_and_both_filters(self):
        files = build_page.site_files()
        self.assertIn("labs-banner", files["style.css"])
        self.assertIn("function filt()", files["filter.js"])
        self.assertIn("function mfilt()", files["filter.js"])

    def test_cli_site_needs_a_commit_and_writes_three_files(self):
        script = str(Path(build_page.__file__))
        with tempfile.TemporaryDirectory() as t:
            r = subprocess.run([sys.executable, "-I", script, "--site", t], capture_output=True, text=True)
            self.assertEqual(r.returncode, 2, r.stderr)
            r = subprocess.run([sys.executable, "-I", script, "--site", t, "--commit", "abc1234"],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(sorted(p.name for p in Path(t).iterdir()), ["filter.js", "index.html", "style.css"])


class ReportFormTests(unittest.TestCase):
    """The four-number report form of the page (CamCraftLabs#105): the same fields the
    Discord /report takes, the bands of the data, and the script that builds the link."""

    def data(self):
        import reportlib
        return build_page.report_data(reportlib.load(DATA))

    def test_the_page_carries_the_four_number_form(self):
        html = build_page.build([], POSTS, {}, COMMIT, report=self.data())
        for want in ('id="rp"', 'id="rp-post"', 'id="rp-machine"', 'id="rp-0"', 'id="rp-1"',
                     'id="rp-2"', 'id="rp-3"', 'id="rp-notes"', 'id="rp-go"', 'id="rp-out"',
                     "Report your machine", "Tormach 770MX", "Tormach PathPilot",
                     "support-report.yml", "var RPD=", "measured-part",
                     "1.250", "31.750", "+/-0.005", "+/-0.127"):
            self.assertIn(want, html)
        # the four measurements, in the order of the report
        self.assertEqual([m["id"] for m in self.data()["m"]],
                         ["length_x", "width_y", "bore_diameter", "bore_depth"])

    def test_the_site_form_keeps_the_report_script_in_filter_js(self):
        rd = self.data()
        html = build_page.build([], POSTS, {}, COMMIT, site_commit="abc1234", report=rd)
        self.assertNotIn("<script>", html)  # no inline script in the site form
        self.assertIn('<script src="filter.js"></script>', html)
        self.assertIn("Report your machine", html)
        files = build_page.site_files(rd)
        self.assertIn("var RPD=", files["filter.js"])
        self.assertIn("rp-go", files["filter.js"])
        self.assertIn("support-report.yml", files["filter.js"])

    def test_without_report_data_the_page_is_unchanged(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertNotIn('id="rp"', html)
        self.assertNotIn("var RPD=", html)

    def test_the_report_data_carries_the_bands_and_the_lists(self):
        rd = self.data()
        self.assertEqual(rd["m"][0]["ni"], 1.250)
        self.assertEqual(rd["m"][0]["nm"], 31.750)
        self.assertEqual(rd["m"][0]["bi"], 0.005)
        self.assertEqual(rd["m"][0]["bm"], 0.127)
        self.assertEqual(rd["t1"], "Gold")
        self.assertEqual(rd["t2"], "Silver")
        self.assertIn("Tormach PathPilot", rd["posts"])
        self.assertIn(["Tormach | Tormach 770MX", "Tormach PathPilot", "mill (VMC)"],
                      [m[:3] for m in rd["machines"]])
        self.assertEqual(rd["release"], COMMIT[:12])
        self.assertEqual(rd["feature"], "3-axis-contour")
        self.assertEqual(rd["material"], "aluminium: 6061")
        self.assertTrue(rd["repo"].startswith("https://github.com/"))

    def test_the_cli_builds_a_site_with_the_report_form(self):
        script = str(Path(build_page.__file__))
        with tempfile.TemporaryDirectory() as t:
            r = subprocess.run([sys.executable, "-I", script, "--site", t, "--commit", "abc1234"],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            index = (Path(t) / "index.html").read_text()
            filt = (Path(t) / "filter.js").read_text()
            self.assertIn('id="rp"', index)
            self.assertIn("var RPD=", filt)


def tables(html):
    return re.findall(r"<table.*?</table>", html, re.S)


class SortedTablesTests(unittest.TestCase):
    """Owner request 2026-12-07: every table is alphabetical, case-insensitive, by its first column.
    The per-tier summary keeps its tier order (a scale, not a list)."""

    def test_posts_table_is_alphabetical_by_name(self):
        posts = [{**POSTS[0], "name": n} for n in ("zeta", "Beta", "alpha", "Gamma")]
        html = build_page.build([], posts, {}, COMMIT)
        names = re.findall(r'<tr data-post="([^"]*)"', html)
        self.assertEqual(names, ["alpha", "Beta", "Gamma", "zeta"])

    def test_tier_summary_keeps_tier_order(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        got = re.findall(r't-(\w+)">', tables(html)[0])
        self.assertEqual(got, list(sl.TIERS))

    def test_report_rows_sorted_by_feature_then_machine(self):
        base = {"tier": "Silver", "evidence": "", "control": "", "nc_software": "", "release": "",
                "post_hash": "0" * 12, "tester": "", "notes": ""}
        rows = [{**base, "feature": f, "machine": m} for f, m in
                (("turning", "b mill"), ("Milling", "Z mill"), ("milling", "a Mill"), ("milling", "B mill"))]
        got = re.findall(r"<tr><td>([^<]*)</td><td>[^<]*</td><td>[^<]*</td><td>([^<]*)</td>", build_page.report_table(rows))
        self.assertEqual(got, sorted(got, key=lambda g: (g[0].lower(), g[1].lower())))
        self.assertEqual([g[0].lower() for g in got], ["milling", "milling", "milling", "turning"])
        self.assertEqual([g[1] for g in got][:3], ["a Mill", "B mill", "Z mill"])


class SortedStatusTablesTests(unittest.TestCase):
    def test_machines_mix_candidates_alphabetically_and_requested_and_status_sorted(self):
        import page_status as ps
        import statuslib as st
        _mc, machines = st.load_machines(DATA / "machines.toml")
        types, caps = st.load_capabilities(DATA / "capabilities.toml")
        families = st.load_materials(DATA / "materials.toml")
        status_rows, asks = st.load_status(DATA / "status.toml")
        cand = lambda v, m, n: {"vendor": v, "model": m, "type": types[0], "control": "x", "status": "open",
                                "issues": list(range(n)), "capabilities": []}
        cands = [cand("zzz", "Last", 9), cand("AAA", "first", 1), cand(machines[0]["vendor"].lower(), "mid", 5)]
        html = ps.machines_section(machines, cands, caps, [], status_rows, asks, families, types)
        got = re.findall(r'<tr data-machine="[^"]*"[^>]*><td><b>([^<]*)</b><br>([^<]*)', html)
        keys = [(v.lower(), m.lower()) for v, m in got]
        self.assertEqual(keys, sorted(keys))
        self.assertIn(("AAA", "first"), got)
        self.assertIn(("zzz", "Last"), got)
        self.assertEqual(len(got), len(machines) + 3)
        rq = ps.requested_section(cands)
        names = re.findall(r"<tr><td>([^<]*)</td>", rq)
        self.assertEqual(names, sorted(names, key=str.lower))
        self.assertEqual(names[0], "AAA first")  # one request, yet first: alphabetical, not by count
        st_html = ps.status_section(status_rows[::-1], asks)
        posts = re.findall(r"<tr><td><b>([^<]*)</b>", st_html)
        self.assertEqual(posts, sorted(posts, key=str.lower))
        self.assertEqual(len(posts), len(status_rows))


if __name__ == "__main__":
    unittest.main()
