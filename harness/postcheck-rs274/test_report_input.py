"""Report-input regressions from our own checker JSON and synthetic programs (#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")
FINDING = {"line": 1, "severity": "error", "check": "test", "message": "test fault"}


class ReportInputTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.canon = self.root / "canon"
        self.pc = self.root / "postcheck"
        self.canon.mkdir()
        self.pc.mkdir()
        self.listing = self.root / "programs.txt"
        self.listing.write_text("first.nc\nlast.nc\n")
        for name in ("first.nc", "last.nc"):
            (self.root / name).write_text("G0 X0\nG1 X1\n")
            (self.canon / (name + ".canon")).write_text("")
            (self.pc / (name + ".json")).write_text('{"findings": []}')
        self.input = self.pc / "last.nc.json"
        self.output = self.pc / "compare.json"

    def run_cli(self):
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(self.root), str(self.listing),
             str(self.canon), str(self.pc)], capture_output=True, text=True, check=False,
        )

    def test_malformed_report_refused_before_publishing_any_comparison(self):
        cases = [
            (b'{', "invalid checker report"),
            (b'\xff', "invalid checker report"),
        ]
        for report in (None, [], {}, {"findings": None}, {"findings": {}}, {"findings": ""}):
            cases.append((json.dumps(report).encode(), "findings must be an array"))
        for value in (None, [], "error", 1):
            report = {"findings": [FINDING, value]}
            cases.append((json.dumps(report).encode(), "finding 2: must be an object"))
        invalid_fields = {
            "severity": (None, "Error", "fatal", "", True, [], {}),
            "line": (None, True, False, 0, -1, 3, 1.0, "1", []),
            "check": (None, "", " \t", 42, []),
            "message": (None, 42, [], {}),
        }
        for field, values in invalid_fields.items():
            for value in values:
                report = {"findings": [FINDING, dict(FINDING, **{field: value})]}
                cases.append((json.dumps(report).encode(), f"finding 2: {field}"))
            missing = {key: value for key, value in FINDING.items() if key != field}
            cases.append((json.dumps({"findings": [missing]}).encode(), f"finding 1: {field}"))
        # Warning rows must be validated even though comparison counts only errors.
        report = {"findings": [dict(FINDING, severity="warning", line=True)]}
        cases.append((json.dumps(report).encode(), "finding 1: line"))
        old = b'{"results": [{"program": "previous.nc"}]}\n'
        for data, diagnostic in cases:
            for existing in (False, True):
                with self.subTest(data=data, existing=existing):
                    self.output.unlink(missing_ok=True)
                    if existing:
                        self.output.write_bytes(old)
                    self.input.write_bytes(data)
                    run = self.run_cli()
                    self.assertEqual(run.returncode, 2, run.stderr)
                    self.assertIn("last.nc.json", run.stderr)
                    self.assertIn(diagnostic, run.stderr)
                    self.assertNotIn("Traceback", run.stderr)
                    self.assertEqual(run.stdout, "")
                    self.assertEqual(self.input.read_bytes(), data)
                    if existing:
                        self.assertEqual(self.output.read_bytes(), old)
                    else:
                        self.assertFalse(self.output.exists())

    def test_valid_errors_warnings_and_extra_metadata_remain_supported(self):
        report = {
            "findings": [
                dict(FINDING, severity="warning", message="warning only", line=2),
                dict(FINDING, message="synthetic fault: α", cite={"basis": "own"}),
            ],
            "checked": {"feed_moves": 1},
            "future_metadata": "ignored",
        }
        self.input.write_text(json.dumps(report))
        (self.canon / "last.nc.canon").write_text("test interpreter fault\nG0 X0\n")
        run = self.run_cli()
        self.assertEqual(run.returncode, 0, run.stderr)
        results = json.loads(self.output.read_text())["results"]
        self.assertEqual(results[0]["postcheck_errors"], 0)
        self.assertEqual(results[1]["postcheck_errors"], 1)
        self.assertEqual(results[1]["both"][0]["line"], 1)
        self.assertEqual(results[1]["checked"], report["checked"])
        # A real difference still completes successfully and preserves Unicode text.
        (self.canon / "last.nc.canon").write_text("")
        run = self.run_cli()
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("synthetic fault: α", run.stdout)
        # Warnings by themselves do not turn into checker errors.
        report["findings"] = report["findings"][:1]
        self.input.write_text(json.dumps(report))
        run = self.run_cli()
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("last.nc: rs274 0 errors, postcheck 0", run.stdout)


if __name__ == "__main__":
    unittest.main()
