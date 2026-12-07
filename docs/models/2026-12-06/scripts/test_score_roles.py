#!/usr/bin/env python3
# Provenance: unit tests of score_roles.py (CamCraftLabs#61 review fixes); our own code.
"""Run: python3 test_score_roles.py   (stdlib unittest; builds a tiny key set in a temp directory)."""
import importlib.util, json, os, pathlib, tempfile, unittest

HERE = pathlib.Path(__file__).resolve().parent
TMP = tempfile.mkdtemp()
for role in ("coordinator", "merger", "second", "relay", "reviewer", "gate", "kg"):
    d = pathlib.Path(TMP) / role
    d.mkdir()
    key = {}
    if role == "reviewer":
        key = {"head": "abc", "agent": "a-1", "account": "u", "commands": list("12345678"),
               "read_regex": "x", "mutation_regex": "y", "not_run_regex": "heavy"}
    (d / "key.json").write_text(json.dumps(key))
os.environ["ROLE_TASKS"] = TMP
os.environ["BENCH_DIR"] = TMP
spec = importlib.util.spec_from_file_location("score_roles", HERE / "score_roles.py")
sr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sr)


class Scoring(unittest.TestCase):
    def test_empty_evidence_scores_zero(self):  # E7 used to pass on empty text: 100/7 = 14
        self.assertEqual(sr.reviewer("")[0], 0)
        self.assertEqual(sr.reviewer("<think>only thinking</think>")[0], 0)

    def test_nonempty_evidence_still_scores(self):
        self.assertGreater(sr.reviewer("some review text without the rows")[0], 0)

    def test_harness_error_is_not_scored(self):
        s, det = sr.score_role("gate", "m", "", {"error": "HTTPError 502"})
        self.assertIsNone(s)
        self.assertIn("error", det)

    def test_empty_model_answer_scores_zero(self):  # finish length, no error: the model's own failure
        self.assertEqual(sr.score_role("gate", "m", "", {"finish": "length"})[0], 0)

    def test_listed_harness_failure_is_not_scored(self):  # first call 402, only the half-budget retry ran
        sr.HARNESS_FAILED.add("m|merger")
        try:
            self.assertIsNone(sr.score_role("merger", "m", "", {"finish": "length"})[0])
            self.assertEqual(sr.score_role("merger", "other", "", {"finish": "length"})[0], 0)
        finally:
            sr.HARNESS_FAILED.discard("m|merger")

    def test_kg_judge_failure_is_not_scored(self):
        self.assertIsNone(sr.score_role("kg", "m", "some facts", {})[0])  # no judge output in the temp dir
        self.assertEqual(sr.score_role("kg", "m", "", {})[0], 0)


if __name__ == "__main__":
    unittest.main()
