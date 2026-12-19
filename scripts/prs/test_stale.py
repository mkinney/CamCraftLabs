# Tests of stale.py (CamCraftLabs#630): the rules, and the conflict list on a real git repository.
import os
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timedelta, timezone

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stale  # noqa: E402

NOW = datetime(2026, 1, 10, tzinfo=timezone.utc)


def pr(age=0, quiet=0, labels=(), draft=False, comment=None):
    return {"created": NOW - timedelta(days=age), "activity": NOW - timedelta(days=quiet),
            "labels": set(labels), "draft": draft,
            "comment": {"id": 1, "body": comment} if comment else None}


class Plan(unittest.TestCase):
    def test_a_fresh_clean_pr_is_left_alone(self):
        self.assertEqual(stale.plan(pr(age=1), [], [], NOW), (None, None))

    def test_old_or_quiet_is_stale(self):
        for case in (pr(age=4), pr(age=3, quiet=3)):
            body, label = stale.plan(case, [], [], NOW)
            self.assertEqual(label, "add")
            self.assertIn("waiting on a review or a merge", body)
        self.assertEqual(stale.plan(pr(age=3, quiet=2), [], [], NOW), (None, None))

    def test_a_new_conflict_gets_a_comment_but_no_label(self):
        body, label = stale.plan(pr(), ["docs/a.md"], [], NOW)
        self.assertIsNone(label)
        self.assertIn("conflict with `main` in `docs/a.md`", body)
        self.assertNotIn("stale.", body)

    def test_the_reason_names_red_checks_and_a_person(self):
        body, _ = stale.plan(pr(age=4, labels=["needs-owner"]), [], ["rust"], NOW)
        self.assertIn("red check: `rust`", body)
        self.assertIn("waiting on a person", body)

    def test_the_same_comment_is_not_written_twice(self):
        first, _ = stale.plan(pr(age=4), [], [], NOW)
        again = stale.plan(pr(age=4, labels=["stale"], comment=first), [], [], NOW)
        self.assertEqual(again, (None, None))

    def test_a_recovered_pr_loses_the_label_and_the_comment_says_so(self):
        body, label = stale.plan(pr(labels=["stale"], comment=stale.MARKER), [], [], NOW)
        self.assertEqual(label, "remove")
        self.assertIn("not stale now", body)

    def test_a_name_from_a_pr_cannot_leave_the_code_span(self):
        self.assertEqual(stale.quoted("a`@someone\n"), "`a?@someone?`")

    def test_red_checks_reads_runs_and_statuses(self):
        rollup = [{"name": "b", "conclusion": "FAILURE"}, {"context": "a", "state": "ERROR"},
                  {"name": "c", "conclusion": "SUCCESS"}, {"name": "d", "conclusion": ""}]
        self.assertEqual(stale.red_checks(rollup), ["a", "b"])


class Conflicts(unittest.TestCase):
    def test_only_the_files_that_do_not_merge(self):
        with tempfile.TemporaryDirectory() as folder:
            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com",
                                "-c", "commit.gpgsign=false", *args],
                               cwd=folder, check=True, capture_output=True)

            def commit(**files):
                for name, text in files.items():
                    with open(os.path.join(folder, name), "w", encoding="utf-8") as out:
                        out.write(text)
                git("add", ".")
                git("commit", "-m", "c")

            git("init", "-b", "main")
            commit(**{".gitattributes": "joined merge=union\n"}, joined="1\n", both="1\n", other="1\n")
            git("branch", "clean")
            git("switch", "-c", "clash")
            commit(both="2\n", joined="2\n")
            git("switch", "clean")
            commit(other="2\n")
            git("switch", "main")
            commit(both="3\n", joined="3\n")
            here = os.getcwd()
            os.chdir(folder)
            try:
                self.assertEqual(stale.conflicts("main", "clash"), ["both", "joined"])
                self.assertEqual(stale.conflicts("main", "clean"), [])
                with self.assertRaises(RuntimeError):
                    stale.conflicts("main", "no-such-ref")
            finally:
                os.chdir(here)


if __name__ == "__main__":
    unittest.main()
