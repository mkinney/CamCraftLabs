# Provenance: compares the pages that have a reader's text, rendered, with the same pages with the English text in its place; our own code (CamCraftLabs#1721).
"""One rule for a text of a reader, before it is stored: each page that has it keeps its blocks (number, kinds, nesting),
its links and its code, and the check of the built pages (build.check_built) finds no new fault. The pages are rendered with
the Markdown renderer of the Labs site, so nothing here reads Markdown. The names of docs_md.py and docs_inline.py are in no
other folder; the folder goes to the end of the path."""

from __future__ import annotations

import os
import sys
import tempfile
from collections import Counter
from html.parser import HTMLParser

import build
import segment
from additions import Additions, target_path

sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'scripts', 'site'))
import docs_md  # noqa: E402

BLOCKS = {'p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'hr', 'ul', 'ol', 'li', 'blockquote', 'pre', 'table', 'thead', 'tbody',
          'tr', 'th', 'td'}


class Shape(HTMLParser):
    """What a rendered page must keep: its blocks as they open and close, where its links lead, its code pieces."""

    def __init__(self, page: str):
        super().__init__()
        self.blocks: list[str] = []
        self.links: Counter = Counter()
        self.code: Counter = Counter()
        self._code: str | None = None
        self.feed(docs_md.Renderer(lambda url: url, lambda src, _: '<img src="%s">' % docs_md.attr(src)).render(page))
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag in BLOCKS:
            self.blocks.append(tag)
        elif tag in ('a', 'img'):
            self.links[(tag, dict(attrs).get('href' if tag == 'a' else 'src'))] += 1
        elif tag == 'code':
            self._code = ''

    def handle_endtag(self, tag):
        if tag in BLOCKS:
            self.blocks.append('/' + tag)
        elif tag == 'code':
            self.code[self._code] += 1
            self._code = None

    def handle_data(self, data):
        if self._code is not None:
            self._code += data


def _difference(english: str, new: str) -> str:
    """What the page with the new text has other than the page with the English text in its place; '' for nothing."""
    a, b = Shape(english), Shape(new)
    for what, same in (('blocks (paragraphs, lists, quotes, tables)', a.blocks == b.blocks), ('links', a.links == b.links),
                       ('code pieces', a.code == b.code)):
        if not same:
            return 'would have other %s than with the English text' % what
    return ''


def refusal(h: str, text: str, on: list[str], pages: dict[str, str], ui: dict[str, str], adds: Additions) -> str:
    """Why the text cannot be stored for the segment `h` of the pages `on`, in one sentence; '' when it can.

    The pages are built twice, with the English text in that place and with the new one. A fault that both have does not
    come from the new text and does not stop it."""
    records = adds.memory.records
    old = records[h]

    def built(folder: str, with_text: str) -> list[str]:
        records[h] = {**old, 'text': with_text}
        build.write_pages(pages, folder, ui, adds)
        if adds.target == 'labs':
            build.write_index(folder, pages, [adds])
        return build.check_built(pages, folder, ui, adds)[0]

    def page(folder: str, path: str) -> str:
        with open(os.path.join(folder, target_path(path, adds.lang, adds.layout)), encoding='utf-8') as fh:
            return fh.read()

    try:
        with tempfile.TemporaryDirectory() as english, tempfile.TemporaryDirectory() as new:
            before, after = built(english, old['source']), built(new, text)
            for path in on:
                if isinstance(pages[path], segment.Summary):
                    continue  # the menu of a book is no page; the check looks at its titles
                why = _difference(page(english, path), page(new, path))
                if why:
                    return 'with this text the page %s %s' % (path, why)
            for fault in after:
                if fault not in before:
                    name, _, what = fault.partition(': ')
                    return 'with this text the page %s would not pass its check (%s)' % (name, what)
    except (segment.SegmentError, RecursionError) as e:
        return 'with this text a page could not be read again (%s)' % e
    finally:
        records[h] = old
    return ''
