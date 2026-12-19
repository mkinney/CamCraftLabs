# Provenance: splits a Markdown page into translatable segments and the text between them; our own code, from the public CommonMark and GFM table rules (CamCraftLabs#768).
# Library for docs_i18n.py. Standard library only.
# The pieces of a page joined again are the page, byte for byte: what is not a segment is never touched.
import hashlib
import re
from dataclasses import dataclass

FENCE = re.compile(r'^(`{3,}|~{3,})')
QUOTE = re.compile(r'^(?:[ \t]*>[ \t]?)+')
ITEM = re.compile(r'^[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]+(?:\[[ xX]\][ \t]+)?')
HEADING = re.compile(r'^([ ]{0,3}#{1,6}[ \t]+)(.*?)((?:[ \t]+#+)?[ \t]*)$')
EXPLICIT_ID = re.compile(r'[ \t]*\{#([\w-]+)\}$')
RULE = re.compile(r'^[ ]{0,3}(?:(?:\*[ \t]*){3,}|(?:-[ \t]*){3,}|(?:_[ \t]*){3,})$')
UNDERLINE = re.compile(r'^[ ]{0,3}(?:=+|-+)[ \t]*$')
DELIMITER = re.compile(r'^[ \t]*\|?[ \t]*:?-+:?[ \t]*(?:\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$')
HTML = re.compile(r'^[ ]{0,3}<(?!https?:|mailto:)[A-Za-z/!]')
SHORTCODE = re.compile(r'^[ \t]*(?:\{\{.*\}\}|\{%.*%\})[ \t]*$')
LINK_DEFINITION = re.compile(r'^[ ]{0,3}\[[^\]]+\]:[ \t]*\S')
META = re.compile(r'^((title|description)[ \t]*=[ \t]*")((?:[^"\\]|\\.)*)("[ \t]*)$')
PIPE = re.compile(r'(?<!\\)\|')


@dataclass
class Piece:
    """`raw` is the source text. A segment also has `text`, one line, between `lead` and `tail`."""
    kind: str
    raw: str
    text: str = None
    lead: str = ''
    tail: str = ''
    anchor: str = None  # the id a heading states itself

    @property
    def hash(self):
        """The key of the segment in the memory. A new line wrap of the source does not change it."""
        return hashlib.sha256(self.text.encode('utf-8')).hexdigest()[:16]


def parse(page):
    """The pieces of a page. Raises ValueError for a page this parser cannot split safely."""
    lines = page.splitlines(keepends=True)
    out, at = [], 0
    if lines and lines[0].rstrip() == '+++':
        at = front_matter(lines, out)
    elif lines and lines[0].rstrip() == '---':
        raise ValueError('YAML front matter is not supported (CamCraft uses +++ TOML)')
    columns = []  # content columns of the open list items
    while at < len(lines):
        at = block(lines, at, columns, out)
    if ''.join(p.raw for p in out) != page:
        raise ValueError('the pieces do not add up to the page')
    return out


def front_matter(lines, out):
    out.append(Piece('literal', lines[0]))
    for n, line in enumerate(lines[1:], 1):
        body, end = split_end(line)
        if body.rstrip() == '+++':
            out.append(Piece('literal', line))
            return n + 1
        m = META.match(body)
        if m:
            out.append(Piece('meta', line, unescape(m.group(3)), m.group(1), m.group(4) + end))
        elif re.match(r'(title|description)\b', body):
            raise ValueError('front matter line %d: %s is not a one-line "..." string' % (n + 1, body.split('=')[0].strip()))
        else:
            out.append(Piece('literal', line))
    raise ValueError('the front matter has no closing +++')


def split_end(line):
    body = line.rstrip('\r\n')
    return body, line[len(body):]


def unescape(s):
    return re.sub(r'\\(["\\])', r'\1', s)


def escape(s):
    return s.replace('\\', '\\\\').replace('"', '\\"')


def width(s):
    return len(s.expandtabs(4))


def prefix(body):
    """The quote marks and the list marker in front of the text of a line: (quotes, marker)."""
    q = QUOTE.match(body)
    quotes = q.group(0) if q else ''
    m = ITEM.match(body[len(quotes):])
    return quotes, m.group(0) if m and not RULE.match(body[len(quotes):]) else ''


