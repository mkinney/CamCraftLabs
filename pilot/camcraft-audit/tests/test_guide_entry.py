"""Checks the example `externalMcpServers` entry in docs/camcraft-audit.md
(CamCraftLabs#19, the final review of PR #151, BLOCKER 1) against the rules of
CamCraft's external-MCP client on main b779bd79 (`external_trust.rs`): the
entry carries a `trustedHash`, and its `command` is a full path or a bare
program name, so the documented entry is not refused when it is used."""

import json
import os
import re
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
GUIDE = os.path.normpath(
    os.path.join(HERE, "..", "..", "..", "docs", "camcraft-audit.md"))


def section(text, heading):
    start = text.index(heading)
    end = text.find("\n## ", start + len(heading))
    return text[start:] if end < 0 else text[start:end]


class GuideEntryTest(unittest.TestCase):
    def setUp(self):
        with open(GUIDE, encoding="utf-8") as fh:
            self.add = section(fh.read(), "## Add it to CamCraft")
        blocks = re.findall(r"```json\n(.*?)```", self.add, re.S)
        self.assertEqual(len(blocks), 1, "one example entry in the section")
        self.entry = json.loads(blocks[0])

    def test_entry_carries_trusted_hash(self):
        # The client refuses an entry with no trustedHash.
        self.assertIn("trustedHash", self.entry)
        self.assertIn("SHA-256", self.entry["trustedHash"])

    def test_command_is_full_path_or_bare_name(self):
        # The client refuses a relative path with a folder in it.
        command = self.entry["command"]
        bare = "/" not in command and "\\" not in command
        self.assertTrue(command.startswith("/") or bare, command)

    def test_guide_does_not_say_trust_fields_are_only_stored(self):
        self.assertNotIn("which CamCraft stores", self.add)
        self.assertIn("refuses the server when the entry has no `trustedHash`",
                      self.add)

    def test_run_steps_set_the_hash(self):
        with open(GUIDE, encoding="utf-8") as fh:
            text = fh.read()
        steps = text[text.index("When #3813 lands on main, the run is"):]
        self.assertIn("`trustedHash`", steps.split("\n", 1)[0])


if __name__ == "__main__":
    unittest.main()
