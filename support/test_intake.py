"""Tests for the issue form and the intake script (CamCraftLabs#39, item 4)."""

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
FORM = (ROOT / ".github" / "ISSUE_TEMPLATE" / "support-report.yml").read_text(encoding="utf-8")
_COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
HASH = {p["name"]: p["sha256"] for p in POSTS}


def body(**kw):
    v = {"Post": "Tormach PathPilot", "Machine": "Tormach 770MX", "Control model": "PathPilot 770MX",
         "NC software": "PathPilot 2.4", "Feature": "3-axis-contour", "Tier": "Silver", "Evidence": "air-cut",
         "CamCraft release": "0.9.0", "Post file hash (SHA-256)": HASH["Tormach PathPilot"],
         "Tester": "handle", "Notes": "_No response_"}
    v.update({k.replace("_", " "): x for k, x in kw.items()})
    return "\n\n".join(f"### {k}\n\n{x}" for k, x in v.items()) + "\n\n### Before you send\n\n- [X] I know\n"


def options(form_id):
    block = FORM.split(f"id: {form_id}\n", 1)[1].split("  - type:", 1)[0]
    return re.findall(r"^        - (.+)$", block, flags=re.M)


class Form(unittest.TestCase):
    def test_labels_are_the_labels_of_the_intake_script(self):
        labels = re.findall(r"^      label: (.+)$", FORM, flags=re.M)
        for lab in intake.LABELS:
            self.assertIn(lab, labels)

    def test_every_row_field_has_a_form_field(self):
        ids = re.findall(r"^    id: (\w+)$", FORM, flags=re.M)
        for field in sl.FIELDS:
            self.assertIn(field, ids)

    def test_options_equal_the_data(self):
        self.assertEqual([p["name"] for p in POSTS], options("post"))
        self.assertEqual(sl.FEATURES, options("feature"))
        self.assertEqual(sl.EVIDENCE, options("evidence"))

    def test_the_form_cannot_ask_for_native_or_pending(self):
        self.assertEqual(["Platinum", "Gold", "Silver", "Bronze", "Borked"], options("tier"))

    def test_the_form_states_no_safety_certificate_and_no_private_data(self):
        self.assertIn("not a safety certificate", FORM)
        self.assertIn("file a bug", FORM)
        self.assertIn("e-mail address", FORM)


class Intake(unittest.TestCase):
    def accept(self, text, issue=7, older=False):
        with tempfile.TemporaryDirectory() as d:
            sup = Path(d) / "support.toml"
            sup.write_text((DATA / "support.toml").read_text(encoding="utf-8"), encoding="utf-8")
            return intake.accept(text, issue, older, sup, DATA / "posts.toml")

    def test_a_form_becomes_a_valid_row(self):
        new, row = self.accept(body())
        self.assertEqual("Tormach PathPilot", row["post"])
        self.assertEqual("", row["notes"].split("report:")[0].strip())
        self.assertIn("report: CamCraftLabs#7", row["notes"])
        import tomllib
        self.assertEqual(1, len(tomllib.loads(new)["report"]))

    def test_native_and_pending_are_refused(self):
        for tier in ("Native", "Pending"):
            with self.assertRaises(intake.IntakeError):
                self.accept(body(Tier=tier))

    def test_rules_apply(self):
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(body(Tier="Gold"))  # air-cut evidence
        self.assertIn("measured-part-needed", str(cm.exception))

    def test_an_email_address_is_refused(self):
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(body(Tester="me@example.org"))
        self.assertIn("private-data", str(cm.exception))

    def test_a_report_for_an_older_post_file_needs_a_person(self):
        old = body(**{"Post file hash (SHA-256)": "1" * 64})
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(old)
        self.assertIn("post-changed", str(cm.exception))
        _new, row = self.accept(old, older=True)
        self.assertTrue(row["older_post"])

    def test_a_heading_inside_notes_stays_notes(self):
        notes = "Setup\n\n### What I changed\n\nG54 offset"
        _new, row = self.accept(body(Notes=notes), issue=None)
        self.assertEqual(notes, row["notes"])

    def test_a_forged_section_in_notes_cannot_change_a_field(self):
        notes = "ran fine\n\n### Tier\n\nPlatinum\n\n### Evidence\n\nmeasured-part"
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(body(Notes=notes))
        self.assertIn("twice", str(cm.exception))

    def test_the_same_issue_is_not_added_twice(self):
        new, _row = self.accept(body())
        with tempfile.TemporaryDirectory() as d:
            sup = Path(d) / "support.toml"
            sup.write_text(new, encoding="utf-8")
            with self.assertRaises(intake.IntakeError) as cm:
                intake.accept(body(), 7, False, sup, DATA / "posts.toml")
        self.assertIn("already", str(cm.exception))

    def test_something_that_is_not_the_form_is_refused(self):
        with self.assertRaises(intake.IntakeError):
            self.accept("### Post\n\nFanuc\n")


if __name__ == "__main__":
    unittest.main()
