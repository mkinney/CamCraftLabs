# Provenance: writes the segments that still need a translation as job files and takes checked answers into the memory; our own code (CamCraftLabs#768).
"""The tool calls no model. A job file holds all that a translator needs; a person, an agent or a batch API answers it.

`<jobs>/<lang>/<NN>.json`          the job: rules, glossary cards, segments with tokens for code, links and labels
`<jobs>/<lang>/<NN>.answer.json`   the answer: [{"id": ..., "text": ..., "other_sense": [terms]}]
"""

from __future__ import annotations

import json
import os
import re

import checks
import segment
from glossary import Glossary
from memory import Memory, key
from pages import NOTICE, page_id
from protect import has_words, hide, link_errors, restore, token_errors
from report import TAGS

RULES = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'rules.md')
LANG_RULES = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'rules.d')  # <lang>.md: more rules for one language


def walk(pages: dict[str, str], extra: tuple[str, ...] = (NOTICE,)):
    """(page path, heading above, Seg) for each segment of each page; first the texts that the build adds (`extra`)."""
    for text in extra:
        yield next(iter(pages)), '', segment.Seg('paragraph', text)
    for path, text in pages.items():
        heading = ''
        for s in segment.segments(text):
            if s.kind == 'heading':
                heading = s.text
            yield path, heading, s


def usable(record: dict | None, kinds: list[str]) -> bool:
    """False when there is no record, or when its text cannot stand in a place that the pages have now.

    A reviewed record is never opened again: `check` reports its page, and a person corrects it."""
    return record is not None and (record['reviewed'] == 'yes' or not checks.kind_errors(record['text'], kinds))


def pending(pages: dict[str, str], memory: Memory, ui: dict[str, str],
            extra: tuple[str, ...] = (NOTICE,)) -> list[dict]:
    """The segments with words and no usable record, each once with all its kinds."""
    out, seen = [], set()
    kinds: dict[str, list[str]] = {}
    for _, _, s in walk(pages, extra):
        have = kinds.setdefault(key(s.text), [])
        if s.kind not in have:
            have.append(s.kind)
    english = {label: label for label in ui}
    for path, heading, s in walk(pages, extra):
        h = key(s.text)
        if h in seen or usable(memory.records.get(h), kinds[h]):
            continue
        seen.add(h)
        hidden, spans = hide(s.text, ui)
        if has_words(hidden):
            out.append({'id': h, 'page': path, 'under': heading, 'kinds': kinds[h], 'text': hidden, 'spans': spans,
                        'stored': hide(s.text, english)[1]})
    return out


def batches(todo: list[dict], words: int) -> list[list[dict]]:
    """Groups of about `words` words; a page's segments stay together and in order."""
    out: list[list[dict]] = []
    size = 0
    for s in todo:
        n = len(s['text'].split())
        if not out or size + n > words:
            out.append([])
            size = 0
        out[-1].append(s)
        size += n
    return out


def rules(lang: str) -> list[str]:
    """The rules for each language, then the word decisions of `lang`: of its native readers, or of the reads of its pages.

    `pt` alone is an error: pt-BR and pt-PT each have a file, and a run that took neither would lose its decisions.
    So is `no`: its file has the name of its pages, nb."""
    if not os.path.exists(os.path.join(LANG_RULES, lang + '.md')):
        several = sorted(n[:-3] for n in os.listdir(LANG_RULES) if n.endswith('.md')
                         and (n.startswith(lang + '-') or TAGS.get(n[:-3]) == lang))
        if several:
            raise ValueError('%s has rules for %s: name one with --rules' % (lang, ' and '.join(several)))
    out = []
    for path in (RULES, os.path.join(LANG_RULES, lang + '.md')):
        if path == RULES or os.path.exists(path):
            with open(path, encoding='utf-8') as fh:
                out += [line.rstrip('\n') for line in fh if line.strip() and not line.startswith('<!--')]
    return out


def write(folder: str, lang: str, todo: list[dict], glossary: Glossary, words: int, variant: str = '') -> list[str]:
    own = rules(variant or lang)  # before the folder is made: an error leaves nothing
    target = os.path.join(folder, lang)
    os.makedirs(target, exist_ok=True)
    old = [n for n in os.listdir(target) if re.fullmatch(r'\d+(\.answer)?\.json', n)]
    if old:
        raise ValueError('%s has job files already; give each round a new --jobs folder' % target)
    names = []
    for n, batch in enumerate(batches(todo, words), 1):
        terms = list(dict.fromkeys(t for s in batch for t in glossary.find(s['text']) if t in glossary.entries))
        cards = [c for c in map(glossary.card, terms) if 'use' in c or 'hint' in c]
        job = {'language': lang, 'rules': own, 'glossary': cards, 'segments': [
            {'id': s['id'], 'page': s['page'], 'under': s['under'], 'kind': ', '.join(s['kinds']), 'text': s['text'],
             'spans': {'⟦%d⟧' % (i + 1): v for i, v in enumerate(s['spans'])},
             'terms': glossary.enforced(s['text']),
             **({'before': s['before']} if 'before' in s else {})} for s in batch]}
        name = os.path.join(target, '%02d.json' % n)
        with open(name, 'w', encoding='utf-8', newline='\n') as fh:
            json.dump(job, fh, ensure_ascii=False, indent=1)
            fh.write('\n')
        names.append(name)
    return names


