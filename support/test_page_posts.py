"""CamCraftLabs#98 item 2: the page shows more than one post above Pending.

Provenance: our own tests of support/supportlib.py and support/build_page.py. Standard library only.

    python3 -I -m unittest discover -s support
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import supportlib as sl

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
HASH = {p["name"]: p["sha256"] for p in POSTS}
CHECKS = sl.load_checks(DATA / "software-checks.toml")
TORMACH, HAAS = "Tormach PathPilot", "Haas"


def row(post=TORMACH, **kw):
    base = dict(post=post, machine="a machine", control="a control", nc_software="v1", feature="3-axis-contour",
                tier="Silver", evidence="measured-part", release="0.30.0", post_hash=HASH[post], tester="handle",
                notes="", materials=["aluminium: 6061"])
    base.update(kw)
    return base


def shown(rows):
    return build_page.shown_above_pending(build_page.build(rows, POSTS, CHECKS, COMMIT))


class AbovePending(unittest.TestCase):
    def test_no_rows_no_post(self):
        self.assertEqual([], sl.posts_above_pending([]))
        self.assertEqual([], shown([]))

    def test_one_post_with_two_features_is_one_post(self):
        rows = [row(), row(feature="probe")]
        self.assertEqual([TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([TORMACH], shown(rows))

    def test_a_second_post_is_counted_and_shown(self):
        rows = [row(), row(HAAS, tier="Bronze")]
        self.assertEqual([HAAS, TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([HAAS, TORMACH], shown(rows))
        self.assertEqual([], sl.check_rows(rows, POSTS))

    def test_borked_is_a_tier_above_pending(self):
        self.assertEqual([HAAS, TORMACH], shown([row(), row(HAAS, tier="Borked")]))

    def test_a_pending_row_does_not_count(self):
        rows = [row(), row(HAAS, tier="Pending", materials=[])]
        self.assertEqual([TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([TORMACH], shown(rows))

    def test_an_older_post_row_does_not_count(self):
        rows = [row(), row(HAAS, post_hash="0" * 64, older_post=True)]
        self.assertEqual([], sl.check_rows(rows, POSTS))
        self.assertEqual([TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([TORMACH], shown(rows))

    def test_a_name_with_markup_is_read_back(self):
        html = '<tr data-post="A &amp; B" data-features="drill" data-tiers="Gold">'
        self.assertEqual(["A & B"], build_page.shown_above_pending(html))
        self.assertEqual([], build_page.shown_above_pending(html.replace("Gold", "Pending")))


class FromAReportForm(unittest.TestCase):
    """Item 2 asks for "a second report": a row added by hand does not meet it."""

    def test_report_issue_reads_the_intake_line(self):
        self.assertEqual(107, sl.report_issue(row(notes="cut as posted\nreport: CamCraftLabs#107")))
        self.assertIsNone(sl.report_issue(row()))
        self.assertIsNone(sl.report_issue(row(notes="see report: CamCraftLabs#107 too")))
        self.assertIsNone(sl.report_issue(row(notes="report: CamCraftLabs#")))

    def test_a_second_post_from_a_report_form_counts(self):
        rows = [row(notes="report: CamCraftLabs#1"), row(HAAS, notes="x\nreport: CamCraftLabs#2")]
        self.assertEqual([HAAS, TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([], sl.posts_above_pending_without_a_report(rows))

    def test_a_second_post_added_by_hand_is_named(self):
        rows = [row(notes="report: CamCraftLabs#1"), row(HAAS, evidence="simulator")]
        self.assertEqual([HAAS, TORMACH], sl.posts_above_pending(rows))
        self.assertEqual([HAAS], sl.posts_above_pending_without_a_report(rows))

    def test_a_reported_pending_or_older_row_does_not_cover_a_hand_row(self):
        for reported in (row(HAAS, tier="Pending", materials=[], notes="report: CamCraftLabs#3"),
                         row(HAAS, post_hash="0" * 64, older_post=True, notes="report: CamCraftLabs#3")):
            rows = [row(notes="report: CamCraftLabs#1"), row(HAAS), reported]
            self.assertEqual([], sl.check_rows(rows, POSTS))
            self.assertEqual([HAAS], sl.posts_above_pending_without_a_report(rows))

    def test_a_copied_report_line_does_not_count(self):
        # One report form names one post: a second post that reuses the first post's report number is a copy.
        rows = [row(notes="report: CamCraftLabs#107"), row(HAAS, notes="report: CamCraftLabs#107")]
        self.assertEqual([], sl.check_rows(rows, POSTS))
        self.assertEqual([HAAS, TORMACH], sl.posts_above_pending_without_a_report(rows))
        # The same post may carry its report number on several of its rows.
        rows = [row(notes="report: CamCraftLabs#107"), row(feature="probe", notes="report: CamCraftLabs#107"),
                row(HAAS, notes="report: CamCraftLabs#108")]
        self.assertEqual([], sl.posts_above_pending_without_a_report(rows))


class CommittedData(unittest.TestCase):
    def setUp(self):
        self.rows = sl.load_rows(DATA / "support.toml")

    def test_page_and_rows_agree(self):
        # All three rows are marked older_post since the post file changed (CamCraftLabs#995): the
        # page shows no post above Pending until a report is made against the current post file.
        self.assertEqual([], sl.posts_above_pending(self.rows))
        self.assertEqual([], shown(self.rows))

    def test_every_post_above_pending_came_from_a_report_form(self):
        # CamCraftLabs#98 items 1 and 2 are reports through the form, accepted and added by intake.py.
        self.assertEqual([], sl.posts_above_pending_without_a_report(self.rows))

    def test_98_item_2_more_than_one_post_above_pending(self):
        # CamCraftLabs#98 item 2 and #171: it needs a real report for a second post, cut on a machine.
        # Until that row merges this test is skipped, and the skip names what is missing.
        above = shown(self.rows)
        if len(above) < 2:
            self.skipTest(f"CamCraftLabs#98 item 2 open: only {above} above Pending; see CamCraftLabs#171")
        for post in above:
            current = [r for r in self.rows if r["post"] == post and not r.get("older_post")]
            self.assertTrue(current, post)
            self.assertTrue(all(r["post_hash"] == HASH[post] for r in current), post)
        self.assertEqual([], sl.posts_above_pending_without_a_report(self.rows), "a row added by hand is not a report")


if __name__ == "__main__":
    unittest.main()
