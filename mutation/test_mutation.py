"""Tests of the mutation check (CamCraftLabs#55). Run:

    python3 -I -m unittest discover -s mutation -p 'test_*.py'

Each kind of surviving mutant has a seeded line whose finding must have every
field of the shared form. The golden file fixtures/report.json is read again by
the Rust test crates/findings/tests/mutation_fixture.rs, which validates it
with the real `Finding::validate`.
"""

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plan
import report

GOLDEN = Path(__file__).resolve().parent / "fixtures" / "report.json"

# One missed-mutant line of each kind (cargo-mutants's own line format).
SEEDED = {
    "compare": "crates/motion/src/a.rs:10:5: replace == with != in clear_chord",
    "boundary": "crates/pathkernel/src/selection.rs:167:12: replace > with >= in touches_segment",
    "arith": "crates/pathkernel/src/selection.rs:165:30: replace * with / in touches_segment",
    "logic": "crates/sim/src/sim.rs:635:27: replace || with && in move_dwells",
    "return": "crates/post/src/post/b.rs:20:5: replace upright_return -> bool with true",
    "negation": "crates/gcode/src/c.rs:30:9: delete ! in is_rapid",
    "guard": "crates/cl/src/d.rs:40:9: replace match guard with true in dir_of",
    "arm": "crates/ui/src/e.rs:50:9: delete match arm in label_for",
    "other": "crates/ui/src/f.rs:60:9: replace x with y in z, w",
}
NUMSTAT = "\n".join(
    [
        "10\t2\tcrates/motion/src/machining2d/slots.rs",
        "5\t0\tcrates/motion/tests/slots.rs",
        "7\t1\tcrates/sim/src/sim_tests.rs",
        "3\t3\tcrates/ui/src/egui_app/shell.rs",
        "-\t-\tcrates/ui/src/icon.png",
        "9\t9\tdocs/decisions/1-x.md",
        "20\t0\tcrates/pathkernel/src/selection.rs",
    ]
)


def results():
    out = []
    for i, (kind, line) in enumerate(SEEDED.items()):
        mut = report.parse_mutant(line)
        crate = mut.file.split("/")[1]
        out.append(
            {
                "crate": crate, "safety": plan.is_safety(crate), "total": 9, "caught": 8,
                "timeout": 0, "unviable": 0, "seconds": 1, "note": "",
                "missed": [(mut, f"let x = {i};")],
            }
        )
    return out


class ParseTests(unittest.TestCase):
    def test_each_kind_parses(self):
        for kind, line in SEEDED.items():
            self.assertEqual(report.parse_mutant(line).kind, kind, line)

    def test_boundary_only_for_adjacent_comparisons(self):
        self.assertEqual(report.parse_mutant("a.rs:1:1: replace < with <= in f").kind, "boundary")
        self.assertEqual(report.parse_mutant("a.rs:1:1: replace < with > in f").kind, "compare")
        self.assertEqual(report.parse_mutant("a.rs:1:1: replace == with <= in f").kind, "compare")

    def test_fields(self):
        m = report.parse_mutant(SEEDED["arith"])
        self.assertEqual((m.file, m.line, m.col, m.func), ("crates/pathkernel/src/selection.rs", 165, 30, "touches_segment"))
        self.assertEqual((m.old, m.new), ("*", "/"))

    def test_not_a_mutant_line(self):
        self.assertIsNone(report.parse_mutant("Found 44 mutants to test"))
        self.assertIsNone(report.parse_mutant(""))

    def test_removed_line(self):
        d = "--- a/x.rs\n+++ b/x.rs\n@@\n ctx\n-    let a = b - c;\n+    let a = b + c;\n"
        self.assertEqual(report.removed_line(d), "let a = b - c;")
        self.assertIsNone(report.removed_line(""))


