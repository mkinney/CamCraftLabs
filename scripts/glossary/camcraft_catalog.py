# Provenance: stores a CamCraft catalogue patch (assets/i18n/<tag>.toml format) in parts under 400 lines and joins the parts into the one file CamCraft reads; our own code (CamCraftLabs#662 piece 5).
# Usage: python3 -I camcraft_catalog.py data/camcraft-i18n <tag> <output .toml> [--with-unchecked]
# Joins the `ready` lines only; --with-unchecked adds the lines that still need a native check.
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # python3 -I leaves the script's folder off the path
import camcraft_terms as ct  # noqa: E402

PART = 350  # rows per stored part: data files stay under 400 lines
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


def part_names(ldir, stem, ext):
    """`stem.ext`, or its parts `stem-1.ext`, `stem-2.ext` ... in number order."""
    rx = re.compile(re.escape(stem) + r'(?:-(\d+))?' + re.escape(ext))
    found = [(int(m.group(1) or 0), f) for f in os.listdir(ldir) for m in [rx.fullmatch(f)] if m]
    return [f for _, f in sorted(found)]


def write_parts(ldir, stem, ext, head, rows):
    """Write `rows` (lines) under `head` (lines) as one file, or as numbered parts; older parts are removed."""
    os.makedirs(ldir, exist_ok=True)
    for old in part_names(ldir, stem, ext):
        os.remove(os.path.join(ldir, old))
    parts = [rows[i:i + PART] for i in range(0, len(rows), PART)] or [[]]
    for n, part in enumerate(parts, 1):
        name = stem + ext if len(parts) == 1 else '%s-%d%s' % (stem, n, ext)
        with open(os.path.join(ldir, name), 'w', encoding='utf-8') as fh:
            fh.write('\n'.join(head + part) + '\n')


def write_catalogue(ldir, lang, rows, ref, kind):
    """<tag>-ready.toml and <tag>-needs-check.toml (or parts): the sections of SECTIONS, in order."""
    head = ['# CamCraft interface: %s (%s). Patch prepared in CamCraftLabs (#662 piece 5), not yet a CamCraft file.' % (
        lang, kind),
        '# Format: assets/i18n/README.md of CamCraft. Keys: the English keys of assets/i18n/zh-CN.toml at %s.' % ref,
        '# Only strings that hold a glossary term (data/glossary); every other key falls back to English.',
        '# Sections are by confidence. Lines under "needs a native check" are proposals for the review sheet.']
    for status in ('ready', 'needs-check'):
        body = []
        for st, sect, title in SECTIONS:
            sel = [(k, r) for k, r in rows.items() if st == status and r['status'] == st and r['translation'] and
                   section_of(r) == sect]
            if sel:
                body += ['# ---- %s (%d) ----' % (title, len(sel))]
                body += ['"%s" = "%s"' % (ct.escape(k), ct.escape(r['translation'])) for k, r in sel]
        write_parts(ldir, '%s-%s' % (lang, status), '.toml', head + [''], body)


def join(ldir, lang, with_unchecked=False):
    """The text of one CamCraft catalogue from the stored parts. ValueError when there is nothing safe to join."""
    head, body, seen = [], [], set()
    for status in ('ready', 'needs-check') if with_unchecked else ('ready',):
        names = part_names(ldir, '%s-%s' % (lang, status), '.toml')
        if not names:
            raise ValueError('%s: no %s-%s.toml' % (ldir, lang, status))
        for name in names:
            with open(os.path.join(ldir, name), encoding='utf-8') as fh:
                top, _, rest = fh.read().partition('\n\n')
            for key, _ in ct.catalog_keys(rest):
                if key in seen:
                    raise ValueError('%s: key %r is in two places' % (name, key))
                seen.add(key)
            head = head or top.split('\n')
            body += rest.rstrip('\n').split('\n')
    if not seen:
        raise ValueError('%s: no lines to join' % lang)
    return '\n'.join(head + [''] + body) + '\n'


def main(argv):
    args = [a for a in argv[1:] if a != '--with-unchecked']
    if len(args) != 3:
        print('usage: camcraft_catalog.py data/camcraft-i18n <tag> <output .toml> [--with-unchecked]', file=sys.stderr)
        return 2
    odir, lang, out = args
    try:
        text = join(os.path.join(odir, lang), lang, '--with-unchecked' in argv)
        with open(out, 'w', encoding='utf-8') as fh:
            fh.write(text)
    except (OSError, ValueError) as err:
        print('error: %s' % err, file=sys.stderr)
        return 1
    print('%s: %d lines of translation' % (out, len(ct.catalog_keys(text))))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
