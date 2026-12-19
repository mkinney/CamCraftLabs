# Provenance: finds the shop terms of the Labs glossary in a docs segment and checks that the translation uses the glossary's word; our own code (CamCraftLabs#768, glossary CamCraftLabs#593).
# Library for docs_i18n.py. Standard library only.
import os
import re
import sys
import unicodedata

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'glossary'))
import camcraft_terms  # noqa: E402
import termbase  # noqa: E402

from keep import prose  # noqa: E402

SETTLED = ('confirmed', 'reviewer-term', 'keep-english')
USABLE = ('high', 'medium', 'keep-english', 'app UI string')


def split_cell(cell):
    """The words of a glossary cell: `a; b`, `a / b` and `a (regional)` name more than one, or add a remark."""
    plain = re.sub(r'\s*[(（][^)）]*[)）]', '', cell or '')
    return [w.strip() for w in re.split(r'[;；、]| / | or ', plain) if w.strip()]


def accepted(rows):
    """The words the glossary allows for one term, best first. A native review settles the term alone."""
    review = [r for r in rows if r['origin'] == 'native-review']
    if review:
        rows = [r for r in review if r['confidence'] in SETTLED]
    else:
        rows = [r for r in rows if r['confidence'] in USABLE]
    out = []
    for r in rows:
        out.extend(w for w in split_cell(r['native_term']) if w not in out)
    return out


def fold(s):
    s = unicodedata.normalize('NFKD', s.casefold())
    return ''.join(c for c in s if unicodedata.category(c) != 'Mn')


def stem(word):
    """The part of a word that an ending leaves: a rough cut, the same for each language."""
    return word[:-3] if len(word) >= 8 else word[:-2] if len(word) >= 6 else word[:-1] if len(word) >= 4 else word


def uses(text, native):
    """True when `text` has `native`, also inflected or inside a compound word."""
    text, words = fold(text), re.findall(r'\w+', fold(native))
    if not native.isascii() and re.search(r'[\u3040-\u30ff\u4e00-\u9fff]', native):
        return ''.join(words) in re.sub(r'\s', '', text)
    long = [w for w in words if len(w) > 3] or words
    return bool(long) and all(stem(w) in text for w in long)


def without_labels(source, text):
    """`source` without the bold UI labels that `text` keeps in English: the app shows them so until it has the language."""
    for label in re.findall(r'\*\*[^*]+\*\*', source):
        if label in text:
            source = source.replace(label, ' ' * len(label), 1)
    return source


class Glossary:
    def __init__(self, folder, lang):
        if lang not in termbase.languages(folder):
            raise ValueError('the glossary has no language %s; it has: %s' % (lang, ' '.join(termbase.languages(folder))))
        rows = {}
        for r in termbase.language_rows(folder, lang):
            rows.setdefault(r['term'], []).append(r)
        self.words = {term: accepted(found) for term, found in rows.items()}
        self.patterns, self.meta = camcraft_terms.compile_terms(folder)

    def terms(self, source):
        """The glossary terms in a segment, outside code, links and numbers, in reading order."""
        return list(dict.fromkeys(t for t, _, _ in camcraft_terms.find_terms(prose(source), self.patterns)))

    def hints(self, source):
        """What a translator needs for a segment: the meaning and the words for each term that has one."""
        return [{'term': t, 'meaning': self.meta[t]['meaning'], 'use': self.words[t][:4]}
                for t in self.terms(source) if self.words.get(t)]

    def violations(self, source, text, other_sense=()):
        """Terms of `source` whose glossary word is not in `text`. `other_sense` names terms used in another sense here."""
        out = []
        for t in self.terms(without_labels(source, text)):
            words = self.words.get(t)
            if t.isupper() and re.search(r'(?<![A-Za-z])%s(?![A-Za-z])' % re.escape(t), text):
                continue  # an acronym that stays, such as WCS
            related = self.words.get(t[:-3] if t.endswith('ing') else t + 'ing') or []  # finish, finishing
            if words and t not in other_sense and not any(uses(text, w) for w in words + related):
                out.append('%s: the glossary has %s' % (t, ', '.join(words[:4])))
        return out
