"""Tests of the evaluation site (CamCraftLabs#88): status rules, README parsing, the output check.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no built binary: the issue data is inline and the output folders are synthetic.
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
import status as st  # noqa: E402
import versions  # noqa: E402

ROOT = HERE.parent.parent

BODY_OPEN = "## Why\nx\n\n## Done means\n\n- [x] first\n- [ ] second\n- [ ] third\n\n## Notes\n- [ ] not a done item\n"
BODY_ALL = "## Done means\n- [x] a\n- [X] b\n"


def data(issues, pulls=()):
    return {"repo": "owner/labs", "issues": list(issues), "pulls": list(pulls)}


def issue(n, state="OPEN", body="", reason=None):
    return {"number": n, "title": f"t{n}", "state": state, "stateReason": reason, "body": body}


def pr(n, text):
    return {"number": n, "title": "x", "body": text}


class StatusTests(unittest.TestCase):
    def test_done_items_stop_at_the_next_heading(self):
        items = st.done_items(BODY_OPEN)
        self.assertEqual(items, [(True, "first"), (False, "second"), (False, "third")])

    def test_no_done_means_gives_no_items(self):
        self.assertEqual(st.done_items("- [ ] loose item"), [])
        self.assertEqual(st.done_items(None), [])

    def test_merged_for_reads_closing_and_part_references(self):
        prs = [pr(5, "Fixes #7"), pr(6, "Refs #7."), pr(8, "see CamCraftLabs#7"), pr(9, "Fixes #70"), pr(10, "nothing")]
        self.assertEqual(st.merged_for(7, prs), [5, 6, 8])

    def test_merged_for_ignores_other_repositories(self):
        prs = [
            pr(5, "Refs NeoTech/Camcraft#7"),
            pr(6, "Fixes someone/other-repo#7"),
            pr(7, "Fixes mkinney/CamCraftLabs#7"),
            pr(8, "Closes #7"),
        ]
        self.assertEqual(st.merged_for(7, prs), [7, 8])

    def test_planned_without_a_merged_pr(self):
        r = st.tool_status([7], data([issue(7, body=BODY_OPEN)]))
        self.assertEqual(r["status"], "planned")
        self.assertEqual(len(r["remaining"]), 2)

    def test_partial_with_a_merged_pr_and_open_items(self):
        r = st.tool_status([7], data([issue(7, body=BODY_OPEN)], [pr(5, "Refs #7")]))
        self.assertEqual(r["status"], "partial")
        self.assertEqual(r["prs"], [5])
        self.assertEqual([x.split(": ", 1)[1] for x in r["remaining"]], ["second", "third"])

    def test_works_when_closed_as_completed(self):
        r = st.tool_status([7], data([issue(7, "CLOSED", BODY_OPEN, "COMPLETED")], [pr(5, "Fixes #7")]))
        self.assertEqual(r["status"], "works")
        self.assertEqual(r["remaining"], [])

    def test_works_when_open_with_every_item_checked_and_a_merged_pr(self):
        self.assertEqual(st.tool_status([7], data([issue(7, body=BODY_ALL)], [pr(5, "Refs #7")]))["status"], "works")

    def test_all_checked_without_a_merged_pr_is_not_works(self):
        self.assertEqual(st.tool_status([7], data([issue(7, body=BODY_ALL)]))["status"], "planned")

    def test_closed_as_not_planned_is_not_works(self):
        r = st.tool_status([7], data([issue(7, "CLOSED", "", "NOT_PLANNED")]))
        self.assertNotEqual(r["status"], "works")
        self.assertIn("not planned", r["remaining"][0])

    def test_open_without_a_section_says_so_and_is_not_works(self):
        r = st.tool_status([7], data([issue(7)], [pr(5, "Fixes #7")]))
        self.assertEqual(r["status"], "partial")
        self.assertIn("no Done-means section", r["remaining"][0])

    def test_prose_done_means_is_shown_and_keeps_partial(self):
        body = "## Why\nx\n\n## Done means\n\nThe tool lints a file.\nIt   reports\nfindings.\n\n## Notes\nother\n"
        r = st.tool_status([7], data([issue(7, body=body)], [pr(5, "Refs #7")]))
        self.assertEqual(r["status"], "partial")
        self.assertEqual(r["remaining"], ["CamCraftLabs#7: Done means: The tool lints a file. It reports findings."])
        self.assertNotIn("no Done-means", r["remaining"][0])

    def test_long_prose_is_shortened(self):
        r = st.tool_status([7], data([issue(7, body="## Done means\n" + "word " * 200)]))
        self.assertLessEqual(len(r["remaining"][0]), 300)
        self.assertTrue(r["remaining"][0].endswith("..."))

    def test_quoted_issue_text_has_no_host_email_or_path(self):
        body = (
            "## Done means\nDeployment steps for example.org are written. Mail a@example.net or use "
            "https://build.example.com/x, see https://github.com/o/r and run.nc. scp deploy@web01:/x "
            "and /Users/someone/x."
        )
        r = st.tool_status([7], data([issue(7, body=body)]))
        text = r["remaining"][0]
        for bad in ("example.org", "a@example.net", "example.com", "web01", "/Users/"):
            self.assertNotIn(bad, text)
        self.assertIn("[host]", text)
        self.assertIn("https://github.com/o/r", text)
        self.assertIn("run.nc", text)

    def test_scrubbed_row_passes_the_output_check(self):
        body = "## Done means\nThe steps for example.org are written down."
        status = st.tool_status([7], data([issue(7, body=body)]))
        e = {"id": "nclint-web", "group": "check", "name": "tool-a", "desc": "Does A", **status}
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out)
            html = bs.index_html([e], "owner/labs", "abc1234")
            self.assertIn("[host]", html)
            (out / "index.html").write_text(html)
            self.assertEqual(cs.check(out), [])

    def test_open_item_text_and_titles_are_scrubbed(self):
        i = issue(7, body="## Done means\n- [ ] publish on example.org\n")
        i["title"] = "Site at example.org"
        r = st.tool_status([7], data([i]))
        self.assertNotIn("example.org", r["remaining"][0])
        self.assertNotIn("example.org", r["issues"][0]["title"])

    def test_every_tracked_issue_must_be_done(self):
        d = data([issue(1, "CLOSED", "", "COMPLETED"), issue(2, body=BODY_OPEN)], [pr(5, "Fixes #1")])
        self.assertEqual(st.tool_status([1, 2], d)["status"], "partial")

    def test_unknown_without_issue_data(self):
        self.assertEqual(st.tool_status([99], data([]))["status"], "unknown")
        self.assertEqual(st.tool_status([], data([]))["status"], "unknown")


class ReadmeTests(unittest.TestCase):
    def setUp(self):
        self.rows = bs.readme_rows((ROOT / "README.md").read_text(encoding="utf-8"))

    def test_rows_are_the_utilities_table_only(self):
        names = [n for n, _ in self.rows]
        self.assertIn("nc-lint", names)
        self.assertIn("refs, formulas", names)
        self.assertFalse([n for n in names if n.startswith("/")], "the Discord command table leaked in")
        self.assertNotIn("Command", names)
        self.assertTrue(all(d for _, d in self.rows))

    def test_every_registered_tool_matches_a_readme_row(self):
        import tomllib

        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        names = {n for n, _ in self.rows}
        self.assertEqual([t["row"] for t in reg["tool"] if t["row"] not in names], [])
        ids = [t["id"] for t in reg["tool"]]
        self.assertEqual(len(ids), len(set(ids)), "tool ids must be unique")

    def test_plain_drops_links_and_backticks(self):
        self.assertEqual(bs.plain("[`nc-lint`](#nc-lint)"), "nc-lint")


def write_site(out: Path, commit="abc1234", extra_index=""):
    """A small valid site: the index, the nclint-web page and one more page (r1), with the cache rules
    and versioned links as build.sh makes them (CamCraftLabs#329)."""
    (out / "site.css").write_text(sl.SITE_CSS)
    shutil.copyfile(HERE / "htaccess", out / ".htaccess")
    ids = ["nclint-web", "r1"]
    links = "".join(f'<a href="{i}/">{i}</a>' for i in ids)
    (out / "index.html").write_text(sl.page("Index", links + extra_index, commit, depth=0))
    for i in ids:
        (out / i).mkdir()
        (out / i / "index.html").write_text(sl.page(i, "<p>ok</p>", commit))
    versions.Versions(out).apply()


class OutputCheckTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.out = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)

    def test_valid_site_passes(self):
        write_site(self.out)
        self.assertEqual(cs.check(self.out), [])

    def test_missing_nclint_web_page(self):
        write_site(self.out)
        (self.out / "nclint-web" / "index.html").unlink()
        self.assertTrue(any("nclint-web" in e for e in cs.check(self.out)))

    def test_broken_index_link(self):
        write_site(self.out, extra_index='<a href="gone/">x</a><a href="r1/missing.html">y</a>')
        errs = cs.check(self.out)
        self.assertEqual(sum("does not resolve" in e for e in errs), 2, errs)

    def test_link_that_leaves_the_output(self):
        write_site(self.out)
        (self.out / "r1" / "index.html").write_text(
            sl.page("r1", '<a href="../../index.html">up</a>', "abc1234")
        )
        self.assertTrue(any("does not resolve" in e for e in cs.check(self.out)))

    def test_fragment_and_github_links_are_fine(self):
        write_site(self.out, extra_index='<a href="#top">t</a><a href="https://github.com/o/r/issues/1">i</a>')
        self.assertEqual(cs.check(self.out), [])

    def test_other_external_links_and_scripts_fail(self):
        write_site(self.out, extra_index='<a href="https://example.org/x">x</a>')
        (self.out / "r1" / "index.html").write_text(
            sl.page("r1", '<script src="https://cdn.example.net/a.js"></script>', "abc1234")
        )
        errs = cs.check(self.out)
        self.assertTrue(any("example.org" in e for e in errs), errs)
        self.assertTrue(any("cdn.example.net" in e for e in errs), errs)

    def test_script_from_github_fails_but_a_local_script_passes(self):
        write_site(self.out)
        p = self.out / "r1" / "index.html"
        p.write_text(sl.page("r1", '<script src="https://github.com/x/y/raw/a.js"></script>', "abc1234"))
        self.assertTrue(any("external script" in e for e in cs.check(self.out)))
        p.write_text(sl.page("r1", '<script src="//github.com/x.js"></script>', "abc1234"))
        self.assertTrue(any("external script" in e for e in cs.check(self.out)))
        (self.out / "r1" / "app.js").write_text("let a = 1;")
        p.write_text(sl.page("r1", '<script src="app.js"></script>', "abc1234"))
        self.assertEqual(cs.check(self.out), [])

    def test_page_without_banner(self):
        write_site(self.out)
        p = self.out / "r1" / "index.html"
        p.write_text(p.read_text().replace(sl.BANNER, "Hello"))
        self.assertTrue(any("no evaluation banner" in e for e in cs.check(self.out)))

    def test_page_without_build_commit(self):
        write_site(self.out)
        p = self.out / "r1" / "index.html"
        p.write_text(p.read_text().replace("Build commit: <code>abc1234</code>", "Build commit: <code></code>"))
        self.assertTrue(any("no build commit" in e for e in cs.check(self.out)))

    def test_unknown_commit_counts_as_missing(self):
        write_site(self.out, commit="unknown")
        self.assertTrue(any("no build commit" in e for e in cs.check(self.out)))

    def test_pages_with_different_commits(self):
        write_site(self.out)
        p = self.out / "r1" / "index.html"
        p.write_text(p.read_text().replace("abc1234", "fff9999"))
        self.assertTrue(any("different build commits" in e for e in cs.check(self.out)))

    def test_home_paths_hosts_and_emails_fail(self):
        for bad in (
            "/Users/someone/work/part.nc",
            "/home/runner/work/x",
            r"C:\Users\someone\x",
            "write to someone@example.com",
            "see https://build-host.lan/path",
            "~/projects/x",
            "scp to buildbox.example.net:/srv/www",
            "rsync site/ deploy@web01:/var/www/camcraft/labs",
            "upload to buildbox.example.net now",
        ):
            with self.subTest(bad=bad), tempfile.TemporaryDirectory() as t:
                out = Path(t)
                write_site(out)
                (out / "r1" / "report.txt").write_text(bad)
                self.assertTrue(cs.check(out), f"not caught: {bad}")

    def test_file_names_and_github_are_not_host_names(self):
        write_site(self.out)
        (self.out / "r1" / "report.txt").write_text(
            "run example.nc and site.css, see data.json, github.com, version 1.2.3, e.g. this, i.e. that."
        )
        self.assertEqual(cs.check(self.out), [])

    def test_home_path_in_a_page_fails(self):
        write_site(self.out)
        (self.out / "r1" / "index.html").write_text(sl.page("r1", "<pre>/Users/x/y</pre>", "abc1234"))
        self.assertTrue(any("home path" in e for e in cs.check(self.out)))

    def test_cli_exit_codes(self):
        write_site(self.out)
        self.assertEqual(cs.main([str(self.out)]), 0)
        (self.out / "index.html").unlink()
        self.assertEqual(cs.main([str(self.out)]), 1)
        self.assertEqual(cs.main([]), 2)


