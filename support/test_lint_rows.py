"""Each post that nc-lint has rules for shows its result on the page (CamCraftLabs#1615).

Provenance: our own test. lane/families.toml says which golden folder gets which rule set, and the folder has the name
of the post file. The page said "not checked" of posts that the lane had linted, because their rows were missing.
"""

import sys
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import supportlib as sl  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
GOLDEN = "crates/app/tests/golden/nc/{}/**"


class LintRows(unittest.TestCase):
    def test_each_post_with_a_rule_set_has_its_row(self):
        families = tomllib.loads((ROOT / "lane" / "families.toml").read_text(encoding="utf-8"))["family"]
        rules = {pattern: f["rules"] for f in families if "rules" in f for pattern in f["patterns"]}
        checks = sl.load_checks(ROOT / "data" / "support" / "software-checks.toml")
        _commit, posts = sl.load_posts(ROOT / "data" / "support" / "posts.toml")
        linted = {p["name"]: rules.get(GOLDEN.format(p["file"].removesuffix(".cps"))) for p in posts}
        self.assertGreater(sum(r is not None for r in linted.values()), 10)
        for post, rule_set in linted.items():
            with self.subTest(post=post):
                row = checks.get(post, {}).get("nc_lint")
                if rule_set is None:
                    self.assertIsNone(row, "a result, but no rule set")
                else:
                    self.assertIsNotNone(row, f"linted with {rule_set}, but the page says that it is not checked")
                    self.assertIn(f"rule set {rule_set}:", row["detail"])


if __name__ == "__main__":
    unittest.main()
