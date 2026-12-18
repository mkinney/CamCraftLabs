# Provenance: checks the reviewed catalog picks (native term + one message id) against the CamCraft and SolidCraft catalogs and writes data/glossary/<lang>-<project>.tsv; our own code (CamCraftLabs#593).
# Usage: python3 -I catalog_fill.py <camcraft checkout> <solidcraft checkout> data/glossary <review dir>
# <review dir> holds <label>.decisions.tsv (rank, term, native_term, message_id, consistency, others) from the review.
import json, os, re, subprocess, sys

CC, SC, GDIR, RDIR = sys.argv[1:5]
ACRO = re.compile(r'^[A-Z0-9&+\-]+$')
# label -> (project, repo, path, language, partial catalog)
CATALOGS = {'sc-ja': ('SolidCraft', SC, 'assets/locales/ja.json', 'ja', False),
            'sc-zh': ('SolidCraft', SC, 'assets/locales/zh.json', 'zh-CN', False),
            'sc-ar': ('SolidCraft', SC, 'assets/locales/ar.json', 'ar', False),
            'sc-de': ('SolidCraft', SC, 'assets/locales/de.json', 'de', True),
            'sc-ko': ('SolidCraft', SC, 'assets/locales/ko.json', 'ko', True),
            'cc-zh': ('CamCraft', CC, 'assets/i18n/zh-CN.toml', 'zh-CN', False)}
PATHS = {(v[3], v[0]): v[2] for v in CATALOGS.values()}
# picks of the review that use the term in a sense other than the glossary meaning: left out
DROP = {('sc-ja', 'insert'): 'UI insert, not a cutting insert', ('sc-zh', 'insert'): 'UI insert, not a cutting insert',
        ('sc-ar', 'insert'): 'UI insert, not a cutting insert', ('sc-ja', 'tab'): 'sheet-metal tab, not a holding tab',
        ('sc-ja', 'tabs'): 'sheet-metal tab, not a holding tab', ('sc-ja', 'travel'): '3D-mouse cap stroke, not axis travel',
        ('sc-zh', 'reach'): 'the verb "to reach"', ('sc-de', 'reach'): 'the verb "to reach"',
        ('sc-zh', 'block'): 'a solid block, not an NC block', ('sc-ko', 'block'): 'a solid block, not an NC block',
        ('sc-ar', 'block'): 'a solid block, not an NC block', ('sc-de', 'block'): 'a solid block, not an NC block',
        ('sc-ar', 'pass'): 'a weld pass, not a cutting pass', ('sc-ar', 'table'): 'a data table, not a machine table',
        ('cc-zh', 'fit'): 'curve fitting, not a mechanical fit'}
TERM_LIST = (8, 9)  # CamCraft zh-CN.toml: the translator's term list in the header comment (lines 8-9)


def git(repo, *a):
    return subprocess.run(['git', '-C', repo, *a], capture_output=True, check=True).stdout.decode('utf-8', 'replace')


def pattern(term):  # the same matching as count_terms.py
    parts = re.split(r'[\s\-]+', term)
    body = r'[\s\-]?'.join(re.escape(p) for p in parts)
    if ACRO.match(term) and len(term) <= 5:
        return re.compile(r'(?<![A-Za-z0-9])' + body + r's?(?![A-Za-z0-9])')
    suffix = r'(?:s|es|ed|ing)?' if len(parts) > 1 or len(term) > 3 else r's?'
    return re.compile(r'(?<![A-Za-z0-9])' + body + suffix + r'(?![A-Za-z])', re.I)


def uses(term, en):  # the term or its -ies plural (assembly -> assemblies)
    return pattern(term).search(en) or (term.endswith('y') and pattern(term[:-1] + 'ies').search(en))


def clean(s):
    return ' '.join(str(s).replace('\t', ' ').split())


def tsv(path):
    lines = [l.rstrip('\n') for l in open(path, encoding='utf-8') if l.strip() and not l.startswith('#')]
    head = lines[0].split('\t')
    return [dict(zip(head, l.split('\t'))) for l in lines[1:]]


