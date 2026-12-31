"""Tests of the strips of three pictures of the plugins (strips.py). Provenance: our own tests; no network, no tool is run.

    python3 -I -m unittest discover -s scripts/site -p 'test_strips.py'
"""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import heroes  # noqa: E402
import home  # noqa: E402
import strips  # noqa: E402

ROOT = HERE.parent.parent
# A plugin of another repository has a notice in place of the strip (plugins_page.py).
WITH = sorted({*home.plugin_names()} - {*home.own_plugins()})
ENTRY = '[[strip]]\npicture = "{}"\ntext = "t"\nalt = "a"\n'


def words(name: str) -> str:
    return " ".join(s["text"] + " " + s["alt"] for s in strips.steps(name))


class Strips(unittest.TestCase):
    def test_each_plugin_has_three_small_pictures_with_words(self):
        for name in WITH:
            with self.subTest(plugin=name):
                html = strips.html(name, "x/")
                self.assertEqual(re.findall(r'src="([^"]+)"', html), [f"x/{name}/{s['picture']}" for s in strips.steps(name)])
                self.assertEqual(len(re.findall(r'alt="[^"]{20,}"', html)), 3)
                for s in strips.steps(name):  # short enough for one look
                    self.assertLessEqual(len(s["text"].split()), 6)

    def test_every_picture_is_used_and_in_the_readme(self):
        self.assertEqual({p.name for p in strips.PICTURES.iterdir()}, {*WITH, "README.md", "strip.css"})
        readme = (strips.PICTURES / "README.md").read_text(encoding="utf-8")
        for name in WITH:
            used = {s["picture"] for s in strips.steps(name)}
            self.assertEqual({p.name for p in (strips.PICTURES / name).iterdir()}, used)
            for picture in used:
                self.assertIn(f"`{name}/{picture}`", readme)

    def test_a_strip_that_is_not_whole_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            entries, pictures = Path(t) / "e", Path(t) / "p"
            entries.mkdir()
            (pictures / "x").mkdir(parents=True)
            (pictures / "x" / "a.webp").write_bytes(b"1")
            (pictures / "x" / "big.webp").write_bytes(b"1" * strips.MOST)
            (pictures / "x" / "a.png").write_bytes(b"1")
            for given, why in ((["a.webp"] * 2, "three"), (["a.webp", "a.webp", "no.webp"], "no picture"),
                               (["a.webp", "a.webp", "a.png"], "no picture"), (["a.webp", "a.webp", "big.webp"], "bytes")):
                (entries / "x.toml").write_text("".join(ENTRY.format(p) for p in given), encoding="utf-8")
                with self.subTest(given=given), self.assertRaisesRegex(strips.StripError, why):
                    strips.steps("x", entries, pictures)
            (entries / "x.toml").write_text(ENTRY.format("a.webp") * 3, encoding="utf-8")
            self.assertEqual(len(strips.steps("x", entries, pictures)), 3)


class TrueToTheTool(unittest.TestCase):
    def test_the_names_and_values_are_those_of_the_sample_plate(self):
        design = json.dumps(json.loads((ROOT / "crates/make-parametric-plugin/designs/plate.json").read_text(encoding="utf-8")))
        svg = (strips.PICTURES / "make-parametric" / "names.svg").read_text(encoding="utf-8")
        rows = re.findall(r"([a-z0-9]+(?:_[a-z0-9]+)+) ([0-9.]+) mm", words("make-parametric"))
        self.assertEqual(len(rows), 4)
        texts = re.findall(r">([^<>\n]+)<", svg)
        for name, value in rows:
            with self.subTest(name=name):
                self.assertIn(name, texts)
                self.assertTrue(any(t in (value, f"{value} mm") for t in texts), value)
                self.assertRegex(design, rf"(?<![0-9.]){re.escape(value)}(?:\.0)?(?![0-9.])")


class OnThePages(unittest.TestCase):
    def test_the_strip_on_a_tool_page_is_a_picture_of_that_page(self):
        hero = heroes.strip_hero("machinability")
        self.assertEqual(hero.count('src="../plugins/strips/machinability/'), 3)
        self.assertNotIn('role="img"', hero)  # it would hide the words of each picture
        page = heroes.inject("<body><section></section></body>", hero, "t")
        self.assertEqual(page, heroes.inject(page, hero, "t"))

    def test_an_svg_picture_follows_the_choice_of_the_page(self):
        for theme in ("light", "dark"):
            self.assertIn(f':root[data-theme="{theme}"] .labs-strip img {{ color-scheme: {theme}; }}', strips.css())


if __name__ == "__main__":
    unittest.main()
