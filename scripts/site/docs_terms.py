"""The note on a guide whose shop terms have almost no source yet, by a rule from the glossary (CamCraftLabs#1223).

Provenance: our own code, from data/glossary through its own reader (scripts/glossary/termbase.py).

A term counts when the language has a word for it from a book, a termbase, a maker's manual or a native reader that the
glossary trusts: `high` or `medium`, or a native reader's verdict that settles it. A `low` row, a word of the two
projects' catalogs, a Wikidata label and an agent's word do not count. A language with fewer than FEW such terms gets the
note, and loses it by itself when it has more.

The note is in English and in the language: terms.d/<lang>.txt, one line with {n} and {total}. Without the file the note
is in English only; test_docs_terms.py asks for the file of each language that is online and has the note.
"""

from __future__ import annotations

import sys
from functools import lru_cache
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_lib as dl  # noqa: E402

sys.path.append(str(dl.ROOT / "scripts" / "glossary"))

import termbase  # noqa: E402

FEW = 50  # a language with fewer terms from a source gets the note
GLOSSARY = dl.ROOT / "data" / "glossary"
NOTES = HERE / "terms.d"
SOURCES = {"books", "termbase", "vendor-manual", "native-review"}  # origins of termbase.py
TRUSTED = {"high", "medium", "confirmed", "reviewer-term", "keep-english"}
NOTE_EN = ("The shop terms of this language are not checked against a source yet (a book, a term database, a machine "
           "manufacturer's manual or a native reader). Terms with a source so far: {n} of {total}.")


@lru_cache(maxsize=None)
def total(glossary: Path = GLOSSARY) -> int:
    return len(termbase.meanings(glossary))


@lru_cache(maxsize=None)
def sourced(lang: str, glossary: Path = GLOSSARY) -> int:
    """How many terms of the glossary have a word from a source in LANG (a name of dl.LANGS)."""
    return len({r["term"] for r in termbase.language_rows(glossary, dl.tool_tag(lang))
                if r["native_term"] and r["origin"] in SOURCES and r["confidence"] in TRUSTED})


def few(lang: str) -> bool:
    return sourced(lang) < FEW


def native(lang: str) -> str:
    """The note in LANG, "" when it has no file."""
    f = NOTES / f"{lang}.txt"
    return f.read_text(encoding="utf-8").strip() if f.is_file() else ""


def note(lang: str) -> str:
    """The note of a page in LANG, in the language and in English; "" when enough terms have a source."""
    if not few(lang):
        return ""
    lines = [(lang, native(lang)), ("en", NOTE_EN)]
    return "".join(f'<p class="docs-full-terms" lang="{tag}">'
                   f"{escape(text.format(n=sourced(lang), total=total()), quote=False)}</p>"
                   for tag, text in lines if text)


def amount(lang: str) -> str:
    """The same for the overview, for each language."""
    count = f"shop terms with a source: {sourced(lang)} of {total()}"
    return f"<strong>{count}, not checked yet</strong>" if few(lang) else count


def errors(rel: str, text: str, lang: str) -> list[str]:
    """What the built page TEXT in LANG has wrong: no note, an old one, or one that it does not need."""
    want = note(lang)
    if (want not in text) if want else ('class="docs-full-terms"' in text):
        return [f"{rel}: the note on the shop terms is not what the glossary says for {lang} "
                f"({sourced(lang)} terms with a source; the note is for fewer than {FEW})"]
    return []
