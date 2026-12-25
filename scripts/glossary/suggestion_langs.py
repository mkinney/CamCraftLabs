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
        'mandarin': 'zh-CN', 'flemish': 'nl', 'mandarin chinese': 'zh-CN'}
# What may stand in brackets after a name without a change of the language: the countries and the written forms of the
# language, in the language itself, and for some languages in English too. Any other text there can be another language or
# script, `Chinese (Cantonese)`, or a remark, `Swedish (not native)`: it is not understood, and the reader is asked. A
# country in a script that is not Latin (Greek, Cyrillic, Arabic, Han, ...) gives the question, as every other text does,
# and so does Nynorsk, the other written standard of Norwegian: the names of `no` are Bokmål.
PLACES = {'ca': 'espanya', 'cs': 'cesko', 'da': 'danmark',
          'de': 'germany, austria, switzerland, deutschland, osterreich, schweiz',
          'es': 'spain, mexico, argentina, chile, colombia, peru, latin america, espana',
          'fi': 'suomi', 'fr': 'france, belgium, canada, switzerland, belgique, suisse',
          'gl': 'espana', 'hr': 'hrvatska', 'hu': 'magyarorszag', 'id': 'indonesia',
          'it': 'italy, switzerland, italia, svizzera', 'ja': 'japan', 'ko': 'korea', 'ms': 'malaysia',
          'nl': 'netherlands, the netherlands, belgium, nederland, belgie', 'no': 'norway, norge, bokmal',
          'pl': 'polska', 'pt': 'brazil, portugal, brasil', 'ro': 'romania, moldova',
          'sr': 'srbija', 'sv': 'sweden, finland, sverige',
          'tr': 'turkiye', 'zh-CN': 'china, mainland china, simplified, simplified characters'}
TAIWAN = ('taiwan', 'traditional', 'traditional characters')  # after `Chinese` or `Mandarin`: zh-TW
WORDS = ('No', 'It', 'Hi', 'He')  # English words, when only the first letter is a capital
TAG = r'[a-z]{2}(?:-[A-Z]{2})?'


def fold(name):
    """NAME without capitals and accents: `Français` and `francais` are one."""
    return ''.join(c for c in unicodedata.normalize('NFD', name.casefold()) if not unicodedata.combining(c))


BY_NAME = {fold(name): code for table in ({v: k for k, v in gd.NAMES.items()}, {v: k for k, v in gd.dl.LANGS.items()}, MORE)
           for name, code in table.items()}
NAMES = frozenset(BY_NAME)  # every name of a language, folded; `suggestions.py` reads a name beside an opinion


def one(text):
    """The code of one language: its name in English or in the language itself, `sv`, `SV` or `sv-SE`; or ''. A
    country of PLACES in brackets, `(Finland)`, and the word `language` after a name are set aside."""
    text = ' '.join(text.split()).rstrip('.!')
    code = CODES.get(text.casefold(), '') if text not in WORDS else ''
    if not code and re.fullmatch(r'[a-z]{2}-[A-Za-z]{2}', text) and not text.startswith('zh'):
        code = CODES.get(text[:2], '')
    code = code or BY_NAME.get(fold(text), '')
    if code:
        return code
    if m := re.fullmatch(r'([^()]+)\(([^()]*)\)', text):
        code, place = one(m.group(1)), fold(m.group(2).strip())
        if code == 'zh-CN' and place in TAIWAN:
            return 'zh-TW'
        return code if place and place in PLACES.get(code, '').split(', ') else ''
    m = re.fullmatch(r'([^()]+)\s+language', text, re.IGNORECASE)
    return BY_NAME.get(fold(m.group(1)), '') if m else ''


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
