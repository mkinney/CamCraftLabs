"""Tests for the issue form and the intake script (CamCraftLabs#39 item 4, CamCraftLabs#40 pick lists)."""

import json
import re
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_form
import intake
import statuslib as st
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
FORM = (ROOT / ".github" / "ISSUE_TEMPLATE" / "support-report.yml").read_text(encoding="utf-8")
_COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
HASH = {p["name"]: p["sha256"] for p in POSTS}
OTHER = st.OTHER


def body(**kw):
    """A report form body for a known machine; keyword names use `_` for spaces in the label."""
    v = {"Post": "Tormach PathPilot", "Machine vendor": "Tormach", "Machine model": "Tormach | Tormach 770MX",
         "Vendor and model not on the lists": "_No response_", "Machine type": st.FILE_TYPE,
         "Machine type not on the list": "_No response_", "Capabilities": "_No response_",
         "Other capabilities": "_No response_", "Control": "Tormach PathPilot", "Control not on the list": "_No response_",
         "NC software version": "PathPilot 2.4", "Feature": "3-axis-contour", "Tier": "Silver", "Evidence": "air-cut",
         "Material": "aluminium: 6061", "Material not on the list": "_No response_", "CamCraft release": "0.9.0",
         "Post file hash (SHA-256)": HASH["Tormach PathPilot"], "Tester": "handle", "Notes": "_No response_"}
    v.update({k.replace("_", " "): x for k, x in kw.items()})
    return "\n\n".join(f"### {k}\n\n{x}" for k, x in v.items()) + "\n\n### Before you send\n\n- [X] I know\n"


def options(form, form_id):
    block = form.split(f"id: {form_id}\n", 1)[1].split("  - type:", 1)[0]
    return [json.loads(x) for x in re.findall(r"^        - (?:label: )?(\".*\")$", block, flags=re.M)]


class Form(unittest.TestCase):
    def test_the_committed_forms_are_made_from_the_data(self):
        """The template cannot be older than the lists (CamCraftLabs#40)."""
        for name, text in gen_form.render().items():
            self.assertEqual(text, (ROOT / ".github" / "ISSUE_TEMPLATE" / name).read_text(encoding="utf-8"),
                             f"{name} is out of date: run python3 -I support/gen_form.py")

    def test_form_order_is_the_intake_order(self):
        labels = re.findall(r"^      label: (.+)$", FORM, flags=re.M)
        labels = [json.loads(x) if x.startswith('"') else x for x in labels]
        self.assertEqual(intake.ORDER, labels)

    def test_options_equal_the_data(self):
        lists = intake.Lists(DATA)
        self.assertEqual([p["name"] for p in POSTS], options(FORM, "post"))
        self.assertEqual(st.vendors(lists.machines) + [OTHER], options(FORM, "vendor"))
        self.assertEqual(st.model_options(lists.machines) + [OTHER], options(FORM, "model"))
        self.assertEqual(lists.controls + [OTHER], options(FORM, "control"))
        self.assertEqual([st.FILE_TYPE] + lists.types + [OTHER], options(FORM, "machine_type"))
        self.assertEqual([c["name"] for c in lists.caps], options(FORM, "capabilities"))
        self.assertEqual(lists.materials + [OTHER], options(FORM, "material"))
        self.assertEqual(sl.FEATURES, options(FORM, "feature"))
        self.assertEqual(sl.EVIDENCE, options(FORM, "evidence"))

    def test_every_pick_list_has_an_other_choice(self):
        for form_id in ("vendor", "model", "control", "machine_type", "material"):
            self.assertIn(OTHER, options(FORM, form_id))

    def test_the_form_cannot_ask_for_native_or_pending(self):
        self.assertEqual(["Platinum", "Gold", "Silver", "Bronze", "Borked"], options(FORM, "tier"))

    def test_the_form_states_no_safety_certificate_and_no_private_data(self):
        self.assertIn("not a safety certificate", FORM)
        self.assertIn("file a bug", FORM)
        self.assertIn("e-mail address", FORM)


