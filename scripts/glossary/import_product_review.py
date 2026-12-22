# Provenance: validates returned product glossary worksheets against their saved originals (#756); our own code.
"""Import a human-reviewed product terminology sheet; preview unless --out names a new file."""
import argparse
import csv
from datetime import date
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import termbase as tb  # noqa: E402

FROZEN = ['rank', 'term', 'meaning', 'domain', 'projects', 'risk', 'confused_with',
          'language', 'candidate', 'source', 'confidence', 'origin', 'candidate_note']
REVIEW = ['verdict', 'reviewer_term', 'reviewer_source', 'reviewer_note']
COLUMNS = FROZEN + REVIEW
OUTPUT = ['rank', 'term', 'meaning', 'language', 'shown_term', 'verdict', 'reviewer_term',
          'status', 'note', 'reviewer_source', 'review_date', 'shown_source',
          'shown_confidence', 'shown_origin', 'shown_note']
STATUS = {'correct': 'confirmed', 'replace': 'reviewer-term', 'unsure': 'unsure'}


def read_sheet(path):
    """CSV quoting and a UTF-8 BOM from a spreadsheet are accepted; ambiguous rows are refused."""
    with Path(path).open(encoding='utf-8-sig', newline='') as stream:
        reader = csv.DictReader(stream, delimiter='\t', strict=True)
        if reader.fieldnames != COLUMNS:
            raise ValueError('worksheet columns must match the product review exporter')
        rows = {}
        for row in reader:
            if None in row or any(v is None for v in row.values()):
                raise ValueError('worksheet row has missing or extra cells')
            if any(any(c in v for c in '\t\r\n\0') for v in row.values()):
                raise ValueError('each worksheet cell must be one line without tabs or NUL')
            term = row['term']
            if not term or term in rows:
                raise ValueError('worksheet has an empty or repeated term')
            rows[term] = row
        if not rows:
            raise ValueError('worksheet has no terms')
        return rows


def product_terms(glossary):
    """The canonical English rows by term; an unusable terms-products.tsv is refused by name."""
    rows = tb.tsv(str(Path(glossary) / 'terms-products.tsv'))  # names the file of a malformed table
    if not rows:
        raise ValueError('terms-products.tsv of the glossary is missing, empty or has no terms')
    if any(k not in r for r in rows for k in FROZEN[:7]):
        raise ValueError('terms-products.tsv of the glossary has a missing column or an incomplete row')
    terms = {}
    for number, row in enumerate(rows, 1):
        blank = [key for key in FROZEN[:6] if not row[key].strip()]
        if blank:
            raise ValueError('terms-products.tsv product row %d has blank required fields: %s'
                             % (number, ', '.join(blank)))
        if row['term'] in terms:
            raise ValueError('terms-products.tsv of the glossary has a repeated term')
        terms[row['term']] = row
    return terms


def convert(original, returned, glossary, language, reviewed_on):
    """Check immutable cells before accepting any verdict. Blank rows confer no approval."""
    terms = product_terms(glossary)
    for term, row in original.items():
        canonical = terms.get(term)
        if canonical is None or any(row[k] != canonical[k] for k in FROZEN[:7]):
            raise ValueError('original English term metadata has changed: ' + term)
        if row['language'] != language:
            raise ValueError('original worksheet has another language: ' + term)
        if any(row[k] for k in REVIEW):
            raise ValueError('original worksheet must have blank reviewer cells: ' + term)
    result = []
    for term, row in returned.items():
        before = original.get(term)
        if before is None or any(row[k] != before[k] for k in FROZEN):
            raise ValueError('returned worksheet changed a fixed cell: ' + term)
        verdict, word = row['verdict'].strip(), row['reviewer_term'].strip()
        if not verdict and not any(row[k].strip() for k in REVIEW):
            continue
        if verdict not in STATUS:
            raise ValueError('verdict must be correct, replace or unsure: ' + term)
        if verdict == 'correct' and (not row['candidate'].strip() or word):
            raise ValueError('correct needs a candidate and an empty reviewer_term: ' + term)
        if verdict == 'replace' and not word:
            raise ValueError('replace needs a reviewer_term: ' + term)
        result.append(dict(rank=row['rank'], term=term, meaning=row['meaning'], language=language,
                           shown_term=row['candidate'], verdict=verdict, reviewer_term=word,
                           status=STATUS[verdict], note=row['reviewer_note'],
                           reviewer_source=row['reviewer_source'], review_date=reviewed_on,
                           shown_source=row['source'], shown_confidence=row['confidence'],
                           shown_origin=row['origin'], shown_note=row['candidate_note']))
    if not result:
        raise ValueError('no completed review rows')
    return sorted(result, key=lambda r: int(r['rank']))


def render(rows):
    header = '# provenance: product glossary review supplied by the caller; imported with import_product_review.py (#756).'
    return '\n'.join([header, '\t'.join(OUTPUT)] + ['\t'.join(r[k] for k in OUTPUT) for r in rows]) + '\n'


def same_folder(one, other):
    """The filesystem decides: on a case-insensitive one, two spellings can name one folder."""
    try:
        return os.path.samefile(one, other)
    except FileNotFoundError:  # a missing folder is not the other one; opening the output reports it
        return False


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original', required=True, help='saved worksheet with blank reviewer cells')
    parser.add_argument('--returned', required=True, help='completed copy from a human reviewer')
    parser.add_argument('--glossary', default=tb.GLOSSARY)
    parser.add_argument('--lang', required=True)
    parser.add_argument('--date', required=True, help='date reviewed, YYYY-MM-DD')
    parser.add_argument('--out', help='new review TSV; omit to validate without writing')
    args = parser.parse_args(argv)
    try:
        if args.lang not in tb.languages(args.glossary):
            raise ValueError('unknown glossary language')
        if date.fromisoformat(args.date).isoformat() != args.date:
            raise ValueError('review date must be YYYY-MM-DD')
        rows = convert(read_sheet(args.original), read_sheet(args.returned), args.glossary,
                       args.lang, args.date)
        if args.out:
            output = Path(args.out)
            chosen = same_folder(output.parent, args.glossary)
            # The default glossary is guarded too: a review validated against a copy must not land there.
            if ((chosen or same_folder(output.parent, tb.GLOSSARY))
                    and (not chosen or output.name != args.lang + '-products-review.tsv')):
                raise ValueError('inside a glossary, output must be <lang>-products-review.tsv '
                                 'of the --glossary folder')
            with output.open('x', encoding='utf-8', newline='') as stream:
                stream.write(render(rows))
    except (OSError, UnicodeError, ValueError, KeyError, csv.Error) as error:
        print('cannot import product review: ' + str(error), file=sys.stderr)
        return 1
    print('%d reviewed rows validated%s' % (len(rows), ' and written' if args.out else '; no file written'))
    print(', '.join('%s: %d' % (v, sum(r['verdict'] == v for r in rows)) for v in STATUS))
    return 0


if __name__ == '__main__':
    sys.exit(main())
