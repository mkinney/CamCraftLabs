# Provenance: fills native terms per (term, language) from the IATE/TERMIUM entries reviewed in data/glossary/reviewed-entries.tsv; our own code (CamCraftLabs#593).
# Usage: python3 -I fill.py ranked.json iate_hits.json termium_hits.json data/glossary/reviewed-entries.tsv filled.json
import json, sys, re
ranked_f, iate_f, term_f, accept_f, out_f = sys.argv[1:6]
TOP = 300
LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg'.split()
IATE_LANGS = {'bg', 'cs', 'da', 'de', 'es', 'fi', 'fr', 'hu', 'it', 'nl', 'pl', 'pt', 'ro', 'sv'}
TERMIUM_LANGS = {'fr', 'es', 'pt'}
ranked = json.load(open(ranked_f))[:TOP]
iate = {'I' + e['id'].replace('IATE-', ''): e for e in json.load(open(iate_f))}
termium = {'T%s-%d' % (r['file'], r['row']): r for r in json.load(open(term_f))}
accept = {}
for l in open(accept_f):
    l = l.split('#')[0].rstrip('\n')
    if l.strip():
        parts = l.split('\t')
        opt = parts[2].split(',') if len(parts) > 2 else []
        accept.setdefault(parts[0].strip().lower(), []).append((parts[1].strip(), opt))

IATE_HIGH = {'6821', '6816'}
IATE_MED = ('68', '64', '48', '66', '3236', '3606', '36')
T_HIGH = re.compile(r'Machine-Tooling|Machine Tools|Industrial Tools|Tools and Equipment \(Mechanics\)|Hand Tools|'
                    r'Mechanical Components|Mechanical Construction|Mechanical Transmission|Machine Shafts|'
                    r'Gears and Friction|Joining Elements|Bearings|Machinery|Sheet Metal|Welding|Metal Forming|'
                    r'Foundry|Plastics Manufacturing|Assembly Mechanics|Oxygen Cutting')
GOOD = re.compile(r'correct|standardized|officially approved')
RANK = {'high': 3, 'medium': 2, 'low': 1}


def iate_pick(e, lg):
    codes = set()
    for s in e['subj']:
        codes |= {c.strip() for c in s.split(',') if c.strip()}
    cls = 2 if codes & IATE_HIGH else 1 if any(c.startswith(IATE_MED) for c in codes) else 0
    tigs = e['langs'].get(lg, [])
    if not tigs:
        return None
    tigs = sorted(tigs, key=lambda t: (-(int(t[1]) if t[1] and t[1].isdigit() else 0), t[2] != 'fullForm'))
    t, rel, _ = tigs[0]
    rel = int(rel) if rel and rel.isdigit() else 0
    if cls == 2 and rel >= 3:
        conf = 'high'
    elif (cls == 2 and rel == 2) or (cls == 1 and rel >= 3):
        conf = 'medium'
    else:
        conf = 'low'
    return t.strip(), conf


def termium_pick(r, lg):
    t = (r.get(lg) or '').strip()
    if not t:
        return None
    p = r.get(lg + '_param') or ''
    if 'avoid' in p:
        return None
    if not GOOD.search(p):
        return t, 'low'
    return t, 'high' if T_HIGH.search(r['subj'] or '') else 'medium'

result = []
for rank, d in enumerate(ranked, 1):
    acc = accept.get(d['term'].lower(), [])
    langs = {}
    for lg in LANGS:
        cands = []
        for i, (sid, opt) in enumerate(acc):
            if '-' + lg in opt:
                continue
            if sid.startswith('I') and lg in IATE_LANGS:
                p = iate_pick(iate[sid], lg)
                src = 'IATE ' + sid[1:]
            elif sid.startswith('T') and lg in TERMIUM_LANGS:
                p = termium_pick(termium[sid], lg)
                src = 'TERMIUM ' + sid[1:]
            else:
                p = None
            if p:
                conf = 'low' if 'low' in opt else p[1]
                cands.append((RANK[conf], -i, p[0], conf, src))
        cands.sort(reverse=True)
        if cands:
            b = cands[0]
            alt = next((c for c in cands[1:] if c[2].lower() != b[2].lower()), None)
            langs[lg] = {'native': b[2], 'source': b[4], 'conf': b[3],
                         'alt': f'{alt[2]} ({alt[4]}, {alt[3]})' if alt else ''}
        else:
            if lg not in IATE_LANGS and lg not in TERMIUM_LANGS:
                note = 'not covered by IATE or TERMIUM'
            elif acc:
                note = 'accepted entry has no term in this language'
            else:
                note = 'no termbase entry in the shop sense'
            langs[lg] = {'native': '', 'source': '', 'conf': 'needs book source', 'alt': note}
    result.append({'rank': rank, **d, 'langs': langs})
json.dump(result, open(out_f, 'w'), ensure_ascii=False, indent=0)
filled = sum(1 for r in result for v in r['langs'].values() if v['native'])
print('terms', len(result), 'with accepted entries', sum(1 for r in result if accept.get(r['term'].lower())), 'filled cells', filled)
