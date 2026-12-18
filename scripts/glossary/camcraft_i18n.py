# Provenance: builds CamCraft catalogue patches (assets/i18n/<tag>.toml format) from the Labs glossary, per language, marked by confidence; our own code (CamCraftLabs#662 piece 5).
# Usage: python3 -I camcraft_i18n.py <camcraft checkout> <ref> data/glossary data/camcraft-i18n [--todo DIR]
# Reads CamCraft's English keys (the keys of assets/i18n/zh-CN.toml) with git only; never writes to CamCraft.
# With --todo, writes <DIR>/<tag>-todo.tsv: the strings to compose by hand into data/camcraft-i18n/<tag>/composed.tsv.
import os
import re
import sys
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # python3 -I leaves the script's folder off the path
import camcraft_terms as ct  # noqa: E402

LANGS = ['ro', 'sv', 'nl', 'ja', 'de', 'fr', 'es']  # new catalogues; zh-CN is checked against CamCraft's own
REVIEWED = {'ro', 'sv', 'nl', 'ja', 'zh-CN'}  # languages with a native reviewer; the others are drafts
TRAIL = ' .:…'
# Key-level sense review (read where CamCraft uses the key, `git grep` at the ref). One key is one translation for
# every place that shows it, so a key used in another sense, or in several, cannot be `ready` from a term alone.
OP_NAMES = 'Face Slot Trace Engrave Thread Drill Bore Deburr Swarf Facing Threading Probe Pocket Contour Chamfer Adaptive'
KEY_CHECK = {k: 'operation name (crates/app operation kinds, ribbon): the glossary word may name the tool or the '
                'feature, not the operation' for k in OP_NAMES.split()}
KEY_CHECK.update({
    'Setup': 'ribbon section and page title as well as the clamping', 'SETUP': 'model-tree section heading',
    'Pitch': 'hole-pattern spacing (stock_quick_op/hole_pattern.rs) as well as thread pitch',
    'Offset': 'a radial offset distance (heights_page.rs), not only the work offset',
    'Origin': 'a ribbon command (set the origin)', 'Program': 'post dialog group: program number and name',
})
KEY_OTHER = {'View': 'menu and view mode (UI sense); the glossary term is a drawing view'}
# One language's word for a whole-string term that the draft pass found unfit as a label (translator-notes.md)
LANG_KEY_CHECK = {('es', 'Spindle speed'): 'the book word is the unit (rpm), not the quantity',
                  ('nl', 'Tool'): 'long for a ribbon cell', ('nl', 'tool'): 'long for a ribbon cell',
                  ('de', 'Stepover'): 'the same word as Engagement: two fields would read alike',
                  ('de', 'Engagement'): 'the same word as Stepover: two fields would read alike',
                  ('fr', 'fixture'): '`montage` also means an assembly'}
# Terms CamCraft uses in another sense in every key (the zh-CN filter cannot tell: one Chinese word for both)
TERM_OTHER = {'view': 'a camera or screen view in CamCraft; the glossary term is a drawing view'}
PH = re.compile(r'\{[^{}]*\}')


def cased(key, word, lang):
    k = key.strip().rstrip(TRAIL)
    if lang in ('ja', 'zh-CN'):
        return word
    if len(k) > 1 and k.isupper():
        return word.upper()
    if k[:1].isupper():
        return word[:1].upper() + word[1:]
    return word if lang == 'de' else word[:1].lower() + word[1:]


def suffix(key):
    k = key.rstrip()
    return k[len(k.rstrip(TRAIL)):]


def stems_ok(text, word, lang):
    """The native term is in the translation; for inflected languages its stem (case and endings vary)."""
    if lang in ('ja', 'zh-CN'):
        return word in text
    low = plain(text)
    return all(plain(w)[:max(len(w) - 3, min(len(w) - 1, 3))] in low for w in word.split())


def plain(s):
    """Casefolded, without accents: an inflection may change a vowel's accent (ro `axă` -> `axa`)."""
    return ''.join(c for c in unicodedata.normalize('NFKD', s.casefold()) if not unicodedata.combining(c))


