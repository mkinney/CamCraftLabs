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

from protect import SPANS

NEW_ISSUE = 'https://github.com/mkinney/CamCraftLabs/issues/new?'
TEMPLATE = 'docs-wrong-translation.yml'  # in .github/ISSUE_TEMPLATE
# id of a field of TEMPLATE -> its label, the heading in the issue; a test compares them
FIELDS = {'page': 'Page', 'language': 'Language', 'segment': 'Segment', 'paragraph': 'The wrong sentence, as it is now',
          'suggestion': 'The better wording'}
LABEL = 'Report a wrong translation'
LABELS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'report.d')  # <lang>.txt: LABEL in the language
SEGMENT = re.compile(r'[0-9a-f]{16}')
ABOUT = re.compile(r'^### Page\n+([a-z]+): [^\n]+\n+### Language\n+([A-Za-z]+(?:-[A-Za-z]+)*)[ \t]*$', re.MULTILINE)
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


def about(body: str) -> tuple[str, str] | None:
    """(project, language) of an issue about a translation, from either docs form; None for any other issue."""
    body = body.replace('\r\n', '\n')
    found, what = ABOUT.search(body), WHAT.match(body)
    if not found or (what and what.group(1).strip().casefold() != 'translation'):
        return None
    return found.group(1), found.group(2)


@lru_cache(maxsize=None)  # the pages of a language share its records
def _shape(text: str) -> str:
    """The text without its bold texts: the build shows app labels and names of sections in the language there."""
    return SPANS.sub(lambda m: '**\x00**' if m.group('label') is not None else m.group(0), text)


def match(texts: list[str], records: Iterable[dict], url: str = '') -> list[str]:
    """The segment id for each text of a built page, in its order; '' when no record or more than one fits.

    `records`: those of the language. When several fit, those with the very same text come first; two English texts with
    one translation (Option, Options) give no id, because a wrong id would show a wrong English text to the person who
    decides. `url`: the official page, for `{{url}}` in a record. Code and numbers alone are copied and have no record. A translation can be one letter
    (`是` for "yes"), so the words of the text say nothing here."""
    by_shape: dict[str, list[dict]] = {}
    for r in records:
        r = {**r, 'text': r['text'].replace('{{url}}', url)}
        by_shape.setdefault(_shape(r['text']), []).append(r)
    out = []
    for text in texts:
        fits = by_shape.get(_shape(text), [])
        fits = [r for r in fits if r['text'] == text] or fits
        out.append(fits[0]['hash'] if len(fits) == 1 else '')
    return out
