"""Tests for the support status, machines, capabilities, materials and asks (CamCraftLabs#40).

    python3 -I -m unittest discover -s support -p 'test_*.py'

The committed data must pass every rule; each rule also has a test that breaks it.
"""

import copy
import os
import re
import sys
import unittest
from html import escape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ask_message
import build_page
import gen_machines
import help_intake
import intake
import page_status
import statuslib as st
import supportlib as sl
from test_intake import body as report_body
from test_rules import POST, row

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
MCOMMIT, MACHINES = st.load_machines(DATA / "machines.toml")
TYPES, CAPS = st.load_capabilities(DATA / "capabilities.toml")
FAMILIES = st.load_materials(DATA / "materials.toml")
CANDS = st.load_candidates(DATA / "candidates.toml")
STATUS, ASKS = st.load_status(DATA / "status.toml")
ROWS = sl.load_rows(DATA / "support.toml")
CHECKS = sl.load_checks(DATA / "software-checks.toml")


def status_problems(status=STATUS, asks=ASKS, rows=ROWS, posts=POSTS):
    return st.check_status(status, asks, posts, MACHINES, rows, CHECKS, CAPS, FAMILIES)


def rules(problems):
    return sorted({p.rule for p in problems})


class CommittedData(unittest.TestCase):
    def test_every_data_file_passes_its_rules(self):
        problems = (st.check_capabilities(TYPES, CAPS) + st.check_machines(MACHINES, TYPES, CAPS, POSTS)
                    + st.check_candidates(CANDS, MACHINES, TYPES, CAPS) + status_problems()
                    + st.check_report_picks(ROWS, TYPES, CAPS, FAMILIES))
        self.assertEqual([], [str(p) for p in problems])

    def test_no_data_file_holds_an_email_address(self):
        for f in DATA.glob("*.toml"):
            self.assertIsNone(sl.EMAIL_RE.search(f.read_text(encoding="utf-8")), f.name)


class Capabilities(unittest.TestCase):
    def test_each_capability_maps_to_a_feature_or_says_no_test_yet(self):
        for c in CAPS:
            self.assertTrue(("feature" in c) != (c.get("no_test_yet") is True), c["name"])
            if "feature" in c:
                self.assertIn(c["feature"], sl.FEATURES)

    def test_a_capability_with_neither_or_both_fails(self):
        for change in ({"no_test_yet": True}, {}):
            caps = [{"name": "x", "group": "g", "feature": "drill", **change}] if change else [{"name": "x", "group": "g"}]
            self.assertEqual(["capability"], rules(st.check_capabilities(TYPES, caps)))

    def test_an_unknown_feature_fails(self):
        self.assertEqual(["capability"], rules(st.check_capabilities(TYPES, [{"name": "x", "feature": "nope"}])))

    def test_the_machine_types_of_the_issue_are_all_there(self):
        for t in ("mill (VMC)", "mill (HMC)", "router", "lathe", "mill-turn", "swiss", "wire EDM", "sinker EDM",
                  "plasma", "laser", "waterjet"):
            self.assertIn(t, TYPES)

    def test_every_machine_has_a_type_and_known_capabilities(self):
        for m in MACHINES:
            self.assertIn(m["type"], TYPES)
            self.assertIsInstance(m["capabilities"], list)


class Machines(unittest.TestCase):
    def test_vendor_comes_from_the_file_or_the_file_name(self):
        self.assertEqual("Sodick", gen_machines.vendor_of("sodick-aq600l", "Sodick"))
        self.assertEqual("Tormach", gen_machines.vendor_of("tormach-770mx", "Camcraft"))
        self.assertEqual("Generic", gen_machines.vendor_of("lathe", "Camcraft"))

    def test_capabilities_are_only_those_the_file_shows(self):
        doc = {"kinematics": {"default": {"units": {"length": "inch"}, "parts": [{"type": "table", "parts": [
            {"type": "linear", "name": n, "travel": {"min": 0, "max": 10}} for n in "XYZ"] + [
            {"type": "rotary", "name": "A"}, {"type": "head", "spindle": {"max_speed": 8000, "rigid_tapping": True},
                                              "tool_station": {"coolants": [{"name": "Flood"}]}}]}]}},
               "tooling": {"number_of_tools": 20}}
        caps, rpm, travels, unconfirmed = gen_machines.derive(doc, "mill")
        self.assertEqual(["3-axis", "rigid tapping", "flood, mist or air", "automatic tool changer"], caps)
        self.assertEqual((8000, {"X": 254.0, "Y": 254.0, "Z": 254.0}), (rpm, travels))
        self.assertEqual(1, len(unconfirmed))  # a rotary A: indexing or simultaneous is not in the file
        self.assertNotIn("4th axis (indexing)", caps)

    def test_a_wire_machine_has_no_3_axis_capability(self):
        caps, *_ = gen_machines.derive({"kinematics": {"default": {"parts": [
            {"type": "linear", "name": n, "travel": {"min": 0, "max": 1}} for n in "XYZUV"]}}}, "wire_edm")
        self.assertEqual(["wire taper"], caps)

    @unittest.skipUnless(os.environ.get("CAMCRAFT_CHECKOUT"), "set CAMCRAFT_CHECKOUT to a CamCraft checkout")
    def test_machines_toml_is_what_the_generator_makes(self):
        text = gen_machines.render(os.environ["CAMCRAFT_CHECKOUT"], MCOMMIT)
        self.assertEqual(text, (DATA / "machines.toml").read_text(encoding="utf-8"))


