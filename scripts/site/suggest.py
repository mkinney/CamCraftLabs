"""The "Got suggestions?" button of the glossary page and of the translated guides (CamCraftLabs#1256).

Provenance: our own code. The button is a plain link to an issue form of GitHub (TEMPLATE), with what the page knows filled
in. The page sends nothing: the reader sends the form on GitHub. glossary.js makes the same link with the word and the marks.
A translated page has a second link, for a reader who found nothing wrong: the same form with the text READ and the version of
the page. What we do with it: docs/docs-previews.md, "A page that a native speaker has read".

A way in for people without a GitHub account (part 2 of CamCraftLabs#1256) is not built. All links are made here and in
`suggestion` of glossary.js.
"""

from __future__ import annotations

import re
from html import escape, unescape
from urllib.parse import parse_qs, quote, urlencode, urlsplit

import docs_lib as dl
import glossary_data as gd
import sitelib as sl

TEMPLATE = "translation-feedback.yml"  # in .github/ISSUE_TEMPLATE
TITLE = "translation feedback: "
LABEL = "Got suggestions?"
SAYS = "Opens a form on GitHub, partly filled in. This page sends nothing; what you send there is public."
READ_LABEL = "I have read this page, it is good"
READ = "page reviewed"  # the text of the form
MARK = 'class="docs-ideas"'
# The button on a page of the guides; on the glossary page glossary.css has its style. The colour is that of a link.
CSS = """.docs-ideas{font-size:14px}
.docs-ideas a{display:inline-block;border:1px solid currentColor;border-radius:8px;padding:.3rem .7rem;margin-inline-end:.4rem;
font-weight:600;text-decoration:none}
@media print{.docs-ideas{display:none}}
"""
LINK = re.compile(rf'<p {MARK} lang="en"><a href="([^"]*)"')
READ_LINK = re.compile(rf'<a href="([^"]*)">{READ_LABEL}</a>')


def language(lang: str) -> str:
    """`Swedish (sv)`: the English name for us, the code for suggestions.py."""
    name = gd.NAMES.get(dl.tool_tag(lang)) or {"zh-TW": "Chinese"}.get(lang)
    if name is None:
        raise dl.DocsError(f"no English name for the language {lang} (NAMES in glossary_data.py)")
    return f"{name} ({lang})"


def link(site: str, lang: str = "", read: str = "") -> str:
    """The form for the page at SITE (`docs/camcraft/de/work-origin`) in LANG. READ: the Labs commit that the page was
    built from, when the reader says that the page is good."""
    name = language(lang) if lang else ""
    fields = {"template": TEMPLATE, "title": TITLE + name, "text": READ if read else "", "language": name,
              "about": f"page: {site}/" + (f" (version {read})" if read else "")}
    return dl.FORM + urlencode({k: v for k, v in fields.items() if v}, quote_via=quote, safe="")


def translated(site: str) -> bool:
    """SITE is a translated page, not the contents of a language (`docs/guide/fi`): only such a page can be read through."""
    return len(site.split("/")) > 3


def button(site: str, lang: str, commit: str) -> str:
    """The button for a page of a guide, and beside it the link of a reader who found the page good. COMMIT: of the build."""
    read = f' <a href="{escape(link(site, lang, commit))}">{READ_LABEL}</a>' if translated(site) else ""
    return f'<p {MARK} lang="en"><a href="{escape(link(site, lang))}">{LABEL}</a>{read} {SAYS}</p>'


def problems(here: str, lang: str, text: str) -> list[str]:
    """What is wrong with the button on the page at HERE; LANG is "" for a page that needs none."""
    found, read = ([unescape(u) for u in x.findall(text)] for x in (LINK, READ_LINK))
    if not lang:
        return [f'{here}: "{LABEL}" on a page that is no guide'] if found or read else []
    if len(found) != 1 or text.count(MARK) != 1 or SAYS not in text:
        return [f'{here}: not one button "{LABEL}" that says that the page sends nothing']
    want = {"template": [TEMPLATE], "title": [TITLE + language(lang)], "language": [language(lang)], "about": [f"page: {here}/"]}
    bad = [] if found[0].startswith(dl.FORM) and parse_qs(urlsplit(found[0]).query) == want else [
        f'{here}: "{LABEL}" is not for this page and language']
    if len(read) != translated(here):
        return bad + [f'{here}: {len(read)} links "{READ_LABEL}"']
    for url in read:
        got = parse_qs(urlsplit(url).query)
        about = re.fullmatch(r"(.*) \(version ([0-9a-f]{7,40})\)", got.pop("about", [""])[0])
        if not url.startswith(dl.FORM) or not about or got | {"about": [about.group(1)]} != want | {"text": [READ]}:
            bad.append(f'{here}: "{READ_LABEL}" is not for this page, language and version')
        elif sl.build_line(about.group(2)) not in text:
            bad.append(f'{here}: "{READ_LABEL}" names another version than the build commit of the page')
    return bad
