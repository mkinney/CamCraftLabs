"""Each translated page of the Labs site says "not natively reviewed" (CamCraftLabs#1346), or the day when a native speaker
had read it (CamCraftLabs#1718).

Provenance: our own code. The builders (docs_site.py, docs_full.py, docs_moved.py) take the day from the translation
memory: a page has one when each of its segments is reviewed. They put it in the head of the page (META) and in the line
READ; docs_check.py asks `errors` about each page. So a page that lost its line is told from a page that was read. The
words of READ are in pilot/docs-full/memory/<lang>/read.jsonl, machine translated; a language without them gets English.
"""

from __future__ import annotations

import re
from functools import lru_cache
from html import escape
from pathlib import Path

import docs_lib as dl

MEMORY = "pilot/docs-full/memory"
READ = "Read by a native speaker: {{date}}"  # the key of its translations in the memory
META = re.compile(r'<meta name="labs-native-review" content="([^"]*)">')
READ_LINE = re.compile(r'<p class="docs-native-read"[^>]*>.*?</p>', re.S)
DAY = re.compile(r"\d{4}-\d\d-\d\d")
FOLDER = re.compile(r"docs/(camcraft|solidcraft|guide)/(?:([^/]+)/)?(.*)index\.html")
LINE = re.compile(r'<p class="docs-full-review" lang="([^"]+)">([^<]*\w[^<]*)')
# The notice in the text of a pilot page: docs_report.py puts the link of the page beside it, and only beside it.
QUOTE = re.compile(r'<blockquote>\n<p>[^<]*\w(?:(?!</blockquote>).)*<a class="docs-report-page"', re.S)
ENGLISH = re.compile(r"\bno (?:one|native speaker) has (?:reviewed|checked)\b", re.I)


def day(links) -> str:
    """The day when a native speaker had read each segment of a page (LINKS: docs_report.Links): the last of the days in
    the memory. "" when a segment is not reviewed. Two English texts can have one translation, and the page does not say
    which one it has: then one reviewed record is enough here, and the notice of tools/docs-i18n, which knows, decides."""
    return "" if links.unread else max(links.days, default="")


@lru_cache(maxsize=None)
def words(lang: str, root: Path = dl.ROOT) -> tuple[str, str]:
    """(READ in the language LANG, its language)."""
    memory = dl.Project("camcraft", "", "", "", "", "", MEMORY)
    text = dl.native_texts(root, memory, [lang], READ, (r"\{\{date\}\}",)).get(lang)
    return (text, lang) if text else (READ, "en")


def line(lang: str, read: str) -> str:
    """The line of a page that a native speaker had read on the day READ; nothing without a day."""
    text, of = words(lang)
    return f'<p class="docs-native-read" lang="{of}">{escape(text.replace("{{date}}", read))}</p>' if read else ""


def mark(html: str, read: str) -> str:
    """The page HTML, with the day READ in its head when a native speaker had read all of it."""
    meta = f'<meta name="labs-native-review" content="{read}">\n'
    return html.replace('<meta name="robots"', f'{meta}<meta name="robots"', 1) if read else html


def read_errors(rel: str, lang: str, marks: list[str], body: str) -> list[str]:
    """What is wrong with a page that says that a native speaker has read it. MARKS: the days in its head."""
    said = [m.group(0) for m in READ_LINE.finditer(body)]
    good = lang in dl.LANGS and len(marks) == 1 and DAY.fullmatch(marks[0]) and said == [line(lang, marks[0])]
    return [] if good and not LINE.search(body) else [
        f"{rel}: not one line in {lang or 'its language'} that a native speaker has read it, with the day of its mark"]


def errors(rel: str, text: str, body: str, moved: bool) -> list[str]:
    """What is wrong with the page TEXT at REL, BODY its <main>. A translated page has the line in its language; a page
    that sends the browser on (MOVED) has it in its language and in English; the contents of a language in English.
    A page that was read: read_errors."""
    m = FOLDER.fullmatch(rel)
    lang, path = (m.group(2) or "", m.group(3)) if m else ("", "")
    marks = META.findall(text)
    if marks or READ_LINE.search(body):
        return read_errors(rel, lang, marks, body)
    if not m or not moved and lang not in dl.LANGS:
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
