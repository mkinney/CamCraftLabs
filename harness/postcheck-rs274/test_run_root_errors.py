"""Harness program-root regressions from CamCraftLabs#663's own CLI contract."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path


RUN = Path(__file__).with_name("run.sh")


class RunRootErrors(unittest.TestCase):
    def test_bad_roots_fail_before_reserving_output(self):
        for shell in ("sh", "bash"):
            for kind in ("missing", "file", "loop"):
                with self.subTest(shell=shell, kind=kind), tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    listing = root / "programs.txt"
                    listing.write_text("part.nc\n")
                    program_root = root / "program root"
                    if kind == "file":
                        program_root.write_text("not a directory")
                    elif kind == "loop":
                        program_root.symlink_to(program_root.name)
                    out = root / "new-parent" / "output"
                    tools = root / "tools"
                    tools.mkdir()
                    cargo = tools / "cargo"
                    cargo.write_text('#!/bin/sh\ntouch "$TOOL_MARKER"\nexit 99\n')
                    cargo.chmod(0o755)
                    marker = root / "tool-started"
                    result = subprocess.run(
                        [shell, str(RUN), str(program_root), str(listing), str(out), "linuxcnc", "-"],
                        capture_output=True, text=True, check=False,
                        env={**os.environ, "PATH": f"{tools}:{os.environ['PATH']}",
                             "TOOL_MARKER": str(marker)},
                    )
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("cannot enter program root", result.stderr)
                    self.assertIn(str(program_root), result.stderr)
                    self.assertIn("choose an accessible program directory and retry", result.stderr)
                    self.assertNotIn("Traceback", result.stderr)
                    self.assertFalse(out.parent.exists())
                    self.assertFalse(marker.exists())


if __name__ == "__main__":
    unittest.main()
