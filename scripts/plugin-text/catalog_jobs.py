#!/usr/bin/env python3
# Provenance: job files for the translation of a text catalog, and the checked answers into locales/; our own code (CamCraftLabs#1106).
"""Translate the text catalogs of a crate (`crates/<crate>/locales/<tag>/*.json`).

The tool calls no model. A person, an agent or a batch API answers the job files.

  cargo run -q -p machinability --example machinability_texts > texts.json
  catalog_jobs.py jobs  --texts texts.json --crate machinability --lang nl --jobs DIR
  catalog_jobs.py take  --texts texts.json --crate machinability --lang nl --jobs DIR
  catalog_jobs.py check --texts texts.json --crate machinability --lang nl

`DIR/<lang>/<NN>.json` is a job, `DIR/<lang>/<NN>.answer.json` its answer: `{id: text}`, or
`{id: {"text": text, "other_sense": [terms]}}`. `take` keeps the good answers, names the others,
and writes `DIR/<lang>.again.json` for the `--again` of the next round.
An id in the `_reviewed` list of a locale file has been read by a native speaker: no job has it and
`take` never replaces it.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools' / 'docs-i18n'))

import checks  # noqa: E402
from glossary import Glossary  # noqa: E402

NOTE = ('Not reviewed by a native speaker. Shop terms follow data/glossary; corrections are welcome as a '
        'CamCraftLabs issue. An id in _reviewed was read by a native speaker.')
# The languages whose catalogs hold `x.few` and `x.many` beside `x.one` and `x.other`: the same
# set as `findings::plural::has_forms` (CamCraftLabs#1106).
FORM_LANGS = ('cs', 'pl', 'ru', 'uk')
PLACEHOLDER = re.compile(r'\{(\w+)\}')
STRING = r'"(?:[^"\\]|\\.)*"'
ENTRY = re.compile(rf'^\s*\(({STRING}),\s*({STRING})\),\s*$')
TAG = re.compile(r'</?[A-Za-z][^<>]*>')


def part(text_id: str) -> str:
    """The locale file that holds an id: small files, so that two changes seldom meet."""
    if text_id.startswith('machinability.rule.MACH-'):
        return 'rules_a_to_h' if text_id[len('machinability.rule.MACH-')] <= 'H' else 'rules_i_to_z'
    if text_id.startswith(('worksheet.', 'machinability.worksheet.')):
        return 'worksheet'  # the Make it page (CamCraftLabs#1295)
    if text_id.startswith('machinability.'):
        return 'tables'
    return 'a_to_f' if text_id[0] <= 'f' else 'g_to_r' if text_id[0] <= 'r' else 's_to_z'


def numbered(text: str) -> str:
    """Each placeholder as a number of its own, so that the number check sees the unit after it."""
    names = sorted(set(PLACEHOLDER.findall(text)))
    return PLACEHOLDER.sub(lambda m: '9%s1' % str(names.index(m.group(1))).zfill(3), text)


def errors(english: str, text: str) -> list[str]:
    """What refuses a translation; an empty list is a pass. The meaning needs a reader."""
    if not text.strip():
        return ['empty translation']
    out = []
    if text.count('\n') != english.count('\n') or '\r' in text:
        out.append('line breaks')
    if (text[0] == ' ', text[-1] == ' ') != (english[0] == ' ', english[-1] == ' '):
        out.append('space at an end')
    names = Counter(PLACEHOLDER.findall(english)), Counter(PLACEHOLDER.findall(text))
    out += checks.diff('placeholders', *names)
    if text.count('{') != english.count('{') or text.count('}') != english.count('}'):
        out.append('a brace that is no placeholder')
    if names[0] == names[1]:
        # `45 deg` may become `45°`: the word for degrees is the language's own.
        own = text if '°' in english else re.sub(r'\s?°(?![CF])', ' ', text)
        a, b = numbered(english), numbered(own)
        out += checks.diff('numbers', checks.numbers(a), checks.numbers(b))
        out += checks.diff('names', Counter(checks.NAME.findall(a)), Counter(checks.NAME.findall(b)))
    for what, pattern in (('code', r'`[^`]*`'), ('tags', TAG.pattern), ('rule ids', r'MACH-[A-Z0-9-]*[A-Z0-9]')):
        out += checks.diff(what, Counter(re.findall(pattern, english)), Counter(re.findall(pattern, text)))
    return out


def english_of(text_id: str, lang: str, texts: dict[str, str]) -> str | None:
    """The English text to translate: the id's own, or the pair's other text for a few/many id
    of a language whose counts need them (CamCraftLabs#1106), None when the id has no English."""
    if text_id in texts:
        return texts[text_id]
    if lang not in FORM_LANGS:
        return None
    base, _, suffix = text_id.rpartition('.')
    if suffix in ('few', 'many') and base + '.one' in texts and base + '.other' in texts:
        return texts[base + '.other']
    return None


def derived_ids(texts: dict[str, str], lang: str) -> list[str]:
    """The `x.few` and `x.many` ids that a language of FORM_LANGS holds beside every counted
    English pair (CamCraftLabs#1106)."""
    if lang not in FORM_LANGS:
        return []
    out, seen = [], set()
    for i in texts:
        base, _, suffix = i.rpartition('.')
        if suffix in ('one', 'other') and base + '.one' in texts and base + '.other' in texts:
            for form in ('few', 'many'):
                d = '%s.%s' % (base, form)
                if d not in seen:
                    seen.add(d)
                    out.append(d)
    return out


def places(crate: str) -> dict[str, str]:
    """The comment above each text of the crate's English catalog: where it is shown, what its values are."""
    folder = ROOT / 'crates' / crate / 'src' / 'text'
    out, note, fresh = {}, [], True
    for path in [folder / 'en.rs', *sorted((folder / 'en').glob('*.rs'))]:
        for line in path.read_text(encoding='utf-8').splitlines():
            entry = ENTRY.match(line)
            if entry:
                out[json.loads(entry.group(1))] = ' '.join(note)
                fresh = True
            elif line.strip().startswith('// '):
                note = ([] if fresh else note) + [line.strip()[3:]]
                fresh = False
            elif not line.strip().startswith('//'):
                note = []
    return out


FIELDS = {'title': 'the title of a finding', 'why': 'why it matters, in a finding',
          'fix': 'a suggested change of the part or the process', 'trade_off': 'what that change costs',
          'name': 'a name in a list', 'group': 'a heading in the list of materials', 'note': 'a note on a material',
          'bend_note': 'a note on bending', 'material': 'the material word in a sentence', 'like': 'how it looks',
          'use': 'typical use', 'work': 'how it is made', 'does': 'what the process does', 'not_for': 'what it is not for'}


def where(text_id: str, texts: dict[str, str], notes: dict[str, str]) -> str:
    if not text_id.startswith('machinability.'):
        return notes.get(text_id, '')
    out = 'data file: ' + FIELDS.get(text_id.rsplit('.', 1)[-1], text_id)
    rule = re.match(r'machinability\.rule\.[A-Z0-9-]+', text_id)
    return out + (', of the rule "%s"' % texts.get(rule.group(0) + '.title', '') if rule else '')


def limit(text_id: str) -> str:
    """The most that the place of a plugin text can show (tests/translations.rs of the plugin)."""
    kind, last = text_id.split('.', 1)[0], text_id.rsplit('.', 1)[-1]
    if kind == 'entry':
        return {'title': '80 bytes', 'text': '160 bytes, one sentence or more with a full stop at the end'}.get(last, '')
    return {'button': '44 characters, better 24', 'ribbon': '20 characters, no hyphen',
            'status': '120 characters, or the length of the English when that is longer',
            'plugin': '240 characters'}.get(kind, '')


LABEL = re.compile(r'button\.|ribbon\.|panel\.tab\.|entry\..*\.title$')


def labels(texts: dict[str, str]) -> list[str]:
    """The buttons and commands of a plugin that a text can name, longest first. The panel shows them in
    English in every language, so a translated text names them in English too (CamCraftLabs#1533)."""
    found = {en for i, en in texts.items() if LABEL.match(i) and (' ' in en or en == 'Settings')}
    return sorted(found, key=lambda name: (-len(name), name))


def label_errors(text_id: str, english: str, text: str, names: list[str]) -> list[str]:
    """A text that tells the user to press a button names it as the panel shows it. `page.settings` is a
    heading of the saved report and names no button."""
    out = []
    for name in names:
        if not LABEL.match(text_id) and text_id != 'page.settings' and name in english:
            english = english.replace(name, ' ')
            if name.casefold() not in text.casefold():
                out.append('does not name "%s" by its English label' % name)
    return out


def read(folder: Path) -> dict[str, dict]:
    """The locale files of a language by name, `{}` when there is none yet."""
    if not folder.is_dir():
        return {}
    return {p.stem: json.loads(p.read_text(encoding='utf-8')) for p in sorted(folder.glob('*.json'))}


def texts_of(files: dict[str, dict]) -> dict[str, str]:
    return {k: v for f in files.values() for k, v in f.items() if not k.startswith('_')}


def reviewed(files: dict[str, dict]) -> set[str]:
    return {i for f in files.values() for i in f.get('_reviewed', [])}


def save(folder: Path, texts: dict[str, str], done: set[str]) -> None:
    """Writes the locale files of a language. The `_note` of a file stays while no text of it
    changed (CamCraftLabs#1690): a file written again with the same texts keeps its review mark,
    and a file that gains or changes a text carries the "Not reviewed" note again."""
    folder.mkdir(parents=True, exist_ok=True)
    parts: dict[str, dict[str, str]] = {}
    for text_id in sorted(texts):
        parts.setdefault(part(text_id), {})[text_id] = texts[text_id]
    for name, rows in parts.items():
        own = sorted(done & set(rows))
        path = folder / (name + '.json')
        old = json.loads(path.read_text(encoding='utf-8')) if path.is_file() else {}
        kept = {k: v for k, v in old.items() if not k.startswith('_')}
        note = old.get('_note', NOTE) if kept == rows else NOTE
        body = {'_note': note, **({'_reviewed': own} if own else {}), **rows}
        with open(path, 'w', encoding='utf-8', newline='\n') as fh:
            fh.write(json.dumps(body, ensure_ascii=False, indent=2) + '\n')


def write_jobs(folder: Path, lang: str, todo: list[str], texts: dict[str, str], notes: dict[str, str],
               old: dict[str, str], glossary: Glossary, size: int, why: dict[str, str], plugin: bool = False) -> int:
    target = folder / lang
    if target.is_dir() and any(target.iterdir()):
        raise SystemExit('%s has files already; give each round a new --jobs folder' % target)
    target.mkdir(parents=True, exist_ok=True)
    rules = [line for line in (Path(__file__).parent / 'catalog_rules.md').read_text(encoding='utf-8').splitlines()
             if line.strip() and not line.startswith('<!--')]
    words = word_list(lang)
    count = 0
    for at in range(0, len(todo), size):
        batch = todo[at:at + size]
        terms = list(dict.fromkeys(t for i in batch for t in glossary.find(english_of(i, lang, texts) or '')
                                   if t in glossary.entries))
        cards = [c for c in map(glossary.card, terms) if 'use' in c or 'hint' in c]
        rows = []
        for i in batch:
            en = english_of(i, lang, texts) or ''
            base, _, suffix = i.rpartition('.')
            at_row = where(i, texts, notes)
            if i not in texts:
                at_row = 'the %s form of `%s.other` of a language whose counts need it' % (suffix, base)
            rows.append({'id': i, 'english': en, 'where': at_row,
                         'terms': glossary.enforced(en), **({'limit': limit(i)} if plugin and limit(i) else {}),
                         **({'before': old[i]} if i in old else {}), **({'wrong': why[i]} if i in why else {})})
        count += 1
        named = [en for en in labels(texts) if any(en in (english_of(i, lang, texts) or '') and not LABEL.match(i)
                                                   for i in batch)]
        job = {'language': lang, 'rules': rules, 'words': words, 'labels': named, 'glossary': cards, 'texts': rows}
        (target / ('%02d.json' % count)).write_text(json.dumps(job, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
    return count


def word_list(lang: str) -> dict[str, str]:
    """words/<lang>.json: one word for one thing, so that the jobs of a language agree with each other."""
    path = Path(__file__).parent / 'words' / (lang + '.json')
    data = json.loads(path.read_text(encoding='utf-8')) if path.is_file() else {}
    return {k: v for k, v in data.items() if not k.startswith('_')}


def answers(folder: Path) -> dict[str, dict]:
    """Every answer of a language as {id: {text, other_sense}}."""
    out: dict[str, dict] = {}
    for path in sorted(folder.glob('*.answer.json')):
        data = json.loads(path.read_text(encoding='utf-8'))
        if not isinstance(data, dict):
            raise SystemExit('%s: the answer is not {id: text}' % path.name)
        for text_id, row in data.items():
            row = {'text': row} if isinstance(row, str) else row
            if not isinstance(row, dict) or not isinstance(row.get('text'), str) or text_id in out:
                raise SystemExit('%s: %s is no text, or is answered twice' % (path.name, text_id))
            out[text_id] = {'text': row['text'], 'other_sense': row.get('other_sense', [])}
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('command', choices=('jobs', 'take', 'check'))
    ap.add_argument('--texts', type=Path, required=True, help='the English, from the example `..._texts` of the crate')
    ap.add_argument('--crate', required=True)
    ap.add_argument('--lang', required=True)
    ap.add_argument('--jobs', type=Path)
    ap.add_argument('--size', type=int, default=60)
    ap.add_argument('--again', type=Path, help='{id: what is wrong}: ids to translate again though they have a text')
    ap.add_argument('--locales', type=Path, help='default: crates/<crate>/locales')
    args = ap.parse_args(argv)
    if args.command != 'check' and args.jobs is None:
        ap.error('--jobs is needed')
    texts = {r['id']: r['english'] for r in json.loads(args.texts.read_text(encoding='utf-8'))}
    folder = (args.locales or ROOT / 'crates' / args.crate / 'locales') / args.lang
    files = read(folder)
    have, done = texts_of(files), reviewed(files)
    glossary = Glossary(str(ROOT / 'data' / 'glossary'), args.lang)
    if args.command == 'jobs':
        again = json.loads(args.again.read_text(encoding='utf-8')) if args.again else {}
        todo = [i for i in texts if (i not in have or i in again) and i not in done]
        todo += [d for d in derived_ids(texts, args.lang) if d not in have and d not in todo]
        n = write_jobs(args.jobs, args.lang, todo, texts, places(args.crate), have, glossary, args.size, again,
                       args.crate.endswith('-plugin'))
        print('%d texts in %d jobs' % (len(todo), n))
        return 0
    given = answers(args.jobs / args.lang) if args.command == 'take' else {i: {'text': t, 'other_sense': []}
                                                                         for i, t in have.items()}
    words = word_list(args.lang)
    bad = 0
    reasons: dict[str, str] = {}
    for text_id, row in given.items():
        en = english_of(text_id, args.lang, texts)
        if en is None or (args.command == 'take' and text_id in done):
            wrong = ['not an English id' if en is None else 'reviewed: not replaced']
        else:
            wrong = errors(en, row['text'])
        for w in wrong:
            print('REFUSED %s: %s' % (text_id, w))
            reasons[text_id] = '%s [%s]' % (row['text'], w)
        bad += bool(wrong)
        if wrong or args.command == 'check':
            continue
        for term in glossary.violations(en, row['text'], row['other_sense']):
            if any(re.search(r'\b%s\b' % re.escape(term), k) for k in words):
                continue  # words/<lang>.json names the word for this thing
            print('GLOSSARY %s: "%s" needs one of %s' % (text_id, term, glossary.entries[term].words))
        have[text_id] = row['text']
    names = labels(texts)
    for text_id in [i for i in texts if i in have]:
        for w in label_errors(text_id, texts[text_id], have[text_id], names):
            print('REFUSED %s: %s' % (text_id, w))
            reasons[text_id] = '%s [%s]' % (have.get(text_id, ''), w)
            bad += 1
            if args.command == 'take' and text_id not in done:
                have.pop(text_id, None)
    if args.command == 'take':
        (args.jobs / (args.lang + '.again.json')).write_text(
            json.dumps(reasons, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
        derived = set(derived_ids(texts, args.lang))
        save(folder, {i: t for i, t in have.items() if i in texts or i in derived}, done)
    missing = [i for i in texts if i not in have]
    lack = [d for d in derived_ids(texts, args.lang) if d not in have]
    for d in lack:
        print('MISSING %s: no few/many form of a counted pair' % d)
    print('%s: %d of %d texts, %d refused, %d reviewed' % (args.lang, len(texts) - len(missing), len(texts), bad, len(done)))
    return 1 if bad or missing or lack else 0


if __name__ == '__main__':
    raise SystemExit(main())
