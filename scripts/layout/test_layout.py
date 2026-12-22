"""Tests of the layout tools (CamCraftLabs#695). Provenance: our own code."""

import importlib.util
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


changelog, decisions, split = load("changelog"), load("decisions"), load("split_shared")


class Folder(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path


class TwoPullRequests(Folder):
    def git(self, *args):
        return subprocess.run(
            ["git", "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *args],
            cwd=self.root, capture_output=True, text=True, check=True).stdout

    def add_rule(self, branch, issue, rule):
        """What a PR with a new rule adds, by the table of docs/layout.md."""
        self.git("switch", "-q", "-c", branch, "main")
        self.write(f"docs/decisions/{issue}-a.md", f'---\nissue: {issue}\nsummary: "{rule}"\n---\n\n## CamCraftLabs#{issue} - a\n')
        self.write(f"crates/moldability-plugin/changelog.d/{issue}-a.md", f"- New: {rule}.\n")
        self.write(f"data/mold/rules/{rule}.json", "{}\n")
        self.write(f"data/mold/pictures/{rule}.svg", "<svg/>\n")
        self.write(f"crates/mold/src/checks/r{issue}.rs", "// a check\n")
        self.write(f"docs/mold-rules/{rule}.md", f"# {rule}\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", branch)

    def test_they_merge_in_either_order(self):
        self.git("init", "-q", "-b", "main")
        self.write("docs/decisions/README.md", "# index\n")
        self.write("crates/moldability-plugin/CHANGELOG.md", "# Changelog\n\n## [Unreleased]\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "base")
        self.add_rule("one", 901, "MOLD-AAA")
        self.add_rule("two", 902, "MOLD-AAB")
        trees = []
        for order in (("one", "two"), ("two", "one")):
            self.git("switch", "-q", "--detach", "main")
            for branch in order:
                self.git("merge", "-q", "--no-ff", "--no-edit", branch)
            trees.append(self.git("rev-parse", "HEAD^{tree}"))
            rows, problems = decisions.rows(self.root / "docs/decisions")
            self.assertEqual([r[0] for r in rows], [902, 901])
            self.assertEqual(problems, [])
            found, problems = changelog.fragments(self.root / "crates/moldability-plugin")
            self.assertEqual((len(found), problems), (2, []))
        self.assertEqual(trees[0], trees[1])


class Changelog(Folder):
    LOG = "# Changelog\n\n## [Unreleased]\n\n## [0.1.0] - 2026-01-01\n\n- First.\n"

    def test_a_release_takes_the_fragments(self):
        log = self.write("p/CHANGELOG.md", self.LOG)
        self.write("p/changelog.d/9-b.md", "- Nine.\n")
        self.write("p/changelog.d/10-a.md", "- Ten.\n- Ten more.\n")
        self.assertEqual(changelog.release(self.root / "p", "0.2.0", "2026-02-02"), 2)
        self.assertEqual(log.read_text(), self.LOG.replace(
            "## [0.1.0]", "## [0.2.0] - 2026-02-02\n\n- Ten.\n- Ten more.\n- Nine.\n\n## [0.1.0]"))
        self.assertEqual(list((self.root / "p/changelog.d").iterdir()), [])
        with self.assertRaisesRegex(ValueError, "no fragment"):
            changelog.release(self.root / "p", "0.3.0", "2026-02-03")

    def test_missing_final_newlines_preserve_printed_and_released_entries(self):
        for gap in ("\n", "\n\n"):
            with self.subTest(gap=gap):
                original = self.LOG.replace("[Unreleased]\n\n", "[Unreleased]\n" + gap)
                log = self.write("p/CHANGELOG.md", original)
                self.write("p/changelog.d/1-a.md", "- One.")
                self.write("p/changelog.d/2-b.md", "- Two.")
                plugin = self.root / "p"
                self.assertEqual(changelog.fragments(plugin)[1], [])
                printed = subprocess.run(
                    ["python3", str(HERE / "changelog.py"), str(plugin)],
                    capture_output=True, text=True, check=True)
                self.assertEqual(printed.stdout, "- Two.\n- One.\n")
                self.assertEqual(changelog.release(plugin, "0.2.0", "2026-02-02"), 2)
                self.assertIn(
                    "## [0.2.0] - 2026-02-02\n\n- Two.\n- One.\n\n## [0.1.0]",
                    log.read_text())
                self.assertEqual(list((plugin / "changelog.d").iterdir()), [])

    def test_every_crate_with_a_changelog_is_found(self):
        self.write("crates/old/CHANGELOG.md", "# Changelog\n\n## [Unreleased]\n")
        self.write("crates/new/changelog.d/3-a.md", "- New plugin.\n")
        self.write("crates/lib/src/lib.rs", "\n")
        self.write("crates/stray.md", "\n")
        got = [c.name for c in changelog.plugins(self.root)]
        self.assertEqual(got, ["new", "old"])

    def test_a_new_plugin_has_fragments_only_and_its_first_release_writes_the_changelog(self):
        plugin = self.root / "crates/new"
        self.write("crates/new/changelog.d/3-a.md", "- New plugin.\n")
        self.write("crates/new/changelog.d/4-b.md", "- And a panel.\n")
        found, problems = changelog.fragments(plugin)
        self.assertEqual((len(found), problems), (2, []))
        self.assertEqual(changelog.release(plugin, "0.1.0", "2026-12-20"), 2)
        self.assertEqual(
            (plugin / "CHANGELOG.md").read_text(encoding="utf-8"),
            "# Changelog\n\n## [Unreleased]\n\n## [0.1.0] - 2026-12-20\n\n- And a panel.\n- New plugin.\n")
        self.assertEqual(changelog.fragments(plugin), ([], []))

    def test_a_changelog_written_by_hand_for_a_new_plugin_is_a_problem(self):
        self.write("crates/new/CHANGELOG.md", "# Changelog\n\n## 0.1.0\n\n- New plugin.\n")
        self.assertEqual(changelog.fragments(self.root / "crates/new")[1], [
            "CHANGELOG.md: no [Unreleased] heading", "CHANGELOG.md: write the heading of 0.1.0 as ## [0.1.0]"])

    def test_a_version_is_released_once_in_either_spelling(self):
        for heading in ("## [0.1.0] - Unreleased", "## 0.1.0"):
            with self.subTest(heading=heading):
                original = self.LOG.replace("## [0.1.0] - 2026-01-01", heading)
                log = self.write("p/CHANGELOG.md", original)
                fragment = self.write("p/changelog.d/7-a.md", "- Seven.\n")
                with self.assertRaisesRegex(ValueError, "0.1.0"):
                    changelog.release(self.root / "p", "0.1.0", "2026-02-02")
                self.assertEqual(log.read_text(), original)
                self.assertTrue(fragment.is_file())

    def test_a_folder_with_no_changelog_is_refused(self):
        typo = str(self.root / "crates/typo-plugin")
        for extra in ([], ["--release", "0.1.0", "--date", "2026-12-20"]):
            with self.subTest(extra=extra):
                run = subprocess.run(
                    ["python3", str(HERE / "changelog.py"), typo, *extra], capture_output=True, text=True)
                self.assertEqual(run.returncode, 2)
                self.assertIn("no CHANGELOG.md and no changelog.d/", run.stderr)

    def test_what_breaks_the_rules_is_named(self):
        self.write("p/CHANGELOG.md", self.LOG.replace("[Unreleased]\n", "[Unreleased]\n\n- By hand.\n"))
        self.write("p/changelog.d/notes.md", "- x\n")
        self.write("p/changelog.d/5-x.md", "## Heading\n")
        self.write("p/changelog.d/6-x.md", "- x\n\n- y\n")
        found, problems = changelog.fragments(self.root / "p")
        self.assertEqual(found, [])
        self.assertEqual(len(problems), 4, problems)
        with self.assertRaises(ValueError):
            changelog.release(self.root / "p", "0.2.0", "2026-02-02")


class Decisions(Folder):
    def rows(self, **files):
        self.write("README.md", "# index\n")
        for name, text in files.items():
            self.write(name.replace("_", "-") + ".md", text)
        return decisions.rows(self.root)

    def test_front_matter_or_the_heading_gives_the_row(self):
        self.write("7-a.md", '---\nissue: 7\nsummary: "x: `a|b`"\nalso_issue: 3\nalso_summary: "y"\n---\n\n## T\n')
        self.write("8-b.md", "## CamCraftLabs#8 - Eight\n")
        rows, problems = self.rows()
        self.assertEqual(problems, [])
        self.assertEqual(rows, [(8, "Eight", "8-b.md"), (7, "x: `a|b`", "7-a.md"), (3, "y", "7-a.md")])
        self.assertIn("| CamCraftLabs#7 | x: `a\\|b` | [7-a.md](7-a.md) |", decisions.table(rows))

    def test_a_file_that_gives_no_row_is_a_problem(self):
        for text in ("---\nissue: 7\n---\n## T\n", "---\nissue: 7\nsummary: \"a\"\n", "---\nissue: x\nsummary: \"a\"\n---\n", "no heading\n",
                     "---\nissue: 7\nsummary: not a string\n---\n"):
            self.write("7-a.md", text)
            self.assertEqual(len(self.rows()[1]), 1, text)

    def test_a_row_by_hand_is_a_problem(self):
        self.write("README.md", "| CamCraftLabs#7 | a | [7-a.md](7-a.md) |\n")
        self.assertIn("README.md", decisions.rows(self.root)[1][0])


class Split(Folder):
    def files(self):
        return {str(p.relative_to(self.root)): p.read_text() for p in self.root.rglob("*") if p.is_file()}

    def old_layout(self, entries):
        """The smallest branch with the old layout, with these changelog entries in one plugin."""
        for tool in ("mold", "machinability"):
            self.write(f"data/{tool}/rules.json", json.dumps({"rules": {"RULE-A": {"title": "t"}}}))
            self.write(f"docs/{tool}.md", "none\n")
        self.write("data/mold/processes.json", "{}\n")
        self.write("crates/mold/src/hit.rs", "")
        self.write("docs/decisions/README.md", "# D\n")
        for p in split.PLUGINS:
            self.write(f"crates/{p}/CHANGELOG.md", "## [Unreleased]\n\n## [0.1.0]\n\n- Old.\n")
        self.write("crates/moldability-plugin/CHANGELOG.md", "## [Unreleased]\n\n" + entries + "\n## [0.1.0]\n\n- Old.\n")

    def refused(self, reason):
        """The split stops, names the reason, and changes no file."""
        before = self.files()
        with self.assertRaisesRegex(SystemExit, reason):
            split.main(self.root)
        self.assertEqual(self.files(), before)

    def test_two_entries_for_one_file_change_nothing(self):
        abs_, pa = (f"- New: check the wall thickness for {m}.\n" for m in ("ABS", "PA66"))
        for issue in ("", " (CamCraftLabs#7)"):
            self.old_layout((abs_ + pa).replace(".\n", f"{issue}.\n"))
            self.refused("two entries want this file.*PA66")
        self.old_layout(abs_ + pa.replace("New: check", "New for nylon: check"))
        split.main(self.root)
        self.assertEqual(len(changelog.fragments(self.root / "crates/moldability-plugin")[0]), 2)

    def test_a_file_with_other_text_is_not_overwritten(self):
        self.old_layout("- One thing.\n")
        fragment = self.write("crates/moldability-plugin/changelog.d/0-one-thing.md", "- One thing, by hand.\n")
        self.refused("0-one-thing.md: is there already with other text")
        fragment.write_text("- One thing.\n")
        rule = self.write("data/mold/rules/RULE-A.json", '{"title": "newer"}\n')
        self.refused("RULE-A.json: is there already with other text")
        rule.unlink()
        split.main(self.root)
        self.assertEqual(fragment.read_text(), "- One thing.\n")

    def test_the_old_layout_becomes_files_and_a_second_run_changes_nothing(self):
        rule = {"title": "t", "processes": ["injection"]}
        table = {"version": 1, "sources": {"b": {"kind": "book"}}, "rules": {"MOLD-A": rule}, "open_questions": {"OPEN-A": {}}}
        self.write("data/mold/rules.json", json.dumps(table))
        self.write("data/machinability/rules.json", json.dumps({"weights": {}, "rules": {"MACH-HOLD": {"title": "h"}}}))
        self.write("data/mold/processes.json", '{\n  "injection": {\n    "rules": ["MOLD-A"],\n    "materials": []\n  }\n}\n')
        self.write("crates/mold/src/hit.rs", 'pub const PART_RULES: [&str; 1] = [\n    "MOLD-A",\n];\n')
        head = "# D\n\n| Issue | Decision | File |\n|---|---|---|\n"
        self.write("docs/decisions/README.md", head + "| CamCraftLabs#7 | a \"b\" \\| c | [7-a.md](7-a.md) |\n")
        self.write("docs/decisions/7-a.md", "## T\n")
        self.assertEqual(split.ROW.match("| CamCraftLabs#8 | no bar. [8-b.md](8-b.md) |").groups(), ("8", "no bar.", "8-b.md"))
        self.assertEqual(split.ROW.match("| CamCraftLabs#9 | in brackets ([9-c.md](9-c.md)) |").groups(), ("9", "in brackets", "9-c.md"))
        for p in split.PLUGINS:
            self.write(f"crates/{p}/CHANGELOG.md", "## [Unreleased]\n\n- One thing (CamCraftLabs#7).\n- Two.\n\n## [0.1.0]\n\n- Old.\n")
        self.write("docs/mold.md", "| Rule | Fires when | Limit (rules.json) |\n|---|---|---|\n| `MOLD-A` | see [x](y.md), [z](#z) | 1 |\n\nend\n")
        self.write("docs/machinability.md", "none\n")
        split.main(self.root)

        got = self.files()
        self.assertEqual(json.loads(got["data/mold/rules/MOLD-A.json"]), {**rule, "part_check": True})
        self.assertEqual(json.loads(got["data/machinability/rules/MACH-HOLD.json"])["seeded_by"], "hold.rs")
        self.assertEqual(json.loads(got["data/mold/rules.json"]), {"version": 1})
        self.assertEqual(json.loads(got["data/mold/processes.json"]), {"injection": {"materials": []}})
        self.assertEqual(got["docs/decisions/README.md"], "# D\n\n")
        self.assertIn("data/mold/sources/b.json", got)
        self.assertIn("data/mold/open_questions/OPEN-A.json", got)
        self.assertEqual(decisions.rows(self.root / "docs/decisions"), ([(7, 'a "b" | c', "7-a.md")], []))
        self.assertEqual(got["crates/moldability-plugin/changelog.d/7-one-thing-camcraftlabs-7.md"], "- One thing (CamCraftLabs#7).\n")
        self.assertEqual(changelog.fragments(self.root / "crates/moldability-plugin")[1], [])
        self.assertIn("see [x](../y.md), [z](../mold.md#z)", got["docs/mold-rules/MOLD-A.md"])
        self.assertTrue(got["docs/mold.md"].endswith("\n\nend\n"))
        split.main(self.root)
        self.assertEqual(self.files(), got)


class ThisRepository(unittest.TestCase):
    def test_every_decision_gives_a_row_and_every_entry_is_a_fragment(self):
        self.assertEqual(decisions.rows()[1], [])
        found = changelog.plugins()
        self.assertIn(ROOT / "crates/moldability-plugin", found)
        for crate in found:
            self.assertEqual(changelog.fragments(crate)[1], [], crate.name)


if __name__ == "__main__":
    unittest.main()
