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


class CommittedData(unittest.TestCase):
    def setUp(self):
        self.rows = sl.load_rows(DATA / "support.toml")

    def test_page_and_rows_agree(self):
        self.assertEqual(sl.posts_above_pending(self.rows), shown(self.rows))
        self.assertTrue(shown(self.rows), "no post above Pending (CamCraftLabs#98 item 1)")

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


if __name__ == "__main__":
    unittest.main()
