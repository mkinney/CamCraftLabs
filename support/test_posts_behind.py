"""Tests of support/posts_behind.py on a small repository of our own (CamCraftLabs#1615). No network."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_posts  # noqa: E402
import posts_behind  # noqa: E402


def git(repo, *args):
    who = ["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"]
    subprocess.run(["git", "-C", str(repo), *who, *args], check=True, capture_output=True)


class PostsBehind(unittest.TestCase):
    def test_a_new_post_and_one_that_is_gone_are_named(self):
        with tempfile.TemporaryDirectory() as t:
            repo, data = Path(t) / "cc", Path(t) / "data"
            data.mkdir()
            source = repo / gen_posts.FILES
            source.parent.mkdir(parents=True)
            git(Path(t), "init", "-q", str(repo))
            for tag, names in (("v1", ("A", "B")), ("v2", ("A", "C Lathe"))):
                rows = "".join(f'    ("{n}", AssetFile("{n[0].lower()}.cps")),\n' for n in names)
                source.write_text(f"pub const BUILTINS: &[(&str, AssetFile)] = &[\n{rows}];\n", encoding="utf-8")
                git(repo, "add", "-A")
                git(repo, "commit", "-q", "-m", tag)
                git(repo, "tag", tag)
            post = '[[post]]\nname = "{}"\nfile = "x.cps"\nsha256 = "0"\ngolden_programs = 0\n'
            (data / "posts.toml").write_text('camcraft_commit = "0"\n' + post.format("A") + post.format("B"), encoding="utf-8")
            self.assertEqual(posts_behind.behind(str(repo), "v1", data), ([], []))
            self.assertEqual(posts_behind.behind(str(repo), "v2", data), (["C Lathe"], ["B"]))
            tool = [sys.executable, "-I", str(Path(posts_behind.__file__)), str(repo), "--data", str(data), "--ref"]
            self.assertEqual(subprocess.run([*tool, "v1"], capture_output=True).returncode, 0)
            late = subprocess.run([*tool, "v2"], capture_output=True, text=True)
            self.assertEqual(late.returncode, 1)
            self.assertIn("not on our list: C Lathe", late.stdout)


if __name__ == "__main__":
    unittest.main()
