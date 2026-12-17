# Provenance: scans the TERMIUM Plus open-data CSVs (Government of Canada); keeps records whose English term or synonym equals one of our terms; our own code (CamCraftLabs#593).
# Usage: python3 -I termium_scan.py <folder of unzipped subject folders> ranked.json termium_hits.json
# Keeps only subject, terms and their parameters (no textual supports / definitions).
import sys, csv, json, glob, os
root, ranked_f, out_f = sys.argv[1:4]
csv.field_size_limit(10**9)
ranked = json.load(open(ranked_f))


def norm(s):
    return ' '.join(s.lower().replace('-', ' ').split())

want = set()
for d in ranked:
    t = norm(d['term'])
    want |= {t, t + 's', t + 'es'}
want |= {'milling cutter', 'end milling cutter', 'cutting tool', 'tool holder', 'feed rate', 'rate of feed',
         'parting off', 'machine vice', 'vice', 'centre drill', 'chuck jaw', 'tool path', 'cutter path',
         'down milling', 'up milling', 'step over', 'finish machining', 'rough machining', 'counter bore',
         'post processor', 'postprocessor', 'numerical control', 'workpiece'}
out = []
for f in sorted(glob.glob(os.path.join(root, '*', '*.csv'))):
    code = os.path.basename(f).rsplit('_', 1)[-1][:-4]
    with open(f, encoding='utf-8-sig', newline='') as fh:
        for i, r in enumerate(csv.DictReader(fh), start=2):
            ens = [r.get('TERM_EN') or ''] + [s for s in (r.get('SYNONYMS_EN') or '').split(';')]
            hit = [e for e in ens if norm(e) in want]
            if not hit:
                continue
            out.append({
                'file': code, 'row': i, 'subj': r.get('SUBJECT_EN'), 'en': [e.strip() for e in ens if e.strip()],
                'en_param': r.get('TERM_EN_PARAMETER'),
                'fr': r.get('TERME_FR'), 'fr_param': r.get('TERME_FR_PARAMETRE'), 'fr_syn': r.get('SYNONYMES_FR'),
                'es': r.get('TERME_TERM_ES'), 'es_param': r.get('TERME_TERM_PARAM_ES'),
                'pt': r.get('TERME_TERM_PT'), 'pt_param': r.get('TERME_TERM_PARAM_PT'),
            })
json.dump(out, open(out_f, 'w'), ensure_ascii=False)
print(len(out), 'records kept')
