"""Seeded-case tests for to_findings.py (CamCraftLabs#56). Original work; the
seeded raw files follow the output formats of the tools, with made-up data.
Run: python3 -I -m unittest discover -s hygiene/tests
Set HY_UPDATE_GOLDEN=1 to rewrite hygiene/tests/golden/findings.json.
"""
import json
import os
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import to_findings  # noqa: E402

GOLDEN = os.path.join(HERE, "golden", "findings.json")


def run_case(case):
    out = tempfile.mkdtemp(prefix="hy-test-")
    try:
        src = os.path.join(HERE, "fixtures", case)
        for name in os.listdir(src):
            shutil.copy(os.path.join(src, name), out)
        to_findings.main(out)
        with open(os.path.join(out, "findings.json"), encoding="utf-8") as fh:
            return json.load(fh)
    finally:
        shutil.rmtree(out)


def validate(f):
    """The same rules as findings::Finding::validate in the Rust crate."""
    assert f["tool"].strip() and f["rule_id"].strip() and f["what"].strip(), f
    assert any(v is not None for v in f["location"].values()), f"no location: {f['rule_id']}"
    assert f["why"]["text"].strip(), f
    assert f["why"]["source"]["document"], f
    assert (f["why"]["measured"] is None) == (f["why"]["limit"] is None), f
    sug, none = f["suggestions"], f["no_safe_suggestion"]
    assert bool(sug) != bool(none), f"suggestions xor reason: {f['rule_id']}"
    for s in sug:
        assert s["fix"].strip() and s["trade_off"].strip(), f


class Seeded(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = run_case("seeded")

    def test_every_rule_has_all_fields(self):
        self.assertEqual(self.report["schema_version"], 1)
        for f in self.report["findings"]:
            validate(f)

    def test_each_tool_and_rule_is_seen(self):
        rules = {f["rule_id"] for f in self.report["findings"]}
        want = {"typos/misspelling", "audit/vulnerability", "audit/unmaintained", "audit/yanked",
                "deny/source-not-allowed", "deny/duplicate", "deny/license-not-encountered",
                "semver/function_missing", "semver/constructible_struct_adds_field",
                "semver/enum_variant_added", "lychee/not-found", "lychee/missing-file",
                "lychee/timeout"}
        self.assertTrue(want <= rules, want - rules)

    def test_noise_is_skipped(self):
        # binary_file lines, "help" diagnostics and the summary line make no
        # finding; semver: a repeated item counts once, a lint without a
        # location still gives one
        self.assertEqual(len(self.report["findings"]), 1 + 2 + 2 + 4 + 4 + 3)

    def test_deny_keeps_one_finding_per_crate_and_code(self):
        mine = [f for f in self.report["findings"] if f["location"]["detail"] == "mine 0.1.0"]
        self.assertEqual(len(mine), 1)
        self.assertEqual(mine[0]["severity"], "costly")

    def test_semver_items_and_paths(self):
        sv = [f for f in self.report["findings"] if f["tool"] == "hygiene-semver"]
        self.assertEqual([f["location"]["line"] for f in sv], [49, 168, 12, None])
        self.assertTrue(all(f["location"]["detail"] == "camcraft-post" for f in sv))
        self.assertIn("camcraft_post::old_name", sv[2]["what"])
        self.assertEqual(sv[2]["location"]["file"], "crates/post/src/lib.rs")

    def test_vulnerability_without_patch_says_why_no_fix(self):
        bar = [f for f in self.report["findings"] if "Bar is broken" in f["what"]][0]
        self.assertEqual(bar["suggestions"], [])
        self.assertTrue(bar["no_safe_suggestion"])
        self.assertEqual(bar["severity"], "unsafe")

    def test_golden(self):
        text = json.dumps(self.report, indent=1, sort_keys=True) + "\n"
        if os.environ.get("HY_UPDATE_GOLDEN") == "1":
            os.makedirs(os.path.dirname(GOLDEN), exist_ok=True)
            with open(GOLDEN, "w", encoding="utf-8") as fh:
                fh.write(text)
        with open(GOLDEN, encoding="utf-8") as fh:
            self.assertEqual(fh.read(), text, "golden is stale: HY_UPDATE_GOLDEN=1 to rewrite")


class Broken(unittest.TestCase):
    def test_unreadable_raw_is_reported_not_fatal(self):
        out = tempfile.mkdtemp(prefix="hy-test-")
        try:
            with open(os.path.join(out, "audit.raw"), "w") as fh:
                fh.write("not json")
            to_findings.main(out)
            with open(os.path.join(out, "summary.json")) as fh:
                s = json.load(fh)
            self.assertIn("could not read", s["audit"]["error"])
        finally:
            shutil.rmtree(out)


if __name__ == "__main__":
    if "--update-golden" in sys.argv:
        sys.argv.remove("--update-golden")
        os.environ["HY_UPDATE_GOLDEN"] = "1"
    unittest.main()