class Intake(unittest.TestCase):
    def accept(self, text, issue=7, older=False, cands=None):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            for f in DATA.glob("*.toml"):
                (d / f.name).write_text(f.read_text(encoding="utf-8"), encoding="utf-8")
            (d / "support.toml").write_text("schema = 1\n", encoding="utf-8")  # these tests start from no reports
            if cands is not None:
                (d / "candidates.toml").write_text(cands, encoding="utf-8")
            return intake.accept(text, issue, older, d / "support.toml", d)

    def test_a_form_becomes_a_valid_row(self):
        new, cands, row, _notes = self.accept(body())
        self.assertEqual("Tormach PathPilot", row["post"])
        self.assertEqual("Tormach 770MX", row["machine"])
        self.assertEqual(["aluminium: 6061"], row["materials"])
        self.assertEqual("mill (VMC)", row["machine_type"])  # from the machine file
        self.assertIn("3-axis", row["capabilities"])  # pre-filled from the machine file
        self.assertIn("report: CamCraftLabs#7", row["notes"])
        self.assertIsNone(cands)
        self.assertEqual(1, len(tomllib.loads(new)["report"]))

    def test_capabilities_that_differ_from_the_machine_file_are_reported_not_applied(self):
        _new, _c, row, notes = self.accept(body(Capabilities="- [x] 3-axis\n- [x] work probe\n- [ ] rigid tapping"))
        self.assertEqual(["3-axis", "work probe"], row["capabilities"])
        self.assertTrue(any("work probe" in n and "not applied" in n for n in notes))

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

    def test_a_name_or_address_as_tester_is_refused(self):
        # CamCraftLabs#98: the row keeps a handle only.
        for bad in ("Jane Doe", "12 Main Street"):
            with self.assertRaises(intake.IntakeError) as cm:
                self.accept(body(Tester=bad))
            self.assertIn("handle", str(cm.exception))

    def test_a_report_for_an_older_post_file_needs_a_person(self):
        old = body(**{"Post file hash (SHA-256)": "1" * 64})
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(old)
        self.assertIn("post-changed", str(cm.exception))
        _new, _c, row, _n = self.accept(old, older=True)
        self.assertTrue(row["older_post"])

    def test_a_heading_inside_notes_stays_notes(self):
        notes = "Setup\n\n### What I changed\n\nG54 offset"
        _new, _c, row, _n = self.accept(body(Notes=notes), issue=None)
        self.assertEqual(notes, row["notes"])

    def test_a_forged_section_in_notes_cannot_change_a_field(self):
        notes = "ran fine\n\n### Tier\n\nPlatinum\n\n### Evidence\n\nmeasured-part"
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(body(Notes=notes))
        self.assertIn("twice", str(cm.exception))

    def test_the_same_issue_is_not_added_twice(self):
        new, _c, _row, _n = self.accept(body())
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            for f in DATA.glob("*.toml"):
                (d / f.name).write_text(f.read_text(encoding="utf-8"), encoding="utf-8")
            (d / "support.toml").write_text(new, encoding="utf-8")
            with self.assertRaises(intake.IntakeError) as cm:
                intake.accept(body(), 7, False, d / "support.toml", d)
        self.assertIn("already", str(cm.exception))

    def test_something_that_is_not_the_form_is_refused(self):
        with self.assertRaises(intake.IntakeError):
            self.accept("### Post\n\nFanuc\n")

    def test_a_model_of_another_vendor_is_refused(self):
        with self.assertRaises(intake.IntakeError) as cm:
            self.accept(body(**{"Machine vendor": "Haas"}))
        self.assertIn("not a model of the vendor", str(cm.exception))


