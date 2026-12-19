# Provenance: compares a translated segment or page with its English source: code, links, numbers, names, structure; our own code (CamCraftLabs#768).
"""Each check returns a list of messages; an empty list is a pass.

Numbers keep the digits, the decimal point, the sign and the unit of the source in every language: the pages hold
wire offsets and coordinates, and `0,245` next to a G-code block with `0.245` invites a typing mistake.
"""

from __future__ import annotations

import re
from collections import Counter

import segment
from protect import SPANS, files

NUMBER = re.compile(r'\d+(?:[.,]\d+)*')
# The whole unit with its denominator: 0.1 mm/rev and 0.1 mm/min are different feeds. `in` alone is left out, because
# "step 2 in the list" is not two inches.
UNIT = re.compile(r'[ \u00a0\u202f-]{0,2}((?:mm|cm|[µμ]m|m|in|ft|deg|°)[²³]?/(?:min|rev|sec|s|h|tooth)|(?:mm|cm)[²³]?|[µμ]m|'
                  r'ipm|ipr|RPM|rpm|SFM|sfm|kW|Nm|kB|KB|MB|GB|px|kHz|Hz|ms|°[CF]|°|%)(?![A-Za-z])')
# a name with a letter and a digit or an underscore: G92, AGIE_QN2, PUNCH40
NAME = re.compile(r'(?<![A-Za-z0-9_])(?=[A-Za-z0-9_]*[A-Z])(?=[A-Za-z0-9_]*[0-9_])[A-Za-z0-9_]{2,}(?![A-Za-z0-9_])')
BLOCK_START = re.compile(r'^\s*(?:#{1,6}\s|[-*+]\s|\d{1,9}[.)]\s|>|\||`{3}|~{3}|\+\+\+)')
LINK = re.compile(r'(?<=\])\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)|https?://[^\s)\]>]*[^\s)\]>.,;:]')


def drop_spans(text: str) -> str:
    """The text without code, links and issue numbers; bold text stays."""
    return SPANS.sub(lambda m: ' ' + drop_spans(m.group('label')) + ' ' if m.group('label') else ' ', text)


def without_kept_labels(source: str, target: str) -> tuple[str, str]:
    """Both texts without the bold labels that the translation keeps word for word (a button that stays English)."""
    kept = set(re.findall(r'\*\*[^*]+\*\*', source)) & set(re.findall(r'\*\*[^*]+\*\*', target))
    for label in kept:
        source, target = source.replace(label, ' '), target.replace(label, ' ')
    return source, target


def numbers(text: str) -> Counter:
    """Each number with its sign and unit. `X−30` and `(-5)` have a sign, `0-5` and `HS-70` a hyphen."""
    out: Counter = Counter()
    for m in NUMBER.finditer(text):
        sign, at = '', m.start()
        if at and text[at - 1] in '+-−±':
            before = text[at - 2] if at > 1 else ' '
            alone = at < 3 or not text[at - 3].isascii() or not text[at - 3].isalnum()
            if not before.isalnum() or not before.isascii() or (before in 'XYZUVWIJKABCR' and alone):
                sign = text[at - 1].replace('−', '-')
        unit = UNIT.match(text, m.end())
        out[sign + m.group(0) + (' ' + unit.group(1).replace('μ', 'µ') if unit else '')] += 1
    return out


def diff(what: str, source: Counter, target: Counter) -> list[str]:
    if source == target:
        return []
    lost, extra = source - target, target - source
    return ['%s: ' % what + '; '.join(
        (['lost ' + ', '.join(sorted(lost.elements()))] if lost else []) +
        (['new ' + ', '.join(sorted(extra.elements()))] if extra else []))]


