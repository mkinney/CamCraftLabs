# Provenance: exports reviewer worksheets from Labs' own product glossary and termbase (#756).
"""Export product terminology with the English sense and visible draft provenance."""
import argparse
import csv
import os
from pathlib import Path
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402

COLUMNS = ['rank', 'term', 'meaning', 'domain', 'projects', 'risk', 'confused_with',
           'language', 'candidate', 'source', 'confidence', 'origin', 'candidate_note',
           'verdict', 'reviewer_term', 'reviewer_source', 'reviewer_note']


def rows(glossary, language, high_risk=False, domains=None):
    source = os.path.join(glossary, 'terms-products.tsv')
    if not os.path.isfile(source):
        raise FileNotFoundError('missing product terms: ' + source)
    terms = tb.tsv(source)
    if not terms:
        raise ValueError('no product terms in ' + source)
    required = set(COLUMNS[:7])
    seen = set()
    for number, term in enumerate(terms, 1):  # before the domain check, which reads these cells
        missing = required - term.keys()
        if missing:
            raise ValueError('missing product terms columns in %s: %s' %
                             (source, ', '.join(sorted(missing))))
        blank = [key for key in COLUMNS[:6] if not term[key].strip()]
        if blank:
            raise ValueError('%s: product row %d has blank context: %s' %
                             (source, number, ', '.join(blank)))
        if term['risk'] not in ('high', 'medium', 'low'):
            raise ValueError('invalid product risk in %s for %r: %r (use high, medium or low)' %
                             (source, term['term'], term['risk']))
        if term['term'] in seen:
            raise ValueError('duplicate product term in %s: %s' % (source, term['term']))
        seen.add(term['term'])
    unknown = set(domains or []) - {term['domain'] for term in terms}
    if unknown:
        raise ValueError('unknown product domain: ' + ', '.join(sorted(unknown)))
    best = {r['term']: r for r in tb.best_rows(tb.language_rows(glossary, language))}
    result = []
    for term in terms:
        if high_risk and term['risk'] != 'high':
            continue
        if domains and term['domain'] not in domains:
            continue
        candidate = best.get(term['term'], {})
        row = {key: term.get(key, '') for key in COLUMNS}
        for field in ('verdict', 'reviewer_term', 'reviewer_source', 'reviewer_note'):
            row[field] = ''
        row.update(language=language, candidate=candidate.get('native_term', ''),
                   source=candidate.get('source', ''), confidence=candidate.get('confidence', ''),
                   origin=candidate.get('origin', ''), candidate_note=candidate.get('note', ''))
        result.append(row)
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--glossary', default=tb.GLOSSARY)
    parser.add_argument('--lang', required=True)
    parser.add_argument('--high-risk', action='store_true', help='only easily confused terms')
    parser.add_argument('--domain', action='append', help='product domain; repeat to combine domains')
    parser.add_argument('--out', required=True, help='new TSV file; refuses to overwrite a returned review')
    args = parser.parse_args(argv)
    try:
        known = tb.languages(args.glossary)
    except OSError as error:
        print('cannot export product review: ' + str(error), file=sys.stderr)
        return 1
    if args.lang not in known:
        parser.error('unknown glossary language')
    try:
        records = rows(args.glossary, args.lang, args.high_risk, args.domain)
        with Path(args.out).open('x', encoding='utf-8', newline='') as stream:
            writer = csv.DictWriter(stream, fieldnames=COLUMNS, delimiter='\t')
            writer.writeheader()
            writer.writerows(records)
    except (OSError, ValueError, KeyError, IndexError) as error:
        print('cannot export product review: ' + str(error), file=sys.stderr)
        return 1
    print('%d product terms exported; verdicts remain blank' % len(records))
    return 0


if __name__ == '__main__':
    sys.exit(main())
