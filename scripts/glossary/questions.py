# Provenance: reads the question cards for native readers (data/glossary/questions/<lang>.md, CamCraftLabs#1244); our own code.
# Standard library only; run with python3 -I.
#   questions.py sv                 the cards of one language as a TSV on standard output, with empty answer columns
"""The one reader of the cards, for a review sheet or a bot. The format is in data/glossary/questions/README.md."""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from camcraft_terms import tsv  # noqa: E402

GLOSSARY = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
FIELDS = ['Term', 'Meaning', 'Our word', 'Other word', 'Sentence', 'Why we ask']
COLUMNS = ['id', 'rank', 'language'] + [f.lower().replace(' ', '_') for f in FIELDS] + ['answer', 'reader_note']
HEAD = re.compile(r'^## ([a-z]{2}(?:-CN)?-(\d+))$')
FIELD = re.compile(r'^- \*\*([^*]+):\*\* (.+)$')
MOST = 25


def cards(path, language, terms):
    """[{column: text}] of one file. A card with a missing, doubled or misplaced field is an error that names it."""
    out = []
    with open(path, encoding='utf-8') as fh:
        for number, line in enumerate(fh, 1):
            line = line.rstrip('\n')
            head, field = HEAD.match(line), FIELD.match(line)
            if head:
                out.append({'id': head.group(1), 'rank': head.group(2), 'language': language, 'fields': []})
            elif line.startswith('## '):
                raise ValueError('%s:%d: a card starts with "## %s-<rank>"' % (path, number, language))
            elif field and out:
                out[-1]['fields'].append((field.group(1), field.group(2)))
    for card in out:
        fields = card.pop('fields')
        if [name for name, _ in fields] != FIELDS:
            raise ValueError('%s: card %s needs the fields %s in this order' % (path, card['id'], ', '.join(FIELDS)))
        card.update((name.lower().replace(' ', '_'), text) for name, text in fields)
        term = terms.get(card['term'])
        if term is None or term['rank'] != card['rank'] or term['meaning'] != card['meaning']:
            raise ValueError('%s: card %s does not have the rank and meaning of the term list' % (path, card['id']))
        if card['id'] != '%s-%s' % (language, card['rank']) or '___' not in card['sentence']:
            raise ValueError('%s: card %s: wrong language, or no ___ in the sentence' % (path, card['id']))
    if not 0 < len(out) <= MOST or len({c['id'] for c in out}) != len(out):
        raise ValueError('%s: %d cards; a reader gets 1 to %d, one for a term' % (path, len(out), MOST))
    return out


def load(glossary, language):
    terms = {t['term']: t for name in ('terms.tsv', 'terms-more.tsv', 'terms-products.tsv')
             for t in tsv(os.path.join(glossary, name))}
    return cards(os.path.join(glossary, 'questions', language + '.md'), language, terms)


def main(argv):
    if len(argv) != 1:
        print('usage: questions.py <language>', file=sys.stderr)
        return 2
    try:
        found = load(GLOSSARY, argv[0])
    except (OSError, ValueError) as error:
        print('cannot read the question cards: %s' % error, file=sys.stderr)
        return 1
    sys.stdout.reconfigure(encoding='utf-8')
    print('\t'.join(COLUMNS))
    for card in found:
        print('\t'.join(card.get(c, '').replace('\t', ' ') for c in COLUMNS))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
