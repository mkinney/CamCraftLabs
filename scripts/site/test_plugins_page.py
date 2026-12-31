"""Tests of the page of the SolidCraft plugins (CamCraftLabs#1258). Our own synthetic release data; no network.

    python3 -I -m unittest discover -s scripts/site -p 'test_plugins_page.py'
"""

import io
import re
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import fetch_gh  # noqa: E402
import home  # noqa: E402
import plugins_page as pp  # noqa: E402
import test_topbar  # noqa: E402
import tool_registry  # noqa: E402
import topbar  # noqa: E402

COMMIT = test_topbar.COMMIT


def release(version="9.8.7", permissions=(), **listing) -> dict:
    return {"tag": f"v{version}", "published": "2031-02-03T04:05:06Z",
            "listing": {"version": version, "min_app_version": "8.7.6", "permissions": list(permissions)} | listing}


def data() -> dict:
    files = ["commands:file", "files:read", "files:write"]
    return {"mkinney/solidcraft-machinability": release(permissions=[*files, "clock"]),
            "mkinney/solidcraft-moldability": release(permissions=files),
            "mkinney/solidcraft-make-parametric": release(), "mkinney/solidcraft-nc2sc": release("1.0.0"),
            "mkinney/pdf2sc": {"tag": "v0.0.9", "published": "2031-02-03T04:05:06Z"}}


def section(html: str, name: str) -> str:
    return re.search(rf'<section class="plugin" id="{name}">.*?</section>', html, re.S).group(0)


