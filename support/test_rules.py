"""Rule tests for support tiers (NeoTech/Camcraft#5162). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'

Each rule has a test that breaks it and expects the rule's problem, and one
that keeps it and expects none. The committed data files must pass all rules.
"""

import copy
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from html import escape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import gen_posts
import supportlib as sl

DATA = Path(__file__).resolve().parent.parent / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
HASH = {p["name"]: p["sha256"] for p in POSTS}
POST = "Tormach PathPilot"
NOTE = "The maintainers cut a measured part (CamCraft maintainers, 2026)."


def row(**kw):
    base = dict(post=POST, machine="Tormach 770MX", control="PathPilot 770MX", nc_software="PathPilot 2.4",
                feature="3-axis-contour", tier="Silver", evidence="air-cut", release="0.9.0",
                post_hash=HASH[POST], tester="handle", notes="", materials=["aluminium: 6061"])
    base.update(kw)
    return base


def rules(rows, posts=POSTS):
    return sorted({p.rule for p in sl.check_rows(rows, posts)})


class CommittedData(unittest.TestCase):
    def test_rows_pass_every_rule(self):
        self.assertEqual([], [str(p) for p in sl.check_rows(sl.load_rows(DATA / "support.toml"), POSTS)])

    def test_checks_pass(self):
        checks = sl.load_checks(DATA / "software-checks.toml")
        self.assertEqual([], [str(p) for p in sl.check_checks(checks, POSTS)])

    def test_post_list_is_whole(self):
        self.assertEqual(len(POSTS), len({p["name"] for p in POSTS}))
        self.assertEqual(40, len(COMMIT))
        for p in POSTS:
            self.assertRegex(p["sha256"], r"^[0-9a-f]{64}$")

    def test_a_real_measured_part_report_is_a_row(self):
        # CamCraftLabs#39, done means: at least one real measured-part report goes
        # through the form into a row. intake.py ends such a row with its issue.
        rows = sl.load_rows(DATA / "support.toml")
        real = [r for r in rows if r["evidence"] == "measured-part" and not r.get("older_post")
                and re.search(r"^report: CamCraftLabs#\d+$", r["notes"], re.M)]
        self.assertTrue(real, "no current measured-part row from an accepted report form")
        html = build_page.build(rows, POSTS, sl.load_checks(DATA / "software-checks.toml"), COMMIT)
        above = re.compile(r'class="tier t-(Native|Platinum|Gold|Silver|Bronze|Borked)"')
        rated = {r["post"] for r in real if sl.tier_for(rows, r["post"], r["feature"])[0] != "Pending"}
        self.assertTrue(rated)
        for post in rated:
            lines = [x for x in html.splitlines() if x.startswith(f'<tr data-post="{escape(post)}"')]
            self.assertEqual(1, len(lines), post)
            self.assertRegex(lines[0], above)

    def test_each_current_row_has_a_handle_and_the_current_post_hash(self):
        # CamCraftLabs#98, done means item 3: each row has a handle only (no e-mail or
        # address) and the current post_hash of its .cps file (older rows are marked).
        rows = sl.load_rows(DATA / "support.toml")
        self.assertTrue(rows)
        for r in rows:
            self.assertRegex(r["tester"], r"^[A-Za-z0-9._-]{1,39}$")
            if not r.get("older_post"):
                self.assertEqual(HASH[r["post"]], r["post_hash"], r["notes"][-30:])

    @unittest.skipUnless(os.environ.get("CAMCRAFT_CHECKOUT"), "set CAMCRAFT_CHECKOUT to compare with CamCraft")
    def test_post_list_matches_camcraft(self):
        text = gen_posts.render(os.environ["CAMCRAFT_CHECKOUT"], COMMIT)
        self.assertEqual(text, (DATA / "posts.toml").read_text(encoding="utf-8"))