class PlanTests(unittest.TestCase):
    def test_touched_crates_skips_tests_binaries_and_docs(self):
        got = plan.touched_crates(NUMSTAT)
        self.assertEqual(sorted(got), ["motion", "pathkernel", "ui"])
        self.assertEqual([f[0] for f in got["motion"]], ["crates/motion/src/machining2d/slots.rs"])

    def test_safety_crates_come_first(self):
        self.assertEqual(plan.order(["ui", "sim", "app", "motion", "cl"]), ["motion", "sim", "cl", "app", "ui"])

    def test_skip_rules(self):
        lim = plan.Limits(max_mutants=60, max_diff_lines=1500)
        self.assertIsNone(plan.skip_reason(100, 60, lim))
        self.assertIn("61 mutants", plan.skip_reason(100, 61, lim))
        self.assertIn("1501 lines", plan.skip_reason(1501, 5, lim))
        self.assertIn("no mutants", plan.skip_reason(5, 0, lim))

    def test_exit_note(self):
        for normal in (0, 2, 3):  # all caught, some missed, some timed out
            self.assertEqual(plan.exit_note(normal, "x"), "")
        self.assertIn("baseline", plan.exit_note(4, "x"))
        self.assertIn("exit 1", plan.exit_note(1, "x"))

    def test_private_data_reason(self):
        why = plan.private_data_reason("HEAD:crates/app/tests/a.rs\nHEAD:crates/app/tests/b.rs\n")
        self.assertEqual(why, "2 test file(s) read testdata/models, which this check does not use")

    def test_package_name(self):
        toml = '[workspace]\nname = "no"\n[package]\nname = "camcraft-motion"\nversion = "1"\n'
        self.assertEqual(plan.package_name(toml), "camcraft-motion")
        self.assertIsNone(plan.package_name("[package]\nversion = 1\n"))


class FindingTests(unittest.TestCase):
    def test_every_finding_has_every_field(self):
        for f in report.report_json(results())["findings"]:
            rule = f["rule_id"]
            self.assertEqual(f["tool"], "mutation-check")
            self.assertTrue(rule.startswith("mutation.survived."), rule)
            self.assertIn(f["severity"], ("unsafe", "will_fail", "costly", "note"))
            self.assertTrue(f["what"].strip(), rule)
            self.assertTrue(f["location"]["file"] and f["location"]["line"], rule)
            self.assertTrue(f["why"]["text"].strip() and "{" not in f["why"]["text"], rule)
            self.assertTrue(f["why"]["measured"] and f["why"]["limit"], rule)
            self.assertTrue(f["why"]["source"]["document"], rule)
            self.assertTrue(f["suggestions"], rule)
            for s in f["suggestions"]:
                self.assertTrue(s["fix"] and s["trade_off"] and "{" not in s["fix"] + s["trade_off"], rule)

    def test_safety_paths_are_listed_first_and_costly(self):
        fs = report.report_json(results())["findings"]
        sev = [f["severity"] for f in fs]
        self.assertEqual(sev, sorted(sev, key=lambda s: s != "costly"))
        by_rule = {f["rule_id"]: f for f in fs}
        self.assertEqual(by_rule["mutation.survived.arithmetic"]["severity"], "costly")
        self.assertEqual(by_rule["mutation.survived.boundary"]["severity"], "note")  # may be equivalent
        self.assertEqual(by_rule["mutation.survived.match-arm"]["severity"], "note")  # ui is not a safety path

    def test_boundary_suggestion_is_unsure(self):
        fs = report.report_json(results())["findings"]
        b = next(f for f in fs if f["rule_id"] == "mutation.survived.boundary")
        self.assertEqual(b["suggestions"][0]["confidence"], "unsure")

    def test_summary_table_shows_skips(self):
        r = results()[0]
        r["note"] = "skipped: 61 mutants are over the limit of 60"
        t = report.summary_table([r])
        self.assertIn("skipped: 61 mutants", t)
        self.assertEqual(t.count("\n"), 3)

    def test_golden_report_is_current(self):
        want = json.dumps(report.report_json(results()), indent=2) + "\n"
        # A change of the form: run mutation/make_golden.py and read the diff.
        self.assertEqual(GOLDEN.read_text(), want)


if __name__ == "__main__":
    unittest.main()
