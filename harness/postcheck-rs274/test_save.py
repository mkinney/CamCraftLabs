"""Report publication regressions from synthetic evidence and Python file operations (#663)."""

import errno
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("compare.py")
SPEC = importlib.util.spec_from_file_location("comparison_save", SCRIPT)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)


class SaveTests(unittest.TestCase):
    def test_cli_reports_output_failure_without_summary_or_traceback(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "part.nc").write_text("M2\n")
            (root / "part.nc.canon").write_text("executing\n")
            (root / "part.nc.json").write_text('{"findings": []}')
            listing = root / "programs.txt"
            listing.write_text("part.nc\n")
            # A directory at the report path deterministically prevents replacement.
            (root / "compare.json").mkdir()
            sentinel = root / "compare.json" / "keep"
            sentinel.write_text("old evidence")
            result = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                 str(root), str(root)], capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertEqual(result.stdout, "")
            self.assertIn("cannot save comparison", result.stderr)
            self.assertIn(str(root / "compare.json"), result.stderr)
            self.assertNotIn("Traceback", result.stderr)
            self.assertEqual(sentinel.read_text(), "old evidence")
            self.assertEqual(list(root.glob(".compare-*")), [])

    def test_failed_replace_preserves_previous_report_and_retry_works(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            report = root / "compare.json"
            report.write_bytes(b"previous report\n")
            with patch.object(COMPARE.os, "replace", side_effect=OSError(errno.ENOSPC, "full")):
                with self.assertRaisesRegex(ValueError, "cannot save comparison"):
                    COMPARE.save_results(root, [{"program": "part.nc"}])
            self.assertEqual(report.read_bytes(), b"previous report\n")
            self.assertEqual(list(root.glob(".compare-*")), [])
            COMPARE.save_results(root, [{"program": "part.nc"}])
            self.assertEqual(json.loads(report.read_text()),
                             {"results": [{"program": "part.nc"}]})

    def test_failed_write_preserves_previous_report(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            report = root / "compare.json"
            report.write_bytes(b"previous report\n")
            # Fail after creating the temporary file, as a disk-full write would.
            with patch.object(COMPARE.json, "dumps", side_effect=OSError(errno.ENOSPC, "full")):
                with self.assertRaisesRegex(ValueError, "cannot save comparison"):
                    COMPARE.save_results(root, [])
            self.assertEqual(report.read_bytes(), b"previous report\n")
            self.assertEqual(list(root.glob(".compare-*")), [])


if __name__ == "__main__":
    unittest.main()
