# Provenance: streams the public IATE TBX download (EU) and keeps entries whose English term equals one of our terms; our own code (CamCraftLabs#593).
# Usage: python3 -I iate_scan.py IATE_export.tbx ranked.json iate_hits.json
# Keeps only: entry id, subject field codes, terms + reliability per language. No definitions.
import sys, json, xml.etree.ElementTree as ET
tbx, ranked_f, out_f = sys.argv[1:4]
XL = '{http://www.w3.org/XML/1998/namespace}lang'
ranked = json.load(open(ranked_f))


def norm(s):
    return ' '.join(s.lower().replace('-', ' ').split())

want = set()
for d in ranked:
    t = norm(d['term'])
    want |= {t, t + 's', t + 'es'}
want |= {'milling cutter', 'end milling cutter', 'cutting tool', 'tool holder', 'workpiece', 'blank',
         'numerical control', 'post processor', 'postprocessor', 'feed rate', 'rate of feed',
         'parting off', 'machine vice', 'vice', 'centre drill', 'centre punch', 'chuck jaw', 'lathe chuck',
         'drill chuck', 'cutting edge', 'tool path', 'cutter path', 'down milling', 'up milling',
         'step over', 'step down', 'finish machining', 'rough machining', 'roughing cut', 'finishing cut',
         'draft angle', 'mould draft', 'fillet radius', 'rib', 'shelling', 'counter bore'}
out = []
n = 0
for ev, el in ET.iterparse(tbx, events=('end',)):
    if el.tag != 'termEntry':
        continue
    n += 1
    langs = {}
    for ls in el.findall('langSet'):
        lg = ls.get(XL)
        for tig in ls.findall('tig'):
            t = tig.findtext('term') or ''
            rel = None
            ttype = None
            for d in tig.findall('descrip'):
                if d.get('type') == 'reliabilityCode':
                    rel = d.text
            for tn in tig.findall('termNote'):
                if tn.get('type') == 'termType':
                    ttype = tn.text
            langs.setdefault(lg, []).append([t, rel, ttype])
    en = [norm(t[0]) for t in langs.get('en', [])]
    if any(e in want for e in en):
        subj = []
        for d in el.iter('descrip'):
            if d.get('type') == 'subjectField' and d.text:
                subj += [x.strip() for x in d.text.split(';')]
        out.append({'id': el.get('id'), 'subj': subj, 'langs': langs})
    el.clear()
json.dump(out, open(out_f, 'w'), ensure_ascii=False)
print(n, 'entries read;', len(out), 'kept')
