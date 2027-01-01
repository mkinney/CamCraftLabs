# Provenance: "Report a wrong translation": the link of each segment, its issue form, and which issues use it; our own code (CamCraftLabs#1108).
"""A built page does not say which segment a text comes from. `match` finds it in the translation memory, so each page
that this tool built gets its links, with no new build of the page. The Labs site (scripts/site) uses this module: it
imports only modules whose names scripts/site does not have (its `pages.py` is not the one of this folder)."""

from __future__ import annotations

import os
import re
from collections.abc import Iterable
from functools import lru_cache
from urllib.parse import quote, urlencode

import segment
from protect import SPANS

NEW_ISSUE = 'https://github.com/mkinney/CamCraftLabs/issues/new?'
TEMPLATE = 'docs-wrong-translation.yml'  # in .github/ISSUE_TEMPLATE
# id of a field of TEMPLATE -> its label, the heading in the issue; a test compares them
FIELDS = {'page': 'Page', 'language': 'Language', 'segment': 'Segment', 'paragraph': 'The wrong sentence, as it is now',
          'suggestion': 'The better wording'}
LABEL = 'Report a wrong translation'
FLAG = '⚑'  # the text of a link; no page has it in its own text
LABELS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'report.d')  # <lang>.txt: LABEL in the language
# Languages of the full guide with another name in the glossary and the app: a page and its memory have the first name
TAGS = {'pt-BR': 'pt', 'pt-PT': 'pt', 'nb': 'no'}
SEGMENT = re.compile(r'[0-9a-f]{16}')
ABOUT = re.compile(r'^### Page\n+([a-z]+): ([^\n]+?)[ \t]*\n+### Language\n+([A-Za-z]+(?:-[A-Za-z]+)*)[ \t]*$', re.MULTILINE)
WHAT = re.compile(r'\s*### What to fix\n+([^\n]*)')  # the first field of docs-feedback.yml


def label(lang: str, folder: str = LABELS) -> tuple[str, str]:
    """(the text of the link, its language): English when the language has no file yet."""
    try:
        with open(os.path.join(folder, lang + '.txt'), encoding='utf-8') as fh:
            text = fh.read().strip()
    except FileNotFoundError:
        text = ''
    return (text, lang) if text else (LABEL, 'en')


def link(project: str, root: str, path: str, lang: str, h: str = '') -> str:
    """The form with the page, the language and the segment filled in, and nothing else of the reader or the page."""
    fields = {'template': TEMPLATE, 'title': 'docs translation: %s %s (%s)' % (project, path, lang),
              'page': '%s: %s/%s' % (project, root, path), 'language': lang}
    return NEW_ISSUE + urlencode(fields | ({'segment': h} if h else {}), quote_via=quote, safe='')


def without_flags(text: str) -> str:
    """Text that a reader copied from a page, without the flags. The style of the pages asks the browser to leave them
    out of a selection, but not every browser and not every way to copy does so."""
    return re.sub(r'[ \t]*%s\ufe0e?' % FLAG, '', text)


def about(body: str) -> tuple[str, str, str] | None:
    """(project, page, language) of an issue about a translation, from either docs form; None for any other issue. The
    page starts with the folder of the English pages (`docs/user-guide/themes.md`)."""
    body = body.replace('\r\n', '\n')
    found, what = ABOUT.search(body), WHAT.match(body)
    if not found or (what and what.group(1).strip().casefold() != 'translation'):
        return None
    return found.group(1), found.group(2), found.group(3)


@lru_cache(maxsize=None)  # the pages of a language share its records
def _shape(text: str) -> str:
    """The text without its bold texts: the build shows app labels and names of sections in the language there."""
    return SPANS.sub(lambda m: '**\x00**' if m.group('label') is not None else m.group(0), text)


def joined(parts: list, records: Iterable[dict]) -> list:
    """The parts of a built page, with each translation of several lines (checks.one_line) as the one segment that it is.

    The order of the records says nothing: the text with the most parts goes first, then the longer one, then by the
    text itself."""
    def shape(found: list) -> list:
        return [(p.kind, _shape(p.text)) if isinstance(p, segment.Seg) else str(p) for p in found]

    # each text with its parts, without the line end after the paragraph
    texts = [(t, shape(segment.parse(t)[:-1])) for t in {r['text'] for r in records if '\n' in r['text']}]
    for _, own in sorted(texts, key=lambda t: (-len(t[1]), -len(t[0]), t[0])):
        for at in range(len(parts) - len(own), -1, -1):
            here = parts[at:at + len(own)]
            if shape(here) == own:
                parts = [*parts[:at], segment.Seg('paragraph', segment.render(here, lambda s: s.text)),
                         *parts[at + len(own):]]
    return parts


def candidates(texts: list[str], records: Iterable[dict], url: str = '') -> list[list[dict]]:
    """The records that each text of a built page can come from, in the order of the texts.

    `records`: those of the language. When several fit, only those with the very same text count. `url`: the official
    page, for `{{url}}` in a record. Code and numbers alone are copied and have no record. A translation can be one
    letter (`是` for "yes"), so the words of the text say nothing here."""
    by_shape: dict[str, list[dict]] = {}
    for r in records:
        r = {**r, 'text': r['text'].replace('{{url}}', url)}
        by_shape.setdefault(_shape(r['text']), []).append(r)
    out = []
    for text in texts:
        fits = by_shape.get(_shape(text), [])
        out.append([r for r in fits if r['text'] == text] or fits)
    return out


def match(texts: list[str], records: Iterable[dict], url: str = '') -> list[str]:
    """The segment id for each text; '' when no record or more than one fits: two English texts can have one translation
    (Option, Options), and a wrong id would show a wrong English text to the person who decides."""
    return [fits[0]['hash'] if len(fits) == 1 else '' for fits in candidates(texts, records, url)]
