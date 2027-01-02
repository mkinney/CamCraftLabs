"""The old addresses of the CamCraft pilot pages that the full guide has too (CamCraftLabs#1336).

Provenance: our own code. The pilot's pages (/docs/camcraft/<lang>/<page>/, docs_site.py) are pages of CamCraft's
docs/user-guide, and the full guide has the same pages at /docs/guide/<lang>/user-guide/<page>/. Two copies of one page
split its readers and its reports, so the old address holds a small page that sends the browser on (`http-equiv=refresh`,
HTML Living Standard: it needs no script and no rule of the server) and has a link to the new address.

The contents of a language and of the pilot go on too, once each page below them does. Each of these pages says in its
language and in English that the translation is not natively reviewed (CamCraftLabs#1346).
"""

from __future__ import annotations

import re
import sys
from html import escape, unescape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_full_lib as fl  # noqa: E402
import docs_full_parts as fp  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_reviewed as rv  # noqa: E402

OLD = f"{dl.SITE}/{dl.CAMCRAFT.name}"  # /docs/camcraft/
REFRESH = re.compile(r'<meta http-equiv="refresh" content="0; url=([^"]*)">')
TABLE = re.compile(r'<h2 id="camcraft">.*?</table></div>\n?', re.S)  # the pilot's part of /docs/review/


def target(text: str) -> str | None:
    """Where the page TEXT sends the browser; None for a page that stays."""
    m = REFRESH.search(text)
    return unescape(m.group(1)) if m else None


def old_site(pg: fl.FullPage) -> str:
    """The address that the pilot has for the page PG of the user guide."""
    return dl.site_dir(dl.CAMCRAFT, pg.lang, pg.path)


def page(lang: str, title: str, english: str, banner: str, review: list[tuple[str, str]], old: str, new: str, commit: str,
         read: str = "") -> str:
    """The page at OLD that sends the browser to NEW. LANG: the language of TITLE. REVIEW: (language, "not natively
    reviewed" in it); none when a native speaker had read all of it on the day READ."""
    href = escape(dl.relative(f"{new}/", old))
    lines = "".join(f'<p class="docs-full-review" lang="{tag}">{escape(words)}</p>\n' for tag, words in review) or rv.line(lang, read)
    html = "\n".join([
        banner, fp.unofficial(), f'<h1>{escape(title)}</h1>\n{lines}<p lang="en">This page is now a part of the '
        f'full CamCraft guide:</p>\n<p class="docs-big"><a href="{href}">{escape(title)}</a></p>',
        f'<footer class="docs-suggest"><p>{fp.dl_footer(f"moved page {old}", commit)}</p></footer>'])
    text = fp.shell(lang, f"{title} (moved)", english, old, html, commit)
    return text.replace('<meta name="robots"', f'<meta http-equiv="refresh" content="0; url={href}">\n'
                                               '<meta name="robots"', 1)


def review(lang: str, pages: list[fl.FullPage], english: str) -> list[tuple[str, str]]:
    """The line of a page in LANG that stands for PAGES, in LANG and in ENGLISH; none when no page has the notice."""
    notice = next((pg.notice for pg in pages if pg.notice), "")
    return [(lang, notice), ("en", english)] if notice else []


def forward(out: Path, pages: list[fl.FullPage], commit: str) -> set[str]:
    """Send each page of the pilot that PAGES has too to its new address. Returns the old folders that go on."""
    if not (out / OLD).is_dir():
        return set()
    old = {f.parent.relative_to(out).as_posix() for f in (out / OLD).rglob("index.html")}
    moved = set()
    for pg in pages:
        site = old_site(pg)
        if pg.part == "user-guide" and site in old:
            html = page(pg.lang, pg.title, pg.english, dl.banner_html(pg.banner, [pg.lang], site),
                        review(pg.lang, [pg], fl.NOTICE_EN), site, pg.site, commit, pg.read)
            dl.write(out, site, rv.mark(html, pg.read))
            moved.add(site)
    langs = [lang for lang in dl.LANGS if f"{OLD}/{lang}" in old]
    for lang in langs:
        site = f"{OLD}/{lang}"
        if all(s in moved for s in old if s.startswith(site + "/")):
            mine = [pg for pg in pages if pg.lang == lang]
            read = max(pg.read for pg in mine) if all(pg.read for pg in mine) else ""
            html = page(lang, f"CamCraft: {dl.LANGS[lang]}", fl.REPO, fp.home_banner(pages, [lang], site),
                        review(lang, mine, f"Machine translated. {fp.review(mine)}"), site, f"{fl.SITE}/{lang}", commit, read)
            dl.write(out, site, rv.mark(html, read))
            moved.add(site)
    if langs and all(f"{OLD}/{lang}" in moved for lang in langs):
        dl.write(out, OLD, page("en", "The CamCraft guide", fl.REPO, fp.home_banner(pages, [], OLD),
                                [("en", f"Machine translated. {fp.review(pages)}")], OLD, fl.SITE, commit))
        moved.add(OLD)
    return moved


def without_pilot(review: str) -> str:
    """/docs/review/ without the table of the pilot, when all of the pilot is in the guide."""
    text, n = TABLE.subn("", review)
    if n != 1:
        raise dl.DocsError(f"{n} tables of the CamCraft pilot in the reviewers' page, not one")
    return text


def errors(out: Path, file: Path, text: str, main: str) -> list[str]:
    """What is wrong with the page TEXT at FILE that sends the browser on: it is an old address of the pilot, it goes to a
    page of the guide that stays, and it has a link there for a browser that does not go on by itself."""
    rel, to = file.relative_to(out).as_posix(), target(text)
    if not rel.startswith(OLD + "/") or to is None:
        return [f"{rel}: a page that sends the browser on and is no old address of the CamCraft pilot"]
    new = (file.parent / to).resolve() / "index.html"
    if not new.is_relative_to((out / fl.SITE).resolve()) or not new.is_file() or target(new.read_text(encoding="utf-8")):
        return [f"{rel}: it sends the browser to {to}, which is no page of the guide"]
    return [] if f'<a href="{escape(to)}">' in main else [f"{rel}: no link to the page that it sends the browser to"]
