# Provenance: follows the links between the translated pages, with their anchors; our own code, the idea from scripts/docs-i18n of CamCraftLabs#771, the `@/` form from Zola's public docs on internal links (CamCraftLabs#806).
"""A translated heading has another id than the English one, so a link to `other.md#english-heading` finds it only when
the built page has the English id too. `check` reads the built files for this and does not trust the build.
"""

from __future__ import annotations

import os
import posixpath
import re
from urllib.parse import unquote

import checks
import segment
from additions import target_path
from protect import fixed_spans

DEFINITION = re.compile(r'^\s*(?:> ?)*\s{0,3}\[[^\]]+\]:\s+<?([^\s>]+)', re.MULTILINE)  # [name]: target
ZOLA_ROOT = 'site/content'  # `@/a.md` in CamCraft's site is this folder's a.md


def targets(text: str) -> list[str]:
    """The target of each Markdown link of a page, outside code and without its title."""
    out = []
    for p in segment.parse(text):
        if isinstance(p, segment.Seg):
            out += [s[1:-1].split()[0] for s in fixed_spans(p.text) if s[0] == '(' and s[1:-1].strip()]
        elif not isinstance(p, segment.Code):
            out += DEFINITION.findall(p)
    return out


def linked_ids(pages: dict[str, str]) -> set[str]:
    """The heading ids that a link of one of the pages names."""
    return {unquote(t.split('#', 1)[1]) for text in pages.values() for t in targets(text) if '#' in t} - {''}


def page_of(page: str, target: str, root: str) -> tuple[str, str] | None:
    """(page below `root`, anchor) that a link of `page` names; None for a link to anything else.

    A link to a heading of its own page has no page name; `checks.anchor_errors` looks at it."""
    path, _, anchor = target.partition('#')
    path = unquote(path)
    if not path.endswith('.md') or path.startswith('/') or re.match(r'[A-Za-z][A-Za-z0-9+.-]*:', path):
        return None
    if path.startswith('@/'):
        found = posixpath.relpath(posixpath.join(ZOLA_ROOT, path[2:]), root)
    else:
        found = posixpath.normpath(posixpath.join(posixpath.dirname(page), path))
    return None if found.startswith('../') else (found, unquote(anchor))


def _read(name: str) -> str | None:
    try:
        with open(name, encoding='utf-8') as fh:
            return fh.read()
    except FileNotFoundError:
        return None


def check(pages: dict[str, str], folder: str, lang: str, layout: str, root: str) -> tuple[list[str], int, int]:
    """(errors, links that lead to a translated page, links to a page with no translation).

    A page of an earlier run counts as translated when its file is in `folder`. In the `suffix` layout a link still
    names the English file; the translated page next to it must have the same ids."""
    errors, good, without = [], 0, 0
    ids: dict[str, set[str] | None] = {}
    for path in pages:
        name = target_path(path, lang, layout)
        text = _read(os.path.join(folder, name))
        try:
            links = targets(text) if text is not None else []
        except segment.SegmentError:
            continue  # check_pages names this page
        for found in filter(None, (page_of(path, t, root) for t in links)):
            other, anchor = target_path(found[0], lang, layout), found[1]
            if other not in ids:
                there = _read(os.path.join(folder, other))
                try:
                    ids[other] = None if there is None else checks.ids(there)
                except segment.SegmentError as e:
                    ids[other] = set()
                    errors.append('%s: %s' % (other, e))
            have = ids[other]
            if have is None:
                without += 1
            elif anchor and anchor not in have:
                errors.append('%s: no heading for the link to %s#%s' % (name, other, anchor))
            else:
                good += 1
    return errors, good, without
