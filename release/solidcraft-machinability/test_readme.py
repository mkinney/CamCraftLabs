"""Tests of the plugin repository's README (CamCraftLabs#319).

The README has the sections the issue asks for, in order, with the owner's links; the web page's
address is in one place. The screenshots have their own tests (test_screenshots.py). Original tests.
"""

import glob
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import repo_files  # noqa: E402
import workshop  # noqa: E402
import test_workshop  # noqa: E402

README = os.path.join(HERE, "repo", "README.md")
MANIFEST = os.path.join(HERE, "..", "..", "crates", "machinability-plugin", "src", "manifest.rs")
TEXTS = os.path.join(os.path.dirname(MANIFEST), "text")
GUIDE = os.path.join(HERE, "..", "..", "docs", "machinability-plugin.md")
PIN = os.path.join(HERE, "..", "..", "tools", "solidcraft-cli", "pin.env")
WEB = "https://labs.craftydevs.org/machinability/"


def readme():
    with open(README, encoding="utf-8") as f:
        return f.read()


def catalog():
    """The plugin's English texts by id (#711): manifest.rs names its titles and labels by id."""
    rows = []
    for path in [os.path.join(TEXTS, "en.rs"), *sorted(glob.glob(os.path.join(TEXTS, "en", "*.rs")))]:
        with open(path, encoding="utf-8") as f:
            rows += re.findall(r'(?m)^    \("([^"]+)", ("(?:[^"\\]|\\.)*")\),$', f.read())
    return {key: json.loads(text) for key, text in rows}


def section(text, title):
    m = re.search(rf"(?ms)^## {re.escape(title)}\n(.*?)(?=^## |\Z)", text)
    return m.group(1) if m else None


