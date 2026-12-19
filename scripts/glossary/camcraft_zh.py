# Provenance: checks CamCraft's shipped zh-CN catalogue against the Labs glossary (which zh-CN strings use a glossary word, which use none, where the catalogue's word differs from the books); our own code (CamCraftLabs#662 piece 5).
# Called by camcraft_i18n.py. CamCraft already ships zh-CN, so no new lines are proposed: only a list for the reviewer.
import os

import camcraft_terms as ct


def run(pairs, terms, words, gdir, odir, ref, write_tsv):
    os.makedirs(odir, exist_ok=True)
    res = ct.resolve(gdir, 'zh-CN')
    own = {r['term']: r['native_term'] for r in ct.tsv(os.path.join(gdir, 'zh-CN-camcraft.tsv'))}
    counts = {'ready': 0, 'needs-check': 0, 'left': 0}
    check, left, uses = [], [], {}
    for key, zh in pairs:
        found = ct.find_terms(key, terms)
        if not found:
            continue
        senses = [(t, ct.sense(t, zh, words)) for t, _, _ in found]
        other = [t for t, s in senses if s == 'other']
        unknown = [t for t, s in senses if s == 'unknown']
        label = '; '.join('%s=%s' % (t, '/'.join(sorted(words.get(t, [])))) for t, _ in senses)
        for t, s in senses:
            if s == 'shop' and own.get(t) and own[t] in zh:
                uses[t] = uses.get(t, 0) + 1
        if other:
            counts['needs-check'] += 1
            check.append((key, zh, label, 'uses no glossary word for %s: another sense, or a different word'
                          % ', '.join(other)))
        elif unknown:
            counts['left'] += 1
            left.append((key, label, 'the glossary has no zh-CN word for %s' % ', '.join(unknown)))
        else:
            counts['ready'] += 1
    diff = []
    for t, word in sorted(own.items()):
        tier, book, src, _ = res.get(t, (None, None, '', ''))
        if tier == ct.B and book and book != word and book not in word:
            diff.append((t, word, book, src, uses.get(t, 0)))
    prov = 'CamCraftLabs#662 piece 5, zh-CN; CamCraft assets/i18n/zh-CN.toml at %s against data/glossary' % ref
    write_tsv(os.path.join(odir, 'native-check.tsv'), prov + ': strings whose translation uses no glossary word',
              ['key', 'catalogue', 'glossary words', 'why'], check)
    write_tsv(os.path.join(odir, 'left.tsv'), prov + ': strings not checked (no zh-CN word in the glossary)',
              ['key', 'terms', 'why'], left)
    write_tsv(os.path.join(odir, 'term-differs.tsv'), prov + ': terms where the catalogue word differs from the '
              'book-high word', ['term', 'catalogue word', 'book word', 'book source', 'strings with the catalogue word'],
              diff)
    return counts
