# Provenance: reads the text catalogs of the two plugins and of their checkers; our own code (CamCraftLabs#1676).
"""The texts that the plugins already have, as {id: (English, {language: translation})}.

A page takes such a text from there, so that the page and the plugin say the same thing. The ids are those of
the catalogs, with the name of the crate before them: "moldability-plugin:summary.none".
"""

from __future__ import annotations

import json
import re
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STRING = r'"((?:[^"\\]|\\.|\\\n)*)"'
ENTRY = re.compile(r'\(\s*"([\w.-]+)"' + r',\s*' + STRING, re.S)


def load(path: Path):
    return json.loads(path.read_text(encoding='utf-8'))


def rust_texts(folder: Path, name: str) -> dict[str, str]:
    """The ("id", "text") pairs of the English catalog of a crate."""
    out = {}
    for path in [p for p in (folder / (name + '.rs'), *sorted(folder.glob(name + '*/*.rs')), *sorted(folder.glob(name + '_*.rs')))
                 if p.is_file()]:
        for text_id, text in ENTRY.findall(path.read_text(encoding='utf-8')):
            out[text_id] = json.loads('"%s"' % re.sub(r'\\\n\s*', '', text), strict=False)
    return out


def short_hash(text: str) -> str:
    """The name of a text without an id of its own: FNV-1a, 32 bits."""
    h = 0x811c9dc5
    for byte in text.encode('utf-8'):
        h = (h ^ byte) * 0x01000193 & 0xffffffff
    return '%08x' % h


def data_texts() -> dict[str, dict[str, str]]:
    """The names that the checkers take from data/: the presses, the titles of the mold rules and the materials."""
    mold, machinability = {}, {}
    for path in sorted((ROOT / 'data/mold/machines').glob('*.json')):
        record = load(path)
        mold['mold.machine.%s.name' % path.stem] = record['name']
        for key, value in record['values'].items():
            if value.get('text'):
                mold['mold.machine.%s.values.%s.text' % (path.stem, key)] = value['text']
    for path in sorted((ROOT / 'data/mold/rules').glob('*.json')):
        mold['mold.rule.%s.title' % path.stem] = load(path)['title']
    materials = load(ROOT / 'data/machinability/materials.json')
    for name, material in materials['materials'].items():
        machinability['machinability.materials.materials.%s.name' % name] = material['name']
    for group in materials['list']:
        machinability['machinability.materials.list.%s.group' % short_hash(group['group'])] = group['group']
    return {'mold': mold, 'machinability': machinability}


@lru_cache(maxsize=None)
def catalogs() -> dict[str, tuple[str, dict[str, str]]]:
    crates = ROOT / 'crates'
    data = data_texts()
    english = {
        'moldability-plugin': load(crates / 'moldability-plugin/locales/en.json'),
        'mold': {**rust_texts(crates / 'mold/src/catalog', 'en'), **data['mold']},
        'machinability': {**rust_texts(crates / 'machinability/src/text', 'en'), **data['machinability']},
        'machinability-plugin': rust_texts(crates / 'machinability-plugin/src/text', 'en'),
    }
    out = {}
    for crate, texts in english.items():
        translated: dict[str, dict[str, str]] = {}
        folder = crates / crate / 'locales'
        for path in sorted([*folder.glob('*.json'), *folder.glob('*/*.json')]):
            language = path.stem if path.parent == folder else path.parent.name
            if language == 'en':
                continue
            for text_id, row in load(path).items():
                if not text_id.startswith('_'):
                    translated.setdefault(text_id, {})[language] = row['text'] if isinstance(row, dict) else row
        for text_id, text in texts.items():
            if text_id in translated:
                out['%s:%s' % (crate, text_id)] = (text, translated[text_id])
    return out
