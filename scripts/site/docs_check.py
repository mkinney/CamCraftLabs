"""Check the translated docs pages of the built Labs site (CamCraftLabs#768).

Provenance: our own code; the owner's rules for the previews in CamCraftLabs#768.

    python3 -I scripts/site/docs_check.py OUT

For each page under OUT/docs/: a lang attribute; robots noindex; a canonical link to an official page
(all but /docs/ and /docs/review/, which stand for two projects); the work-in-progress banner first in <main>, with an English line and a link
to the official docs (a translated page: also a line in its language, both with its canonical page);
on a translated page the language switch with the official English page and "Report a wrong translation"
(CamCraftLabs#1108), each report link for that page and language and with nothing else in it;
the "Suggest a change" footer last in <main>, with two links to the Labs issue form (a translated page:
for that page and language); in <main> no picture, video, frame, form, inline style or event handler,
and no script but the shared top bar's (the two start pages: also docs-lang.js); and every link inside the site goes to a page that exists, and
to an id on it when it has a #part. A start page, /docs/ and /docs/guide/ (CamCraftLabs#1336): the languages
before the banner in the other languages. An old address of the CamCraft pilot goes on to a page of the guide
(docs_moved.py), and no other page links one. A translated page, an old address and the contents of a language say
"not natively reviewed", but for a page that the build marked as reviewed (docs_reviewed.py, CamCraftLabs#1346).
Exit 0 when all pass, 1 otherwise, 2 for bad arguments.
"""

from __future__ import annotations

import html
import re
import sys
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_lib as dl  # noqa: E402
import docs_moved as dm  # noqa: E402
import docs_reviewed as rv  # noqa: E402

LABS_FORM = "https://github.com/mkinney/CamCraftLabs/issues/new?"
OFFICIAL = ("https://github.com/NeoTech/Camcraft", "https://docs.solidcraft.io/")
LANGS = {"en", "zh-CN", "de", "fr", "ro", "ja", "sv", "nl", "es", "pl"}
ROOTS = {"camcraft": "docs/user-guide", "solidcraft": "docs/book/src"}  # the folder of each project's English pages
NO_CANONICAL = {"docs/index.html", "docs/review/index.html"}
LANGS |= {*dl.LANGS}  # each language with a name (CamCraftLabs#1155)
TRANSLATED = re.compile(r"docs/([^/]+)/([^/]+)/(.+)/index\.html")
BANNER_P = re.compile(r'<p lang="([^"]+)"><strong>[^<]+</strong>([^<]+)<a href="([^"]*)">')  # bold start, words, link
MAIN = re.compile(r'<main class="docs">\n(.*)\n</main>', re.S)
WIP = re.compile(r'\A<div class="docs-wip" role="note">(.*?)</div>', re.S)
FOOT = re.compile(r'<footer class="docs-suggest"><p>(.*?)</p></footer>\Z', re.S)
SWITCH = re.compile(r'<nav class="docs-nav docs-langs"[^>]*>(.*?)</nav>', re.S)
REPORT = re.compile(r'<a class="docs-report(-page)?"[^>]* href="([^"]*)"')
LABEL = re.compile(r"<a\b[^>]*>(.*?)</a>", re.S)
HREF = re.compile(r'\bhref="([^"]*)"')
ID = re.compile(r'\bid="([^"]*)"')
FORBIDDEN = re.compile(r"<(img|video|audio|iframe|object|embed|form|input|style|svg|picture|source)\b"
                       r"|\sstyle=|\son[a-z]+\s*=|javascript:", re.I)
SCRIPT = re.compile(r"<script\b([^>]*)>", re.I)
TOPBAR_JS = re.compile(r'^\s*src="(\.\./)*labs-bar\.js(\?v=[0-9a-f]+)?"\s*$')
LANG_JS = re.compile(r'^\s*src="(\.\./)*docs/docs-lang\.js(\?v=[0-9a-f]+)?"\s*$')
START = {"docs/index.html", "docs/guide/index.html"}  # the pages with the languages; only they have docs-lang.js


def _ids(page: Path, cache: dict) -> set[str]:
    if page not in cache:
        cache[page] = set(ID.findall(page.read_text(encoding="utf-8")))
    return cache[page]


