"""Each translated page of the Labs site says "not natively reviewed" (CamCraftLabs#1346), or the day when a native speaker
had read it (CamCraftLabs#1718).

Provenance: our own code. The builders (docs_site.py, docs_full.py, docs_moved.py) take the day from the translation
memory: a page has one when each of its segments is reviewed. They put it in the head of the page (META) and in the line
READ; docs_check.py asks `errors` about each page. So a page that lost its line is told from a page that was read. The
words of READ and SOME are in pilot/docs-full/memory/<lang>/read.jsonl, machine translated; a language without them gets
English. `box` keeps the notice "Unofficial" of a page that stands for many, such as /docs/, true (CamCraftLabs#1753).
"""

from __future__ import annotations

import re
from functools import lru_cache
from html import escape
from pathlib import Path

import docs_lib as dl
import docs_signs as sg

MEMORY = "pilot/docs-full/memory"
READ = "Read by a native speaker: {{date}}"  # the key of its translations in the memory
SOME = "A page that no native speaker has checked says so at its start."  # the same; the words of the notice
SAYS = "a page that no native speaker has reviewed says so at its start"  # in the English box
NOBODY = re.compile(r"no one has reviewed (?:it|them)(?=, and)")  # docs_lib.unofficial
BOX = re.compile(r'(<div class="docs-unofficial" lang="en"><p>.*?</p>)(.*?)(</div>)', re.S)
SOME_LINE = re.compile(r'<p class="docs-some-read" lang="([^"]+)"')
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
def words(lang: str, source: str = READ, root: Path = dl.ROOT) -> tuple[str, str]:
    """(SOURCE, READ or SOME, in the language LANG, its language)."""
    memory = dl.Project("camcraft", "", "", "", "", "", MEMORY)
    text = dl.native_texts(root, memory, [lang], source, (r"\{\{date\}\}",) if source == READ else ()).get(lang)
    return (text, lang) if text else (source, "en")


def line(lang: str, read: str) -> str:
    """The line of a page that a native speaker had read on the day READ; nothing without a day. The day has its
    signs (docs_signs.py) here already, so that the check compares with what stands on a page from right to left."""
    text, of = words(lang)
    html = f'<p class="docs-native-read" lang="{of}">{escape(text.replace("{{date}}", read))}</p>'
    return sg.put(html, of) if read else ""


def box(html: str, langs: set[str]) -> str:
    """HTML, a page that stands for many, with a true notice "Unofficial" when a page in each of LANGS was read: in English and
    in these languages. docs_site.py and then docs_full.py call it for /docs/ and /docs/review/, each with its own pages."""
    m = BOX.search(html)
    if not langs or not m:
        return html
    langs = langs | set(SOME_LINE.findall(m.group(2)))
    said = [words(lang, SOME) for lang in dl.LANGS if lang in langs]
    rtl = {lang: ' dir="rtl"' for lang in dl.RTL}  # /docs/review/ has no style for them
    lines = "".join(f'<p class="docs-some-read" lang="{of}"{rtl.get(of, "")}>{escape(text)}</p>' for text, of in said)
    return html[:m.start()] + NOBODY.sub(SAYS, m.group(1)) + lines + m.group(3) + html[m.end():]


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
