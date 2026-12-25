"""The "Got suggestions?" button of the glossary page and of the translated guides (CamCraftLabs#1256).

Provenance: our own code. The button is a plain link to an issue form of GitHub (TEMPLATE), with what the page knows filled
in. The page sends nothing: the reader sends the form on GitHub. glossary.js makes the same link with the word and the marks.

A way in for people without a GitHub account (part 2 of CamCraftLabs#1256) is not built. All links are made here and in
`suggestion` of glossary.js.
"""

from __future__ import annotations

import re
from html import escape, unescape
from urllib.parse import parse_qs, quote, urlencode, urlsplit

import docs_lib as dl
import glossary_data as gd

TEMPLATE = "translation-feedback.yml"  # in .github/ISSUE_TEMPLATE
TITLE = "translation feedback: "
LABEL = "Got suggestions?"
SAYS = "Opens a form on GitHub, partly filled in. This page sends nothing; what you send there is public."
MARK = 'class="docs-ideas"'
# The button on a page of the guides; on the glossary page glossary.css has its style. The colour is that of a link.
CSS = """.docs-ideas{font-size:14px}
.docs-ideas a{display:inline-block;border:1px solid currentColor;border-radius:8px;padding:.3rem .7rem;margin-inline-end:.4rem;
font-weight:600;text-decoration:none}
@media print{.docs-ideas{display:none}}
"""
LINK = re.compile(rf'<p {MARK} lang="en"><a href="([^"]*)"')


def language(lang: str) -> str:
    """`Swedish (sv)`: the English name for us, the code for suggestions.py."""
    name = gd.NAMES.get(dl.tool_tag(lang)) or {"zh-TW": "Chinese"}.get(lang)
    if name is None:
        raise dl.DocsError(f"no English name for the language {lang} (NAMES in glossary_data.py)")
    return f"{name} ({lang})"


def link(site: str, lang: str = "") -> str:
    """The form for the page at SITE (`docs/camcraft/de/work-origin`) in LANG."""
    name = language(lang) if lang else ""
    fields = {"template": TEMPLATE, "title": TITLE + name, "language": name, "about": f"page: {site}/"}
    return dl.FORM + urlencode({k: v for k, v in fields.items() if v}, quote_via=quote, safe="")


def button(site: str, lang: str) -> str:
    """The button for a page of a guide."""
    return f'<p {MARK} lang="en"><a href="{escape(link(site, lang))}">{LABEL}</a> {SAYS}</p>'


def problems(here: str, lang: str, text: str) -> list[str]:
    """What is wrong with the button on the page at HERE; LANG is "" for a page that needs none."""
    found = [unescape(u) for u in LINK.findall(text)]
    if not lang:
        return [f'{here}: "{LABEL}" on a page that is no guide'] if found else []
    if len(found) != 1 or text.count(MARK) != 1 or SAYS not in text:
        return [f'{here}: not one button "{LABEL}" that says that the page sends nothing']
    got = parse_qs(urlsplit(found[0]).query)
    want = {"template": [TEMPLATE], "title": [TITLE + language(lang)], "language": [language(lang)], "about": [f"page: {here}/"]}
    return [] if found[0].startswith(dl.FORM) and got == want else [f'{here}: "{LABEL}" is not for this page and language']
