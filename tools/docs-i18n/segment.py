# Provenance: splits a Markdown page into translatable segments and puts it together again; our own code from the public CommonMark/GFM rules (CamCraftLabs#768).
"""A page is a list of parts: a `str` is copied as it is, a `Seg` is text to translate.

Code blocks, tables' separator rows, HTML lines, template lines and front matter keys are never in a Seg. A
paragraph that the source wraps over several lines is one Seg on one line: the wrap has no meaning in Markdown.
"""

from __future__ import annotations

import re
from dataclasses import dataclass


class SegmentError(ValueError):
    pass


@dataclass(frozen=True)
class Seg:
    kind: str  # heading, paragraph, item, cell, front
    text: str


FENCE = re.compile(r'^\s*(`{3,}|~{3,})')
HEADING = re.compile(r'^(#{1,6}[ \t]+)(.*?)((?:[ \t]+\{#[^}]*\})?(?:[ \t]+#+)?[ \t]*)$')
ITEM = re.compile(r'^(\s*(?:[-*+]|\d{1,9}[.)])[ \t]+(?:\[[ xX]\][ \t]+)?)(\S.*)$')
INTERRUPTS = re.compile(r'^\s*(?:[-*+]|1[.)])[ \t]+\S')  # a list item that may end a paragraph
QUOTE = re.compile(r'^\s{0,3}> ?')
TABLE_RULE = re.compile(r'^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$')
LITERAL = re.compile(r'^\s*(?:</?[A-Za-z!]|<!--|\{%|\{\{.*\}\}\s*$|\[[^\]]+\]:\s|\[![A-Z]+\]\s*$|(?:[-*_]\s*){3,}$)')
FRONT = re.compile(r'^((?:title|description)\s*=\s*")((?:[^"\\]|\\.)*)("\s*)$')


def split_cells(line: str) -> list[str]:
    """The pieces of a table row, split at each `|` without a backslash; the bars are pieces too."""
    return re.split(r'(?<!\\)(\|)', line)


def _starts_block(line: str, next_line: str, in_item: bool) -> bool:
    if not line.strip() or FENCE.match(line) or HEADING.match(line) or QUOTE.match(line) or LITERAL.match(line):
        return True
    if (ITEM if in_item else INTERRUPTS).match(line):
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


def _text(prefix: str, kind: str, lines: list[str], i: int, first: str, parts: list) -> int:
    """One paragraph or item from line i (its first text is `first`); returns the line after it."""
    chunk, n = [first], i + 1
    while n < len(lines) and not _starts_block(lines[n], lines[n + 1] if n + 1 < len(lines) else '', kind == 'item'):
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
    return n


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
        for line in p.splitlines(keepends=True):
            parts.append(('>' + (' ' if line.strip() else '') if start else '') + line)
            start = line.endswith('\n')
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


def _blocks(lines: list[str]) -> list:
    parts: list = []
    i = 0
    while i < len(lines):
        line, after = lines[i], lines[i + 1] if i + 1 < len(lines) else ''
        fence = FENCE.match(line)
        if fence:
            n = i + 1
            close = re.compile(r'^\s*' + re.escape(fence.group(1)[0]) + '{%d,}\\s*$' % len(fence.group(1)))
            while n < len(lines) and not close.match(lines[n]):
                n += 1
            if n == len(lines):
                raise SegmentError('line %d: the code block has no end' % (i + 1))
            parts.append('\n'.join(lines[i:n + 1]) + '\n')
            i = n + 1
        elif not line.strip() or LITERAL.match(line):
            parts.append(line + '\n')
            i += 1
        elif HEADING.match(line):
            m = HEADING.match(line)
            parts += [m.group(1), Seg('heading', m.group(2)), m.group(3) + '\n'] if m.group(2) else [line + '\n']
            i += 1
        elif QUOTE.match(line):
            i = _quote(lines, i, parts)
        elif '|' in line and '|' in after and TABLE_RULE.match(after):
            i = _table(lines, i, parts)
        elif ITEM.match(line):
            m = ITEM.match(line)
            i = _text(m.group(1), 'item', lines, i, m.group(2), parts)
        else:
            i = _text(re.match(r'^\s*', line).group(0), 'paragraph', lines, i, line, parts)
    return parts


def parse(text: str) -> list:
    """The parts of a page. `render(parse(t), lambda s: s.text)` is `t` with its paragraphs unwrapped."""
    lines = text.replace('\r\n', '\n').split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    parts: list = []
    start = _front(lines, parts)
    return parts + _blocks(lines[start:])


def render(parts: list, translate) -> str:
    return ''.join(translate(p) if isinstance(p, Seg) else p for p in parts)


def segments(text: str) -> list[Seg]:
    return [p for p in parse(text) if isinstance(p, Seg)]
