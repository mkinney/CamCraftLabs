# Provenance: records a native speaker's review of the glossary terms in data/glossary/<lang>-review.tsv and marks the terms that shops keep in English in <lang>.tsv; our own code (CamCraftLabs#593).
# Usage: python3 -I native_review_fill.py <returned review .tsv> <lang> <review date YYYY-MM-DD> data/glossary
# The returned sheet has the columns term, books (the term shown), claude_draft, verdict, reviewer_term, note.
import os, sys

SRC, LG, DATE, GDIR = sys.argv[1:5]
# terms the shops of a language keep in English (CamCraftLabs#593); the reviewer's own term, if any, stays in the review file
KEEP_ENGLISH = {'ro': ['post', 'chain', 'block', 'lead', 'work offset', 'pocket', 'boss']}
# Owner decision 2026-12-18: these reviewer terms supersede keep-English policy.
ACCEPTED = {'ro': {'setup': 'amplasare', 'offset': 'compensa'}}
VERDICT = {'Correct': 'confirmed', 'OK - but I\'d say it differently': 'reviewer-term',
           'Wrong - see my term': 'reviewer-term', 'Not sure': 'unsure'}
NONE_SHOWN = '(no source found - please give your term)'
COLS = 'rank term meaning language shown_term verdict reviewer_term status note'.split()
LANG_COLS = 'rank term meaning language native_term source confidence note'.split()


def unquote(s):  # a spreadsheet export quotes a cell that holds quotes: "a ""b"" c" -> a "b" c
    s = s.strip()
    if len(s) > 1 and s[0] == s[-1] == '"':
        s = s[1:-1].replace('""', '"')
    return ' '.join(s.replace('\t', ' ').split())


def read(path):
    lines = open(path, encoding='utf-8').read().splitlines()
    head = [l for l in lines if l.startswith('#')]
    body = [l for l in lines if not l.startswith('#')]
    cols = body[0].split('\t')
    return head, cols, [dict(zip(cols, l.split('\t'))) for l in body[1:]]


def write(path, head, cols, rows):
    with open(path, 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(head + ['\t'.join(cols)] + ['\t'.join(r.get(c, '') for c in cols) for r in rows]) + '\n')


terms = {t['term']: t for t in read(os.path.join(GDIR, 'terms.tsv'))[2]}
keep = set(KEEP_ENGLISH.get(LG, []))
accepted = ACCEPTED.get(LG, {})
rows = []
for r in read(SRC)[2]:
    term, verdict = r['term'].strip(), r['verdict'].strip()
    t = terms.get(term)
    if t is None or verdict not in VERDICT:
        sys.exit('not a glossary term or not a verdict: %s / %s' % (term, verdict))
    mine, shown = unquote(r.get('reviewer_term', '')), unquote(r['books'])
    status = VERDICT[verdict]
    if status == 'reviewer-term' and not mine:
        status = 'see-note'
    if term in accepted:
        if mine != accepted[term] or status != 'reviewer-term':
            sys.exit('review conflicts with owner decision: ' + term)
    if term in keep:
        status = 'keep-english'
    rows.append({'rank': t['rank'], 'term': term, 'meaning': t['meaning'], 'language': LG,
                 'shown_term': '' if shown == NONE_SHOWN else shown, 'verdict': verdict, 'reviewer_term': mine,
                 'status': status, 'note': unquote(r.get('note', ''))})
missing = (keep | set(accepted)) - {r['term'] for r in rows}
if missing:
    sys.exit('policy terms not in the review: ' + ', '.join(sorted(missing)))
rows.sort(key=lambda r: int(r['rank']))
head = ['# provenance: shop-term glossary (CamCraftLabs#593), native review of the %s terms by a native %s machinist '
        'reviewer, returned %s: the term shown (from the book pass), the verdict, the reviewer\'s term and the '
        'reviewer\'s full note.' % (LG, {'ro': 'Romanian'}.get(LG, LG), DATE)]
write(os.path.join(GDIR, LG + '-review.tsv'), head, COLS, rows)

path = os.path.join(GDIR, LG + '.tsv')
lhead, _, cells = read(path)
for c in cells:
    if c['term'] in accepted:
        c.update({'native_term': accepted[c['term']], 'source': 'native review ' + DATE,
                  'confidence': 'high',
                  'note': 'owner decision 2026-12-18: use the reviewer term; see %s-review.tsv' % LG})
    if c['term'] in keep:
        c.update({'native_term': c['term'], 'source': 'native review ' + DATE, 'confidence': 'keep-english',
                  'note': 'shops keep the English term; see %s-review.tsv for the reviewer\'s note' % LG})
write(path, lhead, LANG_COLS, cells)
print('%d reviewed, %d keep-english' % (len(rows), len(keep)))
