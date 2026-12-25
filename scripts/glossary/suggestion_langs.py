# Provenance: understands the field `Language` of the form "Got suggestions?", filled in by the page or typed by a reader; our own code (CamCraftLabs#1256).
"""The names come from the site (NAMES of glossary_data.py, LANGS of docs_lib.py), so a new language needs no change here."""
import re
import sys
import unicodedata
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / 'site'))
import glossary_data as gd  # noqa: E402

TAGS = {'pt-BR': 'pt', 'pt-PT': 'pt', 'nb': 'no'}  # languages of the guides with another name in the glossary
CODES = {c.casefold(): c for c in [*gd.NAMES, *gd.dl.LANGS]} | {'zh': 'zh-CN'}
# What people write beside the English name and the language's own name
MORE = {'brazilian portuguese': 'pt', 'portuguese (brazil)': 'pt', 'portuguese (portugal)': 'pt', 'português': 'pt',
        'norsk': 'no', 'bokmål': 'no', 'norwegian bokmål': 'no', 'farsi': 'fa', 'castellano': 'es', 'srpski': 'sr',
        'simplified chinese': 'zh-CN', 'chinese (simplified)': 'zh-CN', '中文': 'zh-CN',
        'traditional chinese': 'zh-TW', 'chinese (traditional)': 'zh-TW',
        # Mandarin is the standard speech, and the page has it as zh-CN; Flemish is Dutch in Belgium
        'mandarin': 'zh-CN', 'flemish': 'nl'}
WORDS = ('No', 'It', 'Hi', 'He')  # English words, when only the first letter is a capital
TAG = r'[a-z]{2}(?:-[A-Z]{2})?'


def fold(name):
    """NAME without capitals and accents: `Français` and `francais` are one."""
    return ''.join(c for c in unicodedata.normalize('NFD', name.casefold()) if not unicodedata.combining(c))


BY_NAME = {fold(name): code for table in ({v: k for k, v in gd.NAMES.items()}, {v: k for k, v in gd.dl.LANGS.items()}, MORE)
           for name, code in table.items()}


def one(text):
    """The code of one language: its name in English or in the language itself, `sv`, `SV` or `sv-SE`; or ''. A
    qualifier that is no code, such as `(Finland)`, and the word `language` after a name are set aside."""
    text = ' '.join(text.split()).rstrip('.!')
    for _ in range(3):
        code = CODES.get(text.casefold(), '') if text not in WORDS else ''
        if not code and re.fullmatch(r'[a-z]{2}-[A-Za-z]{2}', text) and not text.startswith('zh'):
            code = CODES.get(text[:2], '')
        if not code:
            code = BY_NAME.get(fold(text), '')
        if code:
            return code
        smaller = re.sub(r'\s*\([^()]*\)$|\s+language$', '', text, count=1, flags=re.IGNORECASE).strip()
        if not smaller or smaller == text:
            return ''
        text = smaller
    return ''


def codes(text):
    """The languages of the field, as the glossary names them. The page writes `Swedish (sv), Dutch (nl)`. When a part of
    a typed text is not understood, there is none: a guess could put a word into the wrong language."""
    found = []
    for part in re.split(r'[,;/&+\u3001\uff0c\uff1b]| and ', text):
        inside = re.findall(r'\((%s)\)' % TAG, part)
        found += inside or [one(part)] if part.strip() else []
    if '' in found:
        return []
    return list(dict.fromkeys(TAGS.get(c, c) for c in found))