class RowRules(unittest.TestCase):
    def test_a_good_row_passes(self):
        self.assertEqual([], rules([row()]))

    def test_missing_and_unknown_fields(self):
        r = row()
        del r["tester"]
        self.assertEqual(["fields"], rules([r]))
        self.assertEqual(["fields"], rules([row(extra="x")]))

    def test_unknown_post_feature_tier_evidence(self):
        self.assertEqual(["unknown-post"], rules([row(post="No Such Post")]))
        self.assertEqual(["bad-value"], rules([row(feature="milling")]))
        self.assertEqual(["bad-value"], rules([row(tier="Diamond")]))
        # A golden test is a software check: it is not an evidence value.
        self.assertEqual(["bad-value"], rules([row(evidence="golden")]))

    def test_platinum_gold_native_need_measured_part(self):
        for tier in ("Platinum", "Gold", "Native"):
            for ev in ("air-cut", "simulator"):
                notes = NOTE if tier == "Native" else ""
                self.assertEqual(["measured-part-needed"], rules([row(tier=tier, evidence=ev, notes=notes)]), (tier, ev))
            notes = NOTE if tier == "Native" else ""
            self.assertEqual([], rules([row(tier=tier, evidence="measured-part", notes=notes)]))

    def test_air_cut_and_simulator_allow_silver_and_below(self):
        for tier in ("Silver", "Bronze", "Borked", "Pending"):
            for ev in ("air-cut", "simulator"):
                self.assertEqual([], rules([row(tier=tier, evidence=ev)]), (tier, ev))

    def test_native_needs_the_maintainer_note(self):
        self.assertEqual(["native-note"], rules([row(tier="Native", evidence="measured-part", notes="works well")]))
        self.assertEqual([], rules([row(tier="Native", evidence="measured-part", notes=NOTE)]))

    def test_hash_must_be_sha256_hex(self):
        self.assertEqual(["hash-format"], rules([row(post_hash="abc")]))

    def test_no_email_in_tester_or_notes(self):
        self.assertEqual(["private-data"], rules([row(tester="a@example.org")]))
        self.assertEqual(["private-data"], rules([row(notes="write to a@example.org")]))

    def test_tester_is_a_handle_only(self):
        # CamCraftLabs#98: a handle only, no name and no street address.
        for bad in ("Jane Doe", "12 Main Street", "me, Springfield", "x" * 40, "a#1234"):
            self.assertEqual(["handle"], rules([row(tester=bad)]), bad)
        for good in ("mkinney", "jane_doe", "jane.doe", "cnc-owner-2", "x" * 39):
            self.assertEqual([], rules([row(tester=good)]), good)


