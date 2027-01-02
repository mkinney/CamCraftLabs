"""Tests of the evaluation site (CamCraftLabs#88): status rules, README parsing, the output check.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no built binary: the issue data is inline and the output folders are synthetic.
The index tests are in test_site_index.py.
"""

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
            html = bs.status_html([e], "owner/labs", "abc1234")
            self.assertIn("[host]", html)
            (out / "status").mkdir(exist_ok=True)
            (out / "status" / "index.html").write_text(html)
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
    """A small valid site: the index, the nclint-web page and one more page (status), with the cache rules
    and versioned links as build.sh makes them (CamCraftLabs#329)."""
    (out / "site.css").write_text(sl.SITE_CSS)
    shutil.copyfile(HERE / "htaccess", out / ".htaccess")
    ids = ["nclint-web", "status", "docs"]  # docs: the translated docs that the index links (CamCraftLabs#768)
    links = "".join(f'<a href="{i}/">{i}</a>' for i in ids)
    (out / "index.html").write_text(sl.page("Index", links + extra_index, commit, depth=0, here=""))
    for i in ids:
        (out / i).mkdir()
        (out / i / "index.html").write_text(sl.page(i, "<p>ok</p>", commit, here=i))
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
        write_site(self.out, extra_index='<a href="gone/">x</a><a href="status/missing.html">y</a>')
        errs = cs.check(self.out)
        self.assertEqual(sum("does not resolve" in e for e in errs), 2, errs)

    def test_link_that_leaves_the_output(self):
        write_site(self.out)
        (self.out / "status" / "index.html").write_text(
            sl.page("status", '<a href="../../index.html">up</a>', "abc1234")
        )
        self.assertTrue(any("does not resolve" in e for e in cs.check(self.out)))

    def test_fragment_and_github_links_are_fine(self):
        write_site(self.out, extra_index='<a href="#top">t</a><a href="https://github.com/o/r/issues/1">i</a>')
        self.assertEqual(cs.check(self.out), [])

    def test_other_external_links_and_scripts_fail(self):
        write_site(self.out, extra_index='<a href="https://example.org/x">x</a>')
        (self.out / "status" / "index.html").write_text(
            sl.page("status", '<script src="https://cdn.example.net/a.js"></script>', "abc1234")
        )
        errs = cs.check(self.out)
        self.assertTrue(any("example.org" in e for e in errs), errs)
        self.assertTrue(any("cdn.example.net" in e for e in errs), errs)

    def test_script_from_github_fails_but_a_local_script_passes(self):
        write_site(self.out)
        p = self.out / "status" / "index.html"
        p.write_text(sl.page("status", '<script src="https://github.com/x/y/raw/a.js"></script>', "abc1234"))
        self.assertTrue(any("external script" in e for e in cs.check(self.out)))
        p.write_text(sl.page("status", '<script src="//github.com/x.js"></script>', "abc1234"))
        self.assertTrue(any("external script" in e for e in cs.check(self.out)))
        (self.out / "status" / "app.js").write_text("let a = 1;")
        p.write_text(sl.page("status", '<script src="app.js"></script>', "abc1234"))
        self.assertEqual(cs.check(self.out), [])

    def test_each_page_has_its_own_line_and_no_other(self):
        write_site(self.out)
        home, tool, plain = (self.out / d / "index.html" for d in ("", "nclint-web", "status"))
        for page, text, want in (
            (home, home.read_text().replace(sl.LINES[""], "Hello"), "index.html: not its line of sitelib.LINES (home)"),
            (tool, tool.read_text().replace(sl.CHECK, ""), "nclint-web/index.html: not its line of sitelib.LINES (nclint-web)"),
            (tool, tool.read_text().replace(sl.LINES["nclint-web"], sl.LINES["machinability"]), "(nclint-web)"),
            (plain, plain.read_text().replace("<h1>", sl.banner("nclint-web") + "<h1>"),
             "status/index.html: a line that sitelib.LINES does not give it"),
        ):
            with self.subTest(want=want):
                good = page.read_text()
                page.write_text(text)
                errs = cs.check(self.out)
                page.write_text(good)
                self.assertEqual(len(errs), 1, errs)
                self.assertIn(want, errs[0])
        self.assertEqual(cs.check(self.out), [])

    def test_the_old_words_fail_on_every_page(self):
        write_site(self.out)
        p = self.out / "docs" / "index.html"
        p.write_text(p.read_text().replace("ok", "Labs evaluation build - not a released tool"))
        self.assertEqual(cs.check(self.out), [f"docs/index.html: old words: {w!r}" for w in cs.OLD_WORDS])

    def test_a_new_page_needs_an_entry(self):
        write_site(self.out)
        (self.out / "new").mkdir()
        (self.out / "new" / "index.html").write_text(sl.page("new", "<p>x</p>", "abc1234"))
        self.assertEqual(cs.check(self.out), ["new/index.html: no entry of sitelib.LINES says what is true for this page"])

    def test_the_support_page_keeps_its_own_notice(self):
        self.assertEqual(cs.line_errors("support", f"<b>{sl.OWN_WORDS['support']}</b>"), [])
        self.assertEqual(len(cs.line_errors("support", "<p>tiers</p>")), 1)

    def test_page_without_build_commit(self):
        write_site(self.out)
        p = self.out / "status" / "index.html"
        p.write_text(p.read_text().replace("Build commit: ", ""))
        self.assertTrue(any("no build commit" in e for e in cs.check(self.out)))

    def test_the_commit_is_short_links_the_whole_one_and_stands_once(self):
        sha = "0123456789abcdef0123456789abcdef01234567"
        write_site(self.out, commit=sha)
        self.assertEqual(cs.check(self.out), [])
        p = self.out / "status" / "index.html"
        good = p.read_text()
        self.assertIn(f'<a href="{sl.LABS}/commit/{sha}"><code>01234567</code></a>', good)
        for bad in (good.replace("<code>01234567</code>", f"<code>{sha}</code>"),
                    good.replace("<code>01234567</code>", "<code>fff99999</code>"),
                    good.replace("</body>", sl.build_line(sha) + "</body>")):
            p.write_text(bad)
            self.assertEqual(cs.check(self.out),
                             ["status/index.html: not one build commit of 8 letters that links the whole one"])

    def test_unknown_commit_counts_as_missing(self):
        write_site(self.out, commit="unknown")
        self.assertTrue(any("no build commit" in e for e in cs.check(self.out)))

    def test_pages_with_different_commits(self):
        write_site(self.out)
        p = self.out / "status" / "index.html"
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
                (out / "status" / "report.txt").write_text(bad)
                self.assertTrue(cs.check(out), f"not caught: {bad}")

    def test_file_names_and_github_are_not_host_names(self):
        write_site(self.out)
        (self.out / "status" / "report.txt").write_text(
            "run example.nc and site.css, see data.json, github.com, version 1.2.3, e.g. this, i.e. that."
        )
        self.assertEqual(cs.check(self.out), [])

    def test_home_path_in_a_page_fails(self):
        write_site(self.out)
        (self.out / "status" / "index.html").write_text(sl.page("status", "<pre>/Users/x/y</pre>", "abc1234"))
        self.assertTrue(any("home path" in e for e in cs.check(self.out)))

    def test_cli_exit_codes(self):
        write_site(self.out)
        self.assertEqual(cs.main([str(self.out)]), 0)
        (self.out / "index.html").unlink()
        self.assertEqual(cs.main([str(self.out)]), 1)
        self.assertEqual(cs.main([]), 2)


if __name__ == "__main__":
    unittest.main()
