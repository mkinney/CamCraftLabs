# Provenance: what a translated segment must keep from the English (code, links, numbers with units, file names) and the check for it; our own code (CamCraftLabs#768).
# Library for docs_i18n.py. Standard library only.
import re
import unicodedata
from collections import Counter

import mdpage

EXTENSIONS = ('md|rs|toml|json|jsonl|nc|cps|mch|mmg|mpf|camproj|cc|step|stp|stl|obj|dxf|svg|png|exe|zip|'
              'txt|tsv|csv|html|js|py|sh|ps1|yml|yaml')
# Units that no other word looks like. "in" is left out: "step 2 in the list" is not two inches.
UNITS = 'mm/min|mm/rev|m/min|in/min|in/rev|mm²|mm³|cm³|mm|cm|µm|μm|ipm|RPM|rpm|SFM|sfm|kW|HP|kB|KB|MB|GB|px|Hz|ms|°C|°F|°|%'
# What may stand between a sign and its value: spaces and bold marks, as in "top + 10" and "± **0.02**".
GAP = r'(?:[\s*_]+(?=[$Ø]?\.?\d))?'
# An axis letter stays with its signed value: "X-5", "X -5", "**X** = -5", "X - 5". With a space only letters that are no
# word: "A -5 mm offset" starts with an article, "A - 5" does not. "formát-10" has no axis T, but "ΔX-5" has an axis X.
AXIS = (r'(?<![A-Za-z0-9_\u00c0-\u024f\u0400-\u052f])'
        r'(?P<axis>[A-Za-z](?=[-−+±])|[XYZBCUVW](?=[\s=:*_]{1,8}[-−+±])|A(?=\s+[-−+±]\s))'
        r'[\s=:*_]{0,8}(?P<axis_sign>[-−+±])' + GAP + r'(?=\.?\d)')
# Any other sign in front of a value. "+", "±" (also "+/-") and "−" are always one. "-" is none directly after a letter or a digit
# ("format-10", "5-10 mm"), but it is one with a space after it: "top - 2" may be a dash, and then the dash stays too.
SIGN = r'(?P<sign>\+/[-−]|[−+±]|(?<![A-Za-z0-9\u00c0-\u052f])-|-(?=\s))' + GAP
PARTS = [
    ('code', r'(?P<tick>`+)(?!`).*?(?<!`)(?P=tick)(?!`)'),
    ('shortcode', r'\{\{.*?\}\}|\{%.*?%\}'),
    ('link', r'(?<=\])\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)'),
    ('url', r'<(?:https?://|mailto:)[^>\s]+>|https?://[^\s<>()\[\]（），。、；]*[^\s<>()\[\]（），。、；.,;:!?\'"]'),
    ('html', r'</?[A-Za-z][^<>]*>|<!--.*?-->'),
    ('file', r'(?<![A-Za-z0-9_./-])(?:\*(?=\.))?[A-Za-z0-9_./-]*\.(?:%s)(?![A-Za-z0-9_])' % EXTENSIONS),
    ('option', r'(?<![A-Za-z0-9_-])--[a-z][a-z0-9-]+|(?<![A-Za-z0-9_])[A-Z][A-Z0-9]*_[A-Z0-9_]+'),
    ('number', r'(?:' + AXIS + '|' + SIGN + r'|(?<![A-Za-z0-9_]))'
               r'(?P<word>(?:(?<!\.)[A-Za-z]?\.|[A-Za-zØ$]*)\d+(?:[.,:/]\d+)*)'  # also ".5"
               r'(?:(?P<gap>[ \u00a0\u202f-]?)(?P<unit>%s)(?![A-Za-z])|(?P<suffix>[A-Za-z_]*))' % UNITS),
]
PART = re.compile('|'.join('(?P<%s>%s)' % p for p in PARTS))
NAMES = [name for name, _ in PARTS]
ORDINAL = re.compile(r'^(?:st|nd|rd|th|e|er)$')
BLOCK_START = re.compile(r'^(?:[-*+]\s|#{1,6}\s|>|\d{1,9}[.)]\s|`{3}|~{3}|\+{3}$)')


def parts(text):
    """The parts a translation keeps: [(kind, value, start, end)]. A number is compared with its unit, not its spacing."""
    out = []
    for m in PART.finditer(text):
        kind = next(n for n in NAMES if m.group(n) is not None)
        value = m.group(0)
        if kind == 'number':
            suffix = m.group('suffix') or ''
            suffix = '' if ORDINAL.match(suffix) else suffix
            sign = (m.group('axis_sign') or m.group('sign') or '').replace('−', '-').replace('+/-', '±')
            value = (m.group('axis') or '') + sign + m.group('word') + (m.group('unit') or suffix)
        out.append((kind, value, m.start(), m.end()))
    return out


def prose(text):
    """`text` with each kept part blanked out, the same length: only words are left."""
    for _, _, start, end in parts(text):
        text = text[:start] + ' ' * (end - start) + text[end:]
    return text


def needs_translation(text):
    """False for a segment with no words, for example a table cell that holds only a code span or an axis letter."""
    words = re.findall(r'[^\W\d_]+', prose(text))
    return any(len(w) > 1 or not w.isascii() for w in words)


def is_punctuation(c):
    return unicodedata.category(c)[0] in 'PS'


def starts_block(text):
    """True when the start of `text` reads as a list, a heading, a quote, code or block HTML, not as a sentence."""
    return bool(BLOCK_START.match(text) or mdpage.HTML.match(text))


def open_bold(text):
    """True when a `**` does not open or close where it should (CommonMark flanking).

    The usual case is Chinese or Japanese: in `**名称（Name）**的` the second mark does not close."""
    hidden = re.sub(r'`[^`]*`', lambda m: '`' + 'x' * (len(m.group(0)) - 2) + '`', text)
    marks = [m.start() for m in re.finditer(r'(?<![*\\])\*\*(?!\*)', hidden)]
    if len(marks) % 2:
        return True
    for i, at in enumerate(marks):
        before = hidden[at - 1] if at else ' '
        after = hidden[at + 2] if at + 2 < len(hidden) else ' '
        inner, outer = (after, before) if i % 2 == 0 else (before, after)
        if inner.isspace() or (is_punctuation(inner) and not (outer.isspace() or is_punctuation(outer))):
            return True
    return False


def problems(source, text, kind):
    """Why `text` cannot stand for `source`; empty when it can. Says nothing about the quality of the words."""
    out = []
    if not text.strip() or text != text.strip():
        return ['the translation is empty or has space around it']
    if re.search(r'[\x00-\x1f\x7f\u2028\u2029\ufffd]', text):
        return ['a line break or a control character; a segment is one line']
    want = Counter((k, v) for k, v, _, _ in parts(source))
    got = Counter((k, v) for k, v, _, _ in parts(text))
    for (k, v), n in (want - got).items():
        out.append('%s %s is missing%s' % (k, v, ' (%d times)' % n if n > 1 else ''))
    for (k, v), n in (got - want).items():
        out.append('%s %s is not in the English%s' % (k, v, ' (%d times)' % n if n > 1 else ''))
    if source.count('](') != text.count(']('):
        out.append('a link has lost its form')
    if kind == 'cell' and re.search(r'(?<!\\)\|', text):
        out.append('a | inside a table cell must be \\|')
    if starts_block(text) and not starts_block(source):
        out.append('the start of the text reads as a Markdown block')
    if open_bold(text) and not open_bold(source):
        out.append('a ** does not open or close: move the punctuation out of the bold text, or add a space')
    if text == source and len(re.findall(r'[^\W\d_]{2,}', prose(source))) >= 5:
        out.append('still in English')
    return out
