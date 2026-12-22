# Provenance: merges the reviewed book-pass rows (native term + book/dictionary/manual citation) into the glossary files of data/glossary (CamCraftLabs#593); our own code.
# Usage: python3 -I book_fill.py <review dir> data/glossary <lang> [<lang> ...]
# The review dir holds, per language, <lang>-books.tsv (rank, term, native_term, source, confidence, note),
# <lang>-sources.tsv (id, sha8, kind, language, citation) and <lang>-nosource.txt (rank, term, what was searched).
# It is the output of the manual book review and is not committed; this script checks it and writes
# data/glossary/<lang>-books.tsv, merges data/glossary/book-sources.tsv and marks <lang>.tsv cells that no
# source fills as 'no source found'.
import os
import re
import sys

SOURCE = re.compile(r'^([A-Z0-9][A-Z0-9-]*) (p\. \d+|pp\. \d+-\d+|PDF p\. \d+|p\. L 165/\d+)$')
CONF = {'high', 'medium', 'low'}
KINDS = {'dictionary', 'book', 'manual', 'regulation'}
CATALOGS = ('-solidcraft.tsv', '-camcraft.tsv')
SPLIT_AT = 390
BAD = re.compile(r'/Users/|/home/|~/|@|https?://')


def clean(s):
    return ' '.join(s.replace('\t', ' ').split())


def read_tsv(path):
    with open(path, encoding='utf-8') as fh:
        lines = [l for l in fh.read().splitlines() if l.strip() and not l.startswith('#')]
    head = lines[0].split('\t')
    return [dict(zip(head, l.split('\t'))) for l in lines[1:]]


def glossary(path):
    with open(path, encoding='utf-8') as fh:
        lines = fh.read().splitlines()
    body = [l for l in lines if not l.startswith('#')]
    head = body[0].split('\t')
    return lines[0], head, [dict(zip(head, l.split('\t'))) for l in body[1:]]


def main(review, out, langs):
    _, _, terms = glossary(os.path.join(out, 'terms.tsv'))
    meaning = {t['term']: t['meaning'] for t in terms}
    rank = {t['term']: int(t['rank']) for t in terms}
    src_path = os.path.join(out, 'book-sources.tsv')
    sources = {}
    if os.path.exists(src_path):
        for s in read_tsv(src_path):
            sources[s['id']] = s
    by_sha = {s['sha8']: i for i, s in sources.items() if s['sha8'] != '-'}
    for lg in langs:
        alias = {}
        for s in read_tsv(os.path.join(review, lg + '-sources.tsv')):
            assert s['kind'] in KINDS, (lg, s)
            assert not BAD.search(s['citation']), (lg, s['id'])
            if s['sha8'] != '-' and s['sha8'] in by_sha and by_sha[s['sha8']] != s['id']:
                alias[s['id']] = by_sha[s['sha8']]  # same book filed under another id by another language
                continue
            sources.setdefault(s['id'], {k: clean(s[k]) for k in ('id', 'sha8', 'kind', 'language', 'citation')})
            if s['sha8'] != '-':
                by_sha[s['sha8']] = s['id']
        rows = []
        for r in read_tsv(os.path.join(review, lg + '-books.tsv')):
            term, native = r['term'].strip(), clean(r['native_term'])
            if term not in rank or not native:
                print(f'{lg}: skipped row {r}', file=sys.stderr)
                continue
            m = SOURCE.match(clean(r['source']))
            assert m, (lg, term, r['source'])
            sid = alias.get(m.group(1), m.group(1))
            assert sid in sources, (lg, term, 'unknown source id ' + sid)
            assert r['confidence'].strip() in CONF, (lg, term, r['confidence'])
            assert len(native) <= 60 and not BAD.search(native + r.get('note', '')), (lg, term)
            note = clean(r.get('note', ''))
            for a, b in alias.items():
                note = note.replace(a, b)
            rows.append((rank[term], term, meaning[term], lg, native, sid + ' ' + m.group(2),
                         r['confidence'].strip(), note))
        rows.sort(key=lambda x: x[0])
        prov = (f'# provenance: shop-term glossary (CamCraftLabs#593), book pass for {lg}: native terms read in '
                'technical dictionaries, native shop books, machine manuals and the EU Machinery Regulation '
                '(ids in book-sources.tsv) for the shop sense; one native term and a page per row, no book text copied.')
        head = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote'
        # files stay under 400 lines: a long language is split at rank 150 into -books and -books-2
        parts = [rows] if len(rows) <= SPLIT_AT else [[r for r in rows if r[0] <= 150], [r for r in rows if r[0] > 150]]
        second = os.path.join(out, lg + '-books-2.tsv')
        if len(parts) == 1 and os.path.exists(second):
            os.remove(second)
        for name, part in zip((lg + '-books.tsv', lg + '-books-2.tsv'), parts):
            assert len(part) <= SPLIT_AT, (name, len(part))
            with open(os.path.join(out, name), 'w', encoding='utf-8') as fh:
                fh.write('\n'.join([prov, head] + ['\t'.join(map(str, r)) for r in part]) + '\n')
        mark_no_source(review, out, lg, {r[1] for r in rows})
        print(f'{lg}: {len(rows)} rows, {len({r[1] for r in rows})} terms')
    prov = ('# provenance: shop-term glossary (CamCraftLabs#593), the books, dictionaries, manuals and regulation '
            'cited by the book pass (<lang>-books.tsv); citations only.')
    with open(src_path, 'w', encoding='utf-8') as fh:
        fh.write('\n'.join([prov, 'id\tsha8\tkind\tlanguage\tcitation'] + [
            '\t'.join(sources[i][k] for k in ('id', 'sha8', 'kind', 'language', 'citation'))
            for i in sorted(sources)]) + '\n')


def mark_no_source(review, out, lg, book_terms):
    """A cell with no termbase, catalog or book source becomes 'no source found', with what was searched.
    A book-only language (el, fa, he, id, th, vi: no IATE or TERMIUM coverage, so no <lang>.tsv) has no cells to mark."""
    if not os.path.exists(os.path.join(out, lg + '.tsv')):
        return
    path = os.path.join(review, lg + '-nosource.txt')
    searched = {}
    if os.path.exists(path):
        with open(path, encoding='utf-8') as fh:
            for line in fh.read().splitlines():
                parts = line.split('\t')
                if len(parts) >= 2 and parts[0].strip().isdigit():
                    searched[parts[1].strip()] = clean(parts[2]) if len(parts) > 2 else ''
    catalog = set()
    for name in os.listdir(out):
        if name.startswith(lg + '-') and name.endswith(CATALOGS) and name[len(lg) + 1:].count('-') == 0:
            catalog |= {c['term'] for c in glossary(os.path.join(out, name))[2]}
    prov, head, cells = glossary(os.path.join(out, lg + '.tsv'))
    for c in cells:
        if c['confidence'] == 'no source found' and c['term'] in book_terms:  # a catalog row keeps the searched note
            c['confidence'], c['note'] = 'needs book source', f'no termbase entry; see {lg}-books.tsv'
        if c['native_term'] or c['term'] in book_terms or c['term'] in catalog or c['term'] not in searched:
            continue
        c['confidence'] = 'no source found'
        what = searched[c['term']]
        c['note'] = 'book pass: no source found' + (f' ({what})' if what else '')
    with open(os.path.join(out, lg + '.tsv'), 'w', encoding='utf-8') as fh:
        fh.write('\n'.join([prov, '\t'.join(head)] + ['\t'.join(c[h] for h in head) for c in cells]) + '\n')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
