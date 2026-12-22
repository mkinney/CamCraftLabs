"""Comparison regressions from our own synthetic programs and harness output format (#663)."""

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")
SPEC = importlib.util.spec_from_file_location("postcheck_compare", SCRIPT)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.canon = self.root / "canon"
        self.pc = self.root / "postcheck"
        self.canon.mkdir()
        self.pc.mkdir()

    def fixture(self, program, errors, finding_lines):
        (self.root / "part.nc").write_text(program)
        (self.canon / "part.nc.canon").write_text(errors)
        findings = [
            {"line": line, "severity": "error", "check": "test", "message": "test fault"}
            for line in finding_lines
        ]
        (self.pc / "part.nc.json").write_text(json.dumps({"findings": findings}))

    def compare(self):
        return COMPARE.compare(self.root, "part.nc", self.canon, self.pc)

    def test_repeated_block_does_not_match_a_later_finding(self):
        self.fixture("G1 X1\nG1 X1\n", "test interpreter error\nG1 X1\n", [2])
        result = self.compare()
        self.assertEqual(result["both"], [])
        self.assertEqual(result["rs274_only"], [])
        self.assertEqual([f["line"] for f in result["postcheck_only"]], [2])
        error = result["rs274_unlocated"][0]
        self.assertEqual(error["lines"], [1, 2])
        self.assertEqual(error["candidate_count"], 2)
        self.assertEqual(error["reason"], "ambiguous-block")

    def test_repeated_block_keeps_all_checker_findings(self):
        self.fixture("G1 X1\nG1 X1\n", "test interpreter error\nG1 X1\n", [1, 2])
        result = self.compare()
        self.assertEqual(result["both"], [])
        self.assertEqual([f["line"] for f in result["postcheck_only"]], [1, 2])

    def test_repeated_block_without_checker_findings_is_still_unlocated(self):
        self.fixture("G1 X1\nG1 X1\n", "test interpreter error\nG1 X1\n", [])
        result = self.compare()
        self.assertEqual(len(result["rs274_unlocated"]), 1)
        self.assertEqual(result["rs274_only"], [])

    def test_candidate_count_is_not_truncated_with_preview(self):
        self.fixture("G1 X1\n" * 7, "test interpreter error\nG1 X1\n", [7])
        result = self.compare()
        error = result["rs274_unlocated"][0]
        self.assertEqual(error["lines"], [1, 2, 3, 4, 5])
        self.assertEqual(error["candidate_count"], 7)
        self.assertEqual(result["postcheck_only"][0]["line"], 7)

    def test_unique_block_preserves_agreement_and_case_normalization(self):
        self.fixture("G0 X0\n  g1 x1  \n", "test interpreter error\nG1 X1\n", [2])
        result = self.compare()
        self.assertEqual(result["both"][0]["line"], 2)
        self.assertEqual(result["postcheck_only"], [])
        self.assertEqual(result["rs274_unlocated"], [])

    def test_unicode_uppercase_collisions_do_not_create_agreement(self):
        for source, evidence in (("straße", "strasse"), ("ı", "i"), ("ﬀ", "ff")):
            with self.subTest(source=source, evidence=evidence):
                self.fixture(f"G1 X1 ({source})\n",
                             f"test interpreter error\nG1 X1 ({evidence})\n", [1])
                result = self.compare()
                self.assertEqual(result["both"], [])
                self.assertEqual(result["rs274_unlocated"][0]["reason"], "block-not-found")
                self.assertEqual(result["postcheck_only"][0]["line"], 1)

    def test_distinct_unicode_blocks_keep_their_own_locations(self):
        self.fixture("G1 X1 (straße)\nG1 X1 (strasse)\n",
                     "test interpreter error\nG1 X1 (straße)\n", [1])
        result = self.compare()
        self.assertEqual(result["both"][0]["line"], 1)
        self.assertEqual(result["rs274_unlocated"], [])

    def test_identical_unicode_with_ascii_code_case_changes_still_matches(self):
        self.fixture("g1 x1 (straße)\n", "test interpreter error\nG1 X1 (straße)\n", [1])
        self.assertEqual(self.compare()["both"][0]["line"], 1)

    def test_cli_saves_distinct_unicode_as_unlocated(self):
        self.fixture("G1 X1 (straße)\n", "test interpreter error\nG1 X1 (strasse)\n", [1])
        listing = self.root / "programs.txt"
        listing.write_text("part.nc\n", encoding="utf-8")
        run = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(listing),
             str(self.canon), str(self.pc)], capture_output=True, text=True, check=False,
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        saved = json.loads((self.pc / "compare.json").read_text())["results"][0]
        self.assertEqual(saved["both"], [])
        self.assertEqual(saved["rs274_unlocated"][0]["candidate_count"], 0)
        self.assertEqual(saved["postcheck_only"][0]["line"], 1)
        self.assertIn("both 0", run.stdout)

    def test_unique_unmatched_block_is_rs274_only(self):
        self.fixture("G1 X1\nG1 X2\n", "test interpreter error\nG1 X1\n", [2])
        result = self.compare()
        self.assertEqual(result["rs274_only"][0]["lines"], [1])
        self.assertEqual(result["rs274_unlocated"], [])
        self.assertEqual(result["postcheck_only"][0]["line"], 2)

    def test_absent_block_and_message_without_block_are_unlocated(self):
        for errors in ("test interpreter error\nG1 X99\n", "test interpreter error\n"):
            with self.subTest(errors=errors):
                self.fixture("G1 X1\n", errors, [1])
                result = self.compare()
                error = result["rs274_unlocated"][0]
                self.assertEqual(error["reason"], "block-not-found")
                self.assertEqual(error["candidate_count"], 0)
                self.assertEqual(error["lines"], [])
                self.assertEqual(len(result["postcheck_only"]), 1)

    def test_mixed_errors_keep_unique_agreement_and_uncertain_locations_separate(self):
        self.fixture(
            "G1 X1\nG1 X2\nG1 X1\nG1 X3\n",
            "test ambiguous\nG1 X1\ntest located\nG1 X2\n"
            "test unmatched\nG1 X3\ntest absent\nG1 X99\n",
            [2, 3],
        )
        result = self.compare()
        self.assertEqual([f["line"] for f in result["both"]], [2])
        self.assertEqual([f["line"] for f in result["postcheck_only"]], [3])
        self.assertEqual(result["rs274_errors"], 4)
        self.assertEqual(result["postcheck_errors"], 2)
        self.assertEqual(result["rs274_only"][0]["lines"], [4])
        self.assertEqual(len(result["rs274_unlocated"]), 2)
        self.assertEqual(
            result["rs274_errors"],
            sum(len(result[key]) for key in ("both", "rs274_only", "rs274_unlocated")),
        )

    def test_many_distinct_errors_preserve_all_agreements_and_ambiguity(self):
        count = 2000
        blocks = [f"G1 X{i}" for i in range(count)]
        program = "\n".join(blocks + ["  g1 x0  ", "", "   "]) + "\n"
        errors = "".join(f"fault {i}\n{block}\n" for i, block in enumerate(blocks))
        errors += "fault with no block\n"
        self.fixture(program, errors, list(range(1, count + 1)))
        result = self.compare()
        self.assertEqual([e["line"] for e in result["both"]], list(range(2, count + 1)))
        self.assertEqual([e["line"] for e in result["postcheck_only"]], [1])
        self.assertEqual(result["rs274_only"], [])
        ambiguous, missing = result["rs274_unlocated"]
        self.assertEqual(ambiguous["lines"], [1, count + 1])
        self.assertEqual(ambiguous["candidate_count"], 2)
        self.assertEqual(missing["reason"], "block-not-found")
        self.assertEqual(missing["candidate_count"], 0)
        self.assertEqual(result["rs274_errors"], count + 1)

    def test_no_errors_has_empty_location_results(self):
        for evidence in ("executing\n", "    1 N..... INIT_CANON()\n",
                         "executing\r\n    1 N..... INIT_CANON()\r\n"):
            with self.subTest(evidence=evidence):
                self.fixture("G0 X0\n", evidence, [])
                result = self.compare()
                self.assertEqual(result["rs274_errors"], 0)
                for key in ("both", "rs274_only", "rs274_unlocated", "postcheck_only"):
                    self.assertEqual(result[key], [])

    def test_cli_missing_evidence_fails_but_preserves_diagnostics(self):
        for missing in ("canon", "postcheck", "both"):
            with self.subTest(missing=missing):
                self.fixture("G0 X0\n", "executing\n", [])
                if missing in ("canon", "both"):
                    (self.canon / "part.nc.canon").unlink()
                if missing in ("postcheck", "both"):
                    (self.pc / "part.nc.json").unlink()
                listing = self.root / "programs.txt"
                listing.write_text("part.nc\n")
                run = subprocess.run(
                    [sys.executable, "-I", str(SCRIPT), str(self.root), str(listing),
                     str(self.canon), str(self.pc)],
                    text=True, capture_output=True,
                )
                self.assertEqual(run.returncode, 2, run.stdout + run.stderr)
                self.assertIn("part.nc: missing", run.stdout)
                result = json.loads((self.pc / "compare.json").read_text())["results"][0]
                self.assertEqual(result["program"], "part.nc")
                self.assertEqual(len(result["missing"]), 2 if missing == "both" else 1)

    def test_cli_partial_run_retains_completed_program_results(self):
        self.fixture("G0 X0\n", "executing\n", [])
        (self.root / "missing.nc").write_text("G0 X0\n")
        listing = self.root / "programs.txt"
        listing.write_text("missing.nc\npart.nc\n")
        run = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(listing),
             str(self.canon), str(self.pc)],
            text=True, capture_output=True,
        )
        self.assertEqual(run.returncode, 2)
        results = json.loads((self.pc / "compare.json").read_text())["results"]
        self.assertIn("missing", results[0])
        self.assertEqual(results[1], self.compare())
        self.assertIn("part.nc: rs274 0 errors, postcheck 0", run.stdout)

    def test_cli_writes_and_prints_unlocated_errors_without_failing_on_difference(self):
        self.fixture("G1 X1\nG1 X1\n", "test interpreter error\nG1 X1\n", [2])
        listing = self.root / "programs.txt"
        listing.write_text("part.nc\n")
        run = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(listing),
             str(self.canon), str(self.pc)],
            text=True, capture_output=True, check=True,
        )
        self.assertIn("both 0, rs274 only 0, rs274 unlocated 1, postcheck only 1", run.stdout)
        self.assertIn("ambiguous-block, 2 candidates", run.stdout)
        result = json.loads((self.pc / "compare.json").read_text())["results"][0]
        self.assertEqual(result, self.compare())


if __name__ == "__main__":
    unittest.main()
