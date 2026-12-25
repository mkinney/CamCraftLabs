"""Tests of what the translated docs previews must refuse (CamCraftLabs#768): another banner text, feedback links for
another page, unreadable colours in the dark theme, and code that Python 3.11 cannot read.

Provenance: our own tests. Contrast: the relative luminance and ratio formulas of WCAG 2.
"""

import ast
import re
import shutil
import subprocess
import sys
import tempfile
import tokenize
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
from test_docs_site import COMMIT, DE_BANNER, DE_FOOTER, DE_NOTICE, form, pilot  # noqa: E402

URL = dl.CAMCRAFT.official("a.md")


def german_page(banner: str = "", translation: str = "", english: str = "", footer: str = DE_FOOTER) -> str:
    return (f"> {banner or DE_BANNER.format(url=URL)}\n>\n> {dl.BANNER_EN.format(url=URL)}\n\n# Titel\n\n"
            f"> {DE_NOTICE}\n\nText.\n\n"
            f"---\n\n{footer.format(t=translation or form('translation'), c=english or form('English text'))}\n")


class RefusesTests(unittest.TestCase):
    def build(self, page: str = "", memory: "str | None" = None) -> list[str]:
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            pilot(root, page=page or german_page())
            if memory is not None:
                (root / dl.CAMCRAFT.memory / "de" / "a.jsonl").write_text(memory, encoding="utf-8")
            ds.build(root / "out", COMMIT, root, (dl.CAMCRAFT,))
            (root / "out" / "site.css").write_text("")
            return dc.check(root / "out")

    def test_the_page_of_these_tests_is_good(self):
        self.assertEqual(self.build(), [])

    def test_a_banner_without_its_warning_stops_the_build(self):
        for banner in (f"<{URL}>", f"**In Arbeit.** <{URL}>.", DE_BANNER.format(url=URL) + " Mehr."):
            with self.subTest(banner=banner), self.assertRaisesRegex(dl.DocsError, "not the one of the translation"):
                self.build(german_page(banner=banner))

    def test_a_memory_without_the_banner_stops_the_build(self):
        with self.assertRaisesRegex(dl.DocsError, "has no de banner"):
            self.build(memory="")
        with self.assertRaisesRegex(dl.DocsError, "a.jsonl line 1: not a memory record"):
            self.build(memory="{}\nnope\n")

    def test_a_feedback_link_for_something_else_stops_the_build(self):
        good = form("translation")
        cases = {
            "longer page": good.replace("a.md&language", "a.md.bak&language"),
            "other page": good.replace("a.md&language", "b.md&language"),
            "other language": good.replace("language=de", "language=de-AT"),
            "page twice": good + "&page=x",
            "other form": good.replace("docs-feedback.yml", "docs-feedback.yml.bak"),
            "no commit": good[: good.index("&commit=")],
            "other repository": good.replace("CamCraftLabs/", "Other/"),
            "the English form": form("English text"),
        }
        for name, link in cases.items():
            self.assertNotEqual(link, good, name)
            with self.subTest(case=name), self.assertRaisesRegex(dl.DocsError, "does not have two links to the Labs"):
                self.build(german_page(translation=link))
        with self.assertRaisesRegex(dl.DocsError, "does not have two links to the Labs"):
            self.build(german_page(english=form("English text").replace("a.md&language", "a.md.bak&language")))

    def test_a_footer_with_another_text_stops_the_build(self):
        for footer in ("**Vorschlag:** []({t}) oder []({c}).", DE_FOOTER.replace("die Übersetzung", ""),
                       DE_FOOTER.replace("den englischen Text", "** **"), "[x]({t}) [y]({c})"):
            with self.subTest(footer=footer), self.assertRaisesRegex(dl.DocsError, "text of the .* footer is not"):
                self.build(german_page(footer=footer))

    def test_a_memory_with_an_empty_label_stops_the_build(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            footer = DE_FOOTER.replace("die Übersetzung", " ")
            pilot(root, page=german_page(footer=footer))
            memory = root / dl.CAMCRAFT.memory / "de" / "a.jsonl"
            record = memory.read_text(encoding="utf-8")
            changed = record.replace("[die \\u00dcbersetzung]", "[ ]")
            self.assertNotEqual(changed, record)
            memory.write_text(changed, encoding="utf-8")
            with self.assertRaisesRegex(dl.DocsError, "has no de footer"):
                ds.build(root / "out", COMMIT, root, (dl.CAMCRAFT,))

    def test_the_output_check_finds_them_too(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            pilot(root)
            out = root / "out"
            ds.build(out, COMMIT, root, (dl.CAMCRAFT,))
            (out / "site.css").write_text("")
            page = out / "docs/camcraft/de/a/index.html"
            good = page.read_text(encoding="utf-8")
            line = re.search(r'<p lang="de">.*?</p>', good).group(0)
            link = re.search(r'<a href="[^"]*">', line).group(0)
            cases = {
                "a line in de": [good.replace(line, ""), good.replace(line, f'<p lang="de">{link}{URL}</a></p>'),
                                 good.replace(line, line.replace("a.md", "b.md"))],
                "not for this page and language": [good.replace("a.md&amp;language", "a.md.bak&amp;language"),
                                                   good.replace("language=de", "language=fr")],
                "without words to click": [good.replace(">die Übersetzung</a>", "></a>"),
                                           good.replace(">den englischen Text</a>", "><strong> </strong></a>")],
            }
            for what, pages in cases.items():
                for html in pages:
                    self.assertNotEqual(html, good)
                    with self.subTest(what=what):
                        page.write_text(html, encoding="utf-8")
                        self.assertTrue(any(what in e for e in dc.check(out)), dc.check(out))


def luminance(colour: str) -> float:
    parts = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    r, g, b = (c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in parts)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: str, b: str) -> float:
    low, high = sorted((luminance(a), luminance(b)))
    return (high + 0.05) / (low + 0.05)


class ContrastTests(unittest.TestCase):
    def test_the_banner_is_readable_in_both_themes(self):
        """topbar.css sets the link colour of each page for the theme, so the banner takes its other colours there."""
        self.assertRegex(ds.CSS, r"html\[data-labs-page\] \.docs-wip\{[^}]*background:var\(--labs-note-bg\);"
                                 r"\ncolor:var\(--labs-text\)\}")
        self.assertNotRegex(ds.CSS, r"\.docs-wip a\{")
        css = (HERE / "topbar.css").read_text(encoding="utf-8")
        self.assertIn("html[data-labs-page] a { color: var(--labs-link); }", css)
        palettes = [dict(re.findall(r"(--labs-[a-z-]+): (#[0-9a-f]{6});", block))
                    for block in re.findall(r":root[^{]*\{([^}]*--labs-bg:[^}]*)\}", css)]
        self.assertEqual(len(palettes), 3)  # light, dark of the system, dark of the visitor
        for p in palettes:
            for colour in ("--labs-link", "--labs-text"):
                with self.subTest(background=p["--labs-note-bg"], colour=colour):
                    self.assertGreaterEqual(contrast(p[colour], p["--labs-note-bg"]), 4.5)


def needs_312(path: Path) -> list[int]:
    """The lines of PATH with an f-string that only Python 3.12 or newer reads: its own quote, a backslash or a
    comment inside `{}`. Needs the f-string tokens of Python 3.12; an older Python fails at the import instead."""
    bad, open_quotes = [], []
    starts = {getattr(tokenize, n) for n in ("FSTRING_START", "TSTRING_START") if hasattr(tokenize, n)}
    middles = {getattr(tokenize, n) for n in ("FSTRING_MIDDLE", "TSTRING_MIDDLE") if hasattr(tokenize, n)}
    ends = {getattr(tokenize, n) for n in ("FSTRING_END", "TSTRING_END") if hasattr(tokenize, n)}
    with open(path, "rb") as fh:
        for tok in tokenize.tokenize(fh.readline):
            if tok.type in ends:
                open_quotes.pop()
                continue
            # The text of an f-string inside another one is inside the `{}` of the outer one.
            outer = open_quotes[:-1] if tok.type in middles else open_quotes
            if outer and (tok.type == tokenize.COMMENT or "\\" in tok.string or any(q in tok.string for q in outer)):
                bad.append(tok.start[0])
            if tok.type in starts:
                open_quotes.append(tok.string.lstrip("rRfFtT"))
    return bad


class Python311Tests(unittest.TestCase):
    """docs/evaluation-site.md and build.sh promise Python 3.11; CI runs a newer one."""

    @unittest.skipUnless(hasattr(tokenize, "FSTRING_START"), "this Python reads no newer f-string")
    def test_the_scripts_have_no_newer_f_string(self):
        with tempfile.TemporaryDirectory() as t:
            f = Path(t) / "x.py"
            for code, bad in (("f'<{a}{f\" b=\\\"{c}\\\"\" if c else \"\"}>'\n", True), ('f"{d["k"]}"\n', True),
                              ("f'{\"\\n\".join(a)}'\n", True), ("f\"{d['k']} \\\"x\\\"\"\n", False),
                              ("f'''{f\"{d['k']}\"}'''\n", False)):
                f.write_text(code)
                with self.subTest(code=code):
                    self.assertEqual(bool(needs_312(f)), bad)
        for script in sorted(HERE.glob("*.py")):
            with self.subTest(script=script.name):
                self.assertEqual(needs_312(script), [])

    def test_the_scripts_parse_with_the_grammar_of_3_11(self):
        """The rest of the 3.11 grammar (ast does not hold f-strings to it: the test above does)."""
        for script in sorted(HERE.glob("*.py")):
            with self.subTest(script=script.name):
                ast.parse(script.read_text(encoding="utf-8"), str(script), feature_version=(3, 11))

    def test_python_3_11_compiles_the_scripts(self):
        py311 = shutil.which("python3.11")
        if not py311:
            self.skipTest("python3.11 is not installed")
        code = "import sys\nfor f in sys.argv[1:]:\n    compile(open(f, encoding='utf-8').read(), f, 'exec')\n"
        run = subprocess.run([py311, "-I", "-c", code, *map(str, sorted(HERE.glob("*.py")))],
                             capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stderr)


if __name__ == "__main__":
    unittest.main()
