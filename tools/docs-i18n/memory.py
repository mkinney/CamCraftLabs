# Provenance: the translation memory, one JSON line per segment, found by the hash of its English text; our own code (CamCraftLabs#768).
"""Files: `<memory>/<lang>/<page name>.jsonl`. A segment that several pages share is kept once, with the first page.

A record: hash, source, text, model, date, reviewed (`no`; `yes` when a person has read the segment: set by `review`),
other_sense (glossary terms that the segment uses in another sense, as the translator said).
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import stat
import tempfile

KEYS = ['hash', 'source', 'text', 'model', 'date', 'reviewed', 'other_sense']


def key(source: str) -> str:
    """The hash of the English text. Any change of the text, its code or its links gives a new hash."""
    return hashlib.sha256(source.encode('utf-8')).hexdigest()[:16]


def unique_fields(pairs: list[tuple[str, object]]) -> dict:
    """Refuse ambiguous records, including escaped spellings of the same field."""
    record = {}
    for name, value in pairs:
        if name in record:
            raise ValueError('duplicate memory field: %r' % name)
        record[name] = value
    return record


class Memory:
    def __init__(self, folder: str, lang: str):
        self.folder = os.path.join(folder, lang)
        for path in (folder, self.folder):
            try:
                directory = stat.S_ISDIR(os.stat(path).st_mode)
            except FileNotFoundError:
                directory = not os.path.lexists(path.rstrip(os.sep) or os.sep)
            except NotADirectoryError:
                directory = False
            if not directory:
                raise ValueError('%s: translation memory must be a directory; '
                                 'use --memory for the parent of the language folders' % path)
        self.records: dict[str, dict] = {}
        self.home: dict[str, str] = {}
        for name in sorted(os.listdir(self.folder)) if os.path.isdir(self.folder) else []:
            if name.endswith('.jsonl'):
                self._read(name)

    def _read(self, name: str) -> None:
        try:
            self._read_utf8(name)
        except UnicodeDecodeError as e:
            raise ValueError('%s: memory file is not valid UTF-8' % os.path.join(self.folder, name)) from e

    def _read_utf8(self, name: str) -> None:
        with open(os.path.join(self.folder, name), encoding='utf-8') as fh:
            for n, line in enumerate(fh, 1):
                where = '%s line %d' % (name, n)
                try:
                    r = json.loads(line, object_pairs_hook=unique_fields)
                except RecursionError as e:
                    raise ValueError('%s: memory JSON is nested too deeply' % where) from e
                except json.JSONDecodeError as e:
                    raise ValueError('%s: invalid memory JSON' % where) from e
                except ValueError as e:
                    raise ValueError('%s: %s' % (where, e)) from e
                if (not isinstance(r, dict) or sorted(r) != sorted(KEYS)
                        or not all(isinstance(r[k], str) for k in KEYS if k != 'other_sense')
                        or not isinstance(r['other_sense'], list)
                        or not all(isinstance(t, str) for t in r['other_sense'])):
                    raise ValueError('%s: not a memory record' % where)
                for field in KEYS:
                    values = r[field] if field == 'other_sense' else [r[field]]
                    if any(re.search(r'[\ud800-\udfff]', value) for value in values):
                        raise ValueError('%s: field %s has a lone surrogate' % (where, field))
                if r['reviewed'] not in ('yes', 'no'):
                    raise ValueError('%s: not a memory record' % where)
                for field in KEYS:
                    values = r[field] if field == 'other_sense' else [r[field]]
                    for value in values:
                        try:
                            value.encode('utf-8')
                        except UnicodeEncodeError as e:
                            raise ValueError('%s: %s has a lone surrogate' % (where, field)) from e
                if r['hash'] != key(r['source']):
                    raise ValueError('%s: the hash is not the hash of the source text' % where)
                if r['hash'] in self.records:
                    raise ValueError('%s: the segment is in the memory twice' % where)
                self.records[r['hash']] = r
                self.home[r['hash']] = name

    def get(self, source: str) -> dict | None:
        return self.records.get(key(source))

    def put(self, page: str, source: str, text: str, model: str, date: str, other_sense: list[str]) -> None:
        """A new translation is never `reviewed`; it replaces an unreviewed one only."""
        h = key(source)
        old = self.records.get(h)
        if old and old['reviewed'] == 'yes':
            raise ValueError('segment %s is reviewed; it is not replaced by a machine translation' % h)
        self.records[h] = dict(zip(KEYS, [h, source, text, model, date, 'no', sorted(other_sense)]))
        self.home.setdefault(h, page + '.jsonl')

    def review(self, h: str, text: str, who: str, date: str, other_sense: list[str]) -> None:
        """A text that a person accepted, for a segment that is in the memory. It replaces a reviewed one too."""
        old = self.records[h]
        self.records[h] = dict(zip(KEYS, [h, old['source'], text, '%s, %s' % (old['model'], who), date, 'yes',
                                          sorted(other_sense)]))

    def save(self, order: list[str]) -> None:
        """Writes the files that changed: the records in the order of the pages (`order`: hashes), then the others as
        they were."""
        rank = {h: i for i, h in enumerate(dict.fromkeys(order))}
        files: dict[str, list[str]] = {}
        for h in sorted(self.records, key=lambda h: rank.get(h, len(rank))):
            files.setdefault(self.home[h], []).append(h)
        os.makedirs(self.folder, exist_ok=True)
        for name, hashes in files.items():
            path = os.path.join(self.folder, name)
            text = ''.join(json.dumps(self.records[h], ensure_ascii=False) + '\n' for h in hashes)
            if os.path.exists(path):
                with open(path, encoding='utf-8', newline='') as fh:
                    if fh.read() == text:
                        continue
            self._replace(path, text)

    def _replace(self, path: str, text: str) -> None:
        """Finish a sibling file before atomically replacing one memory page."""
        temporary = None
        try:
            with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', newline='\n',
                                             dir=self.folder, prefix='.memory-', delete=False) as fh:
                temporary = fh.name
                fh.write(text)
                fh.flush()
                os.fsync(fh.fileno())
            if os.path.exists(path):
                os.chmod(temporary, stat.S_IMODE(os.stat(path).st_mode))
            os.replace(temporary, path)
        finally:
            if temporary is not None and os.path.exists(temporary):
                try:
                    os.unlink(temporary)
                except PermissionError:
                    # Windows cannot unlink a temporary that inherited read-only mode.
                    os.chmod(temporary, stat.S_IMODE(os.stat(temporary).st_mode) | stat.S_IWUSR)
                    os.unlink(temporary)
