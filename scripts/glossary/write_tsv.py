# Provenance: writes the glossary TSV files (terms + one file per language) from filled.json and ranked.json; our own code (CamCraftLabs#593).
# Usage: python3 -I write_tsv.py filled.json ranked.json data/glossary <camcraft rev> <solidcraft rev>
import json, sys, os, collections
filled_f, ranked_f, outdir, cc_rev, sc_rev = sys.argv[1:6]
filled = json.load(open(filled_f))
ranked = json.load(open(ranked_f))
LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg'.split()
RISK = {3: 'high', 2: 'medium', 1: 'low'}
os.makedirs(outdir, exist_ok=True)


def clean(s):
    return ' '.join(str(s).replace('\t', ' ').split())


def example(s):
    s = clean(s)
    return '' if ('@' in s or 'http' in s or '/Users/' in s) else s

prov_terms = ('# provenance: shop-term glossary (CamCraftLabs#593), terms counted in the English UI strings of '
              f'CamCraft upstream/main {cc_rev[:10]} and SolidCraft upstream/main {sc_rev[:10]}; meanings are our own words.')
head = 'rank\tterm\trisk\tdomain\tmeaning\tprojects\tcamcraft_strings\tsolidcraft_strings\ttotal_strings\tscore\texample'


def term_rows(items, start):
    out = []
    for i, d in enumerate(items, start):
        out.append('\t'.join([str(i), d['term'], RISK[d['risk']], d['domain'], clean(d['meaning']), d['projects'],
                              str(d['cc']), str(d['sc']), str(d['count']), str(d['score']), example(d['example'])]))
    return out

with open(os.path.join(outdir, 'terms.tsv'), 'w') as fh:
    fh.write('\n'.join([prov_terms, head] + term_rows(ranked[:300], 1)) + '\n')
with open(os.path.join(outdir, 'terms-more.tsv'), 'w') as fh:
    fh.write('\n'.join([prov_terms + ' Ranks 301 and below (no termbase pass yet).', head]
                       + term_rows(ranked[300:], 301)) + '\n')

stats = collections.Counter()
lhead = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote'
for lg in LANGS:
    rows = []
    for t in filled:
        v = t['langs'][lg]
        stats[(lg, v['conf'])] += 1
        note = v.get('alt', '')
        if v['native'] and note:
            note = 'also: ' + note
        rows.append('\t'.join([str(t['rank']), t['term'], clean(t['meaning']), lg, clean(v['native']), v['source'],
                               v['conf'], clean(note)]))
    prov = ('# provenance: shop-term glossary (CamCraftLabs#593), first termbase pass for ' + lg
            + '. Native terms only, from IATE (EU) and TERMIUM Plus (Government of Canada) entries reviewed for the shop sense; '
            'no definitions or contexts copied. Empty cells need a book source.')
    with open(os.path.join(outdir, lg + '.tsv'), 'w') as fh:
        fh.write('\n'.join([prov, lhead] + rows) + '\n')

print('lang\thigh\tmedium\tlow\tfilled\tneeds')
for lg in LANGS:
    h, m, l = stats[(lg, 'high')], stats[(lg, 'medium')], stats[(lg, 'low')]
    print(f"{lg}\t{h}\t{m}\t{l}\t{h + m + l}\t{stats[(lg, 'needs book source')]}")
