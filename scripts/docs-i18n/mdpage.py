# Provenance: splits a Markdown page into translatable segments and the text between them; our own code, from the public CommonMark and GFM table rules (CamCraftLabs#768).
# Library for docs_i18n.py. Standard library only.
# The pieces of a page joined again are the page, byte for byte: what is not a segment is never touched.
import hashlib
import re
from dataclasses import dataclass

FENCE = re.compile(r'^(`{3,}|~{3,})')
QUOTE = re.compile(r'^(?:[ \t]*>[ \t]?)+')
ITEM = re.compile(r'^[ \t]*(?:[-*+]|\d{1,9}[.)])(?:[ \t]+(?:\[[ xX]\][ \t]+)?|$)')
HEADING = re.compile(r'^([ ]{0,3}#{1,6}[ \t]+)(.*?)((?:[ \t]+#+)?[ \t]*)$')
EXPLICIT_ID = re.compile(r'[ \t]*\{#([\w-]+)\}$')
RULE = re.compile(r'^[ ]{0,3}(?:(?:\*[ \t]*){3,}|(?:-[ \t]*){3,}|(?:_[ \t]*){3,})$')
UNDERLINE = re.compile(r'^[ ]{0,3}(?:=+|-+)[ \t]*$')
DELIMITER = re.compile(r'^[ \t]*\|?[ \t]*:?-+:?[ \t]*(?:\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$')
# The HTML that ends a paragraph without a blank line: a comment or a block tag, not an inline tag such as <kbd>.
HTML_BLOCK = re.compile(
    r'<!--|<(?:pre|script|style|textarea)(?:[ \t>]|$)|</?(?:address|article|aside|base|basefont|blockquote|body|caption|'
    r'center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h[1-6]|'
    r'head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|'
    r'summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:[ \t>]|/>|$)', re.I)
# The HTML that starts a block after a blank line: also any other tag that is alone on its line. A line that goes on
# after an inline tag (`<kbd>Esc</kbd> closes it.`) is a paragraph.
HTML = re.compile(
    HTML_BLOCK.pattern + r'|<[!?]|<(?:/[a-z][a-z0-9-]*|[a-z][a-z0-9-]*(?:[ \t]+[a-z_:][\w.:-]*'
    r'(?:[ \t]*=[ \t]*(?:"[^"]*"|\'[^\']*\'|[^ \t"\'=<>`]+))?)*[ \t]*/?)[ \t]*>[ \t]*$', re.I)
# HTML that goes on over blank lines, up to its end tag.
RAW_HTML = re.compile(r'<(pre|script|style|textarea)(?:[ \t>]|$)', re.I)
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
    def underlined(self):
        """True for a heading that the line of = or - below it makes one, not a #."""
        return self.kind == 'heading' and '#' not in self.lead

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
    columns = []  # (quote depth, content column) of the open list items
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
    inner, bare = body[len(quotes):], rest.strip()
    indent = width(inner) - width(inner.lstrip())
    close_items(columns, quotes, indent)
    if indent - content_column(columns, quotes) >= 4 and bare:
        return literal(lines, at, at + 1, out)  # indented code
    fence = FENCE.match(rest.lstrip())
    if fence:
        return literal(lines, at, fence_end(lines, at, fence.group(1)), out)
    # An item without text in this line has it in the next line, one column after the marker, or it is empty.
    if marker and (bare or (at + 1 < len(lines) and lines[at + 1].strip())):
        columns.append((depth(quotes), width(marker) if bare else width(marker.rstrip()) + 1))
    if not bare or RULE.match(bare) or (bare.startswith('<!--') and bare.endswith('-->')):
        return literal(lines, at, at + 1, out)
    if quotes or marker:
        if HTML_BLOCK.match(bare):
            raise ValueError('line %d: block HTML in a quote or a list item is not supported' % (at + 1))
        if marker and any(prefix(bare)):
            raise ValueError('line %d: a quote or a list in the first line of a list item is not supported' % (at + 1))
    elif bare.startswith('<!--'):
        end = at
        while '-->' not in lines[end] and end + 1 < len(lines):
            end += 1
        return literal(lines, at, end + 1, out)
    elif HTML.match(bare):
        end, raw = blank_line(lines, at), RAW_HTML.match(bare)
        if raw and not re.search(r'</(?:pre|script|style|textarea)>', ''.join(lines[at:end]), re.I):
            raise ValueError('line %d: a <%s> block with an empty line in it, or with no end, is not supported' % (at + 1, raw.group(1)))
        return literal(lines, at, end, out)
    elif SHORTCODE.match(bare) or LINK_DEFINITION.match(bare):
        return literal(lines, at, at + 1, out)
    if HEADING.match(rest.lstrip()):
        space = len(rest) - len(rest.lstrip())
        return heading(lines[at], quotes + marker + rest[:space], rest[space:], out, at)
    if starts_table(lines, at):
        return table(lines, at, quotes, marker, columns, out)
    return paragraph(lines, at, quotes, marker, columns, out)


def depth(quotes):
    return quotes.count('>')


