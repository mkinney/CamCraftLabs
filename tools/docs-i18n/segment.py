# Provenance: splits a Markdown page into translatable segments and puts it together again; our own code from the public CommonMark/GFM rules (CamCraftLabs#768).
"""A page is a list of parts: a `str` is copied as it is, a `Seg` is text to translate.

Code blocks, tables' separator rows, HTML blocks, comments, template lines and front matter keys are never in a Seg. A
paragraph that the source wraps over several lines is one Seg on one line: the wrap has no meaning in Markdown.
"""

from __future__ import annotations

import re
from dataclasses import dataclass


class SegmentError(ValueError):
    pass


@dataclass(frozen=True)
class Seg:
    kind: str  # heading, paragraph, item, cell, front, entry (a title in an mdBook menu)
    text: str


class Code(str):
    """A whole code block, fenced or indented: copied as it is, and compared line by line on the built page."""


class Summary(str):
    """The text of an mdBook SUMMARY.md, the menu of a book: only its titles are text (see mdbook.py)."""


FENCE = re.compile(r'^\s*(`{3,}|~{3,})')
HEADING = re.compile(r'^(#{1,6}[ \t]+)(.*?)((?:[ \t]+\{#[^}]*\})?(?:[ \t]+#+)?[ \t]*)$')
MARKER = re.compile(r'^(\s*(?:[-*+]|\d{1,9}[.)]))([ \t]+)')
ITEM = re.compile(r'^(\s*(?:[-*+]|\d{1,9}[.)])[ \t]+(?:\[[ xX]\][ \t]+)?)(\S.*)$')
INTERRUPTS = re.compile(r'^\s*(?:[-*+]|1[.)])[ \t]+\S')  # a list item that may end a paragraph of its own block
INNER = re.compile(r'^([-*+]|\d{1,9}[.)])([ \t]+|$)')  # a list that opens on the line of its outer item: `- 1. One`
QUOTE = re.compile(r'^\s{0,3}> ?')
TABLE_RULE = re.compile(r'^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$')
# HTML that starts a block, also inside a paragraph (CommonMark 4.6): RAW ends with its closing tag, a comment with
# `-->`, BOX with a blank line. Another tag starts a block only when it stands alone on a line and no text is before it.
RAW = re.compile(r'^\s*<(?:script|pre|style|textarea)(?=[\s>]|$)', re.IGNORECASE)
BOX = re.compile(r'^\s*</?(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|'
                 r'dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h[1-6]|head|header|hr|html|'
                 r'iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|'
                 r'summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?=\s|/?>|$)', re.IGNORECASE)
TAG_LINE = re.compile(r'^\s*(?:<[A-Za-z][A-Za-z0-9-]*(?:\s[^<>]*)?/?>|</[A-Za-z][A-Za-z0-9-]*\s*>)\s*$')
LITERAL = re.compile(r'^\s*(?:<!|\{%|\{\{.*\}\}\s*$|\[[^\]]+\]:\s|\[![A-Z]+\]\s*$|(?:[-*_]\s*){3,}$)')
ENTRY = re.compile(r'^(\s*(?:(?:[-*+]|\d{1,9}[.)])[ \t]+)?\[)(.*)(\]\([^()]*(?:\([^()]*\)[^()]*)*\)\s*)$')  # of SUMMARY.md
FRONT = re.compile(r'^((?:title|description)\s*=\s*")((?:[^"\\]|\\.)*)("\s*)$')


def split_cells(line: str) -> list[str]:
    """The pieces of a table row, split at each `|` without a backslash; the bars are pieces too."""
    return re.split(r'(?<!\\)(\|)', line)


def indent(line: str) -> int:
    """The column of the first character that is no space or tab."""
    line = line.expandtabs(4)
    return len(line) - len(line.lstrip(' '))


def starts_copied(line: str) -> bool:
    """True for a line that is copied and not translated, also directly after a line of text."""
    return bool(LITERAL.match(line) or RAW.match(line) or BOX.match(line))


def _starts_block(line: str, next_line: str, code_at: int, closed: bool) -> bool:
    """True when `line` ends the text above it, which starts at column `code_at - 4` or after it.

    `closed`: that text is no paragraph (a heading, a quote), so a list with any number may follow it.
    """
    if not line.strip() or FENCE.match(line):
        return True
    if indent(line) >= code_at:
        return False  # indented code cannot end a paragraph: the line goes on with the text
    if HEADING.match(line) or QUOTE.match(line) or starts_copied(line):
        return True
    # to the left of the text of the open list item, a marker starts the next item, with any number (CommonMark 5.2)
    if (ITEM if closed or indent(line) < code_at - 4 else INTERRUPTS).match(line):
        return True
    return '|' in line and bool(TABLE_RULE.match(next_line)) and '|' in next_line