def text_errors(source: str, target: str, kind: str) -> list[str]:
    """Checks of one segment (with its code and links in place)."""
    if not target.strip():
        return ['empty translation']
    errors = []
    if '\n' in target or target != target.strip():
        errors.append('line break or space at an end')
    a, b = drop_spans(source), drop_spans(target)
    errors += diff('numbers', numbers(a), numbers(b))
    errors += diff('file names', Counter(files(source)), Counter(files(target)))
    errors += diff('names', Counter(NAME.findall(a)), Counter(NAME.findall(b)))
    if target.count('**') != source.count('**'):
        errors.append('bold marks: %d in the source, %d here' % (source.count('**'), target.count('**')))
    if BLOCK_START.match(target) and not BLOCK_START.match(source):
        errors.append('starts like a heading, list, quote or table')
    if kind == 'cell' and re.search(r'(?<!\\)\|', target):
        errors.append('a | inside a table cell')
    if kind == 'front' and re.search(r'(?<!\\)"', target):
        errors.append('a " inside a front matter value')
    return errors


def outline(text: str) -> dict:
    """What a page must keep, read from the page text itself and not from the memory."""
    parts = segment.parse(text)
    code = [str(p) for p in parts if isinstance(p, segment.Code)]
    prose = segment.render(['\n' if isinstance(p, segment.Code) else p for p in parts],
                           lambda s: '\x00' + s.text + '\x00')
    body = '\n'.join(s.text for s in parts if isinstance(s, segment.Seg))
    spans = [m.group(0) for m in SPANS.finditer(body)] + [
        m.group(0) for b in re.findall(r'\*\*([^*]+)\*\*', body) for m in SPANS.finditer(b)]
    skeleton = []
    for line in prose.split('\n'):
        mark = re.match(r'^(\s*(?:>\s?)*)(#{1,6}\s|[-*+]\s|\d{1,9}[.)]\s)?', line).group(0)
        bars = len(re.findall(r'(?<!\\)\|', re.sub(r'\x00[^\x00]*\x00', '', line)))
        skeleton.append((mark, bars, line.count('\x00') // 2))
    return {
        'code': code,
        'inline': Counter(s for s in spans if s.startswith('`')),
        'files': Counter(files(body)),
        'links': Counter(LINK.findall(body)),
        'issues': Counter(re.findall(r'(?<![A-Za-z0-9_&])#\d+(?![A-Za-z0-9_])', re.sub(r'`[^`]*`', ' ', body))),
        'numbers': numbers(drop_spans(body)),
        'skeleton': skeleton,
    }


def page_errors(source: str, target: str) -> list[str]:
    """Checks of one built page against its English page, without the memory."""
    a, b = outline(source), outline(target)
    errors = []
    if a['code'] != b['code']:
        errors.append('code blocks: %d in the source, %d here, or a changed line' % (len(a['code']), len(b['code'])))
    for key, what in (('inline', 'inline code'), ('files', 'file names'), ('links', 'links'),
                      ('issues', 'issue numbers'), ('numbers', 'numbers')):
        errors += diff(what, a[key], b[key])
    if a['skeleton'] != b['skeleton']:
        n = next((i for i, (x, y) in enumerate(zip(a['skeleton'], b['skeleton'])) if x != y),
                 min(len(a['skeleton']), len(b['skeleton'])))
        errors.append('structure: headings, lists or tables differ from unwrapped line %d' % (n + 1))
    return errors


def slug(heading: str) -> str:
    """The id that GitHub gives a heading."""
    text = re.sub(r'[`*]|\]\([^)]*\)|\[', '', heading).strip().lower()
    return re.sub(r'[^\w\- ]', '', text).replace(' ', '-')


def anchor_errors(text: str) -> list[str]:
    """Links to a heading of the same page that find no heading id."""
    ids = set(re.findall(r'<a id="([^"]+)"></a>', text)) | set(re.findall(r'\{#([^}]+)\}', text))
    ids |= {slug(s.text) for s in segment.segments(text) if s.kind == 'heading'}
    return ['no heading for the link #' + a for a in re.findall(r'\]\(#([^)\s]+)\)', text) if a not in ids]
