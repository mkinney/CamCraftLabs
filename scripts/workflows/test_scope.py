"""Tests of which pull requests start the Rust jobs (CamCraftLabs#1125). Original tests."""

import re
import subprocess
import tempfile
import unittest
from pathlib import Path

from lanes import decide, git_diff, group_lanes, matches
from scope import GLOSSARY, READ_WHOLE, TEXT, code_of, is_text, needle, scope

ROOT = Path(__file__).resolve().parents[2]
CODE = code_of(str(ROOT))
RUST = {"rust": True, "glossary_terms": False}
NONE = {"rust": False, "glossary_terms": False}


def pull_request(*changed: str) -> dict[str, bool]:
    return scope(event="pull_request", changed=list(changed), code=CODE)


class TextOnly(unittest.TestCase):
    def test_text_that_no_crate_reads_starts_no_rust_job(self):
        self.assertEqual(pull_request("docs/evaluation-site-new-page.md"), NONE)
        self.assertEqual(pull_request("pilot/docs-full/ja/site/ja/guide/reference/cycles.md",
                                      "tools/docs-i18n/report.d/ja.txt", "scripts/site/docs_site.py"), NONE)
        # The names of these occur in the crates, for files of other folders.
        self.assertEqual(pull_request("pilot/docs-full/ja/site/ja/guide/fundamentals/surface-finish.md",
                                      "scripts/site/build.sh"), NONE)

    def test_one_other_file_starts_them(self):
        for path in ("crates/mold/src/lib.rs", "Cargo.lock", "Cargo.toml", "data/mold/expected.json",
                     "build-support/collect.rs", ".github/workflows/ci.yml", "tools/step-reader/Dockerfile",
                     "tools/ncfacts-extract/README.md", "pilot/clcheck/cases.toml", "a-new-folder/x.md"):
            self.assertEqual(pull_request("docs/evaluation-site-new-page.md", path), RUST, path)

    def test_a_page_that_a_crate_reads_starts_them(self):
        for path in ("docs/decisions/226-mold-research.md", "docs/ncfacts-contributing.md", "docs/machinability.md",
                     "docs/mold-rules/a-new-rule.md", "docs/tools/findings.md",
                     ".github/ISSUE_TEMPLATE/support-report.yml"):
            self.assertEqual(pull_request(path), RUST, path)

    def test_the_glossary_alone_starts_only_the_test_that_reads_it(self):
        only = {"rust": False, "glossary_terms": True}
        self.assertEqual(pull_request("data/glossary/de.tsv"), only)
        self.assertEqual(pull_request("data/glossary/de.tsv", "scripts/glossary/new_tool.py"), only)
        self.assertEqual(pull_request("data/glossary/de.tsv", "crates/refs/src/lib.rs"), RUST)

    def test_every_doubt_and_every_other_event_starts_them(self):
        for changed in (None, []):
            self.assertEqual(scope(event="pull_request", changed=changed, code=CODE), RUST)
        for event in ("push", "workflow_dispatch", "", "merge_group"):
            self.assertEqual(scope(event=event, changed=["docs/evaluation-site-new-page.md"], code=CODE), RUST)


class NoCrateReadsTheText(unittest.TestCase):
    """Each path under TEXT that a crate's source names is not text."""

    def test_the_paths_in_the_crates(self):
        tracked = subprocess.run(["git", "-C", str(ROOT), "ls-files"], check=True, capture_output=True,
                                 text=True).stdout.splitlines()
        tracked = {path for path in tracked if matches([path], TEXT)}
        source = b"\n".join(CODE).decode(errors="replace")
        roots = "|".join(re.escape(glob.removesuffix("/**")) for glob in TEXT)
        named = {path for path in re.findall(rf"(?:{roots})/[\w./-]*\w", source) if path in tracked}
        self.assertGreater(len(named), 20)
        self.assertEqual([path for path in sorted(named) if is_text(path, CODE)], [])

    def test_every_test_file_that_reads_the_glossary_is_run(self):
        code = subprocess.run(["git", "-C", str(ROOT), "grep", "-lE", r'"[^" ]*glossary"', "--", "crates/*.rs"],
                              check=True, capture_output=True, text=True).stdout.split()
        # The moldability reader is a module of the translations test (tests/shop_words/), so the
        # job's `--test translations` runs it with its test (CamCraftLabs#1533 moved it there).
        self.assertEqual(code, ["crates/make-parametric-plugin/tests/translations.rs",
                                "crates/moldability-plugin/tests/shop_words/mod.rs"],
                         f"the job glossary_terms runs these test files; {GLOSSARY} is read by them")
        workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        self.assertIn("cargo test -p make-parametric-plugin --test translations", workflow)
        self.assertIn("cargo test -p moldability-plugin --test translations", workflow)

    def test_a_common_name_is_searched_with_its_folder(self):
        self.assertEqual(needle("tools/docs-i18n/README.md"), b"docs-i18n/README.md")
        self.assertEqual(needle("docs/README.md"), b"docs/README.md")
        self.assertEqual(needle("docs/mold.md"), b"mold.md")
        self.assertEqual(needle("scripts/site/build.sh"), b"site/build.sh")
        self.assertTrue(all(matches([glob.replace("**", "x")], TEXT) for glob in READ_WHOLE))


class TheDiff(unittest.TestCase):
    def test_a_moved_file_counts_with_its_old_name(self):
        with tempfile.TemporaryDirectory() as root:
            def git(*args: str) -> str:
                return subprocess.run(["git", "-C", root, "-c", "user.name=t", "-c", "user.email=t@example.invalid",
                                       "-c", "commit.gpgsign=false", *args],
                                      check=True, capture_output=True, text=True).stdout.strip()
            git("init", "-q")
            Path(root, "crates").mkdir()
            Path(root, "docs").mkdir()
            Path(root, "crates/a.rs").write_text("fn a() {}\n" * 20, encoding="utf-8")
            git("add", "."), git("commit", "-qm", "a")
            base = git("rev-parse", "HEAD")
            git("mv", "crates/a.rs", "docs/a.rs"), git("commit", "-qm", "b")
            self.assertEqual(git_diff(root, base, "HEAD", 3), ["crates/a.rs", "docs/a.rs"])


class MainRunsEverything(unittest.TestCase):
    def test_every_lane_of_ci_runs_on_a_push_to_main(self):
        flags = decide("ci", event="push", ref="refs/heads/main", changed=["docs/x.md"])
        self.assertEqual(flags, {key: True for key in group_lanes("ci")})


if __name__ == "__main__":
    unittest.main()