def messages(proj, repo, path):
    """message id -> (English, translation); CamCraft ids are 'line N'."""
    text = git(repo, 'show', 'upstream/main:' + path)
    if proj == 'SolidCraft':
        en = json.loads(git(repo, 'show', 'upstream/main:assets/locales/en.json'))
        return {k: (en.get(k, ''), v) for k, v in json.loads(text).items()}, ''
    out = {}
    lines = text.splitlines()
    for n, line in enumerate(lines, 1):
        m = re.match(r'^"((?:[^"\\]|\\.)*)"\s*=\s*"((?:[^"\\]|\\.)*)"', line)
        if m:
            out[f'line {n}'] = (m.group(1), m.group(2))
    return out, ' '.join(lines[TERM_LIST[0] - 1:TERM_LIST[1]])

terms = {t['term']: t for t in tsv(os.path.join(GDIR, 'terms.tsv'))}
shas = {'SolidCraft': git(SC, 'rev-parse', '--short=9', 'upstream/main').strip(),
        'CamCraft': git(CC, 'rev-parse', '--short=9', 'upstream/main').strip()}
picks, rejected = {}, []
for label, (proj, repo, path, lg, partial) in CATALOGS.items():
    msgs, term_list = messages(proj, repo, path)
    for d in tsv(os.path.join(RDIR, label + '.decisions.tsv')):
        term, native, mid = d['term'], clean(d['native_term']), d['message_id'].strip()
        if proj == 'CamCraft':
            mid = 'term list (lines %d-%d)' % TERM_LIST if mid == 'terms' else re.sub(r'^L', 'line ', mid)
        t = terms.get(term)
        if mid.startswith('term list'):
            ok = t and re.search(r'(?<![a-z])' + re.escape(term.lower()) + r' ' + re.escape(native), term_list, re.I)
        else:
            en, tr = msgs.get(mid, ('', ''))
            ok = t and native and len(native) <= 40 and uses(term, en) and native in tr
        if not ok or (label, term) in DROP:
            rejected.append((label, term, native, mid, DROP.get((label, term), 'citation check failed')))
            continue
        varies = d['consistency'].strip() == 'varies'
        support = sum(1 for en, tr in msgs.values() if native in tr and uses(term, en))
        conf = 'medium' if varies or partial or support < 2 else 'high'
        note = ('catalog varies; also: ' + clean(d.get('others', ''))) if varies and d.get('others', '').strip() else ''
        note = '; '.join(x for x in ('partial catalog' if partial else '', 'one message' if support < 2 else '', note) if x)
        picks.setdefault((lg, proj), {})[term] = dict(native=native, conf=conf, note=note,
                                                       source=f'{proj} {path}@{shas[proj]} {mid}')


def norm(s):
    return re.sub(r'[\s\-]', '', s.lower())

disagree = []
for (lg, proj), rows in sorted(picks.items()):
    base = {c['term']: c for c in tsv(os.path.join(GDIR, lg + '.tsv'))}
    other = picks.get((lg, 'CamCraft' if proj == 'SolidCraft' else 'SolidCraft'), {})
    out = []
    for term, t in terms.items():
        p = rows.get(term)
        if not p:
            continue
        notes = [p['note']] if p['note'] else []
        tb = base[term]['native_term']
        if tb and norm(tb) != norm(p['native']):
            notes.append(f"differs from termbase: {tb} ({base[term]['source']})")
            disagree.append((lg, term, proj, 'termbase'))
        o = other.get(term)
        if o and norm(o['native']) != norm(p['native']):
            notes.append(f"differs from {o['source'].split()[0]}: {o['native']}")
            if proj == 'SolidCraft':
                disagree.append((lg, term, 'SolidCraft', 'CamCraft'))
        out.append('\t'.join([t['rank'], term, t['meaning'], lg, p['native'], p['source'], p['conf'], '; '.join(notes)]))
    prov = (f'# provenance: shop-term glossary (CamCraftLabs#593), {lg} terms as used in the {proj} catalog '
            f'{PATHS[(lg, proj)]} at upstream/main '
            f'{shas[proj]}, read for the shop sense; native term and message id only, no message text copied.')
    head = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote'
    with open(os.path.join(GDIR, f'{lg}-{proj.lower()}.tsv'), 'w', encoding='utf-8') as fh:
        fh.write('\n'.join([prov, head] + out) + '\n')
    print(f'{lg}-{proj.lower()}.tsv', len(out), 'high', sum(1 for r in rows.values() if r['conf'] == 'high'),
          'medium', sum(1 for r in rows.values() if r['conf'] == 'medium'))
print('disagreements', len(disagree), {k: sum(1 for d in disagree if d[3] == k) for k in ('termbase', 'CamCraft')})
for r in rejected:
    print('LEFT OUT', *r, sep='\t')
