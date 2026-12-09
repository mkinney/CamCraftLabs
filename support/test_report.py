"""Tests of the LABS-TP1 four-number report (CamCraftLabs#105): the grade the tolerance
bands give, the form body and the pre-filled link, and the end-to-end fake report:
reportlib body in, `intake.py` row out. Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import shutil
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake
import reportlib

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
LOADED = reportlib.load(DATA)

# The owner's real run (CamCraftLabs#107, Tormach 770MX): the caliper readings of the
# report, width +0.007 by both measurers. The bands must propose the Silver he proposed.
REAL = [1.251, 0.757, 0.371, 0.099]
# The same part at its nominal numbers.
NOMINAL = [1.250, 0.750, 0.375, 0.100]
NOMINAL_MM = [31.750, 19.050, 9.525, 2.540]


class GradeTests(unittest.TestCase):
    def test_the_first_real_run_proposes_the_tier_the_owner_proposed(self):
        g = reportlib.grade_all(LOADED, REAL)
        self.assertEqual(g["units"], "inch")
        self.assertEqual(g["tier"], "Silver")
        out = {r["id"] for r in g["out"]}
        self.assertEqual(out, {"width_y"})  # only the width is out of its band
        width = next(r for r in g["results"] if r["id"] == "width_y")
        self.assertAlmostEqual(width["deviation"], 0.007, places=4)
        self.assertEqual([r["label"] for r in g["results"]],
                         ["length X", "width Y", "bore diameter", "bore depth"])

    def test_nominal_numbers_propose_gold(self):
        g = reportlib.grade_all(LOADED, NOMINAL)
        self.assertEqual((g["units"], g["tier"], g["out"]), ("inch", "Gold", []))
        g = reportlib.grade_all(LOADED, NOMINAL_MM)
        self.assertEqual((g["units"], g["tier"]), ("mm", "Gold"))

    def test_the_metric_reading_of_the_real_run_is_also_out(self):
        # width 0.757 in = 19.2278 mm: +0.1778 mm, over the 0.127 mm band.
        g = reportlib.grade_all(LOADED, [31.775, 19.228, 9.423, 2.515])
        self.assertEqual(g["tier"], "Silver")
        self.assertEqual([r["id"] for r in g["out"]], ["width_y"])

    def test_the_band_is_inclusive_and_gross_faults_are_out(self):
        band = LOADED["measures"][0]["band_inch"]
        g = reportlib.grade_all(LOADED, [NOMINAL[0] + band, *NOMINAL[1:]])
        self.assertEqual(g["tier"], "Gold")  # exactly on the band edge is in
        g = reportlib.grade_all(LOADED, [NOMINAL[0] + band + 0.0001, *NOMINAL[1:]])
        self.assertEqual(g["tier"], "Silver")
        g = reportlib.grade_all(LOADED, [NOMINAL[0] - 0.5, *NOMINAL[1:]])
        self.assertEqual(g["tier"], "Silver")  # a wrong offset is out

    def test_mixed_units_are_refused_and_explicit_units_are_used(self):
        with self.assertRaises(reportlib.ReportError):
            reportlib.grade_all(LOADED, [1.250, 19.050, 0.375, 0.100])
        g = reportlib.grade_all(LOADED, NOMINAL_MM, units="mm")
        self.assertEqual((g["units"], g["tier"]), ("mm", "Gold"))
        # Explicit units are honoured as given: inch numbers read as mm are all far out,
        # and the row lists the deviations for the person who accepts.
        g = reportlib.grade_all(LOADED, NOMINAL, units="mm")
        self.assertEqual((g["units"], g["tier"], len(g["out"])), ("mm", "Silver", 4))

    def test_units_are_inferred_from_the_nearest_nominal(self):
        self.assertEqual(reportlib.infer_units(LOADED["measures"], NOMINAL), "inch")
        self.assertEqual(reportlib.infer_units(LOADED["measures"], NOMINAL_MM), "mm")


class LookupTests(unittest.TestCase):
    def test_a_machine_is_found_by_model_or_form_spelling(self):
        for text in ("Tormach 770MX", "tormach 770mx", "Tormach | Tormach 770MX"):
            m = reportlib.find_machine(LOADED, text)
            self.assertEqual(m["model"], "Tormach 770MX")
            self.assertEqual(m["post"], "Tormach PathPilot")
        with self.assertRaises(reportlib.ReportError) as ctx:
            reportlib.find_machine(LOADED, "Nope 9000")
        self.assertIn("not a machine", str(ctx.exception))

    def test_a_post_is_found_by_name_and_carries_its_pinned_hash(self):
        name, post = reportlib.find_post(LOADED, "Tormach PathPilot")
        self.assertEqual(name, "Tormach PathPilot")
        with open(DATA / "posts.toml", "rb") as f:
            pins = {p["name"]: p["sha256"] for p in tomllib.load(f)["post"]}
        self.assertEqual(post["sha256"], pins[name])
        with self.assertRaises(reportlib.ReportError):
            reportlib.find_post(LOADED, "Nope post")


class LinkTests(unittest.TestCase):
    def graded(self):
        machine = reportlib.find_machine(LOADED, "Tormach 770MX")
        name, post = reportlib.find_post(LOADED, "Tormach PathPilot")
        g = reportlib.grade_all(LOADED, REAL)
        notes = reportlib.notes_text(LOADED, name, machine["model"], g, "calipers, two measurers")
        return name, post, machine, g, notes

    def test_the_link_carries_every_field_a_report_can_know(self):
        name, post, machine, g, notes = self.graded()
        params = dict(reportlib.link_params(LOADED, name, post, machine, "labs-test", g, notes))
        with open(DATA / "posts.toml", "rb") as f:
            pins = tomllib.load(f)
        self.assertEqual(params["post"], "Tormach PathPilot")
        self.assertEqual(params["vendor"], "Tormach")
        self.assertEqual(params["model"], "Tormach | Tormach 770MX")
        self.assertEqual(params["control"], "Tormach PathPilot")
        self.assertEqual(params["feature"], "3-axis-contour")
        self.assertEqual(params["tier"], "Silver")
        self.assertEqual(params["evidence"], "measured-part")
        self.assertEqual(params["material"], "aluminium: 6061")
        self.assertEqual(params["release"], pins["camcraft_commit"][:12])
        self.assertEqual(params["post_hash"], post["sha256"])
        self.assertEqual(params["tester"], "labs-test")
        # The two a person must do are not in the link: no nc_software, no tick box.
        self.assertNotIn("nc_software", params)

    def test_the_link_encodes_everything_but_the_unreserved(self):
        url = reportlib.form_link("https://x.example/r",
                                  [("a", "b&c=d e|f#g")])
        self.assertEqual(url, "https://x.example/r/issues/new?template=support-report.yml&a=b%26c%3Dd%20e%7Cf%23g")

    def test_the_notes_carry_the_four_numbers_and_the_bands(self):
        name, post, machine, g, notes = self.graded()
        for want in ("LABS-TP1", "length X 1.251", "width Y 0.757", "bore diameter 0.371",
                     "bore depth 0.099", "OUT of band by 0.007", "nominal 1.250", "+/-0.005",
                     "propose Silver", "calipers, two measurers"):
            self.assertIn(want, notes)

    def test_the_sections_are_the_intake_order(self):
        self.assertEqual(reportlib.SECTIONS, intake.ORDER)


class IntakeEndToEndTests(unittest.TestCase):
    """A fake report the whole way: the form body a person opens, the row intake.py writes."""

    def body(self, **kw):
        name, post, machine, g, notes = self.graded()
        return reportlib.form_body(LOADED, name, machine, "labs-test", g, notes, **kw)

    def graded(self):
        machine = reportlib.find_machine(LOADED, "Tormach 770MX")
        name, post = reportlib.find_post(LOADED, "Tormach PathPilot")
        g = reportlib.grade_all(LOADED, REAL)
        notes = reportlib.notes_text(LOADED, name, machine["model"], g)
        return name, post, machine, g, notes

    def test_a_filled_report_becomes_a_valid_row(self):
        with tempfile.TemporaryDirectory() as t:
            support_path = Path(t) / "support.toml"
            shutil.copyfile(DATA / "support.toml", support_path)
            body = self.body(nc_software="PathPilot v2.14.4", checked=True)
            new, cands, row, notes = intake.accept(body, 999, False, support_path)
            self.assertIsNone(cands)  # the machine is on the list: no candidate
            self.assertEqual(row["post"], "Tormach PathPilot")
            self.assertEqual(row["feature"], "3-axis-contour")
            self.assertEqual(row["tier"], "Silver")
            self.assertEqual(row["evidence"], "measured-part")
            self.assertEqual(row["materials"], ["aluminium: 6061"])
            self.assertEqual(row["nc_software"], "PathPilot v2.14.4")
            self.assertEqual(row["tester"], "labs-test")
            with open(DATA / "posts.toml", "rb") as f:
                sha = next(p["sha256"] for p in tomllib.load(f)["post"] if p["name"] == "Tormach PathPilot")
            self.assertEqual(row["post_hash"], sha)
            self.assertIn("report: CamCraftLabs#999", row["notes"])
            self.assertIn("length X 1.251", row["notes"])
            # the written text parses and keeps every earlier row
            parsed = tomllib.loads(new)
            self.assertEqual(len(parsed["report"]), len(tomllib.loads((DATA / "support.toml").read_text())["report"]) + 1)

    def test_a_report_without_the_nc_software_version_is_not_a_row_yet(self):
        # The bot and the page leave the NC software version to the person; intake refuses empty.
        body = self.body()  # no nc_software, box unticked
        self.assertIn("### NC software version\n\n_No response_", body)
        self.assertIn("- [ ] I know a tier is not a safety certificate", body)
        with tempfile.TemporaryDirectory() as t:
            support_path = Path(t) / "support.toml"
            shutil.copyfile(DATA / "support.toml", support_path)
            with self.assertRaises(intake.IntakeError):
                intake.accept(body, 998, False, support_path)

    def test_the_same_issue_is_not_taken_twice(self):
        with tempfile.TemporaryDirectory() as t:
            support_path = Path(t) / "support.toml"
            shutil.copyfile(DATA / "support.toml", support_path)
            body = self.body(nc_software="PathPilot v2.14.4", checked=True)
            new, _, _, _ = intake.accept(body, 997, False, support_path)
            support_path.write_text(new)
            with self.assertRaises(intake.IntakeError):
                intake.accept(body, 997, False, support_path)


if __name__ == "__main__":
    unittest.main()
