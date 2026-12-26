# Provenance: turns the text that a reader copies from the glossary page (scripts/site/glossary.js) into review rows; our own code (CamCraftLabs#1225).
"""Print the glossary rows of a reader's feedback from /docs/glossary/ (origin `native-review`).

    python3 -I scripts/glossary/page_feedback.py --date 2026-12-24 feedback.txt      (or - for standard input)

The text (a Discord message, a mail, or the list in a GitHub issue) has one line per word:

    CamCraft Labs glossary feedback
    Name: ...                                   only when the reader wants to be named
    Native speaker: yes
    sv | stock | present word | right
    sv | chuck | present word | better: other word | note

It prints, per file, the rows to add to data/glossary/<lang>-review.tsv or <lang>-products-review.tsv, with the
columns that file has (or all, for a new file). termbase.py reads those files as origin `native-review`. It writes
nothing: read the rows, then add them in a pull request. A line that does not fit the glossary is listed on standard
error and skipped, and the other lines are converted (CamCraftLabs#1242); the whole text is still refused when the
reader is not a native speaker or a line does not fit the form. Read the note and the name before you publish them.
"""
import argparse
from datetime import date
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import termbase as tb  # noqa: E402
import word_case  # noqa: E402

COLUMNS = ['rank', 'term', 'meaning', 'language', 'shown_term', 'verdict', 'reviewer_term', 'status', 'note',
           'reviewer_source', 'review_date']
TITLE = 'CamCraft Labs glossary feedback'


def parse(text):
    """(name, is a native speaker, [(line number, lang, term, present word, better word or '', note)])."""
    name, native, marks = '', False, []
    for number, raw in enumerate(text.splitlines(), 1):
        line = ' '.join(raw.split()).removeprefix('> ')
        if not line or line == TITLE or line.startswith('```'):
            continue
        if line.startswith('Name:'):
            name = line[5:].strip()
        elif line.startswith('Native speaker:'):
            native = line[15:].strip().lower() == 'yes'
        else:
            cells = [c.strip() for c in line.split('|')]
            verdict = cells[3] if len(cells) in (4, 5) else ''
            better = verdict.removeprefix('better:').strip() if verdict.startswith('better:') else ''
            if not better and verdict != 'right':
                raise ValueError('line %d is not "language | term | present word | right, or better: word | note": %s'
                                 % (number, line))
            marks.append((number, cells[0], cells[1], '' if cells[2] == '-' else cells[2], better,
                          cells[4] if len(cells) == 5 else ''))
    if not marks:
        raise ValueError('no marked word in the text')
    return name, native, marks


def columns(path):
    """The header of an existing review file, or all columns for a new one."""
    if not path.exists():
        return COLUMNS
    lines = path.read_text(encoding='utf-8').splitlines()
    return next(line for line in lines if line and not line.startswith('#')).split('\t')


def convert(text, glossary, reviewed_on):
    """({file name: (columns, rows)}, [line skipped, with the reason]). A line that does not fit the glossary --
    an unknown language or term, a mark whose word has changed since, a term with a native review already -- is
    listed and skipped, and the other lines are converted (CamCraftLabs#1242). When two lines that fit name one term,
    nobody can tell which one the reader meant: both are listed and skipped."""
    name, native, marks = parse(text)
    if not native:
        raise ValueError('the reader did not say that they are a native speaker: these are hints, not a native review')
    gdir, files, fit, cache, skipped = Path(glossary), {}, {}, {}, []
    terms = {r['term']: (r, kind) for file, kind in (('terms.tsv', 'review'), ('terms-more.tsv', 'review'),
                                                    ('terms-products.tsv', 'products-review'))
             for r in tb.tsv(str(gdir / file))}
    for number, lang, term, present, better, note in marks:
        where = '%s | %s' % (lang, term)
        try:
            if lang not in cache:
                if lang not in tb.languages(glossary):
                    raise ValueError('unknown language: ' + where)
                cache[lang] = tb.language_rows(glossary, lang)
            if term not in terms:
                raise ValueError('unknown term: ' + where)
            rows = [r for r in cache[lang] if r['term'] == term]
            if any(r['origin'] == 'native-review' for r in rows):
                raise ValueError('the term has a native review already; compare the two by hand: ' + where)
            words = [' '.join(r['native_term'].split()) for r in rows]
            if present and present not in words:  # a mark from before CamCraftLabs#1247 can have the old capitals
                same = [w for w in words if word_case.lower(w, lang) == word_case.lower(present, lang)]
                if not same:
                    raise ValueError('"%s" is not a word of the glossary for %s' % (present, where))
                present = same[0]
            if not present and not better:
                raise ValueError('right, but no word: ' + where)
            fit.setdefault((lang, term), []).append((number, present, better, note))
        except ValueError as error:
            skipped.append((number, where, error))
    for (lang, term), found in fit.items():
        if len(found) > 1:
            skipped += [(number, '%s | %s' % (lang, term), 'two lines for one term') for number, *_ in found]
            continue
        (_, present, better, note), = found
        base, kind = terms[term]
        file = '%s-%s.tsv' % (lang, kind)
        cols = files.setdefault(file, (columns(gdir / file), []))[0]
        if name and 'reviewer_source' not in cols:
            note = '; '.join(filter(None, [note, 'reviewer: ' + name]))
        row = dict(rank=base['rank'], term=term, meaning=base['meaning'], language=lang, shown_term=present,
                   verdict='replace' if better else 'correct', reviewer_term=better,
                   status='reviewer-term' if better else 'confirmed', note=note, reviewer_source=name,
                   review_date=reviewed_on)
        files[file][1].append([row.get(c, '') for c in cols])
    return files, ['line %d (%s): %s' % line for line in sorted(skipped, key=lambda line: line[0])]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('text', help='the file with the text, or - for standard input')
    ap.add_argument('--date', required=True, help='the day of the feedback, YYYY-MM-DD')
    ap.add_argument('--glossary', default=tb.GLOSSARY)
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(encoding='utf-8')
    try:
        if date.fromisoformat(args.date).isoformat() != args.date:
            raise ValueError('the date must be YYYY-MM-DD')
        raw = sys.stdin.buffer.read() if args.text == '-' else Path(args.text).read_bytes()
        files, skipped = convert(raw.decode('utf-8-sig'), args.glossary, args.date)
    except (OSError, ValueError) as error:
        print('page_feedback: %s' % error, file=sys.stderr)
        return 1
    for line in skipped:
        print('page_feedback: skipped %s' % line, file=sys.stderr)
    if not files:
        print('page_feedback: no marked word fits the glossary', file=sys.stderr)
        return 1
    for name, (cols, rows) in sorted(files.items()):
        new = not (Path(args.glossary) / name).exists()
        print('== data/glossary/%s (%s)' % (name, 'a new file' if new else 'add these rows'))
        if new:
            print('# provenance: words marked by native readers on the glossary page of the Labs site (CamCraftLabs#1225), '
                  'read with page_feedback.py.')
            print('\t'.join(cols))
        for row in sorted(rows, key=lambda r: int(r[0])):
            print('\t'.join(row))
    return 0


if __name__ == '__main__':
    sys.exit(main())
