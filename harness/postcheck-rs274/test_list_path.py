"""List-path identity for our #663 harness; synthetic fixtures and tool stubs only."""

import json
import subprocess
import unittest

import test_run


class ListPathTests(test_run.FreshOutputTests):
    def test_list_path_retains_trailing_newlines(self):
        for parent_name, filename in (("lists", "selection\n"), ("lists\n", "selection")):
            with self.subTest(parent=parent_name, filename=filename):
                parent = self.root / parent_name
                parent.mkdir()
                selection = parent / filename
                selection.write_text("part.nc\n")
                # A shortened basename must not silently select this sibling.
                if filename.endswith("\n"):
                    (parent / filename.rstrip("\n")).write_text("wrong.nc\n")
                output = self.root / f"output-{len(list(self.root.glob('output-*')))}"
                result = subprocess.run(
                    ["sh", str(self.run_script), str(self.root / "programs"),
                     str(selection), str(output), "linuxcnc", "-"],
                    cwd=self.root, env=self.env, capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual((output / "programs.txt").read_text(), "part.nc\n")
                report = json.loads((output / "postcheck" / "compare.json").read_text())
                self.assertEqual(report["results"][0]["program"], "part.nc")


if __name__ == "__main__":
    unittest.main()
