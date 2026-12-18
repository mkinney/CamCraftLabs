# Provenance: counts each seed term in the English UI strings of both projects and ranks by count and risk; our own code (CamCraftLabs#593).
# Usage: python3 -I count_terms.py strings.jsonl data/glossary/terms.tsv,data/glossary/terms-more.tsv ranked.json
import json, re, sys, math
strings_f, seed_f, out_f = sys.argv[1:4]
rows = [json.loads(l) for l in open(strings_f)]
ACRO = re.compile(r'^[A-Z0-9&+\-]+$')
RISK = {'high': 3, 'medium': 2, 'low': 1, '3': 3, '2': 2, '1': 1}
seen = {}
# seed: one or more TSVs (comma-separated paths) with columns term, risk, domain, meaning
# (a plain 4-column list, or data/glossary/terms.tsv,data/glossary/terms-more.tsv with their header row)
for path in seed_f.split(','):
    cols = ['term', 'risk', 'domain', 'meaning']
    for line in open(path):
        line = line.rstrip('\n')
        if not line.strip() or line.startswith('#'):
            continue
        cells = line.split('\t')
        if cells[0] in ('term', 'rank'):
            cols = cells
            continue
        row = dict(zip(cols, cells))
        term = row['term']
        if term.lower() not in seen:
            seen[term.lower()] = (term, RISK[row['risk']], row['domain'], row['meaning'])


def pattern(term):
    parts = re.split(r'[\s\-]+', term)
    body = r'[\s\-]?'.join(re.escape(p) for p in parts)
    if ACRO.match(term) and len(term) <= 5:
        return re.compile(r'(?<![A-Za-z0-9])' + body + r's?(?![A-Za-z0-9])')
    suffix = r'(?:s|es|ed|ing)?' if len(parts) > 1 or len(term) > 3 else r's?'
    return re.compile(r'(?<![A-Za-z0-9])' + body + suffix + r'(?![A-Za-z])', re.I)

out = []
for key, (term, risk, dom, meaning) in seen.items():
    pat = pattern(term)
    hits = {'camcraft': [], 'solidcraft': []}
    for r in rows:
        if pat.search(r['text']):
            hits[r['project']].append(r['text'])
    n = len(hits['camcraft']) + len(hits['solidcraft'])
    if n == 0:
        continue
    projs = [p for p in ('camcraft', 'solidcraft') if hits[p]]
    pool = hits['camcraft'] + hits['solidcraft']
    good = [s for s in pool if 12 <= len(s) <= 90 and '{' not in s] or [s for s in pool if len(s) <= 120] or pool
    good.sort(key=lambda s: (abs(len(s) - 45), s))
    ex = good[0].replace('\t', ' ')[:120]
    score = round(risk * risk * math.log(2 + n), 2)
    out.append(dict(term=term, risk=risk, domain=dom, meaning=meaning,
                    projects='+'.join(projs), cc=len(hits['camcraft']), sc=len(hits['solidcraft']),
                    count=n, example=ex, score=score))
out.sort(key=lambda d: (-d['score'], -d['count'], d['term'].lower()))
with open(out_f, 'w') as fh:
    json.dump(out, fh, ensure_ascii=False, indent=0)
print(len(out), 'terms with hits;', len(seen) - len(out), 'dropped with no hit')
for i, d in enumerate(out[:40]):
    print(i + 1, d['term'], d['risk'], d['count'], d['score'], '|', d['example'])
