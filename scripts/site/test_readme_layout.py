"""The README is a short front page, and no link into it or its tool pages breaks (CamCraftLabs#457).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own test. The README holds what each tool does, its status in one word and a link to its
page in docs/tools/; the history is on GitHub. Every relative link of the README and of docs/tools/*.md
resolves to a file, and each #anchor to a heading of that file; every link from another document into the
README or docs/tools/ resolves too. GitHub's anchor rule (lower case, punctuation dropped, spaces to
hyphens) is the one used here. No network.
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402

STATUS_WORDS = {"works", "pilot", "prototype", "planned"}
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")


def anchor(heading: str) -> str:
    """GitHub's anchor of a Markdown heading."""
    text = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return text.replace(" ", "-")


def anchors(path: Path) -> set[str]:
    """The anchors of a Markdown file's headings (fenced code left out)."""
    found, fenced = set(), False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("```"):
            fenced = not fenced
        elif not fenced and re.match(r"^#{1,6} ", line):
            found.add(anchor(line.lstrip("#")))
    return found


def strip_code(text: str) -> str:
    text = re.sub(r"(?ms)^```.*?^```", "", text)
    return re.sub(r"`[^`\n]*`", "", text)


def broken_links(doc: Path) -> list[str]:
    """The relative links of a Markdown file that do not resolve (file, or #anchor of a Markdown file)."""
    bad = []
    for target in LINK.findall(strip_code(doc.read_text(encoding="utf-8"))):
        if re.match(r"^[a-z][a-z0-9+.-]*:", target):
            continue
        path, _, frag = target.partition("#")
        dest = (doc.parent / path).resolve() if path else doc
        if not dest.exists():
            bad.append(f"{target}: no file")
        elif frag and dest.suffix == ".md" and frag not in anchors(dest):
            bad.append(f"{target}: no heading for #{frag}")
    return bad


def tracked_markdown() -> list[Path]:
    skip = {"target", ".git", "node_modules", ".worktrees", ".claude"}
    return [p for p in ROOT.rglob("*.md") if not skip & set(p.relative_to(ROOT).parts)]


class ReadmeLayoutTests(unittest.TestCase):
    def setUp(self):
        self.text = (ROOT / "README.md").read_text(encoding="utf-8")
        self.table = bs.readme_table(self.text)

    def test_table_parser_skips_the_header_and_other_tables(self):
        text = (
            "## Utilities\n\n| Tool | What | Status | Try it |\n|---|---|---|---|\n| a | does a | works | |\n"
            "\n## Words\n\n| Term | Meaning |\n|---|---|\n| x | y |\n"
        )
        self.assertEqual(bs.readme_table(text), [["a", "does a", "works", ""]])
        self.assertEqual(bs.readme_rows(text), [("a", "does a")])

    def test_readme_is_short(self):
        self.assertLessEqual(len(self.text.splitlines()), 150)

    def test_status_is_one_plain_word(self):
        self.assertTrue(self.table)
        for cells in self.table:
            with self.subTest(row=cells[0]):
                self.assertIn(cells[2], STATUS_WORDS)

    def test_table_has_no_issue_or_merged_lists(self):
        for cells in self.table:
            row = " | ".join(cells)
            with self.subTest(row=cells[0]):
                self.assertNotRegex(row, r"#\d+")
                self.assertNotIn("Merged", row)

    def test_few_issue_numbers_in_the_readme(self):
        # Only a current limitation gets a link; there were about 100 before CamCraftLabs#457.
        self.assertLessEqual(len(re.findall(r"#\d+", self.text)), 8)

    def test_each_row_links_its_details(self):
        for cells in self.table:
            with self.subTest(row=cells[0]):
                m = LINK.search(cells[0])
                self.assertIsNotNone(m, "the tool cell links its page")
                self.assertTrue((ROOT / m.group(1).partition("#")[0]).is_file(), m.group(1))

    def test_kept_sections(self):
        heads = anchors(ROOT / "README.md")
        for h in ("utilities", "words-and-acronyms", "provenance"):
            self.assertIn(h, heads)

    def test_long_tool_sections_moved_to_docs_tools(self):
        self.assertNotRegex(self.text, r"(?m)^### ")
        self.assertNotIn("```", self.text)
        for name in ("nc-lint", "findings", "machinability", "discord-bot", "refs-formulas", "review-card"):
            self.assertTrue((ROOT / "docs" / "tools" / f"{name}.md").is_file(), name)

    def test_generated_rule_sets_are_described_on_the_nc_lint_page_only(self):
        for page in sorted((ROOT / "docs" / "tools").glob("*.md")):
            with self.subTest(page=page.name):
                text = page.read_text(encoding="utf-8")
                self.assertEqual("`nc-lint gen " in text, page.name == "nc-lint.md")


class LinkTests(unittest.TestCase):
    def test_readme_and_tool_pages_have_no_broken_link(self):
        for doc in [ROOT / "README.md", *sorted((ROOT / "docs" / "tools").glob("*.md"))]:
            with self.subTest(doc=doc.name):
                self.assertEqual(broken_links(doc), [])

    def test_no_document_links_a_missing_readme_or_tool_page_anchor(self):
        # Anchors that other documents point to (for example README.md#nc-lint) exist or were updated.
        readme, tools = ROOT / "README.md", ROOT / "docs" / "tools"
        for doc in tracked_markdown():
            bad = []
            for target in LINK.findall(strip_code(doc.read_text(encoding="utf-8"))):
                path, _, frag = target.partition("#")
                if re.match(r"^[a-z][a-z0-9+.-]*:", target) or not path:
                    continue
                dest = (doc.parent / path).resolve()
                if dest == readme or dest.parent == tools:
                    if not dest.exists() or (frag and frag not in anchors(dest)):
                        bad.append(target)
            with self.subTest(doc=str(doc.relative_to(ROOT))):
                self.assertEqual(bad, [])

    def test_the_checker_catches_a_broken_link(self):
        import tempfile

        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            (d / "b.md").write_text("# Part two\n")
            (d / "a.md").write_text(
                "# A\n[ok](b.md#part-two) [self](#a) [web](https://x.example/) `[code](gone.md)`\n"
                "[gone](gone.md) [bad anchor](b.md#part-three)\n"
            )
            self.assertEqual(
                broken_links(d / "a.md"), ["gone.md: no file", "b.md#part-three: no heading for #part-three"]
            )

    def test_anchor_rule(self):
        self.assertEqual(anchor("Findings (shared form)"), "findings-shared-form")
        self.assertEqual(anchor("review-card and review-tui"), "review-card-and-review-tui")


if __name__ == "__main__":
    unittest.main()