def classify(pairs, terms, meta, words, res, lang):
    """key -> dict(status, translation, terms, note, kind); status ready / needs-check / compose / left."""
    out = {}
    for key, zh in pairs:
        found = ct.find_terms(key, terms)
        if not found:
            continue
        info = []
        for t, s, e in found:
            tier, word, src, why = res.get(t, (None, None, '', 'no source in the glossary'))
            info.append((t, key[s:e], tier, word, src, why, ct.sense(t, zh, words), ct.multisense(meta[t])))
        label = '; '.join('%s=%s [%s %s]' % (t, w or '-', tier or 'none', src) for t, _, tier, w, src, _, _, _ in info)
        row = {'terms': label, 'note': '', 'translation': '', 'kind': 'phrase', 'words': info}
        out[key] = row
        other = [i[0] for i in info if i[6] == 'other']
        unsettled = [i[0] for i in info if i[2] not in ct.SETTLED or (i[7] and i[6] == 'unknown')]
        k = key.strip().rstrip(TRAIL)
        exact = len(info) == 1 and info[0][1].casefold() == k.casefold()
        term_other = [TERM_OTHER[i[0]] for i in info if i[0] in TERM_OTHER]
        if other or key in KEY_OTHER or term_other:
            row.update(status='left', note=KEY_OTHER.get(key) or (term_other[0] if term_other else '') or
                       'another sense: the zh-CN catalogue uses no glossary word for %s' % ', '.join(other))
            continue
        if exact:
            t, matched, tier, word, src, why, sn, multi = info[0]
            row['kind'] = 'term'
            if tier is None:
                row.update(status='left', note='term %s: %s' % (t, why))
            elif tier == ct.K:
                row.update(status='ready', kind='keep-english',
                           note='native review: shops keep the English term; no catalogue line (English fallback)')
            elif matched.casefold() != t.casefold():
                row.update(status='compose', note='plural or variant of %s' % t)
            else:
                text = cased(key, word, lang) + suffix(key)
                long = len(word.split()) > len(k.split()) + 1
                held = KEY_CHECK.get(key) or LANG_KEY_CHECK.get((lang, key))
                if tier in (ct.A, ct.B) and not (multi and sn == 'unknown') and not held and not long:
                    row.update(status='ready', translation=text, note=tier)
                else:
                    why = (held or ('term has two senses; sense not shown by zh-CN' if multi and
                           sn == 'unknown' else '') or ('long for a label' if long else '') or why)
                    row.update(status='needs-check', translation=text, note='%s [%s]' % (why, tier))
                if text == key:  # same as English: the fallback already shows it, and check.py flags such a line
                    row.update(translation='', note=row['note'] + '; same as English, no catalogue line')
            continue
        if unsettled:
            row.update(status='left', note='term not settled: %s' % ', '.join(unsettled))
        else:
            row.update(status='compose', note='composed; terms settled')
    return out


def check_composed(key, text, row, lang):
    """Reason the composed translation is refused, or '' when it uses every term and keeps the placeholders."""
    if not text.strip():
        return 'empty'
    if text.startswith('SKIP:'):  # the translator found that a glossary word does not fit this string
        return 'translator: ' + text[5:].strip()
    if sorted(PH.findall(key)) != sorted(PH.findall(text)):
        return 'placeholders differ'
    if key.count('\n') != text.count('\n'):
        return 'line breaks differ'
    for t, _, tier, word, _, _, _, _ in row['words']:
        need = t if tier == ct.K else word
        if need and not stems_ok(text, need, lang):
            return 'does not use the term %s=%s' % (t, need)
    return ''


def load_composed(ldir):
    """composed.tsv, or its parts composed-1.tsv ...: key -> our translation (or `SKIP: reason`)."""
    out = {}
    for name in sorted(f for f in os.listdir(ldir) if re.fullmatch(r'composed(-\d+)?\.tsv', f)):
        for r in ct.tsv(os.path.join(ldir, name)):
            out[ct.unescape(r['key'])] = ct.unescape(r.get('translation', ''))
    return out


SECTIONS = [
    ('ready', ct.A, 'ready: one glossary term, settled by a native review'),
    ('ready', ct.B, 'ready: one glossary term, settled by books (high: a dictionary or two sources agree)'),
    ('needs-check', 'term', 'needs a native check: one glossary term from a candidate source (book medium, termbase, catalogue)'),
    ('needs-check', 'composed', 'needs a native check: our own wording around settled glossary terms'),
]


def section_of(row):
    if row['status'] == 'ready':
        return row['note']
    return 'composed' if row['kind'] == 'phrase' or row['note'].startswith(('composed', 'plural')) else 'term'


def write_toml(path, lang, rows, ref):
    head = ['# CamCraft interface: %s (%s). Patch prepared in CamCraftLabs (#662 piece 5), not yet a CamCraft file.' % (
        lang, 'draft' if lang not in REVIEWED else 'for native review'),
        '# Format: assets/i18n/README.md of CamCraft. Keys: the English keys of assets/i18n/zh-CN.toml at %s.' % ref,
        '# Only strings that hold a glossary term (data/glossary); every other key falls back to English.',
        '# Sections are by confidence. Lines under "needs a native check" are proposals for the review sheet.', '']
    body = []
    for status, sect, title in SECTIONS:
        sel = [(k, r) for k, r in rows.items() if r['status'] == status and r['translation'] and section_of(r) == sect]
        if sel:
            body += ['# ---- %s (%d) ----' % (title, len(sel))]
            body += ['"%s" = "%s"' % (ct.escape(k), ct.escape(r['translation'])) for k, r in sel] + ['']
    with open(path, 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(head + body).rstrip('\n') + '\n')


PART = 350  # rows per TSV part: data files stay under 400 lines (the .toml catalogue is one file, as in CamCraft)


