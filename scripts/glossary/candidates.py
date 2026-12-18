# Provenance: prints IATE/TERMIUM candidate entries per term (ids, subjects, terms only) for the manual sense review; our own code (CamCraftLabs#593).
# Usage: python3 -I candidates.py ranked.json iate_hits.json termium_hits.json <first rank> <last rank>
import json, sys, re
ranked_f, iate_f, term_f, lo, hi = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
ranked = json.load(open(ranked_f))
iate = json.load(open(iate_f))
termium = json.load(open(term_f))
IATE_HIGH = {'6821', '6816'}
MED = ('68', '64', '48', '66', '3236', '3606')
T_ANY = re.compile(r'Machin|Tool|Mechan|Gear|Joining|Coupling|Bearing|Sheet Metal|Weld|Metal|Foundry|Casting|Plastic|'
                   r'Industrial|Assembly|Computer Graphics|Automation|Engineering|Metrology|Measuring|Aero|Aircraft|Robot|Drawing|Design')


def norm(s):
    return ' '.join(s.lower().replace('-', ' ').split())


def codes(e):
    c = set()
    for s in e['subj']:
        c |= {x.strip() for x in s.split(',') if x.strip()}
    return c

for rank, d in enumerate(ranked[lo - 1:hi], lo):
    tf = {norm(d['term']), norm(d['term']) + 's', norm(d['term']) + 'es'}
    print(f"## {rank} {d['term']} :: {d['meaning'][:70]}")
    rows = []
    for e in iate:
        ens = [t[0] for t in e['langs'].get('en', [])]
        if not {norm(x) for x in ens} & tf:
            continue
        c = codes(e)
        cls = 2 if c & IATE_HIGH else 1 if any(x.startswith(MED) for x in c) else 0
        if not cls:
            continue
        de = (e['langs'].get('de') or [['']])[0][0]
        fr = (e['langs'].get('fr') or [['']])[0][0]
        rows.append((cls, len(e['langs']), f"  I{e['id'][5:]} {','.join(sorted(c))} en={'/'.join(ens[:3])} de={de} fr={fr}"))
    for r in termium:
        if not {norm(x) for x in r['en']} & tf:
            continue
        if not T_ANY.search(r['subj'] or ''):
            continue
        rows.append((1, 3, f"  T{r['file']}-{r['row']} [{r['subj']}] en={'/'.join(r['en'][:3])} fr={r['fr']} es={r['es']}"))
    rows.sort(key=lambda x: (-x[0], -x[1]))
    for r in rows[:9]:
        print(r[2][:230])
