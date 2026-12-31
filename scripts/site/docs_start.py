"""The two start pages of the translated docs: /docs/guide/, and the guide on top of /docs/ (CamCraftLabs#1336).

Provenance: our own code. docs_full.py calls it with the pages of pilot/docs-full; docs_site.py wrote /docs/ before.

Both pages: the work-in-progress banner in English first, then the languages as large links in their own names, and the
notice "Unofficial" and the banner in the other languages below them. docs-lang.js puts the languages of the reader's browser first, with the
banner in that language; without scripts the pages are complete, in the order of docs_lib.LANGS.
"""

from __future__ import annotations

import re
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_behind as db  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_parts as fp  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_terms as dt  # noqa: E402

SITE = fl.SITE
PROJECT = '<section class="docs-project">'  # one part of /docs/ (docs_site.docs_index)
EMPTY = re.compile(r'<h3 lang="[^"]*">(?:(?!</h3>).)*</h3>\n<ul class="docs-pages" lang="[^"]*"></ul>\n')


def picks(pages: list[fl.FullPage], langs: list[str], total: int, base: str, behind: db.Behind) -> str:
    """The languages as large links, each in its own name; one that lacks pages says how many it has, and each says
    how many are behind their English page. BASE: the way from the page to /docs/guide/."""
    absent, out = fp.absent_parts(pages), []
    for lang in langs:
        n = sum(pg.lang == lang for pg in pages)
        note = f'<span class="docs-note" lang="en">{fp.amount(n, total, absent)}</span>' if n < total or absent else ""
        note += db.note(behind.amount([(pg.project.root, pg.path, pg.commit) for pg in pages if pg.lang == lang]))
        out.append(f'<li><a href="{base}{lang}/" hreflang="{lang}" lang="{lang}">{escape(dl.LANGS[lang])}</a>{note}</li>')
    return f'<ul class="docs-pick">{"".join(out)}</ul>'


def native_lines(pages: list[fl.FullPage], langs: list[str]) -> list[tuple[str, str]]:
    """(language, its line of the banner, sent to CamCraft's docs) of each language of the guide."""
    return [(lang, fp.home_line(pages, lang)) for lang in langs]


def amounts(pages: list[fl.FullPage], langs: list[str], total: int) -> str:
    items, absent = [], fp.absent_parts(pages)
    for lang in langs:
        n = sum(pg.lang == lang for pg in pages)
        note = ("partly translated: " if n < total or absent else "") + fp.amount(n, total, absent)
        items.append(f'<li><span lang="{lang}">{escape(dl.LANGS[lang])}</span> '
                     f'<span lang="en">({lang}, {note})</span> <span lang="en">· {dt.amount(lang)}</span></li>')
    return f'<ul class="docs-amounts">{"".join(items)}</ul>'


def start_page(pages: list[fl.FullPage], langs: list[str], total: int, commit: str, behind: db.Behind) -> str:
    """/docs/guide/."""
    here, title = SITE, fl.guide_title(len(langs))
    commits = sorted({pg.commit for pg in pages})
    made = ", ".join(map(fp.source_link, commits))
    html = "\n".join([
        dl.banner_html([dl.BANNER_EN.format(url=fl.REPO)], [], here), f"<h1>{title}</h1>",
        f'<p class="docs-review">Unofficial and machine translated. {fp.review(pages)}</p>',
        picks(pages, langs, total, "", behind), behind.about(*fl.PARTS), fp.unofficial(), fp.crumbs(here, fp.top()[:1], " docs-big"),
        "<h2>About this guide</h2>",
        f"<p>CamCraft's documentation (its website and its user guide), translated by a model for CamCraft Labs. "
        f'It is not a page of the <a href="{fl.REPO}">CamCraft project</a>. '
        "Use the English documentation for real work. Each page links its English original.</p>",
        f"<p>Translated from CamCraft {made}. The pages: "
        f'<a href="{dl.LABS}/tree/main/{fl.SOURCE}">{fl.SOURCE}</a>.</p>',
        "<h2>What each language has</h2>",
        "<p>A shop term has a source when a book, a term database, a machine manufacturer's manual or a native reader "
        f"gives it. Each page of a language with fewer than {dt.FEW} such terms says that they are not checked yet.</p>",
        amounts(pages, langs, total), dl.others_html(native_lines(pages, langs), here),
        f'<footer class="docs-suggest"><p>{fp.dl_footer("guide start", commit)}</p></footer>'])
    return dl.with_lang_script(fp.shell("en", title, fl.REPO, here, html, commit), here)


def front(out: Path, pages: list[fl.FullPage], langs: list[str], total: int, moved: set[str],
          behind: db.Behind) -> None:
    """The guide as the first part of /docs/, which docs_site.py wrote; nothing when it did not run. The pages of the
    pilot that the guide has too (MOVED: their folders, docs_moved.py) are no longer listed."""
    index = out / dl.SITE / "index.html"
    if not index.is_file():
        return
    text = index.read_text(encoding="utf-8")
    text = without_moved(text, moved)
    at, foot = text.find(PROJECT), text.rfind('<footer class="docs-suggest">')
    others = dl.OTHERS.search(text)
    if min(at, foot) < 0 or not others:
        raise dl.DocsError(f"{index}: no place for the guide, or no footer or banner lines")
    known = dict(dl.other_lines(others.group(0)))
    native = {**{lang: dl.line_html(line, dl.SITE) for lang, line in native_lines(pages, langs)}, **known}
    box = dl.others_box([(lang, native[lang]) for lang in dl.LANGS if lang in native])
    part = (f'<section class="docs-guide">\n<h2 id="guide"><a href="guide/">{fl.guide_title(len(langs))}</a></h2>\n'
            f'<p class="docs-review">CamCraft\'s website and user guide. Unofficial and machine translated. {fp.review(pages)}</p>\n'
            f'{picks(pages, langs, total, "guide/", behind)}\n{behind.about(*fl.PARTS)}</section>\n')
    text = text[:at] + part + text[at:others.start()] + box + text[others.end():]
    index.write_text(text.replace("</head>", '\n<link rel="stylesheet" href="guide/guide.css"></head>', 1),
                     encoding="utf-8")


def without_moved(text: str, moved: set[str]) -> str:
    """/docs/ without the pages of MOVED, the languages with no page left and the projects with no language left."""
    for site in moved:
        href = re.escape(dl.relative(f"{site}/", dl.SITE))
        text = re.sub(rf'<li><a href="{href}">(?:(?!</li>).)*</li>', "", text)
    head, *parts = EMPTY.sub("", text).split(PROJECT)
    kept = []
    for part in parts:
        section, end, rest = part.partition("</section>\n")
        kept.append(PROJECT + section + end + rest if "<h3 " in section else rest)
    return head + "".join(kept)
