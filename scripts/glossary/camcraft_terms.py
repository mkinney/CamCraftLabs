# Provenance: ranks the Labs glossary rows per language (native review > book high > termbase and the rest) and finds the glossary terms in CamCraft's catalogue keys; our own code (CamCraftLabs#662 piece 5).
# Library for camcraft_i18n.py. Standard library only; run with python3 -I.
import os
import re
import subprocess

# Tiers, best first. A string is `ready` only when every term in it is tier A or B; `needs-check` when every
# term has at least a tier C source; otherwise it is left in English and listed.
A, B, C, K = 'native-review', 'book-high', 'candidate', 'keep-english'
SETTLED = {A, B, K}


def tsv(path):
    if not os.path.exists(path):
        return []
    with open(path, encoding='utf-8') as fh:
        lines = [(n, line.rstrip('\n')) for n, line in enumerate(fh, 1)
                 if line.strip(' \r\n') and not line.startswith('#')]  # tabs alone are a row of blank cells
    if not lines:
        raise ValueError('%s: missing TSV header' % path)
    head = lines[0][1].split('\t')
    if any(not name.strip() for name in head) or len(set(head)) != len(head):
        raise ValueError('%s:%d: empty or duplicate TSV column' % (path, lines[0][0]))
    rows = []
    for number, line in lines[1:]:
        cells = line.split('\t')
        if len(cells) != len(head):
            raise ValueError('%s:%d: expected %d TSV cells, got %d' %
                             (path, number, len(head), len(cells)))
        rows.append(dict(zip(head, cells)))
    return rows


def catalog_keys(text):
    """(key, value) pairs of a CamCraft catalogue, in file order (format: assets/i18n/README.md)."""
    out = []
    for line in text.splitlines():
        m = re.match(r'^"((?:[^"\\]|\\.)*)"\s*=\s*"((?:[^"\\]|\\.)*)"', line.strip())
        if m:
            out.append((unescape(m.group(1)), unescape(m.group(2))))
    return out


def unescape(s):
    return re.sub(r'\\(["\\nt])', lambda m: {'"': '"', '\\': '\\', 'n': '\n', 't': '\t'}[m.group(1)], s)


def escape(s):
    return s.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n').replace('\t', '\\t')


def git_show(repo, ref, path):
    return subprocess.run(['git', '-C', repo, 'show', '%s:%s' % (ref, path)], capture_output=True,
                          check=True).stdout.decode('utf-8')


def one_term(s):
    """A book or review cell with one term; None for a cell that names several (`a; b`, `a (x); b (y)`)."""
    s = (s or '').strip()
    if not s or ';' in s or ' or ' in s:
        return None
    return re.sub(r'\s*\(.*?\)\s*$', '', s).strip() or None


def resolve(gdir, lang):
    """term -> (tier, native term or None, source, note), the best row per term for one language."""
    out = {}
    for r in tsv(os.path.join(gdir, lang + '-review.tsv')):
        st, word = r['status'], None
        if st == 'confirmed':
            word = one_term(r['shown_term'])
        elif st == 'reviewer-term':
            word = one_term(r['reviewer_term'])
        if st == 'keep-english':
            out[r['term']] = (K, r['term'], 'native review', 'shops keep the English term')
        elif word and len(word.split()) <= 2:
            out[r['term']] = (A, word, 'native review', st)
        elif word:
            out[r['term']] = (C, word, 'native review', 'reviewer gave a description, not a label')
        else:  # see-note or unsure: the reviewer did not settle it; no lower source overrides a native doubt
            out[r['term']] = (None, None, 'native review', st)
    books = {}
    for name in (lang + '-books.tsv', lang + '-books-2.tsv'):
        for r in tsv(os.path.join(gdir, name)):
            books.setdefault(r['term'], []).append(r)
    for term, rows in books.items():
        if term in out:
            continue
        high = {one_term(r['native_term']) for r in rows if r['confidence'] == 'high'}
        split = any('sense:' in r['note'] for r in rows if r['confidence'] == 'high')
        best = [r for r in rows if r['confidence'] == 'high'] or [r for r in rows if r['confidence'] == 'medium']
        if len(high) == 1 and None not in high and not split:
            out[term] = (B, high.pop(), best[0]['source'], 'book high')
        elif best and one_term(best[0]['native_term']):
            why = 'books disagree' if len(high) > 1 else 'book %s' % best[0]['confidence']
            out[term] = (C, one_term(best[0]['native_term']), best[0]['source'], why)
    lower = [(lang + '.tsv', ('high', 'medium')), (lang + '-camcraft.tsv', ('high', 'medium')),
             (lang + '-solidcraft.tsv', ('high', 'medium'))]
    for name, ok in lower:
        for r in tsv(os.path.join(gdir, name)):
            if r['term'] not in out and r['confidence'] in ok and one_term(r['native_term']):
                out[r['term']] = (C, one_term(r['native_term']), r['source'], 'from %s' % name)
    return out


def zh_words(gdir):
    """term -> every zh-CN word the glossary gives for it (CamCraft's catalogue, books, termbase, SolidCraft).

    CamCraft's own zh-CN catalogue is the sense filter: a term in a key is in the glossary sense when the key's
    Chinese translation uses one of these words, in another sense when the glossary knows the term in Chinese
    and the translation uses none of them."""
    words = {}
    for name in ('zh-CN-camcraft.tsv', 'zh-CN-books.tsv', 'zh-CN-books-2.tsv', 'zh-CN.tsv', 'zh-CN-solidcraft.tsv'):
        for r in tsv(os.path.join(gdir, name)):
            if r['confidence'] in ('high', 'medium', 'app UI string'):
                for w in re.split(r'[;；/、]', r['native_term']):
                    w = re.sub(r'[（(].*?[)）]', '', w).strip()
                    if w:
                        words.setdefault(r['term'], set()).add(w)
    return words


def sense(term, zh_value, words):
    """'shop', 'other' or 'unknown' for one term in a key whose zh-CN translation is `zh_value`."""
    known = words.get(term)
    if not known:
        return 'unknown'
    return 'shop' if any(w in zh_value for w in known) else 'other'


def term_regex(term):
    """Whole word, plural, space or hyphen variants; an acronym (`WCS`, `ID`) matches its capitals only."""
    acronym = term.isupper()
    t = re.escape(term if acronym else term.lower()).replace(r'\ ', r'[ -]').replace(r'\-', r'[ -]')
    plural = r'(?:s|es)?' if not term.lower().endswith('y') else ''
    stem = t if not term.lower().endswith('y') else t[:-1] + r'(?:y|ies)'
    return re.compile(r'(?<![\w-])' + stem + plural + r'(?![\w])', 0 if acronym else re.IGNORECASE)


def multisense(meta_row):
    """The glossary meaning names a second sense (`also: ...`, `a; b`)."""
    return 'also' in meta_row['meaning'] or ';' in meta_row['meaning']


def find_terms(key, terms):
    """Glossary terms in `key`, longest first, non-overlapping: [(term, start, end)]."""
    low, taken, found = key, [], []
    for term, rx in terms:
        for m in rx.finditer(low):
            if any(m.start() < e and s < m.end() for s, e in taken):
                continue
            taken.append((m.start(), m.end()))
            found.append((term, m.start(), m.end()))
    return sorted(found, key=lambda x: x[1])


def compile_terms(gdir):
    rows = tsv(os.path.join(gdir, 'terms.tsv'))
    rows.sort(key=lambda r: -len(r['term']))
    return [(r['term'], term_regex(r['term'])) for r in rows], {r['term']: r for r in rows}