class Staleness(unittest.TestCase):
    changed = [dict(p, sha256="0" * 64) if p["name"] == POST else p for p in POSTS]

    def test_changed_post_fails_until_marked(self):
        self.assertEqual(["post-changed"], rules([row()], self.changed))

    def test_marked_older_row_passes_and_the_test_writes_nothing(self):
        rows = [row(older_post=True)]
        before = copy.deepcopy(rows)
        self.assertEqual([], rules(rows, self.changed))
        self.assertEqual(before, rows)

    def test_marking_a_row_whose_post_did_not_change_fails(self):
        self.assertEqual(["older-mismatch"], rules([row(older_post=True)]))

    def test_older_row_does_not_set_the_tier(self):
        rows = [row(tier="Borked", older_post=True)]
        self.assertEqual("Pending", sl.tier_for(rows, POST, "3-axis-contour")[0])
        rows.append(row(tier="Silver"))
        tier, current, older, disagree = sl.tier_for(rows, POST, "3-axis-contour")
        self.assertEqual(("Silver", 1, 1, False), (tier, len(current), len(older), disagree))

    def test_cli_fails_on_a_changed_post_and_leaves_the_files_alone(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            for name in sorted(x.name for x in DATA.glob("*.toml") if x.name != "support.toml"):
                (d / name).write_text((DATA / name).read_text(encoding="utf-8"), encoding="utf-8")
            posts = (d / "posts.toml").read_text(encoding="utf-8").replace(HASH[POST], "0" * 64)
            (d / "posts.toml").write_text(posts, encoding="utf-8")
            r = row()
            lines = ["schema = 1", "", "[[report]]"] + [f"{k} = {json.dumps(v)}" for k, v in r.items()]
            (d / "support.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
            before = (d / "support.toml").read_text(encoding="utf-8")
            page = str(d / "out.html")
            run = subprocess.run([sys.executable, "-I", str(Path(build_page.__file__)), "--data", str(d), "--out", page],
                                 capture_output=True, text=True)
            self.assertEqual(1, run.returncode)
            self.assertIn("post-changed", run.stderr)
            self.assertFalse(Path(page).exists())
            self.assertEqual(before, (d / "support.toml").read_text(encoding="utf-8"))


class TierResolution(unittest.TestCase):
    def tier(self, *tiers):
        rows = [row(tier=t, evidence="measured-part", notes=NOTE) for t in tiers]
        return sl.tier_for(rows, POST, "3-axis-contour")

    def test_no_rows_is_pending(self):
        self.assertEqual("Pending", sl.tier_for([], POST, "3-axis-contour")[0])

    def test_worse_tier_wins_and_both_rows_come_back(self):
        tier, current, _older, disagree = self.tier("Gold", "Bronze")
        self.assertEqual(("Bronze", 2, True), (tier, len(current), disagree))

    def test_order_is_borked_bronze_silver_gold_platinum_native(self):
        order = ["Borked", "Bronze", "Silver", "Gold", "Platinum", "Native"]
        for i, worse in enumerate(order):
            for better in order[i + 1:]:
                self.assertEqual(worse, self.tier(better, worse)[0], (worse, better))

    def test_same_tier_is_not_a_disagreement(self):
        self.assertFalse(self.tier("Gold", "Gold")[3])

    def test_a_feature_is_separate(self):
        rows = [row(feature="drill", tier="Borked")]
        self.assertEqual("Pending", sl.tier_for(rows, POST, "tap")[0])
        self.assertEqual("Borked", sl.tier_for(rows, POST, "drill")[0])


class SoftwareChecks(unittest.TestCase):
    def test_checks_never_raise_a_tier(self):
        checks = sl.load_checks(DATA / "software-checks.toml")
        self.assertTrue(any(c.get("nc_lint", {}).get("state") == "pass" for c in checks.values()))
        html = build_page.build([], POSTS, checks, COMMIT)
        post_rows = [line for line in html.splitlines() if line.startswith("<tr data-post=")]
        self.assertEqual(len(POSTS), len(post_rows))
        for line in post_rows:  # the counts table above them has one badge for each tier
            self.assertNotRegex(line, r'class="tier t-(Native|Platinum|Gold|Silver|Bronze|Borked)"')
        for p in POSTS:
            self.assertEqual("Pending", sl.tier_for([], p["name"], "3-axis-contour")[0])

    def test_a_check_with_a_tier_is_refused(self):
        bad = {"Fanuc": {"name": "Fanuc", "tier": "Gold"}}
        self.assertEqual(["checks-tier"], [p.rule for p in sl.check_checks(bad, POSTS)])

    def test_a_check_for_an_unknown_post_or_state_is_refused(self):
        self.assertEqual(["checks"], [p.rule for p in sl.check_checks({"Nope": {"name": "Nope"}}, POSTS)])
        bad = {"Fanuc": {"name": "Fanuc", "nc_lint": {"state": "great", "detail": "x"}}}
        self.assertEqual(["checks"], [p.rule for p in sl.check_checks(bad, POSTS)])

    def test_a_post_without_a_result_is_not_checked(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertIn("<i>not checked</i>", html)
        self.assertNotIn("<b>pass</b>", html)


class Page(unittest.TestCase):
    def test_every_shipped_post_is_listed(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertEqual([], build_page.missing_names(html, POSTS))

    def test_a_missing_name_is_found(self):
        html = build_page.build([], POSTS[1:], {}, COMMIT)
        self.assertEqual([POSTS[0]["name"]], build_page.missing_names(html, POSTS))

    def test_statements_and_no_tracking(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertIn("A tier is not a safety certificate", html)
        self.assertIn("software check, not a cut", html)
        self.assertNotIn("http://", html)
        self.assertNotIn("https://", html)
        self.assertNotIn("src=", html)

    def test_rows_show_and_older_rows_are_marked(self):
        rows = [row(tier="Gold", evidence="measured-part"), row(tier="Borked", older_post=True, tester="<b>x</b>")]
        html = build_page.build(rows, POSTS, {}, COMMIT)
        self.assertIn("1 current, 1 older post", html)
        self.assertIn("older post: does not set the tier", html)
        self.assertIn("&lt;b&gt;x&lt;/b&gt;", html)  # row text is escaped

    def test_disagreement_shows_both_rows(self):
        rows = [row(tier="Gold", evidence="measured-part", tester="one"), row(tier="Bronze", tester="two")]
        html = build_page.build(rows, POSTS, {}, COMMIT)
        self.assertIn("reports disagree", html)
        self.assertIn("<td>one</td>", html)
        self.assertIn("<td>two</td>", html)


if __name__ == "__main__":
    unittest.main()
