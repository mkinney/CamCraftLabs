# Provenance: finds the old English text and the old translation of a segment whose English changed; our own code, the idea from scripts/docs-i18n of CamCraftLabs#771 (CamCraftLabs#806).
"""The memory keeps the record of a text that no page has any more. When a segment has no translation, the most similar
of these records is most likely the text that stood there before, and the translator sees it as `before` in the job.
"""

from __future__ import annotations

import re
from difflib import SequenceMatcher

from jobs import walk
from memory import Memory, key
from pages import page_id
from protect import TOKEN, hide, restore

ALIKE = 0.6  # the least share of equal words; below it the old text is another text


def _words(text: str) -> list[str]:
    return re.findall(r'\w+|[^\w\s]', text)


def _likeness(a: list[str], b: list[str]) -> float:
    """By words, and without `autojunk`: it drops the frequent letters or words of a long text and finds nothing."""
    m = SequenceMatcher(None, a, b, autojunk=False)
    return m.ratio() if m.real_quick_ratio() >= ALIKE and m.quick_ratio() >= ALIKE else 0.0


def same_tokens(text: str, spans: list[str]) -> str:
    """`text` with the token of the new segment for each code, link or label that the new segment has too.

    Any other one stays readable: it is gone from the English, so it must not come back."""
    labels = {s[2:-2]: s[2:-2] for s in spans if s.startswith('**')}
    hidden, old = hide(text, labels)
    free = {i: s for i, s in enumerate(spans, 1)}

    def one(m: re.Match) -> str:
        span = old[int(m.group(1)) - 1]
        n = next((i for i, s in free.items() if s == span), None)
        if n is None:
            return span
        del free[n]
        return '⟦%d⟧' % n

    return TOKEN.sub(one, hidden)


def add_before(todo: list[dict], pages: dict[str, str], memory: Memory, extra: tuple[str, ...]) -> None:
    """Gives each open segment its `before`: {source, text, reviewed}, where there is one.

    Only records of the pages of this run count: a page that is not read here may still use its own."""
    used = {key(s.text) for _, _, s in walk(pages, extra)}
    homes = {page_id(p) + '.jsonl' for p in pages}
    old = [(h, r, _words(r['source'])) for h, r in memory.records.items() if h not in used and memory.home[h] in homes]
    for s in todo:
        if s['id'] in memory.records:
            continue  # the English is the same; its translation does not fit a new place
        new, home = _words(restore(s['text'], s['stored'])), page_id(s['page']) + '.jsonl'
        # of equal ones the record of the same page, then the newest
        best = max(((_likeness(new, words), memory.home[h] == home, r['date'], h) for h, r, words in old), default=None)
        if best and best[0] >= ALIKE:
            r = memory.records[best[3]]
            s['before'] = {'source': same_tokens(r['source'], s['stored']), 'text': same_tokens(r['text'], s['stored']),
                           'reviewed': r['reviewed']}
