# Provenance: joins the Labs glossary files of data/glossary into one termbase, best source first; our own code (CamCraftLabs#593).
# Standard library only; run with python3 -I.
#   termbase.py lookup setup --lang de --lang ro     every native term for one term, best source first
#   termbase.py export --out termbase.tsv            one TSV with all terms, languages and sources
#   termbase.py export --best --lang de --out de.tsv one row per term: the first row of the order below
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from camcraft_terms import tsv  # noqa: E402

GLOSSARY = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
COLUMNS = ['rank', 'term', 'meaning', 'language', 'native_term', 'source', 'confidence', 'origin', 'note']
# file name -> (language, kind); the kind of a plain <lang>.tsv is None
LANG_FILE = re.compile(
    r'^([a-z]{2}(?:-CN|-TW)?)(?:-(review|products-review|books|books-2|books-products|camcraft|solidcraft|vendor|vendor-2|'
    r'web|wikidata|wikidata-products|reader))?\.tsv$')
# reader: words of readers who are not native readers, by the button "Got suggestions?" (CamCraftLabs#1256); always low
# web: open web pages, PDFs and national termbases, each row read by two readers (CamCraftLabs#1223); it reads as a book
# vendor: the Haas manuals (always low); vendor-2: pass 4, HEIDENHAIN, SINUMERIK and Hypertherm (high when two agree)
# books-products, wikidata-products: the book and Wikidata passes for the terms of terms-products.tsv (CamCraftLabs#756)
ORIGIN = {None: 'termbase', 'books-2': 'books', 'books-products': 'books', 'web': 'books',
          'vendor': 'vendor-manual', 'vendor-2': 'vendor-manual', 'wikidata-products': 'wikidata'}
# a vendor manual in a maker's translation reads below a technical book and above Wikidata
ORIGINS = ['native-review', 'books', 'termbase', 'camcraft', 'solidcraft', 'vendor-manual', 'wikidata', 'reader']
CONFIDENCE = ['high', 'medium', 'low']
HEADER = [
    '# provenance: shop-term glossary (CamCraftLabs#593), joined from data/glossary by scripts/glossary/termbase.py.',
    '# Rows of one term and language are in the order to read them: native review first, then the best source.',
    '# Rows of origin agent are translations by an AI model: no source, no native check; always last.',
    '# Terminology from IATE, © European Union, https://iate.europa.eu (Download IATE, European Union, 2019).',
    '# Contains information licensed under the Open Government Licence – Canada (TERMIUM Plus).',
    '# UI terms from SolidCraft, © SolidCraft contributors, MIT OR Apache-2.0. Book ids: data/glossary/book-sources.tsv',
    '#   and book-sources-products.tsv; web sources, with the licence of each: data/glossary/<lang>-web-sources.tsv.',
    '# Labels from Wikidata (CC0), cited by item id (wikidata Q...); always low confidence.',
    '# Rows of origin reader: a word that a reader suggested on GitHub, no book and no native check; always low.',
    '# Vendor-manual rows (origin vendor-manual): maker translations, term and page only; Haas rows always low, other',
    '#   makers high where two independent sources agree (ids: data/glossary/vendor-sources.tsv).',
    '# Check the attribution wording (data/glossary/README.md) before this file is published elsewhere.',
]


def review_row(r):
    """A native verdict as a termbase row. The status is the confidence: `unsure` and `see-note` settle nothing."""
    word = {'confirmed': r['shown_term'], 'keep-english': r['term']}.get(r['status'], r['reviewer_term'])
    source = 'native review'
    if r.get('review_date'):
        source += ' ' + r['review_date']
    if r.get('reviewer_source'):
        source += '; ' + r['reviewer_source']
    return dict(r, native_term=word, source=source, confidence=r['status'], origin='native-review')


def order(row):
    """Sort key inside one term and language. Low rows come after the reviewed catalogs, then app UI strings;
    an agent translation has no source and is always last."""
    if row['origin'] == 'agent':
        return (5, 0, 0)
    origin = ORIGINS.index(row['origin'])
    if row['origin'] == 'native-review':
        return (0, origin, 0)
    if row['confidence'] not in CONFIDENCE:  # app UI string
        return (4, origin, 0)
    grade = CONFIDENCE.index(row['confidence'])
    if row['confidence'] == 'low':
        return (3, origin, grade)
    return (1 if row['origin'] in ('books', 'termbase') else 2, origin, grade)


def agent_rows(gdir, lang):
    """The agent translations (CamCraftLabs#756) of the product terms, and of older terms that no source fills or
    that a source has in another sense only: no source, so they come last."""
    return [dict(r, origin='agent') for kind in ('products', 'gaps')
            for r in tsv(os.path.join(gdir, '%s-%s-agent.tsv' % (lang, kind)))]