class MachineRules(unittest.TestCase):
    def problems(self, **change):
        m = {**MACHINES[0], **change}
        return st.check_machines([m], TYPES, CAPS, POSTS)

    def test_the_committed_machine_is_clean(self):
        self.assertEqual([], self.problems())

    def test_an_unknown_type_fails(self):
        self.assertEqual(["machine"], rules(self.problems(type="spaceship")))

    def test_an_unknown_capability_fails(self):
        self.assertEqual(["machine"], rules(self.problems(capabilities=["warp drive"])))

    def test_a_post_that_is_not_shipped_fails(self):
        self.assertEqual(["machine"], rules(self.problems(post="No Such Post")))

    def test_a_vendor_and_model_twice_fail(self):
        self.assertEqual(["machine"], rules(st.check_machines([MACHINES[0], dict(MACHINES[0])], TYPES, CAPS, POSTS)))


class Candidates(unittest.TestCase):
    ENTRY = dict(vendor="Acme", model="Mill 9", control="Acme C5", type="router", capabilities=["3-axis"])

    def test_a_machine_is_one_candidate_however_it_is_spelled(self):
        c = st.register_candidate([], self.ENTRY, "CamCraftLabs#1")
        c = st.register_candidate(c, {**self.ENTRY, "model": "MILL-9", "vendor": "ACME"}, "CamCraftLabs#2")
        c = st.register_candidate(c, self.ENTRY, "CamCraftLabs#2")  # the same issue twice counts once
        self.assertEqual([["CamCraftLabs#1", "CamCraftLabs#2"]], [x["issues"] for x in c])

    def test_the_toml_round_trips_and_passes_the_rules(self):
        import tomllib
        c = st.register_candidate([], self.ENTRY, "CamCraftLabs#1")
        back = tomllib.loads(st.candidate_toml(c))["candidate"]
        self.assertEqual([], [str(p) for p in st.check_candidates(back, MACHINES, TYPES, CAPS)])

    def test_an_open_candidate_that_is_on_the_list_fails(self):
        m = MACHINES[0]
        c = st.register_candidate([], {**self.ENTRY, "vendor": m["vendor"], "model": m["model"]}, "CamCraftLabs#1")
        self.assertEqual(["candidate"], rules(st.check_candidates(c, MACHINES, TYPES, CAPS)))

    def test_suggestions_catch_a_spelling_variant(self):
        known = ["Tormach 770M", "Tormach 770MX", "Haas VF-2"]
        self.assertEqual("Tormach 770M", st.suggest(known, "Tormach PCNC 770M")[0])
        self.assertEqual([], st.suggest(known, "Completely Different"))

    def test_requests_are_counted_by_issue(self):
        c = st.register_candidate([], self.ENTRY, "CamCraftLabs#1")
        c = st.register_candidate(c, {**self.ENTRY, "model": "Other 1"}, "CamCraftLabs#2")
        c = st.register_candidate(c, {**self.ENTRY, "model": "Other 1"}, "CamCraftLabs#3")
        html = page_status.requested_section(c)
        self.assertLess(html.index("Other 1"), html.index("Mill 9"))  # the more requested comes first


