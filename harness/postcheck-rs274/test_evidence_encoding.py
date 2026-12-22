"""Evidence encoding regressions from our own synthetic programs and diagnostics (#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class EvidenceEncodingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.canon = self.root / "canon"
        self.pc = self.root / "postcheck"
        self.canon.mkdir()
        self.pc.mkdir()
        self.listing = self.root / "programs.txt"
        self.listing.write_text("first.nc\nlast.nc\n", encoding="utf-8")
        for name in ("first.nc", "last.nc"):
            (self.root / name).write_bytes(b"G1 X1\n")
            (self.canon / (name + ".canon")).write_bytes(b"fault\nG1 X1\n")
            (self.pc / (name + ".json")).write_text(json.dumps({"findings": [{
                "line": 1, "severity": "error", "check": "test", "message": "fault",
            }]}), encoding="utf-8")
        self.program = self.root / "last.nc"
        self.interpreter = self.canon / "last.nc.canon"
        self.output = self.pc / "compare.json"

    def run_cli(self):
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(self.listing),
             str(self.canon), str(self.pc)], capture_output=True, text=True, check=False,
        )

    def test_invalid_evidence_cannot_become_agreement_by_replacement(self):
        # Distinct invalid bytes previously both became U+FFFD and falsely matched.
        for bad_bytes in (b"\xff", b"\x80", b"\xc3", b"\xed\xa0\x80"):
            for invalid_input in ("program", "rs274 output", "both"):
                for existing in (False, True):
                    with self.subTest(data=bad_bytes, invalid_input=invalid_input,
                                      existing=existing):
                        valid = "G1 X1 (\ufffd)\n".encode("utf-8")
                        program = b"G1 X1 (" + bad_bytes + b")\n"
                        canon_bytes = b"\xfe" if invalid_input == "both" else bad_bytes
                        canon = b"fault\nG1 X1 (" + canon_bytes + b")\n"
                        self.program.write_bytes(
                            valid if invalid_input == "rs274 output" else program)
                        self.interpreter.write_bytes(
                            b"fault\n" + valid if invalid_input == "program" else canon)
                        self.output.unlink(missing_ok=True)
                        previous = b'{"results":[{"program":"previous.nc"}]}\n'
                        if existing:
                            self.output.write_bytes(previous)
                        inputs = {path: path.read_bytes() for path in
                                  (self.program, self.interpreter, self.pc / "last.nc.json")}
                        run = self.run_cli()
                        self.assertEqual(run.returncode, 2, run.stdout + run.stderr)
                        expected = ("rs274 output" if invalid_input == "rs274 output"
                                    else "program")
                        path = self.interpreter if expected == "rs274 output" else self.program
                        self.assertIn(f"invalid {expected} {path}: expected UTF-8", run.stderr)
                        self.assertNotIn("Traceback", run.stderr)
                        self.assertEqual(run.stdout, "")
                        for path, data in inputs.items():
                            self.assertEqual(path.read_bytes(), data)
                        if existing:
                            self.assertEqual(self.output.read_bytes(), previous)
                        else:
                            self.assertFalse(self.output.exists())

    def test_invalid_interpreter_message_is_also_refused(self):
        self.interpreter.write_bytes(b"invalid \xff message\nG1 X1\n")
        run = self.run_cli()
        self.assertEqual(run.returncode, 2, run.stdout + run.stderr)
        self.assertIn(f"invalid rs274 output {self.interpreter}", run.stderr)
        self.assertEqual(run.stdout, "")
        self.assertFalse(self.output.exists())

    def test_valid_unicode_and_literal_replacement_character_keep_agreement(self):
        for comment in ("café", "铣削", "😀", "\ufffd"):
            for newline in ("\n", "\r\n"):
                with self.subTest(comment=comment, newline=repr(newline)):
                    block = f"G1 X1 ({comment})"
                    self.program.write_bytes((block + newline).encode("utf-8"))
                    self.interpreter.write_bytes(
                        (f"fault {comment}{newline}" + block + newline).encode("utf-8"))
                    run = self.run_cli()
                    self.assertEqual(run.returncode, 0, run.stderr)
                    result = json.loads(self.output.read_text(encoding="utf-8"))["results"][1]
                    self.assertEqual(result["both"], [{
                        "line": 1, "rs274": f"fault {comment}", "block": block,
                    }])
                    self.assertEqual(result["rs274_unlocated"], [])
                    self.assertEqual(result["postcheck_only"], [])


if __name__ == "__main__":
    unittest.main()
