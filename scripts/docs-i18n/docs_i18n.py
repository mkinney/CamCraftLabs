# Provenance: the docs translation pipeline: English Markdown pages to segments, a checked translation memory, and translated pages; our own code (CamCraftLabs#768).
# Standard library only; run with python3 -I. --docs is a CamCraft checkout. Guide: docs/docs-i18n.md
#   docs_i18n.py status --docs ../Camcraft --lang de
#   docs_i18n.py export --docs ../Camcraft --lang de --page docs/user-guide/work-origin.md --out todo.jsonl
#   docs_i18n.py import --docs ../Camcraft --lang de --model <model id> --date 2026-12-19 done.jsonl
#   docs_i18n.py check  --docs ../Camcraft --lang de
#   docs_i18n.py render --docs ../Camcraft --lang de --out ../Camcraft
import argparse
import datetime
import difflib
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import keep  # noqa: E402
import mdpage  # noqa: E402
import render  # noqa: E402
from memory import Memory  # noqa: E402
from shopterms import Glossary  # noqa: E402

DATA = os.path.join(HERE, '..', '..', 'data')
ROOTS = ['docs/user-guide', 'docs/tester-kits', 'site/content']
TRANSLATED = re.compile(r'\.[a-z]{2}(?:-[A-Z]{2})?\.md$')


class Page:
    def __init__(self, docs, name):
        self.name = name
        with open(os.path.join(docs, *name.split('/')), encoding='utf-8', newline='') as fh:
            try:
                self.pieces = mdpage.parse(fh.read())
            except ValueError as err:
                raise ValueError('%s: %s' % (name, err)) from err
        self.segments, title = [], ''
        for p in self.pieces:
            if p.kind == 'heading':
                title = p.text
            if p.text is not None and keep.needs_translation(p.text):
                self.segments.append((p, title))
        self.hashes = [p.hash for p, _ in self.segments]


def pages(docs, only):
    found = []
    for root in ROOTS:
        for base, dirs, names in os.walk(os.path.join(docs, *root.split('/'))):
            dirs.sort()
            rel = os.path.relpath(base, docs).replace(os.sep, '/')
            found += ['%s/%s' % (rel, n) for n in sorted(names) if n.endswith('.md') and not TRANSLATED.search(n)]
    if not found:
        raise ValueError('%s has no page under %s: --docs is the root of a CamCraft checkout' % (docs, ', '.join(ROOTS)))
    for o in only or []:
        if not any(f == o or f.startswith(o.rstrip('/') + '/') for f in found):
            raise ValueError('no page %s' % o)
    if only:
        found = [f for f in found if any(f == o or f.startswith(o.rstrip('/') + '/') for o in only)]
    return [Page(docs, f) for f in found]


def word_count(text):
    return len(re.findall(r'[^\W\d_]+', keep.prose(text)))


def status(args, memory, _):
    total = [0, 0, 0, 0, 0]
    print('segments  words  left  words left  reviewed  page')
    for page in pages(args.docs, args.page):
        entries = [memory.find(page.name, h) for h in page.hashes]
        words = [word_count(p.text) for p, _ in page.segments]
        row = [len(entries), sum(words), entries.count(None), sum(w for w, e in zip(words, entries) if not e),
               sum(1 for e in entries if e and e['reviewed'])]
        total = [a + b for a, b in zip(total, row)]
        print('%8d %6d %5d %11d %9d  %s' % (*row, page.name))
    print('%8d %6d %5d %11d %9d  total' % tuple(total))
    return 0


def export(args, memory, glossary):
    seen, count = set(), 0
    with open(args.out, 'w', encoding='utf-8', newline='\n') as fh:
        for page in pages(args.docs, args.page):
            old = memory.unused(page.name, set(page.hashes))
            for p, under in page.segments:
                entry = memory.find(page.name, p.hash)
                if p.hash in seen or (entry and (not args.unreviewed or entry['reviewed'])):
                    continue
                seen.add(p.hash)
                row = {'page': page.name, 'hash': p.hash, 'kind': p.kind, 'under': under, 'source': p.text,
                       'glossary': glossary.hints(p.text), 'text': entry['text'] if entry else ''}
                if entry and entry.get('other_sense'):
                    row['other_sense'] = entry['other_sense']
                near = difflib.get_close_matches(p.text, [e['source'] for e in old], 1, 0.6) if not entry else []
                if near:
                    row['before'] = next({'source': e['source'], 'text': e['text']} for e in old if e['source'] == near[0])
                fh.write(json.dumps(row, ensure_ascii=False) + '\n')
                count += 1
    print('%s: %d segments' % (args.out, count))
    return 0


def faults(piece, text, other_sense, glossary):
    out = keep.problems(piece.text, text, piece.kind)
    known = glossary.terms(piece.text)
    out += ['other_sense names %s, which is not a glossary term of this segment' % t for t in other_sense if t not in known]
    return out, glossary.violations(piece.text, text, other_sense)


