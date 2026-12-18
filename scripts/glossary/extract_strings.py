# Provenance: dumps the English UI strings of the public CamCraft and SolidCraft repositories (upstream/main, git read only); our own code (CamCraftLabs#593).
# Usage: python3 -I extract_strings.py <camcraft checkout> <solidcraft checkout> <out.jsonl>
import subprocess, re, json, sys

CC, SC, OUT = sys.argv[1:4]


def git(repo, *a):
    return subprocess.run(['git', '-C', repo, *a], capture_output=True, check=True).stdout.decode('utf-8', 'replace')


def unesc(s):
    return s.replace('\\"', '"').replace('\\n', ' ').replace('\\\\', '\\')

strings = {}  # (project, text) -> source

# CamCraft catalog keys
toml = git(CC, 'show', 'upstream/main:assets/i18n/zh-CN.toml')
for line in toml.splitlines():
    m = re.match(r'^"((?:[^"\\]|\\.)*)"\s*=', line)
    if m:
        strings[('camcraft', unesc(m.group(1)))] = 'assets/i18n/zh-CN.toml'

# CamCraft tr()/tf() and UI label literals in Rust sources
files = git(CC, 'ls-tree', '-r', '--name-only', 'upstream/main', 'crates').split('\n')
pat = re.compile(r'\b(?:tr|tf|label|button|on_hover_text|heading|hint_text|tooltip|selectable_label|checkbox|menu_button|small_button|RichText::new)\(\s*(?:&?ui,\s*)?"((?:[^"\\]|\\.)*)"')
for f in files:
    if not f.endswith('.rs') or '/tests/' in f or f.split('/')[1] not in ('app', 'ui', 'ui-kit', 'simview', 'i18n'):
        continue
    src = git(CC, 'show', 'upstream/main:' + f)
    for m in pat.finditer(src):
        t = unesc(m.group(1))
        if len(t) >= 2 and re.search('[A-Za-z]', t):
            strings.setdefault(('camcraft', t), f)
    # UI crates: labels also go through helpers such as prop_row(ui, "Stepover", ..) that call tr() inside,
    # so take every literal that reads as UI text (not test code, not identifiers or paths).
    if (f.split('/')[1] in ('ui', 'ui-kit', 'simview') and 'test' not in f.rsplit('/', 1)[-1]
            and '/examples/' not in f and '/benches/' not in f):
        body = src.split('#[cfg(test)]')[0]
        for line in body.splitlines():
            s = line.strip()
            if s.startswith(('//', '#[', 'assert', 'debug_assert', 'log::', 'tracing::', 'eprintln', 'println')):
                continue
            for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', line):
                t = unesc(m.group(1))
                if (re.search('[A-Za-z]{3}', t) and (t[:1].isupper() or ' ' in t)
                        and not re.match(r'^[A-Za-z0-9_.:/\\-]+$', t) and '::' not in t and not t.startswith('#')):
                    strings.setdefault(('camcraft', t), f)

# SolidCraft English catalog: en.json; most keys are ids, so the value (the English text) is used
en = json.loads(git(SC, 'show', 'upstream/main:assets/locales/en.json'))
for k, v in en.items():
    t = v if isinstance(v, str) and v.strip() else k
    strings[('solidcraft', t)] = 'assets/locales/en.json#' + k

with open(OUT, 'w') as fh:
    for (p, t), s in sorted(strings.items()):
        fh.write(json.dumps({'project': p, 'text': t, 'src': s}, ensure_ascii=False) + '\n')
print(sum(1 for k in strings if k[0] == 'camcraft'), sum(1 for k in strings if k[0] == 'solidcraft'))