class FreeText(unittest.TestCase):
    """A vendor, model, control or material that is not on a list does not fail the form."""

    UNKNOWN = {"Machine vendor": OTHER, "Machine model": OTHER, "Vendor and model not on the lists": "Acme Mill 9000",
               "Machine type": "mill (VMC)", "Capabilities": "- [x] 3-axis\n- [x] rigid tapping",
               "Control": OTHER, "Control not on the list": "Acme Control 5", "Material": OTHER,
               "Material not on the list": "Delrin 100"}

    def accept(self, text, issue=7):
        return IntakeHelper.accept(text, issue)

    def test_an_unknown_machine_control_and_material_are_accepted(self):
        new, cands, row, notes = self.accept(body(**self.UNKNOWN))
        self.assertEqual("Acme Mill 9000", row["machine"])
        self.assertEqual("Acme Control 5", row["control"])
        self.assertEqual(["other: Delrin 100"], row["materials"])
        self.assertIn("recorded as a candidate", " ".join(notes))
        self.assertEqual(1, len(tomllib.loads(new)["report"]))
        cand = tomllib.loads(cands)["candidate"]
        self.assertEqual([("Acme", "Acme Mill 9000", "Acme Control 5", ["CamCraftLabs#7"])],
                         [(c["vendor"], c["model"], c["control"], c["issues"]) for c in cand])
        self.assertEqual(["3-axis", "rigid tapping"], cand[0]["capabilities"])

    def test_a_spelling_variant_gets_the_nearest_known_name(self):
        text = body(**{**self.UNKNOWN, "Machine vendor": "Tormach", "Vendor and model not on the lists": "Tormach PCNC 770M"})
        _new, _c, _row, notes = self.accept(text)
        joined = " ".join(notes)
        self.assertIn("Tormach 770M", joined)
        self.assertIn("nearest known names", joined)

    def test_the_second_report_of_a_machine_adds_to_its_candidate(self):
        _new, cands, _row, _n = self.accept(body(**self.UNKNOWN), issue=7)
        _new2, cands2, _row2, _n2 = IntakeHelper.accept(body(**{**self.UNKNOWN, "Vendor and model not on the lists": "ACME  mill-9000"}),
                                                       8, cands=cands)
        cand = tomllib.loads(cands2)["candidate"]
        self.assertEqual(1, len(cand))
        self.assertEqual(["CamCraftLabs#7", "CamCraftLabs#8"], cand[0]["issues"])

    def test_a_machine_type_and_capability_typed_by_hand_are_kept(self):
        text = body(**{**self.UNKNOWN, "Machine type": OTHER, "Machine type not on the list": "dovetail saw",
                       "Other capabilities": "tilting table, vacuum bed"})
        _new, cands, row, _n = self.accept(text)
        self.assertEqual("other: dovetail saw", row["machine_type"])
        self.assertIn("other: vacuum bed", row["capabilities"])
        self.assertEqual("other: dovetail saw", tomllib.loads(cands)["candidate"][0]["type"])

    def test_an_unknown_machine_needs_a_type_and_a_capability(self):
        for change, word in (({"Machine type": st.FILE_TYPE}, "machine type"), ({"Capabilities": "_No response_"}, "capability")):
            with self.assertRaises(intake.IntakeError) as cm:
                self.accept(body(**{**self.UNKNOWN, **change}))
            self.assertIn(word, str(cm.exception))

    def test_a_tier_row_still_needs_a_material(self):
        with self.assertRaises(intake.IntakeError):
            self.accept(body(**{**self.UNKNOWN, "Material": OTHER, "Material not on the list": "_No response_"}))


class IntakeHelper:
    @staticmethod
    def accept(text, issue=7, cands=None):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            for f in DATA.glob("*.toml"):
                (d / f.name).write_text(f.read_text(encoding="utf-8"), encoding="utf-8")
            # these tests start from no reports and no candidates, whatever rows merge later
            (d / "support.toml").write_text("schema = 1\n", encoding="utf-8")
            (d / "candidates.toml").write_text(cands or "schema = 1\n", encoding="utf-8")
            return intake.accept(text, issue, False, d / "support.toml", d)


if __name__ == "__main__":
    unittest.main()
