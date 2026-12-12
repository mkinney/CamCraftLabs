"""The README says where each page of the evaluation site is live (CamCraftLabs#88).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own test. A tool with `web = true` in tools.toml is deployed on every push to main:
to Cloudflare Pages at labs.craftydevs.org by ci.yml's `pages` job (CamCraftLabs#338). So its README
row must link the live page at that job's public address (its "Try it" cell, CamCraftLabs#457), must not still say that the page waits for
a deploy, and must not link the old address (now a redirect). No other tracked file links it either
(web pages, the plugin repository's template, crates, scripts), except the few in OLD_LINK_KEPT. No
network; needs git.
"""

import re
import subprocess
import sys
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402


OLD_URL = "https://craftydevs.org/camcraft/labs/"

# A link (with a scheme, or scheme-relative) to the old address, as bytes, so binary files need no decoding.
OLD_LINK = re.compile(rb"(?:https?:)?//(?:www\.)?craftydevs\.org/camcraft/labs\b")

# Tracked files that may still name the old address, each with its reason.
OLD_LINK_KEPT = {
    ".github/workflows/labs-site.yml": "SITE_URL of the DreamHost deploy, kept until the owner turns the redirect on",
    "scripts/site/test_readme_live.py": "this test (OLD_URL and the pattern test)",
    "scripts/site/test_redirect.py": "the redirect tests check the old address answers 301",
}


def tracked_files() -> list[str]:
    """Every file in git, except the decision records of earlier PRs (they keep their wording)."""
    out = subprocess.run(
        ["git", "-C", str(ROOT), "ls-files", "-z"], check=True, capture_output=True
    ).stdout.decode("utf-8")
    return [f for f in out.split("\0") if f and not f.startswith("docs/decisions/")]


def old_links(files) -> list[str]:
    """The files among `files` (paths from the repository root) that link the old address."""
    found = []
    for name in files:
        path = ROOT / name
        if path.is_file() and OLD_LINK.search(path.read_bytes()):
            found.append(name)
    return found


def site_url() -> str:
    """The public address of the Labs site, as the Pages deploy job states it."""
    text = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    m = re.search(r"(?m)^\s+LABS_URL: (https://\S+/)$", text)
    if not m:
        raise ValueError("ci.yml has no LABS_URL")
    return m.group(1)


def readme_states(text: str) -> dict[str, str]:
    """Row name (as tools.toml writes it) -> the raw "Status" cell of the README table "Utilities"."""
    return {bs.plain(c[0]): c[2] for c in bs.readme_table(text) if len(c) >= 3}


def readme_try(text: str) -> dict[str, str]:
    """Row name -> the raw "Try it" cell (the live page) of the README table "Utilities"; empty when none."""
    return {bs.plain(c[0]): (c[3] if len(c) >= 4 else "") for c in bs.readme_table(text) if len(c) >= 3}


def live_link(url: str, tool: str) -> str:
    page = f"{url}{tool}/"
    return f"[{page.removeprefix('https://')}]({page})"


class ReadmeLiveTests(unittest.TestCase):
    def setUp(self):
        self.url = site_url()
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.states = readme_states(readme)
        self.tries = readme_try(readme)
        self.rows = {bs.plain(c[0]): " | ".join(c) for c in bs.readme_table(readme)}
        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        self.web = [(t["row"], t["id"]) for t in reg["tool"] if t.get("web")]
        self.other = [t["row"] for t in reg["tool"] if not t.get("web")]

    def test_the_workflow_address_is_the_labs_name(self):
        self.assertEqual(self.url, "https://labs.craftydevs.org/")

    def test_no_document_links_the_old_address(self):
        # CamCraftLabs#338 item 5: every link moves; the decision records of earlier PRs keep theirs.
        docs = [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]
        old = OLD_URL.removeprefix("https://")
        for doc in docs:
            with self.subTest(doc=doc.name):
                text = doc.read_text(encoding="utf-8")
                links = re.findall(r"https?://" + re.escape(old) + r"\S*", text)
                self.assertEqual(links, [], f"{doc.name} links the old address")

    def test_no_tracked_file_links_the_old_address(self):
        # CamCraftLabs#338 item 5 beyond README and docs: the web pages, the plugin repository's
        # template, the crates and the scripts. Only OLD_LINK_KEPT may still name the old host.
        found = old_links(tracked_files())
        self.assertEqual(sorted(set(found) - set(OLD_LINK_KEPT)), [], "files that link the old address")

    def test_each_kept_old_link_is_still_needed(self):
        # A stale entry would let that file link the old address again without a failing test.
        found = old_links(OLD_LINK_KEPT)
        for name in OLD_LINK_KEPT:
            with self.subTest(file=name):
                self.assertIn(name, found, f"{name} no longer names the old address: drop it from OLD_LINK_KEPT")

    def test_the_old_link_pattern(self):
        for text in (
            "https://craftydevs.org/camcraft/labs/machinability/",
            "http://www.craftydevs.org/camcraft/labs",
            'href="//craftydevs.org/camcraft/labs/support/"',
        ):
            with self.subTest(text=text):
                self.assertRegex(text.encode(), OLD_LINK)
        for text in (
            "https://labs.craftydevs.org/machinability/",
            "craftydevs.org/camcraft/labs/machinability/",  # an old address in prose, not a link
            "https://notcraftydevs.org/camcraft/labs/",
            "https://craftydevs.org/camcraft/status/",
        ):
            with self.subTest(text=text):
                self.assertNotRegex(text.encode(), OLD_LINK)

    def test_every_web_tool_row_links_its_live_page(self):
        self.assertTrue(self.web)
        for row, tool in self.web:
            with self.subTest(tool=tool):
                self.assertIn(row, self.states, f"README has no row '{row}'")
                # CamCraftLabs#457: the live page is in the "Try it" cell; the status cell is one word.
                self.assertEqual(self.tries[row], live_link(self.url, tool))

    def test_no_web_tool_row_still_waits_for_a_deploy(self):
        for row, tool in self.web:
            with self.subTest(tool=tool):
                self.assertNotRegex(self.rows[row], r"(?i)next deploy|not deployed|waits for")

    def test_a_tool_without_a_page_claims_no_live_page(self):
        for row in self.other:
            with self.subTest(row=row):
                self.assertNotIn(self.url, self.rows.get(row, ""))

    def test_the_parser_reads_the_status_and_try_cells(self):
        text = (
            "## Utilities\n\n| Tool | What | Status | Try it |\n|---|---|---|---|\n"
            "| [`a`](x.md) | does a | works | [p](https://p/) |\n| b | does b | pilot | |\n"
        )
        self.assertEqual(readme_states(text), {"a": "works", "b": "pilot"})
        self.assertEqual(readme_try(text), {"a": "[p](https://p/)", "b": ""})
        self.assertEqual(
            live_link("https://labs.example/", "t"),
            "[labs.example/t/](https://labs.example/t/)",
        )


if __name__ == "__main__":
    unittest.main()
