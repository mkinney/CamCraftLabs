"""No translated page of the Labs site is without the line "not natively reviewed" (CamCraftLabs#1346).

Provenance: our own code. The builders (docs_site.py, docs_full.py, docs_moved.py) mark a page on which a native speaker
has reviewed each segment, from the translation memory; docs_check.py asks `errors` about each page. So a page that lost
its line is told from a page that needs none.
"""

from __future__ import annotations

import re

import docs_lib as dl

META = '<meta name="labs-native-review" content="yes">'
FOLDER = re.compile(r"docs/(camcraft|solidcraft|guide)/(?:([^/]+)/)?(.*)index\.html")
LINE = re.compile(r'<p class="docs-full-review" lang="([^"]+)">([^<]*\w[^<]*)')
# The notice in the text of a pilot page: docs_report.py puts the link of the page beside it, and only beside it.
QUOTE = re.compile(r'<blockquote>\n<p>[^<]*\w(?:(?!</blockquote>).)*<a class="docs-report-page"', re.S)
ENGLISH = re.compile(r"\bno (?:one|native speaker) has (?:reviewed|checked)\b", re.I)


def complete(segments: dict[str, bool]) -> bool:
    """SEGMENTS (docs_report.Links) of a page: a native speaker has reviewed each one."""
    return bool(segments) and all(segments.values())


def mark(html: str, reviewed: bool) -> str:
    """The page HTML, marked when a native speaker has REVIEWED all of it."""
    return html.replace('<meta name="robots"', f'{META}\n<meta name="robots"', 1) if reviewed else html


def errors(rel: str, text: str, body: str, moved: bool) -> list[str]:
    """What is wrong with the page TEXT at REL, BODY its <main>. A translated page has the line in its language; a page
    that sends the browser on (MOVED) has it in its language and in English; the contents of a language in English."""
    m = FOLDER.fullmatch(rel)
    lang, path = (m.group(2) or "", m.group(3)) if m else ("", "")
    if not m or META in text or not moved and lang not in dl.LANGS:
        return []
    lines = {tag: words.strip() for tag, words in LINE.findall(body)}
    native = lines.get(lang, "")
    if moved:
        good = ENGLISH.search(lines.get("en", "")) and (not lang or native and native != lines["en"])
    elif path:
        good = native and not ENGLISH.search(native) or m.group(1) != "guide" and QUOTE.search(body)
    else:
        good = ENGLISH.search(body)
    where = "in English" if not lang or not moved and not path else f"in {lang}" + (" and in English" if moved else "")
    return [] if good else [f"{rel}: no line {where} that says that it is not natively reviewed"]
