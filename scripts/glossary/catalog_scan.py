# Provenance: lists, per glossary term, the CamCraft and SolidCraft catalog messages whose English source uses the term, with candidate native words, for the manual catalog review; our own code (CamCraftLabs#593).
# Usage: python3 -I catalog_scan.py <camcraft checkout> <solidcraft checkout> data/glossary/terms.tsv <out dir>
# Reads upstream/main with git only. Writes <out dir>/<catalog>.txt (review sheets) and <out dir>/shas.json.
import collections, json, os, re, subprocess, sys

CC, SC, TERMS, OUT = sys.argv[1:5]
ACRO = re.compile(r'^[A-Z0-9&+\-]+$')
# catalog label -> (repo, path, language)
CATALOGS = {'sc-ja': (SC, 'assets/locales/ja.json', 'ja'), 'sc-zh': (SC, 'assets/locales/zh.json', 'zh-CN'),
            'sc-ar': (SC, 'assets/locales/ar.json', 'ar'), 'sc-de': (SC, 'assets/locales/de.json', 'de'),
            'sc-ko': (SC, 'assets/locales/ko.json', 'ko'), 'cc-zh': (CC, 'assets/i18n/zh-CN.toml', 'zh-CN')}
SAMPLES = 8


def git(repo, *a):
    return subprocess.run(['git', '-C', repo, *a], capture_output=True, check=True).stdout.decode('utf-8', 'replace')


def pattern(term):  # the same matching as count_terms.py
    parts = re.split(r'[\s\-]+', term)
    body = r'[\s\-]?'.join(re.escape(p) for p in parts)
    if ACRO.match(term) and len(term) <= 5:
        return re.compile(r'(?<![A-Za-z0-9])' + body + r's?(?![A-Za-z0-9])')
    suffix = r'(?:s|es|ed|ing)?' if len(parts) > 1 or len(term) > 3 else r's?'
    return re.compile(r'(?<![A-Za-z0-9])' + body + suffix + r'(?![A-Za-z])', re.I)


def unesc(s):
    return s.replace('\\"', '"').replace('\\n', ' ').replace('\\\\', '\\')


def load(repo, path):
    text = git(repo, 'show', 'upstream/main:' + path)
    if path.endswith('.json'):  # message id -> English text of en.json (ids such as ui.trim_tool are not English)
        en = json.loads(git(repo, 'show', 'upstream/main:assets/locales/en.json'))
        return [(k, en[k], v, None) for k, v in json.loads(text).items() if k in en]
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        m = re.match(r'^"((?:[^"\\]|\\.)*)"\s*=\s*"((?:[^"\\]|\\.)*)"', line)
        if m:
            out.append((m.group(1), unesc(m.group(1)), unesc(m.group(2)), n))
    return out


def grams(s, lg):
    if lg in ('ja', 'zh-CN'):
        s = re.sub(r'[\sA-Za-z0-9\W_]+', ' ', s)
        return {s[i:i + n] for n in (2, 3, 4) for i in range(len(s) - n + 1) if ' ' not in s[i:i + n]}
    words = re.findall(r'\w+', s.lower())
    if lg == 'de':
        return set(words) | {w[i:i + n] for w in words if len(w) > 9 for n in (5, 6, 7, 8) for i in range(len(w) - n + 1)}
    if lg == 'ko':
        return {w[:n] for w in words for n in (2, 3, 4) if len(w) >= n}
    return {w[i:] for w in words for i in (0, 1, 2) if len(w) - i >= 3}  # ar: strip up to two prefix letters

terms = [l.rstrip('\n').split('\t') for l in open(TERMS, encoding='utf-8') if not l.startswith('#')][1:]
os.makedirs(OUT, exist_ok=True)
shas = {'camcraft': git(CC, 'rev-parse', '--short=9', 'upstream/main').strip(),
        'solidcraft': git(SC, 'rev-parse', '--short=9', 'upstream/main').strip()}
json.dump(shas, open(os.path.join(OUT, 'shas.json'), 'w'))
for label, (repo, path, lg) in CATALOGS.items():
    msgs = [m for m in load(repo, path) if m[2].strip() and m[2].strip() != m[1].strip()]
    bg = collections.Counter(g for m in msgs for g in grams(m[2], lg))
    lines = [f'# {label} {path} — {len(msgs)} translated messages']
    for t in terms:
        rank, term, meaning = t[0], t[1], t[4]
        pat = pattern(term)
        hits = [m for m in msgs if pat.search(m[1])]
        lines.append(f'\n## {rank} {term} :: {meaning} :: {len(hits)} messages')
        if not hits:
            continue
        fg = collections.Counter(g for m in hits for g in grams(m[2], lg))
        cands = sorted(fg, key=lambda g: (-(fg[g] / len(hits)) * (fg[g] / bg[g]) * (1 + 0.15 * len(g)), g))
        lines.append('cand: ' + ' | '.join(f'{g} {fg[g]}/{len(hits)}' for g in cands[:8]))
        for m in sorted(hits, key=lambda m: (len(m[1]), m[1]))[:SAMPLES]:
            mid = f'L{m[3]}' if m[3] else m[0] if m[0] != m[1] else '='
            lines.append(f'  {mid} {m[1][:90]!r} => {m[2][:90]!r}')
    with open(os.path.join(OUT, label + '.txt'), 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(lines) + '\n')
    print(label, len(msgs), 'translated messages')
print(shas)
