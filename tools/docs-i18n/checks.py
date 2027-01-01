# Provenance: compares a translated segment or page with its English source: code, links, numbers, names, structure; our own code (CamCraftLabs#768).
"""Each check returns a list of messages; an empty list is a pass.

Numbers keep the digits, the decimal point, the sign and the unit of the source in every language: the pages hold
wire offsets and coordinates, and `0,245` next to a G-code block with `0.245` invites a typing mistake.
"""

from __future__ import annotations

import re
from collections import Counter
from itertools import zip_longest
from urllib.parse import unquote

import segment
from protect import CODE, SPANS, files, fixed_spans

NUMBER = re.compile(r'\d+(?:[.,]\d+)*')
# The whole unit with its denominator: 0.1 mm/rev and 0.1 mm/min are different feeds. `in` alone is left out, because
# "step 2 in the list" is not two inches. README.md says what is not compared.
UNIT = re.compile(r'[ \u00a0\u202f-]{0,2}((?:mm|cm|[µμ]m|m|in|ft|deg|°)[²³]?/(?:min|rev|sec|s|h|tooth)|(?:mm|cm)[²³]?|[µμ]m|'
                  r'ipm|ipr|RPM|rpm|SFM|sfm|kW|W(?!\d)|Nm|kN|N(?!\d)|kg|lbs?|bar|psi|[kM]Pa|min|'
                  r'kB|KB|MB|GB|px|kHz|Hz|ms|°[CF]|°|%)(?![A-Za-z])')
# a name with a letter and a digit or an underscore: G92, AGIE_QN2, PUNCH40
NAME = re.compile(r'(?<![A-Za-z0-9_])(?=[A-Za-z0-9_]*[A-Z])(?=[A-Za-z0-9_]*[0-9_])[A-Za-z0-9_]{2,}(?![A-Za-z0-9_])')
BLOCK_START = re.compile(r'^\s*(?:#{1,6}\s|[-*+]\s|\d{1,9}[.)]\s|>|\||`{3}|~{3}|\+\+\+)')
# An address in <> is taken whole. A bare one ends at a space, a bracket, a backtick or a Chinese, Japanese or Korean
# character: such text follows an address with no space (`http://localhost:8080/`。在…). Other letters (`/über`) belong
# to the address.
CJK = r'\u1100-\u11ff\u3000-\u9fff\uac00-\ud7af\uf900-\ufaff\uff00-\uffef\U00020000-\U0003ffff'
LINK = re.compile(r'(?<=\])\((?:[^()\s]|\([^()]*\))*(?:\s+"[^"]*")?\)'
                  r'|(?<=<)https?://[^\s<>]+(?=>)'
                  r'|https?://[^\s)\]>`' + CJK + r']*[^\s)\]>`.,;:' + CJK + ']')

# where a link leads, `<b c.md>` or `b.md`: in the text, and in a line `[name]: target`
TARGET = r'(?:<([^<>\n]*)>|((?:[^()<\s]|\([^()\s]*\))(?:[^()\s]|\([^()\s]*\))*))'
INLINE_TARGET = re.compile(r'(?<=\])\(\s*' + TARGET)
DEFINED_TARGET = re.compile(r'^\s*(?:> ?)*\s{0,3}\[[^\]]+\]:\s+' + TARGET, re.MULTILINE)
NOT_TEXT = re.compile(CODE + r'|<!--.*?-->')