class ReadmeText(unittest.TestCase):
    def test_the_sections_come_in_order(self):
        heads = re.findall(r"(?m)^## (.+)$", readme())
        want = ["Install in SolidCraft", "Use it", "Update / remove", "Troubleshooting", "About / credits"]
        self.assertEqual([h for h in heads if h in want], want)

    def test_install_walks_the_solidcraft_screens_one_action_a_step(self):
        steps = section(readme(), "Install in SolidCraft")
        order = ["machinability-<version>.zip", "machinability-work", "**Home**", "**Preferences**",
                 "Cmd+,", "Ctrl+,", "**Extend**", "**Plugins**", "**Install plugin…**", "**Browse…**",
                 "**Install**", "**Installed**", "**OK**", "**Install from URL…**", "**Review package**"]
        at = [steps.find(word) for word in order]
        self.assertNotIn(-1, at, dict(zip(order, at)))
        self.assertEqual(at, sorted(at), "the steps are out of the screens' order")
        numbered = re.findall(r"(?m)^(\d+)\. ", steps)
        self.assertEqual(numbered, [str(n) for n in range(1, len(numbered) + 1)])
        self.assertIn("Do not\n   unzip it", steps)
        with open(PIN, encoding="utf-8") as f:
            least = re.match(r"SOLIDCRAFT_VERSION=(\S+)\n", f.read()).group(1)
        self.assertIn(f"You need SolidCraft {least} or later", steps)

    def test_the_guide_tells_the_readme_install_order(self):
        # The README installs the zip first and then names Install from URL; the guide says so.
        steps = section(readme(), "Install in SolidCraft")
        self.assertLess(steps.find("**Install plugin…**"), steps.find("**Install from URL…**"))
        with open(GUIDE, encoding="utf-8") as f:
            guide = f.read()
        self.assertIn("release repository's README gives it after the zip steps", guide)
        self.assertNotIn("README makes it the main path", guide)

    def test_use_update_and_troubleshooting_are_there(self):
        text = readme()
        use = section(text, "Use it")
        for word in ("**Inspect**", "**Machinability**", "**Check part**", "**Fix corners**", "**Rate again**"):
            self.assertIn(word, use)
        update = section(text, "Update / remove")
        for word in ("**Update to x.y.z**", "**Install plugin…**", "**Update**", "**Remove**"):
            self.assertIn(word, update)
        trouble = section(text, "Troubleshooting")
        for word in ("**Messages**", "Application Support/SolidCraft/logs/solidcraft.log",
                     "%LOCALAPPDATA%\\SolidCraft\\logs\\solidcraft.log", ".local/share/solidcraft/logs/solidcraft.log",
                     "**Show advanced fuel and memory limits**", "**Max plugin memory (MiB)**", "**Apply**",
                     "128 MiB", "256 host calls", "30000 ms", "100,000,000,000 fuel"):
            self.assertIn(word, trouble)

    def test_the_install_screen_and_the_menu_match_the_manifest(self):
        # The README tells the user what to read on the permission screen, so its count of
        # SolidCraft commands follows the plugin's manifest.rs (it went from 6 to 11 with #312).
        # Its entries and buttons are in manifest/entries.rs (#1386).
        code = ""
        for path in (MANIFEST, os.path.join(os.path.dirname(MANIFEST), "manifest", "entries.rs")):
            with open(path, encoding="utf-8") as f:
                code += f.read()
        size, body = re.search(r"pub const COMMANDS: \[&str; (\d+)\] = \[(.*?)\];", code, re.S).groups()
        commands = re.findall(r'"([a-z_]+\.[a-z_]+)"', body)
        self.assertEqual(len(commands), int(size))
        words = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
                 "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
                 "eighteen", "nineteen", "twenty", "twenty-one", "twenty-two", "twenty-three",
                 "twenty-four", "twenty-five"]
        self.assertLess(len(commands), len(words), "spell out the new command count here")
        steps = " ".join(section(readme(), "Install in SolidCraft").split())
        self.assertIn(f"{words[len(commands)]} SolidCraft commands", steps)
        # Design storage (#398) is a line of its own on the install screen.
        capabilities = re.search(r'"capabilities": \[(.*?)\]', code).group(1)
        if '"storage@0.1"' in capabilities:
            self.assertIn("data in the design", steps)
            # So step 2 speaks of the plugin's files only: the design holds data of its own.
            self.assertNotIn("nothing anywhere else", steps)
            self.assertIn("All the files that the plugin writes go there", steps)
        # Every Plugins-menu entry and hole/radius button of the manifest is named in Use it:
        # every entry that is not "Panel only", but `changed`, which runs by itself (#395 added
        # the two intent entries to the menu).
        use = " ".join(section(readme(), "Use it").split())
        # An entry's id is a string or a constant (`crate::intent::EDIT_ENTRY`, #396).
        # Its title and text are ids of the catalog; an id without a text is a KeyError here.
        text = catalog()
        size, body = re.search(r"pub const ENTRIES: [^=]*; (\d+)\] = \[(.*?)\n\];", code, re.S).groups()
        entries = re.findall(r'\(\s*"?([\w:-]+)"?,\s*"([^"]+)",\s*"([^"]+)",?\s*\)', body)
        self.assertEqual(len(entries), int(size))
        titles = {name: text[title] for name, title, what in entries
                  if not text[what].startswith("Panel only")}
        titles.pop("changed")
        self.assertIn("set-intent", titles)
        self.assertIn("crate::intent::EDIT_ENTRY", titles)
        for title in titles.values():
            self.assertIn(f"**{title}**", use)
        size, body = re.search(r"pub const HOLE_BUTTONS: [^=]*; (\d+)\] = \[(.*?)\];", code, re.S).groups()
        buttons = re.findall(r'\("fix-[a-z-]+", "([^"]+)"\)', body)
        self.assertEqual(len(buttons), int(size))
        for label in buttons:
            self.assertIn(f"**{text[label]}**", use)
        # The ribbon step names every ribbon button of the manifest, in its tab (#1498 took
        # "Fix finding" away: it cannot run from there).
        tab = re.search(r'pub const RIBBON_TAB: &str = "([^"]+)";', code).group(1)
        ribbon = re.search(r"pub const RIBBON_LABELS: [^=]*= \[(.*?)\];", code, re.S).group(1)
        labels = [text[label] for label in re.findall(r',\s*"([^"]+)"\)', ribbon)]
        self.assertEqual(len(labels), len(re.findall(r"\(", ribbon)), ribbon)
        step = re.search(r"ribbon's \*\*(.+?)\*\* tab, the \*\*Machinability\*\* group has (.+?)\.", use)
        self.assertIsNotNone(step, "the Use it ribbon step is missing")
        self.assertEqual(step.group(1), tab)
        self.assertEqual(re.findall(r"\*\*(.+?)\*\*", step.group(2)), labels)

    def test_the_owner_links_and_the_independence_line(self):
        text = readme()
        about = section(text, "About / credits")
        for link in ("https://github.com/NeoTech/Camcraft", "https://github.com/NeoTech)", "https://solidcraft.io/",
                     "https://github.com/tangency-labs/solidcraft"):
            self.assertIn(link, about)
        self.assertIn("Andreas Pettersson", about)
        self.assertIn("not made, reviewed or endorsed by SolidCraft's makers, Tangency\nLabs", about)
        self.assertIn("https://solidcraft.io/", text.split("## ")[0], "SolidCraft is linked at the top too")

    def test_the_web_page_address_is_in_one_place(self):
        text = readme()
        self.assertEqual(text.count(WEB), 1, "the address may change: keep it in the one [web] link")
        self.assertIn(f"[web]: {WEB}\n", text)
        self.assertNotIn("craftydevs.org/camcraft/labs/", text, "the page moved to labs.craftydevs.org (#338)")
        self.assertIn("Try it without installing: [drop a STEP file in your browser][web]", text)

    def test_the_readmes_pictures_and_the_issue_forms_ship_in_the_template(self):
        # CamCraftLabs#222: refresh() removes a file the template does not
        # have, so the plugin repository's README screenshots and issue forms
        # are reviewed files here, and the README shows what the template ships.
        shipped = repo_files.files_of(os.path.join(HERE, "repo"))
        read = readme()
        pictures = sorted(n for n in shipped if n.startswith("docs/images/"))
        forms = sorted(n for n in shipped if n.startswith(".github/ISSUE_TEMPLATE/"))
        self.assertTrue(pictures and forms)
        for picture in sorted(set(pictures) - set(workshop.GALLERY["machinability"])):  # gallery: the Workshop's
            self.assertIn(picture, read, f"the template ships {picture}, the README does not show it")
        for name in pictures + forms:
            self.assertIn(name, repo_files.ALLOWED, name)
        for name in sorted(repo_files.EXTRAS["machinability"]):
            self.assertIn(name, shipped, f"{name} is allowed but the template does not ship it")

    def test_the_picture_notes_name_one_plugin_version(self):
        # The pictures are retaken as a set (#384: v0.2.2), so the note under them and the note
        # under the install screen name the same version, and no second note is left behind.
        text = " ".join(readme().split())
        taken = re.findall(r"with the plugin at v(\d+\.\d+\.\d+)", text)
        self.assertEqual(len(taken), 1, taken)
        update = re.findall(r"The picture shows an update from v[\d.]+ to v(\d+\.\d+\.\d+)", text)
        self.assertEqual(update, taken)

    def test_the_readme_passes_the_public_files_check(self):
        with tempfile.TemporaryDirectory() as repo:
            subprocess.run(["sh", os.path.join(HERE, "make-repo.sh"), repo], check=True, capture_output=True)
            test_workshop.add_to(repo)
            repo_files.only_allowed(repo)


if __name__ == "__main__":
    unittest.main()
