"""Harness list-input regressions from CamCraftLabs#663's own CLI contract."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path


RUN = Path(__file__).with_name("run.sh")


class RunListErrors(unittest.TestCase):
    def test_bad_lists_fail_before_reserving_output(self):
        for shell in ("sh", "bash"):
            for kind in ("missing", "directory", "encoding"):
                with self.subTest(shell=shell, kind=kind), tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    listing = root / "programs.txt"
                    if kind == "directory":
                        listing.mkdir()
                    elif kind == "encoding":
                        listing.write_bytes(b"bad\xff.nc\n")
                    out = root / "new-parent" / "output"
                    tools = root / "tools"
                    tools.mkdir()
                    cargo = tools / "cargo"
                    cargo.write_text('#!/bin/sh\ntouch "$TOOL_MARKER"\nexit 99\n')
                    cargo.chmod(0o755)
                    marker = root / "tool-started"
                    result = subprocess.run(
                        [shell, str(RUN), str(root), str(listing), str(out), "linuxcnc", "-"],
                        capture_output=True, text=True, check=False,
                        env={**os.environ, "PATH": f"{tools}:{os.environ['PATH']}",
                             "TOOL_MARKER": str(marker)},
                    )
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("cannot read program list", result.stderr)
                    self.assertIn(str(listing), result.stderr)
                    self.assertIn("fix the list and retry", result.stderr)
                    self.assertNotIn("Traceback", result.stderr)
                    self.assertFalse(out.parent.exists())
                    self.assertFalse(marker.exists())


if __name__ == "__main__":
    unittest.main()