# an end of a comment, a tag, a template call or inline code that is left over outside a whole one
LOOSE = re.compile(r'<!--|-->|<(?=[A-Za-z/!?])|\{\{|\}\}|\{[%#]|%\}|`')
# a backslash with the sign it escapes (\x00: code, a link, a file name or a tag)
ESCAPE = re.compile(r'\\[!-/:-@\[-`{-~\x00]?')
LINE_END = re.compile(r'\\\n|\n\n')  # in a translation that a reader broke into lines
TAG = re.compile(r'<(/?)([A-Za-z][A-Za-z0-9-]*)(?:\s[^>]*?)?(/?)>')
VOID = {'area', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr'}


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


def markup(text: str) -> Counter:
    """HTML, comments and template calls, whole or only one end: an added `<!--` hides the text after it."""
    return Counter([s for s in fixed_spans(text) if s[0] in '<{'] + LOOSE.findall(drop_spans(text)))


def code_and_links(text: str) -> Counter:
    return Counter(s for s in fixed_spans(text) if s[0] not in '<{')


def _marked(text: str) -> str:
    """The text with \\x00 in the place of each code, link, file name or tag."""
    return SPANS.sub(lambda m: '**%s**' % _marked(m.group('label')) if m.group('label') else '\x00', text)


def escapes(text: str) -> Counter:
    """Backslashes and image marks: one more or less turns code or a link into text, or a link into an image."""
    plain = _marked(text)
    return Counter([e.replace('\x00', '(code or link)') for e in ESCAPE.findall(plain)] + re.findall(r'!(?=\[)', plain))


def nested(text: str) -> bool:
    """True when each HTML tag closes after it opens and no two cross."""
    still_open: list[str] = []
    for m in filter(None, map(TAG.fullmatch, fixed_spans(text))):
        end, name, alone = m.group(1), m.group(2).lower(), m.group(3)
        if alone or name in VOID:
            continue
        if not end:
            still_open.append(name)
        elif not still_open or still_open.pop() != name:
            return False
    return not still_open


def one_line(text: str) -> str:
    """A paragraph that a reader wrote in several lines, on one line; any other text as it is.

    A line ends with a backslash (a line break) or has an empty line after it, and each is plain text of a paragraph."""
    lines = LINE_END.split(text)
    try:
        found = [(p.kind, p.text) for p in segment.parse(text) if isinstance(p, segment.Seg)]
    except segment.SegmentError:
        return text
    return ' '.join(lines) if found == [('paragraph', line) for line in lines] else text


def _starts_like_block(text: str) -> bool:
    return bool(BLOCK_START.match(text) or segment.starts_copied(text) or segment.TAG_LINE.match(text))


def diff(what: str, source: Counter, target: Counter) -> list[str]:
    if source == target:
        return []
    lost, extra = source - target, target - source
    return ['%s: ' % what + '; '.join(
        (['lost ' + ', '.join(sorted(lost.elements()))] if lost else []) +
        (['new ' + ', '.join(sorted(extra.elements()))] if extra else []))]


def _brackets_close(text: str) -> bool:
    depth = 0
    for c in re.findall(r'(?<!\\)[\[\]]', re.sub(CODE, '', text)):
        depth += 1 if c == '[' else -1
        if depth < 0:
            return False
    return depth == 0


def kind_errors(target: str, kinds) -> list[str]:
    """What a translation cannot have in a place of one of these kinds."""
    errors = []
    if 'cell' in kinds and re.search(r'(?<!\\)\|', target):
        errors.append('a | inside a table cell')
    if 'front' in kinds and re.search(r'(?<!\\)"', target):
        errors.append('a " inside a front matter value')
    if 'entry' in kinds and not _brackets_close(target):
        errors.append('a [ or ] with no partner inside a title of the menu')
    return errors


def text_errors(source: str, target: str, *kinds: str) -> list[str]:
    """Checks of one segment (with its code and links in place); `kinds`: each kind of place that has this text."""
    if not target.strip():
        return ['empty translation']
    errors = []
    if '\n' in target or '\r' in target or target != target.strip():
        errors.append('line break or space at an end')
    a, b = drop_spans(source), drop_spans(target)
    errors += diff('numbers', numbers(a), numbers(b))
    errors += diff('code or links', code_and_links(source), code_and_links(target))
    errors += diff('HTML or template', markup(source), markup(target))
    errors += diff('backslashes or image marks', escapes(source), escapes(target))
    if nested(source) and not nested(target):
        errors.append('HTML tags: one closes before it opens, or two cross')
    errors += diff('file names', Counter(files(source)), Counter(files(target)))
    errors += diff('names', Counter(NAME.findall(a)), Counter(NAME.findall(b)))
    if target.count('**') != source.count('**'):
        errors.append('bold marks: %d in the source, %d here' % (source.count('**'), target.count('**')))
    if _starts_like_block(target) and not _starts_like_block(source):
        errors.append('starts like a heading, list, quote, table, HTML block or link definition')
    return errors + kind_errors(target, kinds)


def outline(text: str) -> dict:
    """What a page must keep, read from the page text itself and not from the memory."""
    parts = segment.parse(text)
    code = [str(p) for p in parts if isinstance(p, segment.Code)]
    # \x00 is a segment and \x01 a code block: the rest is the text that `build` copies, with the structure of the page
    frame = segment.render(['\x01' if isinstance(p, segment.Code) else p for p in parts], lambda s: '\x00')
    texts = [s.text for s in parts if isinstance(s, segment.Seg)]
    body = '\n'.join(texts)

    def each(found) -> Counter:
        # text by text: `<all` in one table cell and `rejected>` in another are not a tag
        out: Counter = Counter()
        for t in texts:
            out.update(found(t))
        return out

    def inline(t: str) -> list[str]:
        spans = [m.group(0) for m in SPANS.finditer(t)] + [
            m.group(0) for b in re.findall(r'\*\*([^*]+)\*\*', t) for m in SPANS.finditer(b)]
        return [s for s in spans if s.startswith('`')]

    return {
        'code': code,
        'inline': each(inline),
        'files': each(files),
        'links': Counter(LINK.findall(body)),
        'issues': Counter(re.findall(r'(?<![A-Za-z0-9_&])#\d+(?![A-Za-z0-9_])', re.sub(r'`[^`]*`', ' ', body))),
        'numbers': each(lambda t: numbers(drop_spans(t))),
        'names': each(lambda t: NAME.findall(drop_spans(t))),
        'markup': each(markup),
        'escapes': each(escapes),
        'crossed': sum(not nested(t) for t in texts),
        'frame': frame.split('\n'),
    }


def page_errors(source: str, target: str) -> list[str]:
    """Checks of one built page against its English page, without the memory."""
    a, b = outline(source), outline(target)
    errors = []
    if a['code'] != b['code']:
        errors.append('code blocks: %d in the source, %d here, or a changed line' % (len(a['code']), len(b['code'])))
    for key, what in (('inline', 'inline code'), ('files', 'file names'), ('links', 'links'),
                      ('issues', 'issue numbers'), ('numbers', 'numbers'), ('names', 'names'), ('markup', 'HTML or template'),
                      ('escapes', 'backslashes or image marks')):
        errors += diff(what, a[key], b[key])
    if a['crossed'] != b['crossed']:
        errors.append('HTML tags that cross or have no partner: in %d texts of the source, in %d here' % (
            a['crossed'], b['crossed']))
    if a['frame'] != b['frame']:
        lines = enumerate(zip_longest(a['frame'], b['frame'], fillvalue='(no line)'), 1)
        n, pair = next((n, pair) for n, pair in lines if pair[0] != pair[1])
        errors.append('structure or a copied line: unwrapped line %d is "%s" in the source, "%s" here' % (
            n, *(line.replace('\x00', '...').replace('\x01', '(code)') for line in pair)))
    return errors


def slug(heading: str) -> str:
    """The id that GitHub gives a heading."""
    text = re.sub(r'[`*]|\]\([^)]*\)|\[', '', heading).strip().lower()
    return re.sub(r'[^\w\- ]', '', text).replace(' ', '-')


def heading_ids(parts: list) -> list[tuple[str, bool]]:
    """(id, the page writes it as `{#id}`) for each heading of a parsed page, in order.

    A repeated id gets the next free number, as GitHub and Zola do it: `part`, `part-1`, `part-2`. An id that the page
    writes itself is never given to another heading."""
    found = []
    for p, after in zip(parts, parts[1:] + ['']):
        if isinstance(p, segment.Seg) and p.kind == 'heading':
            own = re.match(r'\s*\{#([^}]*)\}', after)
            found.append((own.group(1), True) if own else (slug(p.text), False))
    used = {name for name, own in found if own}
    out = []
    for name, own in found:
        free, n = name, 0
        while not own and free in used:
            n += 1
            free = '%s-%d' % (name, n)
        used.add(free)
        out.append((free, own))
    return out


def ids(text: str) -> set[str]:
    """Every id of a built page that a link can name."""
    found = set(re.findall(r'<a id="([^"]+)"></a>', text)) | set(re.findall(r'\{#([^}]+)\}', text))
    return found | {name for name, _ in heading_ids(segment.parse(text))}


def targets(text: str) -> list[str]:
    """Where each Markdown link of a page leads, outside code, without its title and its `<>`."""
    out = []
    for p in segment.parse(text):
        if isinstance(p, segment.Seg):
            out += INLINE_TARGET.findall(NOT_TEXT.sub('', p.text))
        elif not isinstance(p, segment.Code):
            out += DEFINED_TARGET.findall(p)
    return [a or b for a, b in out if a or b]


def anchor_errors(text: str) -> list[str]:
    """Links to a heading of the same page that find no heading id."""
    have = ids(text)
    return ['no heading for the link ' + t for t in targets(text) if t[0] == '#' and unquote(t[1:]) not in have | {''}]
