# Provenance: fills empty termbase cells of data/glossary/<lang>.tsv from the IATE (EU) and TERMIUM Plus (Government of Canada) shop subsets, using the entries reviewed in reviewed-entries.tsv; our own code (CamCraftLabs#593).
# Usage: python3 -I termbase_gap_fill.py data/glossary iate-shop-<date>.tsv termium-shop-<date>.tsv
# Reads the reviewed-entries.tsv lines after GAP_MARK. Options per entry (comma-separated):
#   -xx drop language xx; only=xx/yy keep these languages only; low / medium cap the confidence;
#   xx=<term> use this term of the entry for language xx; note=<text> add a note to every cell filled.
# Fills only empty cells: a cell with a native term (termbase, keep-english) is never changed, and the
# Romanian terms with a native review (ro-review.tsv) are left as they are. Only the native term and the entry id
# are written; no definition or context.
import os
import re
import sys

GAP_MARK = '# gap fill 2026-12-18'
# The sentence added once to the provenance line of a language file; a second run must find it there.
PROV_NOTE = (' Gap fill 2026-12-18 (termbase_gap_fill.py): empty cells filled from the IATE and TERMIUM'
             ' shop subsets, same review rules.')
LANGS = 'sv nl ro de fr es it pl cs fi da pt'.split()
IATE_HIGH = {'6821', '6816'}
IATE_MED = ('68', '64', '48', '66', '3236', '3606', '36')
T_HIGH = re.compile(r'Machine-Tooling|Machine Tools|Industrial Tools|Tools and Equipment \(Mechanics\)|Hand Tools|'
                    r'Mechanical Components|Mechanical Construction|Mechanical Transmission|Machine Shafts|'
                    r'Gears and Friction|Joining Elements|Bearings|Machinery|Sheet Metal|Welding|Metal Forming|'
                    r'Foundry|Plastics Manufacturing|Assembly Mechanics|Oxygen Cutting')
GOOD = re.compile(r'correct|standardized|officially approved')
RANK = {'high': 3, 'medium': 2, 'low': 1}


def read_tsv(path):
    with open(path, encoding='utf-8') as fh:
        lines = fh.read().splitlines()
    body = [l for l in lines if not l.startswith('#')]
    head = body[0].split('\t')
    return lines, head, [dict(zip(head, l.split('\t'))) for l in body[1:]]


def load_decisions(path):
    out, on = [], False
    with open(path, encoding='utf-8') as fh:
        for line in fh.read().splitlines():
            if line.startswith(GAP_MARK):
                on = True
                continue
            if not on or line.startswith('#') or not line.strip():
                continue
            cells = line.split('\t')
            opts = {'drop': set(), 'only': None, 'cap': None, 'pick': {}, 'note': ''}
            for o in (cells[2].split(',') if len(cells) > 2 and cells[2] else []):
                if o.startswith('-'):
                    opts['drop'].add(o[1:])
                elif o.startswith('only='):
                    opts['only'] = set(o[5:].split('/'))
                elif o in ('low', 'medium'):
                    opts['cap'] = o
                elif o.startswith('note='):
                    opts['note'] = o[5:]
                elif re.match(r'^[a-z]{2}=', o):
                    opts['pick'][o[:2]] = o[3:]
                else:
                    sys.exit('unknown option %r in: %s' % (o, line))
            out.append((cells[0], cells[1], opts))
    return out


def load_subset(path, ids, key):
    ent = {}
    with open(path, encoding='utf-8') as fh:
        head = fh.readline().rstrip('\n').split('\t')
        for line in fh:
            r = dict(zip(head, line.rstrip('\n').split('\t')))
            if r[key] in ids:
                e = ent.setdefault(r[key], {'dom': r['domain'], 'langs': {}})
                e['langs'].setdefault(r['lang'], []).append((r['term'], r['reliability'], r.get('term_type', '')))
    return ent


def iate_conf(e, rel):
    codes = {p.strip().split(' ')[0] for p in e['dom'].split(';') if p.strip()}
    cls = 2 if codes & IATE_HIGH else 1 if any(c.startswith(IATE_MED) for c in codes) else 0
    rel = int(rel) if rel.isdigit() else 0
    if cls == 2 and rel >= 3:
        return 'high'
    if (cls == 2 and rel == 2) or (cls == 1 and rel >= 3):
        return 'medium'
    return 'low'