def unescape_attr(value: str) -> str:
    return html.unescape(value)


def check_translated(rel: str, banner: str, links: list[str], canonical: list[str]) -> list[str]:
    """A translated page: its banner has a line with words in its language and one in English, each with a link to
    the canonical page, and both form links are for this page and language."""
    m = TRANSLATED.fullmatch(rel)
    if not m or m.group(1) not in ROOTS:
        return []
    project, lang, path = m.groups()
    errs = []
    found = [(tag, href) for tag, words, href in BANNER_P.findall(banner) if words.strip()]
    if len(canonical) != 1 or found != [(lang, canonical[0]), ("en", canonical[0])]:
        errs.append(f"{rel}: the banner does not have a line in {lang} and one in English, each with a link to the "
                    "official page")
    want = {"template": ["docs-feedback.yml"], "page": [f"{project}: {ROOTS[project]}/{path}.md"], "language": [lang]}
    for link in links:
        got = parse_qs(urlsplit(link).query)
        if {k: got.get(k) for k in want} != want:
            errs.append(f'{rel}: a "Suggest a change" link that is not for this page and language: {link}')
    return errs


def check_report(rel: str, body: str, canonical: list[str]) -> list[str]:
    """A translated page: its language switch, and links that report a wrong translation of this page and language."""
    m = TRANSLATED.fullmatch(rel)
    if not m or m.group(1) not in ROOTS:
        return []
    project, lang, path = m.groups()
    return report_errors(rel, body, canonical, project, ROOTS[project], path + ".md", lang)


def report_errors(rel: str, body: str, canonical: list[str], project: str, root: str, path: str, lang: str) -> list[str]:
    """The same for the page PATH below ROOT, the folder of the English pages; docs_full_check.py uses it too."""
    errs = []
    nav = SWITCH.search(body)
    if not nav or not canonical or f'<a href="{canonical[0]}" hreflang="en"' not in nav.group(1) or (
            f'<strong lang="{lang}" aria-current="page">' not in nav.group(1)):
        errs.append(f"{rel}: no language switch with this language and the official English page")
    found = REPORT.findall(body)
    if sum(bool(page) for page, _ in found) != 1:
        errs.append(f'{rel}: not one link "Report a wrong translation" for the page')
    want = {"template": ["docs-wrong-translation.yml"], "title": [f"docs translation: {project} {path} ({lang})"],
            "page": [f"{project}: {root}/{path}"], "language": [lang]}
    for page, link in found:
        link = unescape_attr(link)
        got = parse_qs(urlsplit(link).query)
        ids = got.pop("segment", [])
        if not link.startswith(LABS_FORM) or got != want or not (
                ids == [] if page else len(ids) == 1 and re.fullmatch(r"[0-9a-f]{16}", ids[0])):
            errs.append(f"{rel}: a report link that is not for this page, language and one segment: {link}")
    return errs


def check_start(rel: str, body: str, banner: str) -> list[str]:
    """A start page (CamCraftLabs#1336): the banner on top in English only, the languages before the banner in the other
    languages, and a line on the review above each list."""
    errs = []
    if re.findall(r'<p lang="([^"]+)">', banner) != ["en"]:
        errs.append(f"{rel}: the banner above the languages is not in English only")
    others, lists = body.find('<section id="docs-others">'), [m.start() for m in re.finditer(r'<ul class="docs-(?:pick|pages)"', body)]
    if not lists or others < max(lists):
        errs.append(f"{rel}: the banner in the other languages is not below the languages")
    said = [m.start() for m in re.finditer(r'<p class="docs-review">[^<]*Unofficial[^<]*reviewed', body)]
    if not said or not lists or said[0] > lists[0]:
        errs.append(f"{rel}: it does not say above the languages that they are unofficial and not natively reviewed")
    return errs


