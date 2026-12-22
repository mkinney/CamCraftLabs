"""Whitespace agreement regressions from our synthetic checker evidence (CamCraftLabs#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class EvidenceWhitespaceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.canon = self.root / "canon"
        self.pc = self.root / "postcheck"
        self.canon.mkdir()
        self.pc.mkdir()
        self.listing = self.root / "programs.txt"
        self.listing.write_text("part.nc\n", encoding="utf-8")
        self.report = {"findings": [
            {"line": 1, "severity": "error", "check": "test", "message": "test fault"}
        ]}
        (self.pc / "part.nc.json").write_text(json.dumps(self.report), encoding="utf-8")

    def compare(self, program, evidence):
        (self.root / "part.nc").write_bytes((program + "\n").encode())
        (self.canon / "part.nc.canon").write_bytes(evidence.encode())
        run = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(self.listing),
             str(self.canon), str(self.pc)], capture_output=True, text=True, check=False,
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertEqual(run.stderr, "")
        result = json.loads((self.pc / "compare.json").read_text())["results"][0]
        return run, result

    def test_control_separators_do_not_create_agreement(self):
        for separator in ("\x1c", "\x1d", "\x1e", "\x1f"):
            for block in (separator + "G1 X1", "G1 X1" + separator):
                for source, interpreter in ((block, "G1 X1"), ("G1 X1", block)):
                    with self.subTest(source=repr(source), interpreter=repr(interpreter)):
                        run, result = self.compare(source, f"fault\n{interpreter}\n")
                        self.assertEqual(result["both"], [])
                        self.assertEqual(result["rs274_errors"], 1)
                        self.assertEqual(result["postcheck_only"][0]["line"], 1)
                        unlocated = result["rs274_unlocated"][0]
                        self.assertEqual(unlocated["candidate_count"], 0)
                        self.assertEqual(unlocated["block"], interpreter)
                        self.assertIn("both 0", run.stdout)

    def test_control_prefixed_canonical_lookalike_is_not_discarded(self):
        for separator in ("\x1c", "\x1d", "\x1e", "\x1f"):
            for message in (separator + "1 N..... synthetic diagnostic",
                            "1" + separator + "N..... synthetic diagnostic",
                            "1 N....." + separator + "synthetic diagnostic"):
                with self.subTest(message=repr(message)):
                    _, result = self.compare("G1 X1", f"{message}\nG1 X1\n")
                    self.assertEqual(result["rs274_errors"], 1)
                    self.assertEqual(result["both"][0]["rs274"], message)
                    self.assertEqual(result["postcheck_only"], [])

    def test_control_only_diagnostic_is_retained_as_unlocated(self):
        for separator in ("\x1c", "\x1d", "\x1e", "\x1f"):
            with self.subTest(separator=repr(separator)):
                _, result = self.compare("G1 X1", separator + "\n")
                self.assertEqual(result["rs274_errors"], 1)
                self.assertEqual(result["rs274_unlocated"][0]["rs274"], separator)
                self.assertEqual(result["postcheck_only"][0]["line"], 1)

    def test_identical_control_separators_still_locate_the_exact_line(self):
        for separator in ("\x1c", "\x1d", "\x1e", "\x1f"):
            for block in (separator + "G1 X1", "G1 X1" + separator):
                with self.subTest(block=repr(block)):
                    _, result = self.compare(block.lower(), f"fault\n{block}\n")
                    self.assertEqual(result["both"][0]["line"], 1)
                    self.assertEqual(result["both"][0]["block"], block)
                    self.assertEqual(result["rs274_unlocated"], [])
                    self.assertEqual(result["postcheck_only"], [])

    def test_distinct_source_blocks_do_not_become_ambiguous(self):
        for separator in ("\x1c", "\x1d", "\x1e", "\x1f"):
            for distinct in (separator + "G1 X1", "G1 X1" + separator):
                with self.subTest(distinct=repr(distinct)):
                    _, result = self.compare("G1 X1\n" + distinct, "fault\nG1 X1\n")
                    self.assertEqual(result["both"][0]["line"], 1)
                    self.assertEqual(result["rs274_unlocated"], [])
                    self.assertEqual(result["postcheck_only"], [])

    def test_checker_whitespace_and_canonical_output_stay_supported(self):
        for whitespace in (" ", "\t", "\r", "\v", "\f", "\u0085", "\u00a0", "\u1680",
                           "\u2000", "\u200a", "\u2028", "\u2029", "\u202f", "\u205f", "\u3000"):
            with self.subTest(whitespace=repr(whitespace)):
                _, result = self.compare(whitespace + "g1 x1" + whitespace,
                                         "executing\r\n  1 N..... INIT_CANON()\r\nfault\r\nG1 X1\r\n")
                self.assertEqual(result["both"][0]["line"], 1)
                self.assertEqual(result["rs274_errors"], 1)
                self.assertEqual(result["postcheck_only"], [])


if __name__ == "__main__":
    unittest.main()