def judge(todo: dict[str, dict], answer: dict, source: str, glossary: Glossary) -> tuple[str, list[str], list[str]]:
    """(text with its spans back, errors that refuse it, glossary violations) for one answer.

    The text has its app labels in English: `build` writes what the app shows on that day."""
    s, text = todo[answer['id']], answer['text']
    errors = token_errors(text, len(s['spans'])) or link_errors(text, s['spans'])
    if errors:
        return '', errors, []
    other = answer.get('other_sense', [])
    unknown = [t for t in other if t not in glossary.enforced(s['text'])]
    if unknown:
        errors.append('other_sense names terms that the segment does not have: ' + ', '.join(unknown))
    full = restore(text, s['stored'])
    errors += checks.text_errors(source, full, *s['kinds'])
    return full, errors, glossary.violations(*checks.without_kept_labels(s['text'], text), other)


def _is_row(r) -> bool:
    if not isinstance(r, dict) or not isinstance(r.get('id'), str) or not isinstance(r.get('text'), str):
        return False
    other = r.get('other_sense', [])
    return isinstance(other, list) and all(isinstance(t, str) for t in other)


def read_answer(path: str) -> list[dict]:
    """The rows of an answer file. A wrong shape is an error here, before a row is judged or stored."""
    def unique_fields(pairs):
        row = {}
        for field, value in pairs:
            if field in row:
                raise ValueError('%s: duplicate answer field %r' % (path, field))
            row[field] = value
        return row

    try:
        with open(path, encoding='utf-8') as fh:
            rows = json.load(fh, object_pairs_hook=unique_fields)
    except RecursionError as e:
        raise ValueError('%s: answer JSON is nested too deeply' % path) from e
    except json.JSONDecodeError as e:
        raise ValueError('%s: invalid answer JSON at line %d column %d: %s' %
                         (path, e.lineno, e.colno, e.msg)) from e
    except UnicodeDecodeError as e:
        raise ValueError('%s: answer file is not valid UTF-8' % path) from e
    if not isinstance(rows, list):
        raise ValueError('%s: the answer is not a list of {"id", "text", "other_sense"}' % path)
    for n, r in enumerate(rows, 1):
        if isinstance(r, dict):
            unknown = sorted(set(r) - {'id', 'text', 'other_sense'})
            if unknown:
                raise ValueError('%s: row %d: unknown answer fields: %s' % (path, n, ', '.join(map(repr, unknown))))
        if not _is_row(r):
            raise ValueError('%s: row %d is not {"id": text, "text": text, "other_sense": [texts]}' % (path, n))
        for field in ('id', 'text', 'other_sense'):
            values = r.get(field, []) if field == 'other_sense' else [r[field]]
            if any(re.search(r'[\ud800-\udfff]', value) for value in values):
                raise ValueError('%s: row %d field %s has a lone surrogate' % (path, n, field))
    return rows


def take(folder: str, lang: str, pages: dict[str, str], ui: dict[str, str], memory: Memory, glossary: Glossary,
         model: str, date: str, store: bool, extra: tuple[str, ...] = (NOTICE,)) -> tuple[int, list[str], list[str]]:
    """Reads every answer of a language: (accepted, refusals, glossary violations); `store` puts them in the memory."""
    todo = {s['id']: s for s in pending(pages, memory, ui, extra)}
    sources = {key(s.text): s.text for _, _, s in walk(pages, extra)}
    target = os.path.join(folder, lang)
    good, refused, wrong, seen = 0, [], [], set()
    for name in sorted(os.listdir(target)):
        if not re.fullmatch(r'\d+\.answer\.json', name):
            continue
        for row in read_answer(os.path.join(target, name)):
            label = '%s %s' % (name.split('.')[0], row['id'])
            if row['id'] not in todo or row['id'] in seen:
                refused.append('%s: no open segment has this id, or it is answered twice' % label)
                continue
            seen.add(row['id'])
            full, errors, violations = judge(todo, row, sources[row['id']], glossary)
            if errors:
                refused += ['%s: %s' % (label, e) for e in errors]
                continue
            wrong += ['%s: "%s" needs one of %s' % (label, t, glossary.entries[t].words) for t in violations]
            good += 1
            if store:
                memory.put(page_id(todo[row['id']]['page']), sources[row['id']], full, model, date,
                           row.get('other_sense', []))
    missing = [h for h in todo if h not in seen]
    if missing:
        refused.append('%d segments have no answer yet: %s%s' % (len(missing), ' '.join(missing[:5]),
                                                                ' ...' if len(missing) > 5 else ''))
    if store:
        memory.save([key(s.text) for _, _, s in walk(pages, extra)])
    return good, refused, wrong