def import_(args, memory, glossary):
    """Takes a file only as a whole: one bad segment and nothing is written."""
    by_name, new, bad, left = {p.name: p for p in pages(args.docs, None)}, {}, 0, 0
    with open(args.file, encoding='utf-8') as fh:
        rows = [(n, json.loads(line)) for n, line in enumerate(fh, 1) if line.strip()]
    for n, row in rows:
        page = by_name.get(row.get('page'))
        piece = next((p for p, _ in page.segments if p.hash == row.get('hash')), None) if page else None
        where = '%s line %d (%s)' % (args.file, n, row.get('page'))
        if piece is None:
            print('%s: the page has no segment %s now; export again' % (where, row.get('hash')), file=sys.stderr)
            bad += 1
            continue
        if not row.get('text'):
            left += 1
            continue
        other = row.get('other_sense') or {}
        wrong, terms = faults(piece, row['text'], other, glossary)
        for w in wrong + terms:
            print('%s: %s\n    %s\n    %s' % (where, w, piece.text, row['text']), file=sys.stderr)
        bad += bool(wrong or terms)
        entry = {'hash': piece.hash, 'source': piece.text, 'text': row['text'], 'model': args.model,
                 'date': args.date, 'reviewed': args.reviewed}
        if other:
            entry['other_sense'] = other
        new.setdefault(page.name, []).append(entry)
    if bad:
        print('%d of %d segments have a problem: nothing is written' % (bad, len(rows)), file=sys.stderr)
        return 1
    for name, entries in new.items():
        for path in memory.write(name, entries, by_name[name].hashes):
            print('wrote %s' % os.path.relpath(path))
    print('%d segments in, %d without a text' % (sum(map(len, new.values())), left))
    return 0


def check(args, memory, glossary):
    bad = count = 0
    for page in pages(args.docs, args.page):
        for p, _ in page.segments:
            entry = memory.find(page.name, p.hash)
            if not entry:
                continue
            count += 1
            wrong, terms = faults(p, entry['text'], entry.get('other_sense', {}), glossary)
            if entry['source'] != p.text:
                wrong.append('the stored English is not the English of the page')
            for w in wrong + terms:
                print('%s %s: %s' % (page.name, p.hash, w))
            bad += bool(wrong or terms)
    print('%d translations checked, %d with a problem' % (count, bad))
    return 1 if bad else 0


def render_(args, memory, _):
    everything = pages(args.docs, None)
    chosen = {p.name for p in pages(args.docs, args.page)}

    def ready(page):
        have = [memory.find(page.name, h) is not None for h in page.hashes]
        return bool(have) and (any(have) if args.partial else all(have))

    done = {p.name for p in everything if ready(p) and p.name in chosen}
    written = []
    for page in everything:
        if page.name not in done:
            continue
        try:
            text, missing = render.render(page.name, page.pieces, args.lang, memory.find, done)
            render.verify(page.pieces, text)
        except ValueError as err:
            raise ValueError('%s: %s' % (page.name, err)) from err
        written.append((render.sibling(page.name, args.lang), text, missing, mdpage.english_html(page.pieces)))
    for name, text, missing, html in written:  # only after every page has passed
        path = os.path.join(args.out, *name.split('/'))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w', encoding='utf-8', newline='') as fh:
            fh.write(text)
        print('%s%s%s' % (name, ' (%d segments in English)' % missing if missing else '',
                          ' (%d HTML blocks with words stay in English)' % html if html else ''))
    print('%d pages written, %d not translated%s' % (
        len(written), len(chosen) - len(written), '' if args.partial else ' in full'))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description='Translates CamCraft docs pages by segment, with a memory and the shop-term glossary.')
    sub = ap.add_subparsers(dest='cmd', required=True)
    for name, run, text in (('status', status, 'what is translated, per page'),
                            ('export', export, 'write the segments that need a translation'),
                            ('import', import_, 'check translated segments and add them to the memory'),
                            ('check', check, 'check every translation in the memory against the pages'),
                            ('render', render_, 'write the translated pages')):
        p = sub.add_parser(name, help=text)
        p.set_defaults(run=run)
        p.add_argument('--docs', required=True, help='the root of a CamCraft checkout')
        p.add_argument('--lang', required=True, help='a language of data/glossary, for example de')
        p.add_argument('--memory', default=os.path.join(DATA, 'docs-i18n'), help='the translation memory')
        p.add_argument('--glossary', default=os.path.join(DATA, 'glossary'), help='the data/glossary directory')
        if name == 'import':
            p.add_argument('file', help='the exported file with its text fields filled in')
            p.add_argument('--model', required=True, help='what translated it: a model id, or "human"')
            p.add_argument('--date', default=datetime.date.today().isoformat(), help='YYYY-MM-DD')
            p.add_argument('--reviewed', action='store_true', help='a person who speaks the language has read every segment')
        else:
            p.add_argument('--page', action='append', help='a page or a folder; repeat for more (default: all)')
        if name == 'export':
            p.add_argument('--unreviewed', action='store_true', help='also the translations that nobody has reviewed')
        if name in ('export', 'render'):
            p.add_argument('--out', required=True, help='the file to write' if name == 'export' else 'the folder to write to; the checkout itself puts each page next to its English page')
        if name == 'render':
            p.add_argument('--partial', action='store_true', help='also pages with segments that are still in English')
    args = ap.parse_args(argv)
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, 'reconfigure'):
            stream.reconfigure(encoding='utf-8')
    try:
        return args.run(args, Memory(args.memory, args.lang), Glossary(args.glossary, args.lang))
    except (ValueError, OSError) as err:
        print('error: %s' % err, file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
