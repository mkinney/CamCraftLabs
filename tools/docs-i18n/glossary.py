# Provenance: finds the Labs glossary terms (data/glossary, CamCraftLabs#593) in an English segment and checks that the translation uses a glossary word; our own code (CamCraftLabs#768).
"""A term is enforced when the glossary gives a word from a native review, a book, a termbase or a project catalogue
with the confidence `high` or `medium` (or `keep-english`). `low` and `app UI string` rows are hints only."""

from __future__ import annotations

import importlib
import os
import re
import sys
import unicodedata
from dataclasses import dataclass, field

from inflect import inflected

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
SOLID = {'high', 'medium', 'confirmed', 'reviewer-term', 'keep-english'}
NO_SPACES = {'zh-CN', 'zh-TW', 'ja', 'th', 'lo'}  # languages whose words are compared whole


@dataclass
class Entry:
    term: str
    meaning: str
    words: list[str] = field(default_factory=list)   # a translation must use one of these
    hints: list[str] = field(default_factory=list)   # weaker rows: shown to the translator, not enforced
    notes: list[str] = field(default_factory=list)


def _tools():
    """The glossary scripts of this repository (one reader of the files, not two)."""
    folder = os.path.join(REPO, 'scripts', 'glossary')
    if folder not in sys.path:
        sys.path.insert(0, folder)
    return importlib.import_module('termbase'), importlib.import_module('camcraft_terms')


def words_of(cell: str) -> list[str]:
    """`a; b (note)` -> [a, b]."""
    out = []
    for w in re.split(r'[;；/、]| or ', cell):
        w = re.sub(r'\s*[（(].*?[)）]', '', w).strip()
        if w and w not in out:
            out.append(w)
    return out


def plain(s: str) -> str:
    """Casefolded and without accents: an inflection can change a vowel (Span, Späne)."""
    return ''.join(c for c in unicodedata.normalize('NFKD', s.casefold()) if not unicodedata.combining(c))


def uses(text: str, word: str, lang: str) -> bool:
    """The word is in the text; in inflected languages the stem of each of its parts is, or a form with another stem."""
    if lang in NO_SPACES:
        return word.casefold() in text.casefold()
    low = plain(text)
    parts = [p for p in re.split(r"[\s'’-]+", word) if len(plain(p)) > 2] or [word]
    return all(_stem(plain(p)) in low or inflected(text, p, lang) for p in parts)


def _stem(p: str) -> str:
    return p[:len(p) if len(p) <= 4 else max(4, len(p) - 2)]


class Glossary:
    def __init__(self, folder: str, lang: str, skip: frozenset[str] = frozenset()):
        """`skip`: origins of rows to leave out (`camcraft` for another project's docs)."""
        termbase, ct = _tools()
        if lang not in termbase.languages(folder):
            raise ValueError('the glossary has no language %s' % lang)
        self.lang, self._ct = lang, ct
        self._terms, _ = ct.compile_terms(folder)
        canonical = termbase.meanings(folder)
        self.entries: dict[str, Entry] = {}
        for r in termbase.language_rows(folder, lang):
            if r['origin'] in skip:
                continue
            e = self.entries.setdefault(r['term'], Entry(r['term'], canonical.get(r['term'], r['meaning'])))
            found = words_of(r['native_term'])
            into = e.words if r['confidence'] in SOLID else e.hints
            into += [w for w in found if w not in into]
            if found and r['confidence'] in SOLID and 'sense' in r['note']:
                e.notes.append('%s: %s' % (found[0], r['note']))

    def find(self, text: str) -> list[str]:
        """The terms in a text, each once, in order."""
        return list(dict.fromkeys(t for t, _, _ in self._ct.find_terms(text, self._terms)))

    def enforced(self, text: str) -> list[str]:
        return [t for t in self.find(text) if t in self.entries and self.entries[t].words]

    def violations(self, source: str, target: str, other_sense: list[str]) -> list[str]:
        """Enforced terms of the source with no glossary word in the target. `source` and `target` have no code."""
        return [t for t in self.enforced(source)
                if t not in other_sense and not any(uses(target, w, self.lang) for w in self.entries[t].words)]

    def card(self, term: str) -> dict:
        """What the translator reads about a term."""
        e = self.entries[term]
        out: dict = {'term': term, 'meaning': e.meaning}
        if e.words:
            out['use'] = e.words
        elif e.hints:
            out['hint'] = e.hints
        if e.notes:
            out['notes'] = e.notes[:4]
        return out
