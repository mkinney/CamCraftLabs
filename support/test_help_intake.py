"""Tests for the help-offer intake (CamCraftLabs#40): offers, asks and candidate machines.

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import help_intake
import intake
import statuslib as st
from test_intake import body as report_body

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
MCOMMIT, MACHINES = st.load_machines(DATA / "machines.toml")


class HelpOffer(unittest.TestCase):
    ORDER = help_intake.ORDER

    def offer(self, **kw):
        v = {"Machine vendor": "Tormach", "Machine model": "Tormach | Tormach 770MX", "Vendor and model not on the lists": "_No response_",
             "Machine type": st.FILE_TYPE, "Machine type not on the list": "_No response_", "Capabilities": "_No response_",
             "Other capabilities": "_No response_", "Control": "Tormach PathPilot", "Control not on the list": "_No response_",
             "NC software version": "PathPilot 2.4", "What I can help with": "- [x] air-cut\n- [x] review\n- [ ] measured-part",
             "Material I can cut (optional)": "Any material", "How to reach me": "Reply on this issue", "Handle": "_No response_"}
        v.update({k.replace("_", " "): x for k, x in kw.items()})
        return "\n\n".join(f"### {k}\n\n{x}" for k, x in v.items()) + "\n\n### Before you send\n\n- [X] ok\n"

    def test_an_offer_gets_the_matching_open_asks(self):
        offer, asks, cands = help_intake.run(self.offer(), 9)
        self.assertEqual({"air-cut", "review"}, {a["type"] for a in asks})
        self.assertEqual({"Tormach PathPilot"}, {a["post"] for a in asks})
        self.assertIsNone(cands)

    def test_a_capability_or_material_ask_needs_the_capability_and_the_material(self):
        _o, asks, _c = help_intake.run(self.offer(**{"What I can help with": "- [x] measured-part"}), 9)
        self.assertEqual(["tormach-pathpilot-measured-part"], [a["id"] for a in asks])
        _o, none, _c = help_intake.run(self.offer(**{"What I can help with": "- [x] measured-part",
                                                     "Material I can cut (optional)": "steel: 4140"}), 9)
        self.assertEqual([], none)

    def test_an_unknown_machine_becomes_a_candidate_with_no_name_of_a_person(self):
        text = self.offer(**{"Machine vendor": st.OTHER, "Machine model": st.OTHER, "Vendor and model not on the lists": "Acme Mill 9",
                             "Machine type": "router", "Capabilities": "- [x] 3-axis", "Control": "Tormach PathPilot",
                             "Handle": "somebody"})
        _o, _asks, cands = help_intake.run(text, 9)
        self.assertIn('issues = ["CamCraftLabs#9"]', cands)
        self.assertNotIn("somebody", cands)

    def test_a_known_machine_with_a_typed_control_is_not_a_candidate_and_the_files_stay_valid(self):
        text = self.offer(Control=st.OTHER, **{"Control not on the list": "Mach4"})
        _o, _asks, cands = help_intake.run(text, 9)
        self.assertIsNone(cands)
        new, cands, _row, notes = intake.accept(report_body(Control=st.OTHER, **{"Control not on the list": "Mach4"}), 9,
                                                False, DATA / "support.toml", DATA)
        self.assertIsNone(cands)
        self.assertIn("not recorded as a candidate", " ".join(notes))

    def test_candidate_text_is_checked_before_it_is_returned(self):
        lists = intake.Lists(DATA)
        known = {"unknown": True, "vendor": MACHINES[0]["vendor"], "model": MACHINES[0]["model"], "type": "mill (VMC)",
                 "capabilities": ["3-axis"]}
        with self.assertRaises(intake.IntakeError):
            intake.candidate_text(lists, known, "Mach4", 9)

    def test_the_offer_form_has_no_other_material_and_other_is_refused(self):
        form = (DATA.parent.parent / ".github" / "ISSUE_TEMPLATE" / "help-offer.yml").read_text(encoding="utf-8")
        block = form.split("id: material\n", 1)[1].split("  - type:", 1)[0]
        self.assertNotIn(st.OTHER, block)
        with self.assertRaises(help_intake.IntakeError):
            help_intake.run(self.offer(**{"Material I can cut (optional)": st.OTHER}), 9)

    def test_an_email_address_or_no_ask_refuses_the_offer(self):
        for text in (self.offer(Handle="me@example.org"), self.offer(**{"What I can help with": "- [ ] air-cut"}),
                     self.offer(**{"How to reach me": "Post a letter"})):
            with self.assertRaises(help_intake.IntakeError):
                help_intake.run(text, 9)

    def test_the_offer_form_has_the_pick_lists_and_the_ask_types(self):
        form = (DATA.parent.parent / ".github" / "ISSUE_TEMPLATE" / "help-offer.yml").read_text(encoding="utf-8")
        for a in st.ASK_TYPES:
            self.assertIn(f'- label: "{a}"', form)
        self.assertIn('"Other (type it)"', form)
        self.assertIn("e-mail address", form)


if __name__ == "__main__":
    unittest.main()