class PluginsPageTests(unittest.TestCase):
    def test_each_plugin_has_what_the_issue_asks_for(self):
        html = pp.render(data(), COMMIT)
        self.assertEqual(re.findall(r'<section class="plugin" id="([^"]+)"', html),
                         ["machinability", "moldability", "nc2sc", "make-parametric", "pdf2sc"])
        for name in sorted({*home.plugin_names()} - {*home.own_plugins()}):
            part, repo = section(html, name), f"https://github.com/mkinney/solidcraft-{name}"
            with self.subTest(plugin=name):
                self.assertEqual(part.count("<img "), 3)
                self.assertEqual(len(re.findall(r'alt="[^"]{20,}"', part)), 3)
                self.assertRegex(part, r'Version \d+\.\d+\.\d+ · released <time datetime="2031-02-03">2031-02-03</time> · '
                                       r"needs SolidCraft 8\.7\.6 or later")
                for want in ("<b>For:</b>", "<b>Asks for:</b>", "<b>Install:</b>", f"<code>mkinney/solidcraft-{name}</code>",
                             f'href="{repo}/releases/tag/v', f'href="{repo}/blob/main/CHANGELOG.md"',
                             f'href="{repo}/issues/new/choose"', ">Source</a>"):
                    self.assertIn(want, part)
        self.assertIn('href="../machinability/">Try it in your browser', section(html, "machinability"))
        self.assertIn('href="../nc2sc/">Try it in your browser', section(html, "nc2sc"))
        self.assertNotIn("Try it in your browser", section(html, "make-parametric"))

    def test_a_plugin_of_another_repository_says_that_it_is_early(self):
        """pdf2sc releases its plugin itself (CamCraftLabs#1615): no pictures, but a notice first."""
        self.assertEqual(home.own_plugins(), {"pdf2sc": "mkinney/pdf2sc"})
        part, repo = section(pp.render(data(), COMMIT), "pdf2sc"), "https://github.com/mkinney/pdf2sc"
        self.assertIn("Version 0.0.9 · released", part)
        self.assertRegex(part, r'<p class="plugin-early">An alpha, not ready for real work: a wrong part is possible')
        for want in ("<code>mkinney/pdf2sc</code>", f'href="{repo}/releases/tag/v0.0.9"', f'href="{repo}/issues/new/choose"',
                     f'href="{repo}/blob/main/plugin/CHANGELOG.md"', 'href="../pdf2sc/">Try it in your browser'):
            self.assertIn(want, part)
        self.assertNotIn("<img", part)
        guide = f'<a href="{repo}/blob/main/docs/plugin.md#install-update-remove">Its guide</a> says which SolidCraft version'
        self.assertIn(guide, part)
        listed = section(pp.render(data() | {"mkinney/pdf2sc": release()}, COMMIT), "pdf2sc")
        self.assertIn("needs SolidCraft 8.7.6 or later", listed)
        self.assertNotIn("Its guide</a>", listed)  # the release says it itself

    def test_the_plugin_of_each_tool_repository_is_on_the_page(self):
        """A tool that lives in a repository of its own and has a plugin there: its plugin has an entry."""
        sources = [e["source"] for e in pp.entries()]
        for tool, repo in tool_registry.taken().items():
            with self.subTest(tool=tool):
                self.assertTrue(any(s.startswith(f"https://github.com/{repo}/") for s in sources))

    def test_a_plugin_that_renames_steps_says_so(self):
        """What Make Parametric does to a design is the list of commands in its manifest (CamCraftLabs#1615)."""
        root = HERE.parent.parent
        code = (root / "crates/make-parametric-plugin/src/manifest.rs").read_text(encoding="utf-8")
        self.assertIn('"timeline.rename"', code)
        self.assertIn('"timeline.group"', code)
        repo = root / "release/solidcraft-make-parametric/repo"
        for text in (section(pp.render(data(), COMMIT), "make-parametric"), (repo / "README.md").read_text(encoding="utf-8"),
                     (repo / "docs/workshop.md").read_text(encoding="utf-8")):
            self.assertIn("Tidy history", text)
            self.assertRegex(text, r"renames\s+steps\s+and\s+puts\s+them\s+into\s+folders")
            self.assertNotRegex(text, r"only\s+reads\s+the\s+design")

    def test_a_problem_is_reported_in_the_repository_of_the_plugin(self):
        for name in ("moldability", "make-parametric"):
            with self.subTest(plugin=name):
                text = (HERE.parent.parent / "release" / f"solidcraft-{name}" / "repo" / "README.md").read_text(encoding="utf-8")
                self.assertIn(f"https://github.com/mkinney/solidcraft-{name}/issues/new/choose", text)
                self.assertNotRegex(text, r"its\s+issues|issue\s+in\s+CamCraftLabs")

    def test_the_top_says_once_what_holds_for_all_and_nothing_says_translated(self):
        html = pp.render(data(), COMMIT)
        for once in ("Apache-2.0", "Independent:", "A check and not a promise"):
            self.assertEqual(html.count(once), 1)
            self.assertLess(html.index(once), html.index("<section"))
        self.assertNotRegex(html.lower(), r"translat|languages?\b")

    def test_unread_release_data_is_not_mentioned(self):
        for given in ({}, {r: {"tag": "<b>", "published": 1} for r in data()}, {r: "x" for r in data()}):
            html = pp.render(given, COMMIT)
            with self.subTest(given=given):
                self.assertNotRegex(html, r"plugin-facts|Asks for|or later|For the folder|Version ")
                self.assertIn('href="https://github.com/mkinney/solidcraft-nc2sc/releases/latest"', html)
        # Each value alone: a listing of another version says nothing about this release.
        self.assertEqual(pp.facts(release() | {"listing": release("1.1.1")["listing"]}),
                         {"tag": "v9.8.7", "version": "9.8.7", "day": "2031-02-03"})
        self.assertNotIn("needs", pp.facts(release(min_app_version="soon")))
        self.assertNotIn("permissions", pp.facts(release() | {"listing": {"version": "9.8.7", "permissions": "none"}}))
        self.assertNotIn("day", pp.facts(release() | {"published": None}))

    def test_a_permission_with_no_reason_is_shown_by_its_name(self):
        given = data() | {"mkinney/solidcraft-nc2sc": release(permissions=["files:read", "settings"])}
        part = section(pp.render(given, COMMIT), "nc2sc")
        self.assertIn("<code>files:read</code>", part)
        self.assertIn("<code>settings</code>", part)
        self.assertNotIn("no permission", part)
        # Half of a reason is not that reason: only read is asked for.
        half = data() | {"mkinney/solidcraft-moldability": release(permissions=["files:read"])}
        part = section(pp.render(half, COMMIT), "moldability")
        self.assertIn("<code>files:read</code>", part)
        self.assertNotIn("one folder that you choose", part)
        self.assertIn("<b>Asks for:</b> no permission.", section(pp.render(data(), COMMIT), "nc2sc"))

    def test_the_reasons_name_all_that_a_plugin_writes(self):
        html = pp.render(data(), COMMIT)
        asks = {name: re.search(r"<p><b>Asks for:</b>.*?</p>", section(html, name)).group(0)
                for name in ("machinability", "moldability")}
        for name, said in asks.items():  # `report_save` and `export_report` of the two plugins write into the folder
            with self.subTest(plugin=name):
                self.assertRegex(said, r"one folder that you choose, [^;]*\breport when you click Export report")
        # `storage@0.1` is a capability: the listing's permissions never have it, so only the entry can say it.
        self.assertRegex(asks["machinability"], r"data in the design: [^;]*pass/fail requirement[^;]*threads that you confirm[^;]*\.sc file")
        self.assertRegex(asks["machinability"], r"one folder that you choose, [^;]*\bpage to print when you click Make it")
        self.assertNotIn("data in the design", asks["moldability"])

    def test_memory_over_the_default_ceiling_is_said_with_the_size_of_the_manifest(self):
        html, over = pp.render(data(), COMMIT), []
        for name in home.plugin_names():
            manifest = HERE.parent.parent / "crates" / f"{name}-plugin" / "src" / "manifest.rs"
            if not manifest.is_file():  # nc2sc is built in its own repository
                continue
            mib = int(re.search(r"^pub const MEMORY_MIB: u64 = (\d+);", manifest.read_text(encoding="utf-8"), re.M).group(1))
            with self.subTest(plugin=name):
                said = re.findall(r"(\d+) MiB of memory, more than SolidCraft&#x27;s usual limit of 128 MiB", section(html, name))
                self.assertEqual(said, [str(mib)] if mib > 128 else [])
            over += [name] if mib > 128 else []
        self.assertEqual(over, ["machinability", "moldability"])

    def test_every_release_folder_needs_its_file(self):
        with tempfile.TemporaryDirectory() as t:
            for path in (HERE / "plugins.d").glob("*.toml"):
                if path.stem != "nc2sc":
                    (Path(t) / path.name).write_text(path.read_text(encoding="utf-8"), encoding="utf-8")
            with self.assertRaisesRegex(pp.PluginsError, "nc2sc"):
                pp.entries(Path(t))

    def test_the_built_page_passes_the_link_checks_and_a_missing_piece_fails(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            test_topbar.build(out)
            pp.write(out, data(), COMMIT)
            page = out / "plugins" / "index.html"
            page.write_text(topbar.inject(page.read_text(encoding="utf-8"), Path("plugins/index.html"), topbar.web_tools()),
                            encoding="utf-8")
            self.assertEqual(cs.check(out), [])
            self.assertEqual(pp.problems(out), ["index.html: the home page does not link plugins/"])
            start = out / "index.html"
            start.write_text(start.read_text(encoding="utf-8").replace("</body>", home.PLUGINS_LINK + "</body>"), encoding="utf-8")
            self.assertEqual(pp.problems(out), [])
            # A picture that is gone fails both checks; a section or a link that is gone fails the page's own.
            (out / "plugins" / "strips" / "nc2sc" / "part.webp").unlink()
            self.assertTrue(any("nc2sc/part.webp" in e for e in cs.check(out)))
            html = page.read_text(encoding="utf-8")
            html = html.replace(section(html, "moldability"), "").replace("solidcraft-machinability/issues/new/choose", "x")
            page.write_text(html, encoding="utf-8")
            bad = "\n".join(pp.problems(out))
            for want in ("nc2sc does not have its three pictures", "no section for the plugin moldability", "machinability has no link"):
                self.assertIn(want, bad)

    def test_the_build_makes_and_checks_the_page(self):
        script = (HERE / "build.sh").read_text(encoding="utf-8")
        self.assertLess(script.index("build_site.py"), script.index('plugins_page.py" "$out"'))
        self.assertLess(script.index('plugins_page.py" "$out"'), script.index('topbar.py" "$out"'))
        self.assertIn('plugins_page.py" --check "$out"', script)


class ReleaseDataTests(unittest.TestCase):
    def test_the_listing_is_read_at_the_tag_and_a_failure_leaves_it_out(self):
        asked = []

        def ask(*args):
            asked.append(args)
            repo = args[3] if args[0] == "release" else args[-1]
            if "none" in repo or (args[0] == "api" and "bare" in repo):
                raise subprocess.CalledProcessError(1, "gh", stderr="HTTP 404")
            if args[0] == "release":
                return {"tagName": "v1.2.3&x" if "odd" in repo else "v1.2.3", "publishedAt": "2031-02-03T04:05:06Z"}
            return {"version": "1.2.3"}

        with redirect_stderr(io.StringIO()) as err:
            got = fetch_gh.plugin_releases(["o/good", "o/none", "o/bare", "o/odd"], ask)
        self.assertEqual(sorted(got), ["o/bare", "o/good", "o/odd"])
        self.assertEqual(got["o/good"]["listing"], {"version": "1.2.3"})
        self.assertNotIn("listing", got["o/bare"])
        self.assertNotIn("listing", got["o/odd"])
        self.assertIn("repos/o/good/contents/solidcraft-workshop.json?ref=v1.2.3", asked[1])
        self.assertEqual(sum(a[0] == "api" for a in asked), 2)  # an odd tag never goes into an address
        self.assertEqual(err.getvalue().count("warning"), 3)

    def test_the_facts_of_a_tool_repository_and_a_failure_that_leaves_them_out(self):
        def ask(*args):
            if args[0] == "release":
                return {"tagName": "v1.2.3", "publishedAt": "2031-02-03T04:05:06Z"}
            if "n=bad" in args:
                raise subprocess.CalledProcessError(1, "gh", stderr="HTTP 502")
            return {"data": {"repository": {"pullRequests": {"totalCount": 41}}}}

        with redirect_stderr(io.StringIO()) as err:
            got = fetch_gh.tool_facts(["o/good", "o/bad"], ask)
        self.assertEqual(got["o/good"], {"tag": "v1.2.3", "published": "2031-02-03T04:05:06Z", "merged": 41})
        self.assertEqual(got["o/bad"], {"tag": "v1.2.3", "published": "2031-02-03T04:05:06Z"})
        self.assertEqual(err.getvalue().count("warning"), 1)


if __name__ == "__main__":
    unittest.main()