class Materials(unittest.TestCase):
    def test_a_tier_row_needs_a_material(self):
        self.assertEqual(["material-needed"], rules(sl.check_rows([row(materials=[])], POSTS)))
        self.assertEqual(["material-needed"], rules(sl.check_rows([{k: v for k, v in row().items() if k != "materials"}], POSTS)))

    def test_a_pending_row_needs_none(self):
        self.assertEqual([], rules(sl.check_rows([row(tier="Pending", materials=[])], POSTS)))

    def test_the_worse_tier_rule_applies_within_one_material(self):
        rows = [row(tier="Gold", evidence="measured-part", materials=["aluminium: 6061"]),
                row(tier="Bronze", evidence="air-cut", materials=["steel: 4140"]),
                row(tier="Silver", evidence="air-cut", materials=["aluminium: 6061"])]
        self.assertEqual({"aluminium: 6061": "Silver", "steel: 4140": "Bronze"},
                         sl.tiers_by_material(rows, POST, "3-axis-contour"))

    def test_an_older_post_row_sets_no_material_tier(self):
        self.assertEqual({}, sl.tiers_by_material([row(older_post=True)], POST, "3-axis-contour"))

    def test_picks_must_come_from_the_lists_or_be_typed_as_other(self):
        ok = [row(materials=["aluminium: 6061", "other: Delrin"], capabilities=["3-axis", "other: x"], machine_type="router")]
        self.assertEqual([], [str(p) for p in st.check_report_picks(ok, TYPES, CAPS, FAMILIES)])
        for bad in ({"materials": ["unobtainium"]}, {"capabilities": ["levitation"]}, {"machine_type": "spaceship"}):
            self.assertEqual(["bad-value"], rules(st.check_report_picks([row(**bad)], TYPES, CAPS, FAMILIES)))


class Status(unittest.TestCase):
    def test_every_post_has_a_status_row(self):
        self.assertEqual({p["name"] for p in POSTS}, {s["post"] for s in STATUS})
        self.assertEqual(len(STATUS), len(POSTS))

    def test_a_post_without_a_status_row_fails(self):
        self.assertEqual(["status-missing"], rules(status_problems(status=STATUS[1:])))

    def test_every_post_has_an_ask_and_every_ask_has_its_four_fields(self):
        for s in STATUS:
            self.assertTrue([a for a in ASKS if a["post"] == s["post"]], s["post"])
        for a in ASKS:
            for k in ("we_send", "we_need", "time", "safety"):
                self.assertTrue(a[k].strip(), (a["id"], k))

    def test_an_ask_missing_a_field_fails(self):
        for k in ("we_send", "we_need", "time", "safety", "who"):
            asks = copy.deepcopy(ASKS)
            asks[0][k] = " "
            self.assertEqual(["ask"], rules(status_problems(asks=asks)), k)

    def test_the_safety_note_of_a_cutting_ask_names_the_air_cut(self):
        cutting = [a for a in ASKS if a["type"] in st.CUTTING_ASKS]
        self.assertTrue(cutting)
        asks = copy.deepcopy(ASKS)
        i = asks.index(next(a for a in asks if a["type"] == "air-cut"))
        asks[i]["safety"] = "Be careful."
        self.assertEqual(["ask"], rules(status_problems(asks=asks)))

    def test_ask_types_are_the_six_of_the_issue(self):
        self.assertEqual(["air-cut", "measured-part", "control-check", "machine-data", "manual-pages", "review"], st.ASK_TYPES)
        self.assertEqual(set(st.ASK_TYPES), {a["type"] for a in ASKS})

    def test_a_bad_type_or_an_address_in_an_ask_fails(self):
        for change in ({"type": "dance"}, {"we_need": "write to me@example.org"}, {"who": "see https://example.org"},
                       {"capability": "levitation"}, {"material": "unobtainium"}):
            asks = copy.deepcopy(ASKS)
            asks[0].update(change)
            self.assertEqual(["ask"], rules(status_problems(asks=asks)), change)

    def test_an_ask_can_name_a_capability_and_a_material_gap(self):
        asks = copy.deepcopy(ASKS) + [{**ASKS[0], "id": "gap", "capability": "3-axis", "material": "steel: 4140"}]
        self.assertEqual([], [str(p) for p in status_problems(asks=asks)])

    def test_a_stage_the_data_does_not_show_fails(self):
        status = copy.deepcopy(STATUS)
        status[0]["stage"] = "measured part"
        self.assertEqual(["stage-mismatch"], rules(status_problems(status=status)))
        status[0]["stage"] = "levitating"
        self.assertEqual(["status"], rules(status_problems(status=status)))

    def test_a_report_moves_the_stage_and_the_missing_list(self):
        name = "Tormach PathPilot"
        hashes = {p["name"]: p["sha256"] for p in POSTS}
        rows = [row(post=name, tier="Gold", evidence="measured-part", post_hash=hashes[name])]
        self.assertEqual("measured part", st.computed_stage(name, rows, CHECKS))
        # the status row still says the old stage, and still lists "no accepted report": the data disagrees
        problems = status_problems(rows=rows)
        self.assertIn("stage-mismatch", rules(problems))

    def test_what_the_data_shows_missing_must_be_listed(self):
        status = copy.deepcopy(STATUS)
        status[0]["missing"] = []
        self.assertEqual(["missing-item"], rules(status_problems(status=status)))

    def test_open_issues_and_dates_are_checked(self):
        for change in ({"open_issues": ["#26"]}, {"last_update": "yesterday"}, {"release": " "}):
            status = copy.deepcopy(STATUS)
            status[0].update(change)
            self.assertEqual(["status"], rules(status_problems(status=status)), change)

    def test_the_software_stage_needs_every_recorded_check_to_pass(self):
        self.assertEqual("software checks pass", st.software_stage(CHECKS["Fanuc"]))
        self.assertEqual("post exists", st.software_stage(CHECKS["Haas"]))  # a read-back with findings
        self.assertEqual("post exists", st.software_stage(None))