def termium_conf(e, rel):
    if not GOOD.search(rel):
        return 'low'
    return 'high' if T_HIGH.search(e['dom'].split('|')[0]) else 'medium'


def pick(kind, e, lg, opts):
    terms = e['langs'].get(lg, [])
    if kind == 'T':
        terms = [t for t in terms if 'avoid' not in t[1]]
    if not terms:
        return None
    if lg in opts['pick']:
        hit = [t for t in terms if t[0] == opts['pick'][lg]]
        if not hit:
            sys.exit('%s has no %s term %r' % (e, lg, opts['pick'][lg]))
        t = hit[0]
    elif kind == 'I':
        t = sorted(terms, key=lambda t: (-(int(t[1]) if t[1].isdigit() else 0), t[2] != 'fullForm'))[0]
    else:
        t = sorted(terms, key=lambda t: not GOOD.search(t[1]))[0]
    conf = iate_conf(e, t[1]) if kind == 'I' else termium_conf(e, t[1])
    if opts['cap'] and RANK[conf] > RANK[opts['cap']]:
        conf = opts['cap']
    return t[0].strip(), conf


def book_words(gdir, lg):
    words = {}
    for suf in ('-books.tsv', '-books-2.tsv'):
        p = os.path.join(gdir, lg + suf)
        if os.path.exists(p):
            for r in read_tsv(p)[2]:
                words.setdefault(r['term'], []).append(r['native_term'])
    return words


def main(argv):
    gdir, iate_f, term_f = argv
    dec = load_decisions(os.path.join(gdir, 'reviewed-entries.tsv'))
    iate = load_subset(iate_f, {'IATE-' + d[1][1:] for d in dec if d[1].startswith('I')}, 'iate_id')
    term = load_subset(term_f, {d[1][1:] for d in dec if d[1].startswith('T')}, 'termium_id')
    reviewed_ro = {r['term'] for r in read_tsv(os.path.join(gdir, 'ro-review.tsv'))[2]}
    by_term = {}
    for i, (t, sid, opts) in enumerate(dec):
        e = iate.get('IATE-' + sid[1:]) if sid[0] == 'I' else term.get(sid[1:])
        if e is None:
            sys.exit('entry not in the subset: ' + sid)
        by_term.setdefault(t, []).append((i, sid, e, opts))
    counts = {}
    for lg in LANGS:
        path = os.path.join(gdir, lg + '.tsv')
        lines, head, rows = read_tsv(path)
        books = book_words(gdir, lg)
        n = 0
        for r in rows:
            if r['native_term'] or (lg == 'ro' and r['term'] in reviewed_ro):
                continue
            cands = []
            for i, sid, e, opts in by_term.get(r['term'], []):
                if lg in opts['drop'] or (opts['only'] is not None and lg not in opts['only']):
                    continue
                p = pick(sid[0], e, lg, opts)
                if p:
                    src = ('IATE ' if sid[0] == 'I' else 'TERMIUM ') + sid[1:]
                    cands.append((RANK[p[1]], -i, p[0], p[1], src, opts['note']))
            if not cands:
                continue
            cands.sort(reverse=True)
            b = cands[0]
            note = [b[5]] if b[5] else []
            alt = next((c for c in cands[1:] if c[2].lower() != b[2].lower()), None)
            if alt:
                note.append('also: %s (%s, %s)' % (alt[2], alt[4], alt[3]))
            if r['term'] in books:
                bw = sorted(set(books[r['term']]))
                same = any(b[2].lower() == w.lower() or b[2].lower() in [x.strip().lower() for x in w.split(';')]
                           for w in bw)
                note.append('same as book' if same else 'differs from book: ' + '; '.join(bw))
            r.update(native_term=b[2], source=b[4], confidence=b[3], note='; '.join(note))
            n += 1
        counts[lg] = n
        prov = lines[0]
        if PROV_NOTE not in prov:
            prov += PROV_NOTE
        out = [prov] + [l for l in lines[1:] if l.startswith('#')] + ['\t'.join(head)]
        out += ['\t'.join(r[h] for h in head) for r in rows]
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write('\n'.join(out) + '\n')
    print(' '.join('%s %d' % kv for kv in counts.items()), 'total', sum(counts.values()))


if __name__ == '__main__':
    main(sys.argv[1:4])
