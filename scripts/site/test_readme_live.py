"""The README says where each page of the evaluation site is live (CamCraftLabs#88).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own test. A tool with `web = true` in tools.toml is deployed on every push to main:
to Cloudflare Pages at labs.craftydevs.org by ci.yml's `pages` job (CamCraftLabs#338). So its README
row must link the live page at that job's public address, must not still say that the page waits for
a deploy, and must not link the old address (now a redirect). No network.
"""

import re
import sys
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402


OLD_URL = "https://craftydevs.org/camcraft/labs/"


def site_url() -> str:
    """The public address of the Labs site, as the Pages deploy job states it."""
    text = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    m = re.search(r"(?m)^\s+LABS_URL: (https://\S+/)$", text)
    if not m:
        raise ValueError("ci.yml has no LABS_URL")
    return m.group(1)


def readme_states(text: str) -> dict[str, str]:
    """Row name (as tools.toml writes it) -> the raw "State" cell of the README table "Utilities"."""
    states, inside = {}, False
    for line in text.splitlines():
        if line.startswith("#"):
            inside = line.lstrip("#").strip() == "Utilities"
        elif inside and line.startswith("|") and not re.match(r"^\|\s*-", line) and "Utility" not in line[:12]:
            cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
            if len(cells) >= 3:
                states[bs.plain(cells[0])] = cells[2]
    return states


def live_link(url: str, tool: str) -> str:
    page = f"{url}{tool}/"
    return f"Live: [{page.removeprefix('https://')}]({page})"


class ReadmeLiveTests(unittest.TestCase):
    def setUp(self):
        self.url = site_url()
        self.states = readme_states((ROOT / "README.md").read_text(encoding="utf-8"))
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

    def test_every_web_tool_row_links_its_live_page(self):
        self.assertTrue(self.web)
        for row, tool in self.web:
            with self.subTest(tool=tool):
                self.assertIn(row, self.states, f"README has no row '{row}'")
                self.assertIn(live_link(self.url, tool), self.states[row])

    def test_no_web_tool_row_still_waits_for_a_deploy(self):
        for row, tool in self.web:
            with self.subTest(tool=tool):
                self.assertNotRegex(self.states[row], r"(?i)next deploy|not deployed|waits for")

    def test_a_tool_without_a_page_claims_no_live_page(self):
        for row in self.other:
            with self.subTest(row=row):
                self.assertNotIn(self.url, self.states.get(row, ""))

    def test_the_parser_reads_the_state_cell(self):
        text = "## Utilities\n\n| Utility | What | State |\n|---|---|---|\n| [`a`](#a) | does a | Live: x |\n"
        self.assertEqual(readme_states(text), {"a": "Live: x"})
        self.assertEqual(
            live_link("https://labs.example/", "t"),
            "Live: [labs.example/t/](https://labs.example/t/)",
        )


if __name__ == "__main__":
    unittest.main()