def _front(lines: list[str], parts: list) -> int:
    if not lines or lines[0].strip() != '+++':
        if lines and lines[0].strip() == '---':
            raise SegmentError('YAML front matter is not supported (the CamCraft site uses +++)')
        return 0
    parts.append(lines[0] + '\n')
    for i in range(1, len(lines)):
        m = FRONT.match(lines[i])
        if lines[i].strip() == '+++':
            parts.append(lines[i] + '\n')
            return i + 1
        if m and m.group(2):
            parts += [m.group(1), Seg('front', m.group(2)), m.group(3) + '\n']
        else:
            parts.append(lines[i] + '\n')
    raise SegmentError('front matter has no end')


def _inner_lists(text: str, column: int, items: list[int]) -> str:
    """Adds the text column of each list that opens inside an item's first line; returns the text after the markers."""
    while not starts_copied(text) and (m := INNER.match(text)):
        gap = len((' ' * (column + m.end(1)) + m.group(2)).expandtabs(4)) - column - m.end(1)
        code = gap > 4  # the inner item starts with indented code
        column += m.end(1) + (1 if code or not gap else gap)
        items.append(column)
        text = '' if code else text[m.end():]
    return text


def _text(prefix: str, kind: str, lines: list[str], i: int, first: str, parts: list, code_at: int,
          closed: bool = False) -> int:
    """One paragraph or item from line i (its first text is `first`); returns the line after it."""
    chunk, n, at = [first], i + 1, len(parts)
    while n < len(lines) and not _starts_block(lines[n], lines[n + 1] if n + 1 < len(lines) else '', code_at,
                                               closed):
        if re.match(r'^\s*=+\s*$', lines[n]):
            raise SegmentError('line %d: an underlined heading is not supported; use #' % (n + 1))
        chunk.append(lines[n])
        n += 1
    parts.append(prefix)
    run: list[str] = []
    for k, line in enumerate(chunk):
        hard = k + 1 < len(chunk) and re.search(r'(?: {2,}|\\)$', line)
        run.append(line.strip().removesuffix('\\') if hard else line.strip())
        if hard:
            parts += [Seg(kind, ' '.join(run)), hard.group(0) + '\n', re.match(r'^\s*', chunk[k + 1]).group(0)]
            run = []
    parts += [Seg(kind, ' '.join(run)), '\n']
    if re.match(r'<!--(?!.*-->)', ' '.join(p.text for p in parts[at:] if isinstance(p, Seg))):
        raise SegmentError('line %d: the comment has no end in its list item' % (i + 1))
    return n


def _copied(lines: list[str], i: int) -> int:
    """The line after the HTML block, the comment or the single copied line that starts at line i."""
    n, raw = i, RAW.match(lines[i])
    if raw or re.match(r'^\s*<!--', lines[i]):
        end = re.compile(r'</(?:script|pre|style|textarea)>' if raw else '-->', re.IGNORECASE)
        while n < len(lines) and not end.search(lines[n]):
            n += 1
        if n == len(lines):
            raise SegmentError('line %d: the comment or HTML block has no end' % (i + 1))
    elif BOX.match(lines[i]) or TAG_LINE.match(lines[i]):
        while n + 1 < len(lines) and lines[n + 1].strip():
            n += 1
    return n + 1


def _quote(lines: list[str], i: int, parts: list) -> int:
    n = i
    while n < len(lines) and QUOTE.match(lines[n]):
        n += 1
    inner, start = _blocks([QUOTE.sub('', line) for line in lines[i:n]]), True
    for p in inner:
        if isinstance(p, Seg):
            if start:
                parts.append('> ')
            parts.append(p)
            start = False
            continue
        quoted = ''
        for line in p.splitlines(keepends=True):
            quoted += ('>' + (' ' if line.strip() else '') if start else '') + line
            start = line.endswith('\n')
        parts.append(type(p)(quoted))
    return n


def _table(lines: list[str], i: int, parts: list) -> int:
    n = i
    while n < len(lines) and lines[n].strip() and '|' in lines[n]:
        if n == i + 1:
            parts.append(lines[n] + '\n')
        else:
            for piece in split_cells(lines[n]):
                body = piece.strip()
                if not body or body == '|':
                    parts.append(piece)
                else:
                    at = piece.index(body)
                    parts += [piece[:at], Seg('cell', body), piece[at + len(body):]]
            parts.append('\n')
        n += 1
    return n


