"""Tests of support/testpart/compare.py: is a cut program the reference LABS-TP1 program?
(CamCraftLabs#105, step 1 of #170). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'

The cut programs here are made from the committed reference program, so no private file
is needed; a throwaway reference directory covers the refusals.
"""

import hashlib
import io
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "testpart"))
import compare

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / "support" / "testpart" / "reference"
TORMACH = REFERENCE / "tormach-pathpilot" / "tormach-pathpilot.nc"


class CompareRun(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.ref = TORMACH.read_text()

    def run_compare(self, data, *args, reference=REFERENCE):
        cut = self.tmp / "cut.nc"
        cut.write_bytes(data if isinstance(data, bytes) else data.encode())
        out, err = io.StringIO(), io.StringIO()
        code = compare.main([str(cut), *args], reference=reference, out=out, err=err)
        return code, out.getvalue(), err.getvalue()

    def verdict(self, out):
        return next(line for line in out.splitlines() if line.startswith("verdict: "))[9:]


class VerdictTests(CompareRun):
    def test_the_reference_itself_is_identical_and_the_default_post_is_tormach(self):
        code, out, _ = self.run_compare(TORMACH.read_bytes())
        self.assertEqual(code, 0)
        self.assertEqual(self.verdict(out), "identical")
        self.assertIn("post: Tormach PathPilot (tormach.cps, inch)", out)
        digest = hashlib.sha256(TORMACH.read_bytes()).hexdigest()
        self.assertIn(f"cut: cut.nc sha256 {digest}", out)

    def test_a_transfer_that_changes_line_ends_and_adds_tape_marks_is_same_text(self):
        moved = "%\r\n" + self.ref.replace("\n", "  \r\n") + "\r\n%\r\n"
        code, out, _ = self.run_compare(moved)
        self.assertEqual((code, self.verdict(out)), (0, "same-text"))

    def test_a_changed_comment_is_same_motion_and_is_named(self):
        cut = self.ref.replace("(VMC 3-AXIS)", "(MY 770MX)", 1)
        code, out, _ = self.run_compare(cut)
        self.assertEqual((code, self.verdict(out)), (0, "same-motion"))
        self.assertIn("1 comment lines differ", out)
        self.assertIn("1: (VMC 3-AXIS)  |  1: (MY 770MX)", out)

    def test_a_changed_feed_is_different_at_its_line_in_both_files(self):
        lines = self.ref.splitlines()
        n = next(i for i, line in enumerate(lines) if line.endswith("F34"))
        lines[n] = lines[n][: -len("F34")] + "F40"
        code, out, _ = self.run_compare("\n".join(lines) + "\n")
        self.assertEqual((code, self.verdict(out)), (1, "different"))
        self.assertIn("1 lines differ", out)
        self.assertIn(f"{n + 1}: {self.ref.splitlines()[n]}  |  {n + 1}: {lines[n]}", out)

    def test_a_missing_line_is_shown_against_none(self):
        lines = self.ref.splitlines()
        n = lines.index("M8")
        del lines[n]
        code, out, _ = self.run_compare("\n".join(lines) + "\n")
        self.assertEqual(code, 1)
        self.assertIn(f"{n + 1}: M8  |  -: (none)", out)

    def test_a_comment_moved_into_a_motion_line_does_not_hide_a_word(self):
        cut = self.ref.replace("S9500 M3", "S9500 (M3)", 1)
        code, out, _ = self.run_compare(cut)
        self.assertEqual((code, self.verdict(out)), (1, "different"))

    def test_the_list_stops_at_max_and_counts_the_rest(self):
        cut = self.ref.replace("F34", "F35")
        count = self.ref.count("F34")
        code, out, _ = self.run_compare(cut, "--max", "3")
        self.assertEqual(code, 1)
        listed = [line for line in out.splitlines() if line.startswith("  ") and "|" in line]
        self.assertEqual(len(listed), 3)
        self.assertIn(f"... {count - 3} more", out)

    def test_another_post_is_chosen_by_name_or_program_file(self):
        haas = (REFERENCE / "haas" / "haas.nc").read_bytes()
        for name in ("Haas", "haas.nc", "haas"):
            code, out, _ = self.run_compare(haas, "--post", name)
            self.assertEqual((code, self.verdict(out)), (0, "identical"), name)
        code, out, _ = self.run_compare(haas)  # against the Tormach reference
        self.assertEqual((code, self.verdict(out)), (1, "different"))


class RefusalTests(CompareRun):
    def test_an_unknown_post_is_refused_with_the_posted_names(self):
        code, out, err = self.run_compare(self.ref, "--post", "Nope 9000")
        self.assertEqual((code, out), (2, ""))
        self.assertIn("no shipped post 'Nope 9000'", err)
        self.assertIn("Tormach PathPilot", err)

    def test_a_post_that_refused_the_part_has_no_reference(self):
        code, _, err = self.run_compare(self.ref, "--post", "Tormach PathPilot Plasma")
        self.assertEqual(code, 2)
        self.assertIn("CamCraft refused the part", err)

    def test_a_file_that_is_not_text_is_refused(self):
        code, _, err = self.run_compare(b"\xff\xfe G0 X0\n")
        self.assertEqual(code, 2)
        self.assertIn("not UTF-8 text", err)

    def test_a_missing_file_and_a_bad_max_are_refused(self):
        out, err = io.StringIO(), io.StringIO()
        code = compare.main([str(self.tmp / "none.nc")], out=out, err=err)
        self.assertEqual(code, 2)
        self.assertIn("cannot read none.nc", err.getvalue())
        code, _, err = self.run_compare(self.ref, "--max", "0")
        self.assertEqual(code, 2)
        self.assertIn("--max must be at least 1", err)

    def test_a_reference_program_that_was_changed_is_refused(self):
        ref = self.tmp / "reference"
        shutil.copytree(REFERENCE, ref)
        target = ref / "tormach-pathpilot" / "tormach-pathpilot.nc"
        target.write_text(self.ref.replace("F34", "F35"))
        code, _, err = self.run_compare(self.ref, reference=ref)
        self.assertEqual(code, 2)
        self.assertIn("not the one manifest.toml records", err)


class CommandLineTests(unittest.TestCase):
    def test_the_command_runs_isolated_from_the_repository_root(self):
        run = subprocess.run(
            [sys.executable, "-I", "support/testpart/compare.py", str(TORMACH)],
            cwd=ROOT, capture_output=True, text=True, check=False,
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("verdict: identical", run.stdout)


if __name__ == "__main__":
    unittest.main()
