# Provenance: what mdBook does with a book's source: `{{#include}}` and the menu SUMMARY.md; our own code from mdBook's public user guide (chapters "mdBook-specific features" and "SUMMARY.md") (CamCraftLabs#768).
"""A page of a book can be one line, `{{#include ../../../mcp.md}}`. The text of that file is what a reader sees, so it is
put into the page when the English is read: it is translated and checked like the rest, and a change in the file opens
its segments again. A translated page has no include left; its path would be wrong in another folder, and its text English.

SUMMARY.md is the menu. mdBook takes each link in it for a chapter, so the build adds no banner, notice or footer to it.
"""

from __future__ import annotations

import os
import posixpath
import re

import checks
import segment
from memory import Memory
from protect import has_words, hide, show_labels
from segment import Seg, Summary

SUMMARY = 'SUMMARY.md'
DIRECTIVE = re.compile(r'(\\?)\{\{\s*#([A-Za-z0-9_]+)\s+([^}]+?)\s*\}\}')
UNSUPPORTED = ('rustdoc_include', 'playground', 'playpen', 'title')
DEPTH = 10  # as mdBook: an include in an include, up to here


def _anchored(lines: list[str], name: str, where: str) -> list[str]:
    """The lines between `ANCHOR: name` and `ANCHOR_END: name`, without the lines of other anchors."""
    out, inside, found = [], False, False
    for line in lines:
        mark = re.search(r'ANCHOR(_END)?:\s*([\w-]+)', line)
        if mark and mark.group(2) == name:
            ending = bool(mark.group(1))
            if ending != inside:
                raise ValueError('%s: anchor %s has an unmatched %s' %
                                 (where, name, 'end' if ending else 'start'))
            inside, found = not ending, True
        elif inside and not mark:
            out.append(line)
    if not found:
        raise ValueError('%s: no anchor %s' % (where, name))
    if inside:
        raise ValueError('%s: anchor %s has no end' % (where, name))
    return out


def _part(text: str, spec: list[str], where: str) -> str:
    """The lines that `file:spec` names: all, `:5`, `:5:`, `:5:10`, `::10` or `:anchor`."""
    lines = text.replace('\r\n', '\n').removesuffix('\n').split('\n')
    if not spec:
        return '\n'.join(lines)
    if len(spec) == 1 and not re.fullmatch(r'\d*', spec[0]):
        return '\n'.join(_anchored(lines, spec[0], where))
    if len(spec) > 2 or not all(re.fullmatch(r'\d*', s) for s in spec) or not any(spec):
        raise ValueError('%s: the lines are not :5, :5:, :5:10, ::10 or :anchor' % where)
    first = int(spec[0] or 1)
    last = first if len(spec) == 1 else int(spec[1] or len(lines))
    if not 1 <= first <= last <= len(lines):
        raise ValueError('%s: the file has %d lines' % (where, len(lines)))
    return '\n'.join(lines[first - 1:last])


def expand(text: str, name: str, read, depth: int = 0) -> str:
    """The page with each `{{#include}}` replaced by its text, also inside a code block, as mdBook does it.

    `name`: the page in the repository; `read`: path in the repository -> text. A file that is not there is an error."""
    def one(m: re.Match) -> str:
        kind, where = m.group(2), '%s: %s' % (name, m.group(0))
        if m.group(1) or kind not in UNSUPPORTED + ('include',):
            return m.group(0)
        if kind != 'include':
            raise ValueError('%s is not supported' % where)
        if depth == DEPTH:
            raise ValueError('%s: more than %d includes in each other' % (where, DEPTH))
        path, *spec = m.group(3).split(':')
        path = posixpath.normpath(posixpath.join(posixpath.dirname(name), path.strip()))
        if path.startswith(('../', '/')):
            raise ValueError('%s is outside the repository' % where)
        try:
            found = read(path)
        except ValueError as e:
            raise ValueError('%s: %s' % (where, e)) from e
        return expand(_part(found, spec, where), path, read, depth + 1)

    return DIRECTIVE.sub(one, text)


def chapters(text: str) -> list[str]:
    """The page that each entry of the menu names; a draft `[Title]()` has none."""
    return [a or b for p in segment.parse(Summary(text)) if not isinstance(p, Seg)
            for a, b in re.findall(r'\]\(\s*' + checks.TARGET, p) if a or b]


def translate_summary(text: str, memory: Memory, ui: dict[str, str]) -> tuple[str, dict]:
    """(menu, counts). A title has the record of the heading with the same words, so the two are always the same."""
    count = {'segments': 0, 'missing': 0, 'reviewed': 0}

    def one(s: Seg) -> str:
        if not has_words(hide(s.text, ui)[0]):
            return show_labels(s.text, ui)
        count['segments'] += 1
        r = memory.get(s.text)
        count['missing'] += r is None
        count['reviewed'] += r is not None and r['reviewed'] == 'yes'
        return show_labels(r['text'] if r else s.text, ui)

    return segment.render(segment.parse(Summary(text)), one), count


def summary_errors(text: str, built: str, ui: dict[str, str]) -> list[str]:
    """Compares the built menu with the English one: the same chapters in the same order and depth, and whole titles."""
    a, b = segment.parse(Summary(text)), segment.parse(Summary(built))
    frames = [segment.render(p, lambda s: '\x00').split('\n') for p in (a, b)]
    if frames[0] != frames[1]:
        n = next((n for n, (x, y) in enumerate(zip(*frames), 1) if x != y), min(map(len, frames)) + 1)
        return ['the menu is not the English one from line %d: mdBook needs the same chapters and levels' % n]
    titles = [[p for p in parts if isinstance(p, Seg)] for parts in (a, b)]
    return ['"%s": %s' % (s.text, e) for s, t in zip(*titles)
            for e in checks.text_errors(show_labels(s.text, ui), t.text, s.kind)]


def not_there(text: str, folder: str, skip: frozenset[str] = frozenset()) -> list[str]:
    """Chapters of the menu with no regular file in `folder`: mdBook stops at one, or writes an empty page for it.

    `skip`: chapters the project generates at build time and gitignores; the translated book leaves them out
    (CamCraftLabs#1585)."""
    return [c for c in chapters(text)
            if checks.unquote(c) not in skip and not os.path.isfile(os.path.join(folder, checks.unquote(c)))]
