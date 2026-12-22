"""Tests of the owner's real 770MX report (CamCraftLabs#105 done-means 3, CamCraftLabs#170): the
row in data/support/support.toml is exactly what the /report path makes from the four
measured numbers, so the report went through that path and not by hand. Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import re
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import intake
import intake_pr
import reportlib
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
ISSUE = 170
# The owner's 770MX run of 2026-12-07 (CamCraftLabs#107): length X, width Y, bore, depth (inch).
REAL = [1.251, 0.757, 0.371, 0.099]
NOTES = ("The part of CamCraftLabs#107 (cut 2026-12-07, calipers, two measurers), sent again through "
         "/report for CamCraftLabs#105: the same cut, not a second part. Its full readings and the post "
         "observations are in the CamCraftLabs#107 row.")
TAG = f"report: CamCraftLabs#{ISSUE}"


def rows():
    return tomllib.loads((DATA / "support.toml").read_text(encoding="utf-8"))["report"]


def the_row():
    (row,) = [r for r in rows() if r["notes"].endswith(TAG)]
    return row


def without_the_row(text):
    """support.toml as it was before the report: the text with its [[report]] block removed."""
    blocks = re.split(r"\n\n(?=\[\[report\]\]\n)", text)
    kept = [b for b in blocks if TAG not in b]
    return "\n\n".join(b.rstrip("\n") for b in kept) + "\n"


def report_body(loaded):
    """The /report command with the owner's numbers: grade, notes and form body (reportlib)."""
    machine = reportlib.find_machine(loaded, "Tormach 770MX")
    name, _post = reportlib.find_post(loaded, "Tormach PathPilot")
    g = reportlib.grade_all(loaded, REAL)
    text = reportlib.notes_text(loaded, name, machine["model"], g, NOTES)
    return reportlib.form_body(loaded, name, machine, "mkinney", g, text,
                               nc_software="PathPilot v2.14.4", checked=True)


class RealReportTests(unittest.TestCase):
    def test_the_row_is_what_the_report_path_makes(self):
        row = the_row()
        loaded = reportlib.load(DATA)
        # The pin may move later: the report was made against the commit and post file in its row.
        self.assertTrue(loaded["commit"].startswith(row["release"]) or row.get("older_post"))
        loaded["posts"]["Tormach PathPilot"] = dict(loaded["posts"]["Tormach PathPilot"], sha256=row["post_hash"])
        loaded["commit"] = row["release"]
        body = report_body(loaded)
        with tempfile.TemporaryDirectory() as tmp:
            before = Path(tmp) / "support.toml"
            before.write_text(without_the_row((DATA / "support.toml").read_text(encoding="utf-8")), encoding="utf-8")
            self.assertNotIn(TAG, before.read_text(encoding="utf-8"))
            new, cands, made, _notes = intake.accept(body, ISSUE, bool(row.get("older_post")), before, DATA)
        self.assertIsNone(cands)
        self.assertEqual(tomllib.loads(new)["report"][-1], row)
        self.assertEqual(made["tier"], "Silver")

    def test_the_row_grades_the_real_numbers(self):
        row = the_row()
        self.assertEqual((row["post"], row["machine"], row["control"], row["feature"], row["tier"], row["evidence"]),
                         ("Tormach PathPilot", "Tormach 770MX", "Tormach PathPilot", "3-axis-contour",
                          "Silver", "measured-part"))
        for want in ("length X 1.251", "width Y 0.757 (nominal 0.750, band +/-0.005): OUT of band by 0.007",
                     "bore diameter 0.371", "bore depth 0.099", "not a second part"):
            self.assertIn(want, row["notes"])

    def test_it_is_the_post_file_of_the_cut_part(self):
        row = the_row()
        (first,) = [r for r in rows() if r["notes"].endswith("report: CamCraftLabs#107")]
        self.assertEqual(row["post_hash"], first["post_hash"])
        self.assertEqual((row["machine"], row["feature"], row["tier"]), (first["machine"], first["feature"], first["tier"]))

    def test_the_rules_accept_the_file(self):
        _c, posts = sl.load_posts(DATA / "posts.toml")
        self.assertEqual(sl.check_rows(rows(), posts), [])

    def test_the_report_is_not_made_twice(self):
        body = report_body(reportlib.load(DATA))
        with self.assertRaises(intake.IntakeError) as e:
            intake.accept(body, ISSUE, False, DATA / "support.toml", DATA)
        self.assertIn(f"issue {ISSUE} is already in support.toml", str(e.exception))
        with self.assertRaises(intake.IntakeError):
            intake_pr.plan(ISSUE, body, ROOT)

    def test_the_page_lists_the_report_and_keeps_it_visible(self):
        commit, posts = sl.load_posts(DATA / "posts.toml")
        all_rows = sl.load_rows(DATA / "support.toml")
        # The two rows of this part only: later reports of the same post may give another tier.
        # The post file changed since both reports (CamCraftLabs#995): both rows are marked
        # older_post and set no tier until the part is cut and reported again.
        pair = [r for r in all_rows if sl.report_issue(r) in (107, ISSUE)]
        tier, current, older, disagree = sl.tier_for(pair, "Tormach PathPilot", "3-axis-contour")
        self.assertEqual((tier, len(current), len(older), disagree), ("Pending", 0, 2, False))
        html = build_page.build(all_rows, posts, sl.load_checks(DATA / "software-checks.toml"), commit)
        self.assertIn(f"CamCraftLabs#{ISSUE}", html)
        self.assertIn("CamCraftLabs#107", html)


if __name__ == "__main__":
    unittest.main()