class Message(unittest.TestCase):
    def test_the_message_has_what_we_send_what_we_need_the_time_and_the_safety_note(self):
        for a in ASKS:
            text = ask_message.message(a)
            for k in ("we_send", "we_need", "time", "safety", "who"):
                self.assertIn(a[k], text, (a["id"], k))
            self.assertNotIn("@", text)

    def test_the_message_is_the_same_each_time_and_sends_nothing(self):
        self.assertEqual(ask_message.message(ASKS[0]), ask_message.message(ASKS[0]))
        src = Path(ask_message.__file__).read_text(encoding="utf-8")
        for word in ("socket", "urllib", "smtplib", "requests", "subprocess", "http.client"):
            self.assertNotIn(f"import {word}", src)

    def test_the_message_never_asks_for_other_cam_output(self):
        self.assertIn("any other CAM product", ask_message.message(ASKS[0]))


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
        import intake as it
        new, cands, _row, notes = it.accept(report_body(Control=st.OTHER, **{"Control not on the list": "Mach4"}), 9,
                                            False, DATA / "support.toml", DATA)
        self.assertIsNone(cands)
        self.assertIn("not recorded as a candidate", " ".join(notes))

    def test_candidate_text_is_checked_before_it_is_returned(self):
        import intake as it
        lists = it.Lists(DATA)
        known = {"unknown": True, "vendor": MACHINES[0]["vendor"], "model": MACHINES[0]["model"], "type": "mill (VMC)",
                 "capabilities": ["3-axis"]}
        with self.assertRaises(it.IntakeError):
            it.candidate_text(lists, known, "Mach4", 9)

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


class Page(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.html = cls.build()

    @staticmethod
    def build(rows=ROWS, cands=CANDS):
        extra = (page_status.requested_section(cands)
                 + page_status.machines_section(MACHINES, cands, CAPS, rows, STATUS, ASKS, FAMILIES, TYPES)
                 + page_status.status_section(STATUS, ASKS))
        return build_page.build(rows, POSTS, CHECKS, COMMIT, extra)

    def test_every_post_and_machine_is_on_the_page(self):
        self.assertEqual([], build_page.missing_names(self.html, POSTS))
        for m in MACHINES:
            self.assertIn(f'data-machine="{m["vendor"]} | {m["model"]}"', self.html.replace("&amp;", "&"))

    def test_the_asks_are_in_plain_words(self):
        for a in ASKS:
            self.assertIn(escape(a["who"]), self.html)

    def test_the_page_has_every_filter(self):
        for i in ("mtype", "mvendor", "mcontrol", "mtier", "mstage", "mmat", "mhelp", "mcaps"):
            self.assertIn(f'id="{i}"', self.html)
        for c in CAPS:
            self.assertIn(f'value="{c["name"]}"', self.html)

    def test_no_capability_without_a_feature_claims_a_tier(self):
        self.assertIn("no test yet", self.html)

    def test_the_most_requested_unsupported_machines_are_shown(self):
        cands = st.register_candidate([], Candidates.ENTRY, "CamCraftLabs#1")
        html = self.build(cands=cands)
        self.assertIn("Most requested machines", html)
        self.assertIn("Mill 9", html)
        self.assertIn("candidate (no machine file yet)", html)

    def test_materials_stand_behind_a_tier(self):
        name = "Tormach PathPilot"
        hashes = {p["name"]: p["sha256"] for p in POSTS}
        rows = [row(post=name, tier="Gold", evidence="measured-part", post_hash=hashes[name],
                    materials=["aluminium: 6061", "plastics: acetal (POM)"])]
        html = self.build(rows=rows)
        self.assertIn("aluminium: 6061, plastics: acetal (POM)", html)
        self.assertIn("not tested in:", html)
        self.assertIn("steel", html.split("not tested in:")[1].split("</small>")[0])

    def test_values_are_escaped(self):
        cands = st.register_candidate([], {**Candidates.ENTRY, "model": "<script>x</script>"}, "CamCraftLabs#1")
        self.assertNotIn("<script>x</script>", self.build(cands=cands))

    def test_the_page_has_no_external_request(self):
        self.assertIsNone(re.search(r'(src|href)="https?:', self.html))
        self.assertIn("default-src 'none'", self.html)


if __name__ == "__main__":
    unittest.main()
