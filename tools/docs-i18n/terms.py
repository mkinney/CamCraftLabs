# Provenance: lists the segments that use a glossary term, after its glossary row was corrected; our own code (CamCraftLabs#1108).
from __future__ import annotations

import checks
from glossary import Glossary
from jobs import walk
from memory import Memory, key
from protect import hide


def segments(term: str, pages: dict[str, str], memory: Memory, ui: dict[str, str], glossary: Glossary,
             extra: tuple[str, ...]) -> list[tuple[str, list[str], str, str]]:
    """(id, its pages, state, text of now or the English text) for each segment whose English text has the term."""
    if term not in glossary.entries:
        raise ValueError('the glossary has no term "%s" for %s' % (term, glossary.lang))
    out: dict[str, tuple[str, list[str], str, str]] = {}
    for path, _, s in walk(pages, extra):
        h = key(s.text)
        if h in out:
            if path not in out[h][1]:
                out[h][1].append(path)
            continue
        hidden, _ = hide(s.text, ui)
        if term not in glossary.find(hidden):
            continue
        r = memory.records.get(h)
        out[h] = (h, [path], _state(term, hidden, r, glossary), r['text'] if r else s.text)
    return list(out.values())


def _state(term: str, hidden: str, record: dict | None, glossary: Glossary) -> str:
    if record is None:
        return 'not translated'
    english, native = checks.without_kept_labels(hidden, record['text'])
    if term in record['other_sense']:
        state = 'another sense'
    elif term not in glossary.find(english):
        state = 'only in a label'
    elif term in glossary.violations(english, checks.drop_spans(native), []):
        state = 'no glossary word'
    else:
        state = 'glossary word' if glossary.entries[term].words else 'term not enforced'
    return state + (', reviewed' if record['reviewed'] == 'yes' else '')
