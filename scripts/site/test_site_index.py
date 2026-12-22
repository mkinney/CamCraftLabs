"""Tests of the evaluation site's index (CamCraftLabs#88, layout of CamCraftLabs#457).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no built binary: the issue data is inline and the output folders are synthetic.
"""

import re
import sys
import tempfile
import unittest
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import check_site as cs  # noqa: E402
import sitelib as sl  # noqa: E402
import status as st  # noqa: E402
from test_site import BODY_OPEN, data, issue, pr, write_site  # noqa: E402


def rows_of(html: str) -> list[str]:
    return re.findall(r"<tr><td>.*?</tr>", html)


class IndexTests(unittest.TestCase):
    def setUp(self):
        d = data([issue(7, body=BODY_OPEN), issue(8, "CLOSED", "", "COMPLETED")], [pr(5, "Refs #7"), pr(6, "Fixes #8")])
        self.entries = [
            {"id": "a", "group": "check", "name": "tool-a", "desc": "Does A", "search": "tool a", **st.tool_status([7], d)},
            {"id": "b", "group": "facts", "name": "tool-b", "desc": "Does B", **st.tool_status([8], d)},
            {"id": "c", "group": "review", "name": "tool-c", "desc": "Does C", **st.tool_status([99], d)},
        ]
        self.html = bs.index_html(self.entries, "owner/labs", "abc1234")

    def test_index_rows_show_status_and_keep_the_evidence(self):
        html = self.html
        self.assertIn('<a href="a/">tool-a</a>', html)
        self.assertLess(html.index("Check posted G-code"), html.index("Control facts"))
        self.assertLess(html.index("Control facts"), html.index("Review and project tools"))
        self.assertIn("st-works", html)
        self.assertIn("st-unknown", html)
        # The computed rules still decide; the numbers are kept, in the evidence block.
        self.assertIn("https://github.com/owner/labs/pull/5", html)
        self.assertIn("https://github.com/owner/labs/issues/7", html)
        self.assertIn("second", html)

    def test_three_columns_and_no_number_column(self):
        # CamCraftLabs#457: Tool, What it does, Status. No "Issues and merged PRs" or "What remains" column.
        self.assertEqual(re.findall(r"<th>([^<]*)</th>", self.html), ["Tool", "What it does", "Status"] * 3)
        self.assertNotIn("Issues and merged PRs", self.html)
        for row in rows_of(self.html):
            self.assertEqual(row.count("<td>"), 3, row)

    def test_partial_is_shown_as_pilot(self):
        row_a = rows_of(self.html)[0]
        self.assertIn('<span class="st st-pilot">pilot</span>', row_a)
        self.assertNotIn(">partial<", self.html)
        self.assertEqual(bs.LABELS["partial"], "pilot")

    def test_numbers_are_only_inside_one_collapsed_evidence_block_per_tool(self):
        for row in rows_of(self.html):
            self.assertEqual(row.count('<details class="ev">'), 1, row)
            self.assertNotIn("<details open", row)
            outside = re.sub(r"<details.*?</details>", "", row)
            self.assertNotRegex(outside, r">#\d+<", row)

    def test_what_remains_is_one_search_link_only_when_something_is_open(self):
        a, b, _ = rows_of(self.html)
        self.assertEqual(a.count('class="remains"'), 1)
        outside = re.sub(r"<details.*?</details>", "", a)
        links = re.findall(r'href="(https://github[^"]*)"', outside)
        self.assertEqual(len(links), 1, outside)
        self.assertEqual(links[0], bs.open_issues_url("owner/labs", "tool a"))
        self.assertIn("is%3Aopen", links[0])
        self.assertIn("in%3Atitle", links[0])
        self.assertNotIn("remains", b)  # tool-b: every tracked issue done
        self.assertNotIn("nothing open", self.html)

    def test_no_open_issues_link_when_no_tracked_issue_is_open(self):
        # An issue closed as not planned remains, but a search for open issues would not show it.
        dropped, still_open = issue(7, "CLOSED", "", "NOT_PLANNED"), issue(8)
        for issues, link in (([dropped], False), ([dropped, still_open], True)):
            e = st.tool_status([i["number"] for i in issues], data(issues, [pr(5, "Refs #7")]))
            html = bs.index_html([{"id": "a", "group": "check", "name": "tool-a", "desc": "Does A", **e}], "owner/labs", "c")
            outside = re.sub(r"<details.*?</details>", "", rows_of(html)[0])
            self.assertEqual("Work remains: see Evidence" in outside, not link, outside)
            self.assertEqual("/issues?q=" in outside, link, outside)

    def test_the_evidence_label_follows_the_dark_palette_of_the_top_bar(self):
        # topbar.css (CamCraftLabs#427) sets --labs-muted for each theme; a fixed #555 is unreadable on dark.
        self.assertIn("details.ev summary{cursor:pointer;color:var(--labs-muted,#555)}", sl.SITE_CSS)
        self.assertIn("--labs-muted:", (HERE / "topbar.css").read_text(encoding="utf-8"))

    def test_search_defaults_to_the_row_name(self):
        readme = "## Utilities\n\n| Tool | What | Status |\n|---|---|---|\n| a | Does A | x |\n| b | Does B | x |\n"
        registry = {
            "tool": [
                {"id": "a", "row": "a", "group": "check", "web": True, "issues": [1]},
                {"id": "b", "row": "b", "group": "check", "web": True, "issues": [2], "search": "bee tool"},
            ]
        }
        self.assertEqual([e["search"] for e in bs.compute_entries(readme, registry, data([]))], ["a", "bee tool"])

    def test_search_finds_the_tracked_issues_of_every_web_tool(self):
        # A reopened tracked issue must be in the result of "Work remains: open issues".
        import tomllib

        titles = {
            20: "Bring your own library: import and export of references and formula facts",
            27: "nc-lint web: a browser linter (WebAssembly) for craftydevs.org",
            33: "machinability: rate how easy a part is to mill (SolidCraft file, STEP), as an MCP server and a web page",
            39: "support-tiers: a machine and post support rating (Native to Borked), prototype of NeoTech/Camcraft#5157",
            88: "Evaluation site: deploy each Labs tool to craftydevs.org/camcraft/labs/<tool>",
            97: "machinability: SolidCraft input, browser page, last checks and page citations",
            232: "mold: part checks for injection (draft, undercut, wall, corners, ribs, thick sections)",
            371: "moldability: SolidCraft plugin for the mold checks, released from mkinney/solidcraft-moldability",
            428: "moldability web page, like machinability's: check a part in the browser (wasm), examples, docs",
            663: "Post checker: check posted G-code against control facts, with an rs274 cross-check",
            668: "G-code to solid: simulate a program, show what it cuts, compare with the model "
                 "(level 1); rebuild a SolidCraft model (level 2)",
        }
        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        for t in (t for t in reg["tool"] if t.get("web")):
            terms = t.get("search", t.get("row"))
            terms = [terms] if isinstance(terms, str) else terms
            for n in t.get("issues", []):
                self.assertTrue(any(w.lower() in titles[n].lower() for w in terms), f"{t['id']}: #{n} not found")

    def test_a_search_list_is_one_link_with_the_title_qualifier_at_each_term(self):
        q = parse_qs(urlsplit(bs.open_issues_url("owner/labs", ["a b", "c"])).query)["q"]
        self.assertEqual(q, ['is:issue is:open (in:title "a b" OR in:title "c")'])
        q = parse_qs(urlsplit(bs.open_issues_url("owner/labs", "a b")).query)["q"]
        self.assertEqual(q, ['is:issue is:open in:title "a b"'])

    def test_intro_sentence_moved_to_the_footer(self):
        head = self.html[: self.html.index("<h2>")]
        self.assertNotIn("Status is computed", head)
        foot = self.html[self.html.index("<footer") :]
        self.assertIn("Status is computed from the issues and merged pull requests", foot)
        self.assertIn("docs/decisions/88-evaluation-site.md", foot)
        self.assertEqual(self.html.count("88-evaluation-site.md"), 1)

    def test_new_index_passes_the_output_check(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out)
            entries = [dict(e, id=i) for e, i in zip(self.entries, ["nclint-web", "r1", "r1"])]
            (out / "index.html").write_text(bs.index_html(entries, "owner/labs", "abc1234"))
            self.assertEqual(cs.check(out), [])

    def test_empty_groups_are_left_out(self):
        e = {"id": "a", "group": "check", "name": "tool-a", "desc": "Does A", **st.tool_status([99], data([]))}
        html = bs.index_html([e], "owner/labs", "abc1234")
        self.assertIn("Check posted G-code", html)
        self.assertNotIn("Control facts", html)
        self.assertNotIn("Review and project tools", html)

    def test_only_web_tools_are_listed(self):
        readme = "## Utilities\n\n| Tool | What | Status |\n|---|---|---|\n| a | Does A | x |\n| b | Does B | x |\n| c | Does C | x |\n"
        registry = {
            "tool": [
                {"id": "a", "row": "a", "group": "check", "web": True, "issues": [1]},
                {"id": "b", "row": "b", "group": "check", "issues": [2]},
            ]
        }
        entries = bs.compute_entries(readme, registry, data([]))
        self.assertEqual([e["id"] for e in entries], ["a"])  # b has no browser build; c is not registered

    def test_registry_lists_the_live_page_and_the_support_page_as_web_tools(self):
        import tomllib

        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        self.assertEqual(
            [t["id"] for t in reg["tool"] if t.get("web")],
            ["nclint-web", "postcheck-web", "formulas-web", "machinability", "moldability", "nc2sc", "docs",
             "support"],
        )
        self.assertTrue(all(t["group"] in dict(bs.GROUPS) for t in reg["tool"]))

    def test_a_tool_with_its_own_url_is_listed_and_links_out(self):
        # CamCraftLabs#994: nc2sc has its own repository and page; the index lists it with its
        # one-line description and links to the address, and the output check accepts that link.
        import tomllib

        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        readme = "## Utilities\n\n| Tool | What | Status |\n|---|---|---|\n"
        entries = [e for e in bs.compute_entries(readme, reg, data([])) if e["id"] == "nc2sc"]
        self.assertEqual(len(entries), 1)
        self.assertEqual(entries[0]["name"], "G-code to SolidCraft")
        self.assertIn("independent of Tangency Labs", entries[0]["desc"])
        html = bs.index_html(entries, "owner/labs", "abc1234")
        self.assertIn('<a href="https://mkinney.github.io/nc2sc/" rel="noopener">G-code to SolidCraft</a>', html)
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out)
            (out / "index.html").write_text(html)
            self.assertEqual(cs.check(out), [])

    def test_build_script_makes_a_page_for_every_web_tool(self):
        # A web tool on the index links <id>/; build.sh must build that folder, or the link breaks.
        import tomllib

        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        script = (HERE / "build.sh").read_text(encoding="utf-8")
        built = set(re.findall(r'--live "([a-z0-9-]+)=', script))
        built |= set(re.findall(r'--site "\$out/([a-z0-9-]+)"', script))
        built.add("docs")  # the translations: docs_site.py writes <out>/docs/ (CamCraftLabs#768)
        for t in reg["tool"]:
            # A tool with its own `url` has its page elsewhere (CamCraftLabs#994): no folder here.
            if t.get("web") and not t.get("url"):
                self.assertIn(t["id"], built, f"build.sh builds no page for {t['id']}")
        self.assertIn("sh crates/formulas-web/build.sh", script)
        self.assertIn("docs_site.py", script)

    def test_live_argument_names_the_page_folder(self):
        import argparse

        self.assertEqual(bs.live_arg("machinability=t/mw"), ("machinability", Path("t/mw")))
        self.assertEqual(bs.live_arg("t/nclint-web"), ("nclint-web", Path("t/nclint-web")))
        for bad in ("../x=t", "A=t", "=t"):
            with self.assertRaises(argparse.ArgumentTypeError):
                bs.live_arg(bad)

    def test_live_page_gets_banner_commit_and_style(self):
        with tempfile.TemporaryDirectory() as t:
            live, dest = Path(t) / "live", Path(t) / "out" / "nclint-web"
            live.mkdir()
            (live / "index.html").write_text("<!doctype html><body><main><h1>x</h1></main></body>")
            (live / "style.css").write_text("body{}")
            bs.add_live_page(live, dest, "abc1234")
            html = (dest / "index.html").read_text()
            self.assertIn(sl.BANNER, html)
            self.assertIn("Build commit: <code>abc1234</code>", html)
            self.assertIn("labs-banner", (dest / "style.css").read_text())



if __name__ == "__main__":
    unittest.main()
