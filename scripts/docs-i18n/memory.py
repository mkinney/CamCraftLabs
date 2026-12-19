# Provenance: the translation memory of the docs, one JSON line per segment and one file per page and language; our own format (CamCraftLabs#768, docs/decisions/768-docs-translation-memory.md).
# Library for docs_i18n.py. Standard library only.
import json
import os
import re

FIELDS = {'hash': str, 'source': str, 'text': str, 'model': str, 'date': str, 'reviewed': bool}
OPTIONAL = {'other_sense': dict}
LINES = 350  # a file stays under the 400 lines of AGENTS.md


def check_entry(e):
    for name, kind in FIELDS.items():
        if not isinstance(e.get(name), kind):
            raise ValueError('%s is missing or not a %s' % (name, kind.__name__))
    for name in e:
        if name not in FIELDS and not isinstance(e[name], OPTIONAL.get(name, ())):
            raise ValueError('unknown or wrong field %s' % name)
    if not re.fullmatch(r'\d{4}-\d{2}-\d{2}', e['date']):
        raise ValueError('date %s is not YYYY-MM-DD' % e['date'])


class Memory:
    """All translations of one language. The same English in two pages can have two translations."""

    def __init__(self, folder, lang):
        self.root = os.path.join(folder, lang)
        self.pages = {}
        for base, dirs, names in os.walk(self.root):
            dirs.sort()
            for name in sorted(names):
                if name.endswith('.jsonl'):
                    self.read(os.path.join(base, name))
        self.any = {}
        for page in sorted(self.pages):
            for h, e in self.pages[page].items():
                if h not in self.any or (e['reviewed'] and not self.any[h]['reviewed']):
                    self.any[h] = e

    def read(self, path):
        rel = os.path.relpath(path, self.root).replace(os.sep, '/')
        page = re.sub(r'(?:\.\d+)?\.jsonl$', '', rel) + '.md'
        with open(path, encoding='utf-8') as fh:
            for n, line in enumerate(fh, 1):
                try:
                    entry = json.loads(line)
                    check_entry(entry)
                except ValueError as err:
                    raise ValueError('%s line %d: %s' % (path, n, err)) from err
                self.pages.setdefault(page, {})[entry['hash']] = entry

    def find(self, page, segment_hash):
        """The translation made for this page, else one made for another page."""
        return self.pages.get(page, {}).get(segment_hash) or self.any.get(segment_hash)

    def unused(self, page, hashes):
        """Entries of a page whose English is no longer in it: the old text of a changed segment."""
        return [e for h, e in self.pages.get(page, {}).items() if h not in hashes]

    def write(self, page, entries, order):
        """Adds `entries` to the file of `page`, in page order, then the entries that the page no longer uses."""
        have = self.pages.setdefault(page, {})
        have.update((e['hash'], e) for e in entries)
        place = {h: i for i, h in enumerate(dict.fromkeys(order))}
        rows = sorted(have.values(), key=lambda e: place.get(e['hash'], len(place)))
        stem = os.path.join(self.root, *page[:-len('.md')].split('/'))
        os.makedirs(os.path.dirname(stem), exist_ok=True)
        files = []
        for n in range(0, len(rows), LINES):
            files.append(stem + ('.%d' % (n // LINES + 1) if n else '') + '.jsonl')
            with open(files[-1], 'w', encoding='utf-8', newline='\n') as fh:
                fh.writelines(json.dumps(e, ensure_ascii=False) + '\n' for e in rows[n:n + LINES])
        return files