def block(lines, at, columns, out):
    """Reads the block that starts at line `at`, appends its pieces and returns the line after it."""
    body, _ = split_end(lines[at])
    if not body.strip():
        out.append(Piece('literal', lines[at]))
        return at + 1
    quotes, marker = prefix(body)
    rest = body[len(quotes) + len(marker):]
    if quotes and not rest.strip():
        return literal(lines, at, at + 1, out)
    indent = width(body[len(quotes):]) - width(body[len(quotes):].lstrip())
    while columns and indent < columns[-1]:
        columns.pop()
    if indent - (columns[-1] if columns else 0) >= 4:
        return literal(lines, at, at + 1, out)  # indented code
    fence = FENCE.match(rest.lstrip())
    if fence:
        return literal(lines, at, fence_end(lines, at, fence.group(1)), out)
    if marker:
        columns.append(width(quotes + marker) - width(quotes))
    elif not quotes:
        if body.lstrip().startswith('<!--'):
            end = at
            while '-->' not in lines[end] and end + 1 < len(lines):
                end += 1
            return literal(lines, at, end + 1, out)
        if HTML.match(body):
            return literal(lines, at, paragraph_end(lines, at, lambda line: False), out)
        if RULE.match(body) or SHORTCODE.match(body) or LINK_DEFINITION.match(body):
            return literal(lines, at, at + 1, out)
        if '|' in body and at + 1 < len(lines) and is_delimiter(lines[at + 1]):
            return table(lines, at, out)
    if HEADING.match(rest) and (quotes or marker or indent < 4):
        return heading(lines[at], quotes + marker, rest, out, at)
    return paragraph(lines, at, quotes, marker, out)


def literal(lines, at, end, out):
    out.append(Piece('literal', ''.join(lines[at:end])))
    return end


def fence_end(lines, at, mark):
    closing = re.compile(r'^[ \t>]*%s{%d,}[ \t]*$' % (re.escape(mark[0]), len(mark)))
    for n in range(at + 1, len(lines)):
        if closing.match(split_end(lines[n])[0]):
            return n + 1
    raise ValueError('line %d: the code block has no end' % (at + 1))


def is_delimiter(line):
    body = split_end(line)[0]
    return '|' in body and '-' in body and bool(DELIMITER.match(body))


def table(lines, at, out):
    end = paragraph_end(lines, at, lambda line: False)
    for n in range(at, end):
        if n == at + 1:
            out.append(Piece('literal', lines[n]))
            continue
        body, eol = split_end(lines[n])
        cells = PIPE.split(body)
        for i, cell in enumerate(cells):
            stop = '|' if i + 1 < len(cells) else eol
            word = cell.strip()
            if not word:
                out.append(Piece('literal', cell + stop))
                continue
            cut = cell.index(word)
            out.append(Piece('cell', cell + stop, word, cell[:cut], cell[cut + len(word):] + stop))
    return end


def heading(line, lead, rest, out, at):
    eol = split_end(line)[1]
    m = HEADING.match(rest)
    text, anchor = m.group(2), None
    own = EXPLICIT_ID.search(text)
    tail = m.group(3) + eol
    if own:
        anchor, tail, text = own.group(1), own.group(0) + tail, text[:own.start()]
    if text:
        out.append(Piece('heading', line, text, lead + m.group(1), tail, anchor))
    else:
        out.append(Piece('literal', line))
    return at + 1


def paragraph_end(lines, at, stops):
    n = at + 1
    while n < len(lines) and lines[n].strip() and not stops(split_end(lines[n])[0]):
        n += 1
    return n


def paragraph(lines, at, quotes, marker, out):
    def stops(body):
        q, m = prefix(body)
        inner = body[len(q):]
        if bool(q) != bool(quotes) and q:
            return True
        if quotes and not inner.strip():
            return True  # an empty quote line ends the paragraph
        # In a list each marker starts an item; in plain text only a bullet or the number 1 does.
        starts = m and (marker or not m.strip()[0].isdigit() or re.match(r'1[.)]', m.strip()))
        return bool(starts or FENCE.match(inner.lstrip()) or HEADING.match(inner) or RULE.match(inner)
                    or UNDERLINE.match(inner))

    end = paragraph_end(lines, at, stops)
    first, eol = split_end(lines[at])
    lead = quotes + marker or re.match(r'[ \t]*', first).group(0)
    words = [first[len(lead):]]
    for n in range(at + 1, end):
        body, eol = split_end(lines[n])
        words.append(body[len(QUOTE.match(body).group(0)):] if quotes and QUOTE.match(body) else body)
    if not ''.join(words).strip():
        return literal(lines, at, end, out)
    text = ''
    for i, w in enumerate(words):
        hard = i + 1 < len(words) and re.search(r'(?: {2,}|\\)$', w)
        text += (w[:hard.start()] if hard else w).strip() + ('' if i + 1 == len(words) else '<br>' if hard else ' ')
    out.append(Piece('item' if marker else 'paragraph', ''.join(lines[at:end]), text, lead, eol))
    if end < len(lines) and UNDERLINE.match(split_end(lines[end])[0]) and not marker and not quotes:
        return literal(lines, end, end + 1, out)
    return end


def fill(piece, text, anchor=''):
    """The source form of a segment with `text` in place of the English."""
    if piece.kind == 'meta':
        text = escape(text)
    return piece.lead + text + anchor + piece.tail


def skeleton(pieces):
    """What a translation must keep: the order and kind of the blocks, their markers, and all that is not a segment."""
    out = []
    for p in pieces:
        if p.text is not None:
            out.append((p.kind, p.lead))
        elif out and out[-1][0] == 'literal':
            out[-1] = ('literal', out[-1][1] + p.raw)
        else:
            out.append(('literal', p.raw))
    return out
