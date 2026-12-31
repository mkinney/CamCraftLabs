"""Tests that the site tools know every language of the translation tool (CamCraftLabs#1155).

Provenance: our own tests. tools/docs-i18n translates into the languages of data/glossary and no other (glossary.py),
and its results are the folders of pilot/docs-full. A language with no name here fails in the PR that adds it.
"""

import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "glossary")]

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import termbase  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
# The languages of the full docs that CamCraftLabs#1155 orders, beside those of the first pilots.
ORDERED = "it pl cs pt-BR ko tr ru uk hu da fi nb ar bg hi pt-PT zh-TW he id vi bs ca eu gl hr ka lo lv ms sr".split()


class LanguageTests(unittest.TestCase):
    def test_each_language_of_the_translation_tool_has_a_name(self):
        named = {dl.tool_tag(lang) for lang in dl.LANGS}
        tool = set(termbase.languages(dl.ROOT / "data" / "glossary"))
        self.assertEqual(tool - named, set(), "add it to docs_lib.LANGS")

    def test_each_translated_folder_has_a_name(self):
        for folder in (fl.SOURCE, fl.MEMORY):
            found = {d.name for d in (dl.ROOT / folder).iterdir() if d.is_dir()} - {Path(fl.MEMORY).name}
            self.assertEqual(found - set(dl.LANGS), set(), f"{folder}: add it to docs_lib.LANGS")

    def test_each_ordered_language_has_its_own_name(self):
        self.assertEqual([lang for lang in ORDERED if lang not in dl.LANGS], [])
        self.assertEqual(len(set(dl.LANGS.values())), len(dl.LANGS))


class GuideTests(unittest.TestCase):
    """The committed German guide under another language's name, laid out as tools/docs-i18n does it for that one."""

    def build(self, lang: str) -> tuple[list[str], str]:
        tag = dl.tool_tag(lang)
        with tempfile.TemporaryDirectory() as tmp:
            root, out = Path(tmp) / "root", Path(tmp) / "out"
            shutil.copytree(dl.ROOT / fl.MEMORY / "de", root / fl.MEMORY / lang)
            for part in fl.PARTS:
                source = dl.ROOT / fl.SOURCE / "de" / part / "de"
                for f in source.rglob("*.md"):
                    to = root / fl.SOURCE / lang / part / tag / f.relative_to(source)
                    to.parent.mkdir(parents=True, exist_ok=True)
                    text = f.read_text(encoding="utf-8").replace("%28de%29", f"%28{tag}%29")
                    to.write_text(text.replace("language=de&", f"language={tag}&"), encoding="utf-8")
            ds.build(out, COMMIT)
            (out / "site.css").write_text("")
            df.build(out, COMMIT, root)
            page = (out / fl.SITE / lang / "user-guide" / "themes" / "index.html").read_text(encoding="utf-8")
            return dc.check(out) + dfc.check(out), page

    def test_a_language_with_another_tag_in_the_tool_builds(self):
        for lang in ("pt-BR", "nb"):
            with self.subTest(lang=lang):
                errors, page = self.build(lang)
                self.assertEqual(errors, [])
                self.assertIn(f'<html lang="{lang}">', page)

    def test_a_right_to_left_language_builds(self):
        errors, page = self.build("ar")
        self.assertEqual(errors, [])
        self.assertIn('<html lang="ar" dir="rtl">', page)

    def test_only_arabic_hebrew_and_persian_go_right_to_left(self):
        for lang in ("en", *dl.LANGS):
            html = dl.shell(lang, "", "", "docs", "", "abc1234")
            self.assertEqual('dir="rtl"' in html, lang in {"ar", "he", "fa"}, lang)

    def test_the_styles_name_no_left_or_right_edge(self):
        self.assertEqual(re.findall(r"(?:margin|padding|border)-(?:left|right)", ds.CSS + df.CSS), [])


if __name__ == "__main__":
    unittest.main()