def check_page(out: Path, page: Path, cache: dict, moved: frozenset[Path] = frozenset()) -> list[str]:
    rel = page.relative_to(out).as_posix()
    text = page.read_text(encoding="utf-8")
    errs = []
    lang = re.search(r'<html lang="([^"]+)"', text)
    if not lang or lang.group(1) not in LANGS:
        errs.append(f"{rel}: no lang attribute of a known language on <html>")
    if '<meta name="robots" content="noindex">' not in text:
        errs.append(f"{rel}: no robots noindex")
    canon = re.findall(r'<link rel="canonical" href="([^"]*)">', text)
    if rel not in NO_CANONICAL and (len(canon) != 1 or not unescape_attr(canon[0]).startswith(OFFICIAL)):
        errs.append(f"{rel}: no canonical link to an official page")
    main = MAIN.search(text)
    if not main:
        return errs + [f"{rel}: no <main class=\"docs\">"]
    body = main.group(1)
    wip = WIP.match(body)
    if not wip or '<p lang="en"><strong>Work in progress.</strong>' not in wip.group(1) or not any(
            f'href="{o}' in wip.group(1) for o in OFFICIAL):
        errs.append(f"{rel}: the page does not start with the work-in-progress banner (its language and English) "
                    "and a link to the official docs")
    foot = FOOT.search(body)
    links = [unescape_attr(u) for u in HREF.findall(foot.group(1))] if foot else []
    if len(links) != 2 or not all(u.startswith(LABS_FORM) for u in links):
        errs.append(f'{rel}: the page does not end with "Suggest a change" and two links to the Labs form')
    labels = [html.unescape(re.sub(r"<[^>]*>", "", a)) for a in LABEL.findall(foot.group(1))] if foot else []
    if not all(re.search(r"\w", label) for label in labels):
        errs.append(f'{rel}: a "Suggest a change" link without words to click')
    goes_on = 'http-equiv="refresh"' in text.lower()
    errs += rv.errors(rel, text, body, goes_on)
    if goes_on:
        errs += dm.errors(out, page, text, body)
    else:
        errs += check_translated(rel, wip.group(1) if wip else "", links, canon)
        errs += check_report(rel, body, canon)
    if rel in START:
        errs += check_start(rel, body, wip.group(1) if wip else "")
    for m in FORBIDDEN.finditer(body):  # the top bar outside <main> has its own icons
        errs.append(f"{rel}: not allowed in a docs page: {m.group(0).strip()!r}")
    for attrs in SCRIPT.findall(text):
        if not TOPBAR_JS.match(attrs) and not (rel in START and LANG_JS.match(attrs)):
            errs.append(f"{rel}: a script that is not the shared top bar's: <script{attrs}>")
    for href in HREF.findall(text):
        href = unescape_attr(href)
        parts = urlsplit(href)
        if parts.scheme or href.startswith("//"):
            if parts.scheme != "https":
                errs.append(f"{rel}: a link that is not https: {href}")
            continue
        target = (page.parent / unquote(parts.path)).resolve() if parts.path else page.resolve()
        if target.is_dir():
            target = target / "index.html"
        try:
            target.relative_to(out.resolve())
        except ValueError:
            errs.append(f"{rel}: a link that leaves the site: {href}")
            continue
        if not target.is_file():
            errs.append(f"{rel}: a broken link: {href}")
        elif target in moved and not rel.startswith(dm.OLD + "/"):
            errs.append(f"{rel}: a link to an old address: {href}")
        elif parts.fragment and target.suffix == ".html" and unquote(parts.fragment) not in _ids(target, cache):
            errs.append(f"{rel}: a link to a part that is not on its page: {href}")
    return errs


def check(out: Path) -> list[str]:
    folder = out / "docs"
    # The glossary is no translated page: it has its own script and check (glossary_page.py --check, CamCraftLabs#1225).
    pages = sorted(p for p in folder.rglob("*.html") if p.parent != folder / "glossary")
    if not pages:
        return [f"{folder}: no docs page"]
    cache: dict = {}
    moved = frozenset(p.resolve() for p in (out / dm.OLD).rglob("index.html") if dm.target(p.read_text(encoding="utf-8")))
    return [e for page in pages for e in check_page(out, page, cache, moved)]


def main(argv: list[str]) -> int:
    if len(argv) != 1 or not Path(argv[0]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    errs = check(Path(argv[0]))
    for e in errs:
        print(f"docs_check: {e}", file=sys.stderr)
    print(f"docs_check: {'FAILED, ' + str(len(errs)) + ' problem(s)' if errs else 'ok'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