def _indented_code(lines: list[str], i: int, code_at: int, parts: list) -> int:
    """The code block from line i: blank lines inside it belong to it, blank lines after it do not."""
    n = end = i + 1
    while n < len(lines) and (not lines[n].strip() or indent(lines[n]) >= code_at):
        n += 1
        end = n if lines[n - 1].strip() else end
    parts.append(Code('\n'.join(lines[i:end]) + '\n'))
    return end


def _blocks(lines: list[str]) -> list:
    parts: list = []
    i = 0
    items = [0]  # the column where the text of each open list item starts; four more columns make code
    while i < len(lines):
        line, after = lines[i], lines[i + 1] if i + 1 < len(lines) else ''
        while line.strip() and indent(line) < items[-1]:
            items.pop()
        code_at = items[-1] + 4
        fence, marker = FENCE.match(line), MARKER.match(line)
        if fence:
            n = i + 1
            close = re.compile(r'^\s*' + re.escape(fence.group(1)[0]) + '{%d,}\\s*$' % len(fence.group(1)))
            while n < len(lines) and not close.match(lines[n]):
                n += 1
            if n == len(lines):
                raise SegmentError('line %d: the code block has no end' % (i + 1))
            parts.append(Code('\n'.join(lines[i:n + 1]) + '\n'))
            i = n + 1
        elif line.strip() and indent(line) >= code_at:
            i = _indented_code(lines, i, code_at, parts)
        elif not line.strip():
            parts.append(line + '\n')
            i += 1
        elif starts_copied(line) or TAG_LINE.match(line):
            n = _copied(lines, i)
            parts.append('\n'.join(lines[i:n]) + '\n')
            i = n
        elif HEADING.match(line):
            m = HEADING.match(line)
            parts += [m.group(1), Seg('heading', m.group(2)), m.group(3) + '\n'] if m.group(2) else [line + '\n']
            i += 1
        elif QUOTE.match(line):
            i = _quote(lines, i, parts)
        elif '|' in line and '|' in after and TABLE_RULE.match(after):
            i = _table(lines, i, parts)
        elif marker and ITEM.match(line):
            at, text_at = len(marker.group(1).expandtabs(4)), len(marker.group(0).expandtabs(4))
            if text_at - at > 4:  # `-     code`: an item that starts with indented code
                items.append(at + 1)
                i = _indented_code(lines, i, at + 5, parts)
                continue
            items.append(text_at)
            m = ITEM.match(line)
            text = m.group(2) if len(m.group(1)) > marker.end() else _inner_lists(m.group(2), text_at, items)
            closed = not text or any(r.match(text) for r in (HEADING, QUOTE, FENCE, TAG_LINE)) or starts_copied(text)
            i = _text(m.group(1), 'item', lines, i, m.group(2), parts, items[-1] + 4, closed)
        else:
            i = _text(re.match(r'^\s*', line).group(0), 'paragraph', lines, i, line, parts, code_at)
    return parts


def _summary(lines: list[str]) -> list:
    """The titles of the chapters and of the parts. The first heading is not shown in the book, so it is copied."""
    parts: list = []
    for line in lines:
        entry, part = ENTRY.match(line), HEADING.match(line)
        if entry and entry.group(2).strip():
            parts += [entry.group(1), Seg('entry', entry.group(2)), entry.group(3) + '\n']
        elif part and part.group(2) and any(p.strip() for p in parts):
            parts += [part.group(1), Seg('heading', part.group(2)), part.group(3) + '\n']
        else:
            parts.append(line + '\n')
    return parts


def parse(text: str) -> list:
    """The parts of a page. `render(parse(t), lambda s: s.text)` is `t` with its paragraphs unwrapped."""
    lines = text.replace('\r\n', '\n').split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    if isinstance(text, Summary):
        return _summary(lines)
    parts: list = []
    start = _front(lines, parts)
    return parts + _blocks(lines[start:])


def render(parts: list, translate) -> str:
    return ''.join(translate(p) if isinstance(p, Seg) else p for p in parts)


def segments(text: str) -> list[Seg]:
    return [p for p in parse(text) if isinstance(p, Seg)]


def not_shown(text: str) -> set[str]:
    """The descriptions in the front matter that no other place of the page has: the Labs preview does not show them."""
    parts = parse(text)
    hidden = {i for i, (before, p) in enumerate(zip(parts, parts[1:]), 1)
              if isinstance(p, Seg) and p.kind == 'front' and before.startswith('description')}
    return {parts[i].text for i in hidden} - {p.text for i, p in enumerate(parts) if isinstance(p, Seg) and i not in hidden}