def close_items(columns, quotes, indent):
    """Takes off `columns` each list item that a line with these quote marks and this indent is not in."""
    here, before = depth(quotes), width(quotes) - width(quotes.lstrip())
    while columns and (columns[-1][0] > here or columns[-1][1] > (indent if columns[-1][0] == here else before)):
        columns.pop()


def content_column(columns, quotes):
    """The content column of the open list item at this quote depth, counted from the quote marks; 0 without one."""
    return next((column for level, column in reversed(columns) if level == depth(quotes)), 0)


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
    body = body[len(prefix(body)[0]):]
    return ('|' in body or ':' in body) and '-' in body and bool(DELIMITER.match(body))


def starts_table(lines, at):
    if '|' not in lines[at] or at + 1 == len(lines) or not is_delimiter(lines[at + 1]):
        return False
    quotes, marker = prefix(split_end(lines[at + 1])[0])
    if depth(quotes) != depth(prefix(lines[at])[0]):
        return False
    if marker:
        raise ValueError('line %d: a table delimiter that also reads as a list item: start it with |' % (at + 2))
    return True


def table(lines, at, quotes, marker, columns, out):
    """The cells of a table. It may be in a quote or start in the line of a list item."""
    end = at + 2
    while end < len(lines) and lines[end].strip() and not interrupts(lines[end], quotes, marker, columns):
        if depth(prefix(lines[end])[0]) < depth(quotes):
            break  # unlike a paragraph, a table does not go on outside its quote
        end += 1
    for n in range(at, end):
        if n == at + 1:
            out.append(Piece('literal', lines[n]))
            continue
        body, eol = split_end(lines[n])
        lead = quotes + marker if n == at else prefix(body)[0]
        cells = PIPE.split(body[len(lead):])
        for i, cell in enumerate(cells):
            stop = '|' if i + 1 < len(cells) else eol
            word = cell.strip()
            if not word:
                out.append(Piece('literal', lead + cell + stop))
            else:
                cut = cell.index(word)
                out.append(Piece('cell', lead + cell + stop, word, lead + cell[:cut], cell[cut + len(word):] + stop))
            lead = ''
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


def blank_line(lines, at):
    """The next blank line, or the end of the page."""
    while at < len(lines) and lines[at].strip():
        at += 1
    return at


def interrupts(line, quotes, marker, columns):
    """True when `line` starts a block of its own directly after a line of text or a table row.

    `quotes` and `marker` are those of the block before it, `columns` the open list items."""
    body = split_end(line)[0]
    q, m = prefix(body)
    inner = body[len(q):]
    bare = inner.strip()
    if depth(q) > depth(quotes) or (q and not bare):
        return True  # a deeper quote, or an empty quote line
    column = content_column(columns, q)
    indent = width(inner) - width(inner.lstrip())
    if indent - column >= 4:
        return False  # too far in for a block: the text goes on
    # Left of the open item, or out of the quote, any marker starts an item: "4." is the next step of the list.
    # In the block itself only a bullet or the number 1 does: "12. Then stop." can be the end of a sentence.
    outside = indent < column or depth(q) < depth(quotes)
    number = re.match(r'(?!1[.)])\d', bare)
    starts = m and (outside or (bare != m.strip() and (marker or not number)))
    return bool(starts or FENCE.match(bare) or HEADING.match(bare) or RULE.match(bare) or underlines(line, quotes, columns)
                or HTML_BLOCK.match(bare))


def underlines(line, quotes, columns):
    """True when `line` makes a heading of the text above it: a line of = or - in the same quote and list item."""
    body = split_end(line)[0]
    q = prefix(body)[0]
    inner = body[len(q):]
    indent = width(inner) - width(inner.lstrip())
    return depth(q) == depth(quotes) and 0 <= indent - content_column(columns, q) < 4 and bool(UNDERLINE.match(inner.strip()))


def paragraph(lines, at, quotes, marker, columns, out):
    end = at + 1
    while (end < len(lines) and lines[end].strip() and not starts_table(lines, end)
           and not interrupts(lines[end], quotes, marker, columns)):
        if is_delimiter(lines[end]):
            raise ValueError('line %d: a table row, but the line above is no table header' % (end + 1))
        end += 1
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
    if end < len(lines) and underlines(lines[end], quotes, columns):
        if end > at + 1:
            raise ValueError('line %d: an underlined heading over several lines is not supported' % (at + 1))
        own = EXPLICIT_ID.search(text)
        tail = own.group(0) + eol if own else eol
        out.append(Piece('heading', lines[at], text[:own.start()] if own else text, lead, tail, own and own.group(1)))
        return literal(lines, end, end + 1, out)
    out.append(Piece('item' if marker else 'paragraph', ''.join(lines[at:end]), text, lead, eol))
    return end


def english_html(pieces):
    """How many HTML blocks have words in them. They stay as they are, so a translated page has this much English."""
    blocks = (p.raw for p in pieces if p.text is None and HTML.match(p.raw.strip()))
    return sum(1 for raw in blocks if re.search(r'[^\W\d_]{2,}', re.sub(r'<!--.*?-->|<[^>]*>', '', raw, flags=re.S)))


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