def languages(gdir):
    return sorted({m.group(1) for m in map(LANG_FILE.match, os.listdir(gdir)) if m})


def language_rows(gdir, lang):
    """All rows of one language by rank, best source first; a term that no file fills keeps one empty row."""
    cells, empty = {}, {}
    for name in sorted(os.listdir(gdir)):
        m = LANG_FILE.match(name)
        if not m or m.group(1) != lang:
            continue
        kind = m.group(2)
        for r in tsv(os.path.join(gdir, name)):
            if kind in ('review', 'products-review'):
                row = review_row(r)
            else:
                row = dict(r, origin=ORIGIN.get(kind, kind))
                if not row['native_term']:
                    empty[r['term']] = row
                    continue
                if row['source'].startswith('native review'):
                    continue  # the review file carries this verdict
            cells.setdefault(r['term'], []).append(row)
    for row in agent_rows(gdir, lang):
        cells.setdefault(row['term'], []).append(row)
    for term, row in empty.items():
        cells.setdefault(term, [dict(row, origin='')])
    out = []
    for rows in sorted(cells.values(), key=lambda rows: int(rows[0]['rank'])):
        out.extend(sorted(rows, key=order) if len(rows) > 1 else rows)
    return out


def best_rows(rows):
    seen, out = set(), []
    for r in rows:
        if r['term'] not in seen:
            seen.add(r['term'])
            out.append(r)
    return out


def to_tsv(rows):
    body = ['\t'.join(r[c] for c in COLUMNS) for r in rows]
    return '\n'.join(HEADER + ['\t'.join(COLUMNS)] + body) + '\n'


def meanings(gdir):
    """Canonical senses for display; sourced rows retain the sense their source checked."""
    return {r['term']: r['meaning'] for name in ('terms.tsv', 'terms-more.tsv', 'terms-products.tsv')
            for r in tsv(os.path.join(gdir, name))}


def show(term, rows, gdir=GLOSSARY):
    meaning = meanings(gdir).get(term, rows[0]['meaning'])
    lines = ['%s: %s' % (term, meaning)]
    product = next((r for r in tsv(os.path.join(gdir, 'terms-products.tsv'))
                    if r['term'] == term), None)
    if product:
        lines.append('  Context: %s; products: %s; translation risk: %s' %
                     (product['domain'], product['projects'], product['risk']))
        if product['confused_with']:
            lines.append('  Distinguish from: ' + product['confused_with'])
    for r in rows:
        line = '  %-6s %s  [%s, %s]' % (r['language'], r['native_term'] or '-', r['confidence'], r['source'] or 'none')
        lines.append(line + (' ' + r['note'] if r['note'] else ''))
        if r['meaning'] != meaning:
            lines.append('    Source meaning: ' + r['meaning'])
    return '\n'.join(lines)


def run(args):
    """Read the glossary before exclusively creating a new export."""
    known = languages(args.glossary)
    for lang in args.lang or []:
        if lang not in known:
            print('unknown language %s; the glossary has: %s' % (lang, ' '.join(known)), file=sys.stderr)
            return 2
    langs = args.lang or known
    if args.cmd == 'lookup':
        rows = [r for lang in langs for r in language_rows(args.glossary, lang)
                if r['term'].lower() == args.term.lower()]
        if not rows:
            print('no row for "%s"; the terms are in terms.tsv, terms-more.tsv and terms-products.tsv; the product terms have native '
                  'terms only in the languages with a <lang>-products-agent.tsv' % args.term, file=sys.stderr)
            return 1
        sys.stdout.reconfigure(encoding='utf-8')
        print(show(rows[0]['term'], rows, args.glossary))
        return 0
    rows = []
    for lang in langs:
        found = language_rows(args.glossary, lang)
        rows.extend(best_rows(found) if args.best else found)
    with open(args.out, 'x', encoding='utf-8', newline='\n') as fh:
        fh.write(to_tsv(rows))
    print('%s: %d rows, %d languages' % (args.out, len(rows), len(langs)))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description='The shop-term glossary as one termbase.')
    ap.add_argument('--glossary', default=GLOSSARY, help='the data/glossary directory')
    sub = ap.add_subparsers(dest='cmd', required=True)
    look = sub.add_parser('lookup', help='print every native term for one English term')
    look.add_argument('term')
    exp = sub.add_parser('export', help='write one TSV')
    exp.add_argument('--out', required=True, help='the file to write')
    exp.add_argument('--best', action='store_true', help='one row per term and language')
    for p in (look, exp):
        p.add_argument('--lang', action='append', help='a language; repeat for more (default: all)')
    args = ap.parse_args(argv)

    try:
        return run(args)
    except (OSError, UnicodeError) as exc:
        print('cannot read or export termbase: %s' % exc, file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