class IndexTests(unittest.TestCase):
    def test_index_rows_show_status_issues_and_what_remains(self):
        d = data([issue(7, body=BODY_OPEN), issue(8, "CLOSED", "", "COMPLETED")], [pr(5, "Refs #7"), pr(6, "Fixes #8")])
        entries = [
            {"id": "a", "group": "check", "name": "tool-a", "desc": "Does A", **st.tool_status([7], d)},
            {"id": "b", "group": "facts", "name": "tool-b", "desc": "Does B", **st.tool_status([8], d)},
            {"id": "c", "group": "review", "name": "tool-c", "desc": "Does C", **st.tool_status([99], d)},
        ]
        html = bs.index_html(entries, "owner/labs", "abc1234")
        self.assertIn('<a href="a/">tool-a</a>', html)
        self.assertLess(html.index("Check posted G-code"), html.index("Control facts"))
        self.assertLess(html.index("Control facts"), html.index("Review and project tools"))
        self.assertIn("st-partial", html)
        self.assertIn("st-works", html)
        self.assertIn("st-unknown", html)
        self.assertIn("https://github.com/owner/labs/pull/5", html)
        self.assertIn("second", html)
        self.assertIn("nothing open", html)

    def test_empty_groups_are_left_out(self):
        e = {"id": "a", "group": "check", "name": "tool-a", "desc": "Does A", **st.tool_status([99], data([]))}
        html = bs.index_html([e], "owner/labs", "abc1234")
        self.assertIn("Check posted G-code", html)
        self.assertNotIn("Control facts", html)
        self.assertNotIn("Review and project tools", html)

    def test_only_web_tools_are_listed(self):
        readme = "## Utilities\n\n| Utility | What | State |\n|---|---|---|\n| a | Does A | x |\n| b | Does B | x |\n| c | Does C | x |\n"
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
            ["nclint-web", "formulas-web", "machinability", "moldability", "support"],
        )
        self.assertTrue(all(t["group"] in dict(bs.GROUPS) for t in reg["tool"]))

    def test_build_script_makes_a_page_for_every_web_tool(self):
        # A web tool on the index links <id>/; build.sh must build that folder, or the link breaks.
        import tomllib

        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        script = (HERE / "build.sh").read_text(encoding="utf-8")
        built = set(re.findall(r'--live "([a-z0-9-]+)=', script))
        built |= set(re.findall(r'--site "\$out/([a-z0-9-]+)"', script))
        for t in reg["tool"]:
            if t.get("web"):
                self.assertIn(t["id"], built, f"build.sh builds no page for {t['id']}")
        self.assertIn("sh crates/formulas-web/build.sh", script)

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
