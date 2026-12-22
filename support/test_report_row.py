"""Tests of support/report_row.py (CamCraftLabs#170): four numbers sent through the /report
path become a support row. The row of CamCraftLabs#170 in data/support/support.toml (made by
#216 through intake_pr.plan, test_real_report.py) is also exactly what report_row.py makes from
the same numbers, so the two routes agree. Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import contextlib
import io
import re
import shutil
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake
import report_row
import reportlib
from formlib import IntakeError

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
REAL = [1.251, 0.757, 0.371, 0.099]  # the owner's 770MX run, CamCraftLabs#107
# The arguments of the committed row of CamCraftLabs#170 (the notes are those of support/test_real_report.py).
FIRST = dict(post="Tormach PathPilot", machine="Tormach 770MX", numbers=REAL, issue=170, tester="mkinney",
             nc_software="PathPilot v2.14.4", agree=True,
             notes="The part of CamCraftLabs#107 (cut 2026-12-07, calipers, two measurers), sent again through "
                   "/report for CamCraftLabs#105: the same cut, not a second part. Its full readings and the post "
                   "observations are in the CamCraftLabs#107 row.")


def without_block(text, issue):
    """support.toml text with the [[report]] block of one issue taken out."""
    blocks = re.split(r"\n(?=\[\[report\]\]\n)", text.rstrip("\n"))
    keep = [b for b in blocks if f"report: CamCraftLabs#{issue}\"" not in b]
    if len(keep) != len(blocks) - 1:
        raise AssertionError(f"expected one block of CamCraftLabs#{issue}")
    return "\n".join(keep) + "\n"


class Tmp:
    """A copy of support.toml without the row of CamCraftLabs#170."""

    def __enter__(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = Path(self.dir.name) / "support.toml"
        self.path.write_text(without_block((DATA / "support.toml").read_text(encoding="utf-8"), 170), encoding="utf-8")
        return self.path

    def __exit__(self, *exc):
        self.dir.cleanup()


def run_main(argv, support_path):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        rc = report_row.main(argv, DATA, support_path)
    return rc, out.getvalue(), err.getvalue()


ARGS = ["--post", "Tormach PathPilot", "--machine", "Tormach 770MX", "--issue", "901", "--tester", "labs-test",
        "--nc-software", "PathPilot v2.14.4", "--agree", *map(str, REAL)]


class CommittedRowTests(unittest.TestCase):
    def test_report_row_makes_the_committed_row_of_170(self):
        # The row of CamCraftLabs#170 on main came through intake_pr.plan; report_row.py, made from the
        # file without it, must give the committed block byte for byte (the two routes agree). The block
        # need not be the last one: later reports come after it (CamCraftLabs#98). The row was made
        # against the post file of its own release; the lists moved on since (CamCraftLabs#995) and a
        # person marked the Tormach rows older_post, so the path runs against the data as it was then:
        # that pin, that post hash, and the two earlier rows without a mark they did not yet carry.
        made = next(r for r in tomllib.loads((DATA / "support.toml").read_text(encoding="utf-8"))["report"]
                    if r["notes"].endswith("report: CamCraftLabs#170"))
        with Tmp() as p, tempfile.TemporaryDirectory() as t:
            before = p.read_text(encoding="utf-8").replace("older_post = true\n", "")
            p.write_text(before, encoding="utf-8")
            d = Path(t)
            shutil.copytree(DATA, d, dirs_exist_ok=True)
            with open(DATA / "posts.toml", "rb") as f:
                now = tomllib.load(f)
            posts = (d / "posts.toml").read_text(encoding="utf-8")
            # The release is the first 12 characters of the commit, and the row names it.
            posts = posts.replace(now["camcraft_commit"], made["release"], 1)
            sha_now = next(q["sha256"] for q in now["post"] if q["name"] == "Tormach PathPilot")
            posts = posts.replace(sha_now, made["post_hash"], 1)
            (d / "posts.toml").write_text(posts, encoding="utf-8")
            new, row, graded, said = report_row.make(**FIRST, support_path=p, d=d)
        block = "\n\n" + intake.toml_block(row)
        self.assertEqual(new, before.rstrip("\n") + block)
        committed = (DATA / "support.toml").read_text(encoding="utf-8")
        self.assertIn(block, committed)
        # The mark of #5162 follows the block: the post file changed since the report, and a person set it.
        self.assertIn(block + "older_post = true", committed)
        self.assertEqual((graded["tier"], [r["id"] for r in graded["out"]]), ("Silver", ["width_y"]))
        self.assertEqual(said, [])

    def test_there_is_one_row_of_170_silver_naming_the_part_it_repeats(self):
        rows = tomllib.loads((DATA / "support.toml").read_text(encoding="utf-8"))["report"]
        mine = [r for r in rows if r["notes"].endswith("report: CamCraftLabs#170")]
        self.assertEqual(len(mine), 1)
        r = mine[0]
        with open(DATA / "posts.toml", "rb") as f:
            sha = next(p["sha256"] for p in tomllib.load(f)["post"] if p["name"] == "Tormach PathPilot")
        self.assertEqual((r["post"], r["machine"], r["feature"], r["tier"], r["evidence"]),
                         ("Tormach PathPilot", "Tormach 770MX", "3-axis-contour", "Silver", "measured-part"))
        # The post file changed since the report (CamCraftLabs#995): the row keeps the hash it was
        # made with and carries the mark of #5162, so it is not the current post file.
        self.assertNotEqual(r["post_hash"], sha)
        self.assertTrue(r.get("older_post"))
        # The duplicate rule (docs/decisions/105-support-intake-pr.md): the row says it is the part of
        # #107, so nobody counts it as a second cut.
        self.assertIn("The part of CamCraftLabs#107", r["notes"])
        self.assertIn("not a second part", r["notes"])
        self.assertIn("width Y 0.757 (nominal 0.750, band +/-0.005): OUT of band by 0.007", r["notes"])

    def test_the_two_rows_of_the_same_part_are_marked_older_and_set_no_tier(self):
        import supportlib as sl
        # Later reports of the same post may give another tier: only the two rows of this part count here.
        # The post file changed since both reports (CamCraftLabs#995): both rows are marked older_post
        # and set no tier until the part is cut and reported again.
        rows = [r for r in sl.load_rows(DATA / "support.toml") if sl.report_issue(r) in (107, 170)]
        tier, current, older, disagree = sl.tier_for(rows, "Tormach PathPilot", "3-axis-contour")
        self.assertEqual((tier, len(current), len(older), disagree), ("Pending", 0, 2, False))


class PathTests(unittest.TestCase):
    def test_prints_the_row_and_writes_nothing_by_default(self):
        with Tmp() as p:
            before = p.read_text(encoding="utf-8")
            rc, out, err = run_main(ARGS, p)
            self.assertEqual(rc, 0)
            self.assertEqual(p.read_text(encoding="utf-8"), before)
        self.assertTrue(out.startswith("[[report]]\n"))
        row = tomllib.loads(out)["report"][0]
        self.assertEqual((row["tier"], row["tester"]), ("Silver", "labs-test"))
        self.assertTrue(row["notes"].endswith("report: CamCraftLabs#901"))
        self.assertIn("the bands propose Silver (inch; out of band: width Y)", err)

    def test_write_adds_one_row_and_keeps_every_other(self):
        with Tmp() as p:
            n = len(tomllib.loads(p.read_text(encoding="utf-8"))["report"])
            rc, _out, _err = run_main([*ARGS, "--write"], p)
            self.assertEqual(rc, 0)
            rows = tomllib.loads(p.read_text(encoding="utf-8"))["report"]
        self.assertEqual(len(rows), n + 1)
        self.assertTrue(rows[-1]["notes"].endswith("report: CamCraftLabs#901"))

    def test_the_body_is_the_one_the_report_link_fills_with_the_two_person_fields(self):
        loaded = reportlib.load(DATA)
        body, _g = report_row.body_for(loaded, "Tormach PathPilot", "Tormach 770MX", REAL, "labs-test",
                                       "PathPilot v2.14.4", agree=True)
        m = reportlib.find_machine(loaded, "Tormach 770MX")
        g = reportlib.grade_all(loaded, REAL)
        text = reportlib.notes_text(loaded, "Tormach PathPilot", m["model"], g)
        self.assertEqual(body, reportlib.form_body(loaded, "Tormach PathPilot", m, "labs-test", g, text,
                                                   nc_software="PathPilot v2.14.4", checked=True))
        self.assertIn(f"- [x] {reportlib.AGREE}", body)

    def test_nominal_numbers_propose_gold_and_metric_works(self):
        with Tmp() as p:
            _new, row, _g, _s = report_row.make("Tormach PathPilot", "Tormach 770MX", [1.25, 0.75, 0.375, 0.1],
                                                902, "labs-test", "PathPilot v2.14.4", agree=True, support_path=p)
            self.assertEqual(row["tier"], "Gold")
            _new, row, g, _s = report_row.make("Tormach PathPilot", "Tormach 770MX", [31.75, 19.05, 9.525, 2.54],
                                               903, "labs-test", "PathPilot v2.14.4", agree=True, support_path=p)
            self.assertEqual((row["tier"], g["units"]), ("Gold", "mm"))

    def test_refused_without_the_tick_box_or_the_nc_software_or_a_tester(self):
        with Tmp() as p:
            before = p.read_text(encoding="utf-8")
            for argv in ([a for a in ARGS if a != "--agree"],
                         [*ARGS[:9], "  ", *ARGS[10:]],
                         [*ARGS[:7], " ", *ARGS[8:]]):
                rc, out, err = run_main([*argv, "--write"], p)
                self.assertEqual((rc, out), (1, ""), argv)
                self.assertIn("not accepted", err)
            self.assertEqual(p.read_text(encoding="utf-8"), before)

    def test_refused_for_a_machine_or_post_not_on_the_list_or_mixed_units(self):
        with Tmp() as p:
            for kw in (dict(machine="Tormach 9999"), dict(post="No Such Post"),
                       dict(numbers=[1.251, 19.2, 0.371, 0.099])):
                args = {**FIRST, "issue": 904, **kw}
                with self.assertRaises((IntakeError, reportlib.ReportError)):
                    report_row.make(**args, support_path=p)

    def test_the_same_issue_is_not_taken_twice(self):
        # The committed file already holds #170: sending it again is refused.
        with self.assertRaises(IntakeError):
            report_row.make(**FIRST, support_path=DATA / "support.toml")
        with tempfile.TemporaryDirectory() as t:
            p = Path(t) / "support.toml"
            shutil.copyfile(DATA / "support.toml", p)
            rc, _out, err = run_main([*ARGS[:5], "170", *ARGS[6:], "--write"], p)
            self.assertEqual(rc, 1)
            self.assertIn("already in support.toml", err)

    def test_the_row_goes_through_every_intake_rule(self):
        # report_row adds no rule of its own and skips none: it calls intake.accept.
        with Tmp() as p:
            new, row, _g, _s = report_row.make(**{**FIRST, "issue": 905}, support_path=p)
        self.assertEqual(new.rstrip("\n").rsplit("\n\n", 1)[1] + "\n", intake.toml_block(row))


if __name__ == "__main__":
    unittest.main()