def write_tsv(path, provenance, cols, rows):
    """Write `path`, or `name-1.tsv`, `name-2.tsv` ... when the rows do not fit in one part."""
    base = path[:-4]
    for old in [f for f in os.listdir(os.path.dirname(path)) if re.fullmatch(
            re.escape(os.path.basename(base)) + r'(-\d+)?\.tsv', f)]:
        os.remove(os.path.join(os.path.dirname(path), old))
    rows = list(rows)
    parts = [rows[i:i + PART] for i in range(0, len(rows), PART)] or [[]]
    for n, part in enumerate(parts, 1):
        name = path if len(parts) == 1 else '%s-%d.tsv' % (base, n)
        with open(name, 'w', encoding='utf-8') as fh:
            fh.write('# provenance: ' + provenance + '\n' + '\t'.join(cols) + '\n')
            for r in part:
                fh.write('\t'.join(ct.escape(str(x)).replace('\t', ' ') for x in r) + '\n')


def run_lang(lang, pairs, terms, meta, words, gdir, odir, ref, todo):
    rows = classify(pairs, terms, meta, words, ct.resolve(gdir, lang), lang)
    ldir = os.path.join(odir, lang)
    os.makedirs(ldir, exist_ok=True)
    composed = load_composed(ldir)
    if composed:  # keep the hand-made file in parts under 400 lines, with its own provenance line
        first = sorted(f for f in os.listdir(ldir) if re.fullmatch(r'composed(-\d+)?\.tsv', f))[0]
        with open(os.path.join(ldir, first), encoding='utf-8') as fh:
            prov = fh.readline()[len('# provenance: '):].strip()
        write_tsv(os.path.join(ldir, 'composed.tsv'), prov, ['key', 'translation'], composed.items())
    pending = []
    for key, row in rows.items():
        if row['status'] != 'compose':
            continue
        text = composed.get(key)
        if text is not None and not text.startswith('SKIP:') and text.strip():
            # the UI joins a key to its neighbours: keep the key's own leading and trailing spaces and breaks
            text = key[:len(key) - len(key.lstrip())] + text.strip() + key[len(key.rstrip()):]
        why =check_composed(key, text, row, lang) if text is not None else 'not composed yet'
        if why:
            row.update(status='left', note='%s (%s)' % (row['note'], why))
            pending.append(key)
        elif text == key:  # the same words in this language: no line, the English fallback shows them
            row.update(status='needs-check', note=row['note'] + '; same as English, no catalogue line')
        else:
            row.update(status='needs-check', translation=text)
    if todo:
        write_tsv(os.path.join(todo, lang + '-todo.tsv'), 'strings to compose for %s' % lang, ['key', 'terms'],
                  [(k, rows[k]['terms']) for k in pending if 'not composed yet' in rows[k]['note']])
    write_toml(os.path.join(ldir, lang + '.toml'), lang, rows, ref)
    prov = 'CamCraftLabs#662 piece 5, %s; CamCraft keys at %s; terms from data/glossary' % (lang, ref)
    cols = ['key', 'proposed', 'terms', 'why']
    write_tsv(os.path.join(ldir, 'native-check.tsv'), prov + ': strings that need a native check', cols,
              [(k, r['translation'], r['terms'], r['note']) for k, r in rows.items() if r['status'] == 'needs-check'])
    write_tsv(os.path.join(ldir, 'left.tsv'), prov + ': strings left in English, with the reason', ['key', 'terms', 'why'],
              [(k, r['terms'], r['note']) for k, r in rows.items() if r['status'] == 'left'])
    keep = [(k, r['terms']) for k, r in rows.items() if r.get('kind') == 'keep-english']
    if keep:
        write_tsv(os.path.join(ldir, 'keep-english.tsv'), prov + ': ready, kept in English by the native review',
                  ['key', 'terms'], keep)
    return {s: sum(1 for r in rows.values() if r['status'] == s) for s in ('ready', 'needs-check', 'left')}


def main(argv):
    cc, ref, gdir, odir = argv[1:5]
    todo = argv[argv.index('--todo') + 1] if '--todo' in argv else None
    pairs = ct.catalog_keys(ct.git_show(cc, ref, 'assets/i18n/zh-CN.toml'))
    terms, meta = ct.compile_terms(gdir)
    words = ct.zh_words(gdir)
    counts = []
    for lang in LANGS:
        n = run_lang(lang, pairs, terms, meta, words, gdir, odir, ref, todo)
        counts.append((lang, 'draft' if lang not in REVIEWED else 'reviewer', n['ready'], n['needs-check'], n['left']))
    import camcraft_zh  # zh-CN: CamCraft already ships the catalogue; check it against the glossary instead
    n = camcraft_zh.run(pairs, terms, words, gdir, os.path.join(odir, 'zh-CN'), ref, write_tsv)
    counts.append(('zh-CN', 'reviewer (catalogue check)', n['ready'], n['needs-check'], n['left']))
    write_tsv(os.path.join(odir, 'counts.tsv'), 'CamCraftLabs#662 piece 5: strings per language, CamCraft keys at %s'
              % ref, ['lang', 'kind', 'ready', 'needs-check', 'left'], counts)
    for c in counts:
        print('\t'.join(str(x) for x in c))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
