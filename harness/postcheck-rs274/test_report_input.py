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
            (self.canon / (name + ".canon")).write_text("executing\n")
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
            (b'{"findings":[],"findings":[]}', "duplicate object key"),
            (b'{"findings":[{"line":1,"severity":"error","severity":"warning",'
             b'"check":"test","message":"fault"}]}', "duplicate object key"),
            (b'{"findings":[],"checked":{"x":1,"x":2}}', "duplicate object key"),
        ]
        for constant in ("NaN", "Infinity", "-Infinity", "1e400", "-1e400"):
            cases.append((f'{{"findings":[],"checked":{constant}}}'.encode(), "non-finite"))
        cases.append((b'{"findings":[],"checked":{"value":"\\ud800"}}', "Unicode"))
        cases.append((b'{"findings":[],"checked":{"\\udfff":0}}', "Unicode"))
        for field in ("check", "message"):
            for surrogate in ("\ud800", "\udfff"):
                for severity in ("error", "warning"):
                    row = dict(FINDING, severity=severity, **{field: surrogate})
                    cases.append((json.dumps({"findings": [row]}).encode(), "Unicode"))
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
        canon_path = self.canon / "last.nc.canon"
        for missing_canon in (False, True):
            if missing_canon:
                canon_path.unlink()
            for data, diagnostic in cases:
                for existing in (False, True):
                    with self.subTest(data=data, existing=existing, missing_canon=missing_canon):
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

    def test_missing_inputs_keep_missing_result_and_fail(self):
        for missing_canon, missing_report in ((True, False), (False, True), (True, True)):
            with self.subTest(canon=missing_canon, report=missing_report):
                canon_path = self.canon / "last.nc.canon"
                canon_path.write_text("executing\n")
                self.input.write_text(json.dumps({"findings": [FINDING]}))
                if missing_canon:
                    canon_path.unlink()
                if missing_report:
                    self.input.unlink()
                run = self.run_cli()
                self.assertEqual(run.returncode, 2, run.stderr)
                self.assertIn("last.nc: missing", run.stdout)
                result = json.loads(self.output.read_text())["results"][1]
                expected = [str(path) for path in (canon_path, self.input) if not path.exists()]
                self.assertEqual(result, {"program": "last.nc", "missing": expected})

    def test_source_line_numbers_follow_rust_lf_and_crlf_boundaries(self):
        for separator in ("\f", "\v", "\r", "\x85", "\u2028", "\u2029"):
            with self.subTest(separator=repr(separator)):
                (self.root / "last.nc").write_text(f"G0 X0{separator}G1 X1\n")
                self.input.write_text(json.dumps({"findings": [dict(FINDING, line=2)]}))
                self.output.write_bytes(b"previous\n")
                run = self.run_cli()
                self.assertEqual(run.returncode, 2, run.stderr)
                self.assertIn("finding 1: line", run.stderr)
                self.assertEqual(run.stdout, "")
                self.assertEqual(self.output.read_bytes(), b"previous\n")
                self.input.write_text(json.dumps({"findings": [FINDING]}))
                (self.canon / "last.nc.canon").write_text("fault\nG1 X1\n")
                run = self.run_cli()
                self.assertEqual(run.returncode, 0, run.stderr)
                result = json.loads(self.output.read_text())["results"][1]
                self.assertEqual(result["both"], [])
                self.assertEqual(result["rs274_unlocated"][0]["candidate_count"], 0)
        for text in ("G0 X0\nG1 X1\n", "G0 X0\r\nG1 X1\r\n", "G0 X0\nG1 X1"):
            with self.subTest(text=text):
                (self.root / "last.nc").write_bytes(text.encode())
                self.input.write_text(json.dumps({"findings": [dict(FINDING, line=2)]}))
                (self.canon / "last.nc.canon").write_text("fault\nG1 X1\n")
                run = self.run_cli()
                self.assertEqual(run.returncode, 0, run.stderr)
                result = json.loads(self.output.read_text())["results"][1]
                self.assertEqual(result["both"][0]["line"], 2)

    def test_valid_errors_warnings_and_extra_metadata_remain_supported(self):
        report = {
            "findings": [
                dict(FINDING, severity="warning", message="warning only", line=2),
                dict(FINDING, message="synthetic fault: α 😀", cite={"basis": "own"}),
            ],
            "checked": {"feed_moves": 1},
            "future_metadata": {"label": "ignored 😀", "ratio": 1.25, "optional": None},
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
        (self.canon / "last.nc.canon").write_text("executing\n")
        run = self.run_cli()
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("synthetic fault: α 😀", run.stdout)
        # Warnings by themselves do not turn into checker errors.
        report["findings"] = report["findings"][:1]
        self.input.write_text(json.dumps(report))
        run = self.run_cli()
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("last.nc: rs274 0 errors, postcheck 0", run.stdout)

    def test_nested_reports_are_refused_without_publishing(self):
        for depth in (128, 140, 1200):
            for prefix in ('{"findings":[', '{"findings":[],"metadata":'):
                data = (prefix + '[' * depth + '0' + ']' * depth
                        + (']}' if prefix.endswith('[') else '}')).encode()
                for existing in (False, True):
                    with self.subTest(depth=depth, prefix=prefix, existing=existing):
                        self.input.write_bytes(data)
                        self.output.unlink(missing_ok=True)
                        if existing:
                            self.output.write_bytes(b"previous\n")
                        run = self.run_cli()
                        self.assertEqual(run.returncode, 2, run.stderr)
                        self.assertIn("invalid checker report", run.stderr)
                        self.assertIn("last.nc.json", run.stderr)
                        self.assertIn("nesting", run.stderr)
                        self.assertNotIn("Traceback", run.stderr)
                        self.assertEqual(run.stdout, "")
                        self.assertEqual(self.input.read_bytes(), data)
                        if existing:
                            self.assertEqual(self.output.read_bytes(), b"previous\n")
                        else:
                            self.assertFalse(self.output.exists())
        # Nested metadata below the supported limit still round-trips.
        for depth in (100, 127):
            with self.subTest(valid_depth=depth):
                data = '{"findings":[],"checked":' + '[' * depth + '0' + ']' * depth + '}'
                self.input.write_text(data)
                run = self.run_cli()
                self.assertEqual(run.returncode, 0, run.stderr)
                result = json.loads(self.output.read_text())["results"][1]
                self.assertEqual(result["checked"], json.loads(data)["checked"])

    def test_interpreter_blocks_keep_non_lf_separators(self):
        for separator in ("\f", "\v", "\r", "\x1c", "\x1d", "\x1e", "\x85", "\u2028", "\u2029"):
            for newline in ("\n", "\r\n"):
                for finding_line in (1, 2):
                    with self.subTest(separator=repr(separator), newline=newline,
                                      finding_line=finding_line):
                        block = f"G1 X1{separator}Y2"
                        (self.root / "last.nc").write_bytes(
                            f"G1 X1{newline}{block}{newline}".encode())
                        (self.canon / "last.nc.canon").write_bytes(
                            f"fault{newline}{block}{newline}".encode())
                        self.input.write_text(json.dumps({
                            "findings": [dict(FINDING, line=finding_line)]}))
                        run = self.run_cli()
                        self.assertEqual(run.returncode, 0, run.stderr)
                        result = json.loads(self.output.read_text())["results"][1]
                        self.assertEqual(result["rs274_errors"], 1)
                        self.assertEqual(result["rs274_unlocated"], [])
                        if finding_line == 1:
                            self.assertEqual(result["both"], [])
                            self.assertEqual(result["rs274_only"][0]["lines"], [2])
                            self.assertEqual(result["postcheck_only"][0]["line"], 1)
                        else:
                            self.assertEqual(result["both"][0]["line"], 2)
                            self.assertEqual(result["both"][0]["block"], block)
                            self.assertEqual(result["postcheck_only"], [])


if __name__ == "__main__":
    unittest.main()
