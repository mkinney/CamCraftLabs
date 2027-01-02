"""Build the full translated CamCraft guide into the Labs site under /docs/guide/ (CamCraftLabs#1114).

Provenance: our own code. It renders the committed pages of pilot/docs-full (tools/docs-i18n, the
`labs/docs-<lang>` PRs of CamCraftLabs#768; read by docs_full_lib.py) into static HTML. Nothing is translated here.

    python3 -I scripts/site/docs_full.py OUT --commit SHA [--gh FILE] [--behind COUNT]

writes OUT/docs/guide/ (nothing when pilot/docs-full has no page):
    /docs/guide/                          the start page: the languages, in their own names, and how much each has
    /docs/guide/<lang>/                   the contents of one language, in the order of the original
    /docs/guide/<lang>/site/<address>/    a page of the site (`guide/set-up/tools.md` -> `site/guide/set-up/tools/`)
    /docs/guide/<lang>/user-guide/<page>/ a page of CamCraft's docs/user-guide
    /docs/guide/guide.css                 the style of these pages, on top of docs/docs.css
and the guide's part of /docs/ (docs_start.py) and of /docs/review/, which docs_site.py wrote before; the pages of the
CamCraft pilot that the guide has too send the browser on to it (docs_moved.py). FILE and COUNT: as for docs_site.py.

Each page: the work-in-progress banner first, "not natively reviewed" in its language (or the day when a native
speaker had read it, docs_reviewed.py), the English original and the CamCraft commit, the language switch and "Report a wrong translation" (docs_report.py), the note on shop terms with
no source (docs_terms.py), previous and next, and its "Suggest a change" line last. Exit 1 when a page has no banner or footer
(or one for another page, or in other words than the translation memory), 2 for bad arguments. docs_check.py and docs_full_check.py check the output.
"""

from __future__ import annotations

import re
import sys
from collections.abc import Callable
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_behind as db  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_parts as fp  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402
import docs_moved as dm  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_reviewed as rv  # noqa: E402
import docs_signs as sg  # noqa: E402
import docs_start as ds  # noqa: E402
import docs_terms as dt  # noqa: E402

SITE = fl.SITE
CSS = """/* The full translated CamCraft guide (CamCraftLabs#1114): scripts/site/docs_full.py. System fonts only. */
.docs-full-head{border-inline-start:4px solid #888;padding:.1rem .8rem;margin:0 0 1rem;font-size:14px}
.docs-full-head p{margin:.35rem 0}
.docs-toc ul{padding-inline-start:1.2rem}.docs-toc li{margin:.15rem 0}
.docs-toc .d1{margin-inline-start:1.2rem}.docs-toc .d2{margin-inline-start:2.4rem}.docs-toc .d3{margin-inline-start:3.6rem}
.docs-toc .d4{margin-inline-start:4.8rem}
.docs-toc .en{font-size:13px;color:#555}
html[data-labs-page] .docs-toc .en{color:var(--labs-muted,#555)}
.docs-pager{display:flex;flex-wrap:wrap;justify-content:space-between;gap:.5rem;margin:2rem 0 0;font-size:15px}
.docs-amounts li{margin:.4rem 0}
/* Japanese and Chinese share code points with different glyphs: each names its own fonts before the system's. */
html:lang(ja) body,.docs [lang="ja"]{font-family:"Hiragino Sans","Hiragino Kaku Gothic ProN","Yu Gothic UI",
"Yu Gothic","Meiryo","Noto Sans CJK JP","Noto Sans JP","Source Han Sans JP",system-ui,sans-serif;line-height:1.7}
html:lang(zh-CN) body,.docs [lang="zh-CN"]{font-family:"PingFang SC","Hiragino Sans GB","Microsoft YaHei",
"Noto Sans CJK SC","Noto Sans SC","Source Han Sans SC",system-ui,sans-serif;line-height:1.7}
html:lang(zh-TW) body,.docs [lang="zh-TW"]{font-family:"PingFang TC","Microsoft JhengHei",
"Noto Sans CJK TC","Noto Sans TC","Source Han Sans TC",system-ui,sans-serif;line-height:1.7}
/* Right to left (docs_lib.RTL, dir="rtl" on <html>): English parts, code and the top bar stay left to right. */
.docs :is([lang="ar"],[lang="he"],[lang="fa"]){direction:rtl;unicode-bidi:isolate}
html[dir="rtl"] :is(.labs-bar,.docs [lang="en"],.docs pre,.docs code){direction:ltr;unicode-bidi:isolate}
@media (max-width:40rem){.docs-pager{flex-direction:column}.docs-toc ul{padding-inline-start:.6rem}
.docs-toc .d1{margin-inline-start:.7rem}.docs-toc .d2{margin-inline-start:1.4rem}.docs-toc .d3,.docs-toc .d4{margin-inline-start:2.1rem}}
"""
PART_TITLES = {"site": "CamCraft website", "user-guide": "CamCraft user guide (docs/user-guide)"}
# More HTML for the head of a page, after the notice, "Report a wrong translation" and the English original: each
# function takes the page and the pages of the same part and path in all languages. This build adds nothing to it.
EXTRAS: list[Callable[[fl.FullPage, list[fl.FullPage]], str]] = []
REVIEW_NOTE = ("\n<p>CamCraft's user guide is in both CamCraft tables, as a preview and in the full guide. A report "
               "about one of its pages does not say which one, so it is counted in both.</p>\n")


def page_html(pg: fl.FullPage, seq: list[fl.FullPage], by_key: dict, commit: str, links: dr.Links, late: str) -> str:
    """One translated page. SEQ: the pages of its language in the order of the contents (previous and next). LINKS: its
    report links (docs_report.py). LATE: the notice that the English page has changed, or nothing."""
    here = pg.site
    r = docs_md.Renderer(lambda u: rel(fl.resolve(pg, u, by_key), here), lambda s, a: media(pg, s, a, by_key))
    article = links.put(r.render(links.text))
    title = pg.title
    if not r.title:  # a website page has its title in the front matter; a user-guide page in its text (`# Title`)
        article = f"{dr.heading(f'<h1>{escape(pg.title)}</h1>', links.front.get('title', ''))}\n{article}"
    words = docs_md.Renderer(lambda u: None, dl.media_html).inline(pg.notice)
    notice = f'<p class="docs-full-review" lang="{pg.lang}">{words}</p>' if pg.notice else rv.line(pg.lang, pg.read)
    notice += f"{dt.note(pg.lang)}<p>{dr.page_link(pg)}</p>"
    source = (f'<p class="docs-full-source" lang="en"><a href="{escape(pg.english)}" hreflang="en">English original</a>'
              f" · translated from CamCraft {fp.source_link(pg.commit)}</p>")
    same = [p for p in by_key.values() if p.key == pg.key]
    extras = "".join(f(pg, same) for f in EXTRAS)
    head = f'<div class="docs-full-head">{notice}{source}{extras}</div>'
    i = seq.index(pg)
    prev = (f'<a rel="prev" href="{escape(dl.relative(seq[i - 1].site + "/", here))}">‹ {escape(seq[i - 1].title)}</a>'
            if i else "<span></span>")
    nxt = (f'<a rel="next" href="{escape(dl.relative(seq[i + 1].site + "/", here))}">{escape(seq[i + 1].title)} ›</a>'
           if i + 1 < len(seq) else "<span></span>")
    contents = f'<a href="{escape(dl.relative(f"{SITE}/{pg.lang}/", here))}">☰ {escape(dl.LANGS[pg.lang])}</a>'
    pager = f'<nav class="docs-pager" aria-label="Pages">{prev}{contents}{nxt}</nav>'
    foot = docs_md.Renderer(lambda u: u if u.startswith(dl.FORM) else None, dl.media_html).inline(pg.foot)
    html = "\n".join([dl.banner_html(pg.banner, [pg.lang], here) + late, fp.unofficial(), head,
                      fp.crumbs(here, fp.top(pg.lang)), dr.switch(pg, {p.lang: p for p in same}, here),
                      f"<article>\n{article}\n</article>", pager,
                      f'<footer class="docs-suggest"><p>{foot}</p></footer>'])
    html = sg.put(html, pg.lang)
    return fp.shell(pg.lang, f"{title} (CamCraft guide, {pg.lang}, unofficial translation)", pg.english, here, html, commit)


def rel(href: str | None, here: str) -> str | None:
    return None if href is None else dl.relative(href, here)


def media(pg: fl.FullPage, src: str, alt: str, by_key: dict) -> str:
    """A picture is a link to the file of the original site; the site's CSP shows no picture from outside."""
    href = fl.resolve(pg, src, {})
    return dl.media_html(href if href and href.startswith("https://") else None, alt)


# TOTAL is every page that at least one language has. A page that none has is not known here, so no page of the guide
# says that a language has all of CamCraft's pages.
UNKNOWN = "The contents has each page that at least one language has here; CamCraft may have more."


def toc_html(lang: str, entries: list, by_key: dict) -> str:
    """The contents of LANG: every page of the original, nested; one with no translation links to English."""
    out, part, here = [], "", f"{SITE}/{lang}"
    for (p, path), depth in entries:
        if p != part:
            out.append(("</ul>" if part else "") + f'<h2 lang="en">{PART_TITLES[p]}</h2><ul>')
            part = p
        pg = by_key.get((lang, p, path))
        cls = f' class="d{min(depth, 4)}"' if depth else ""
        if pg:
            out.append(f'<li{cls}><a href="{escape(dl.relative(pg.site + "/", here))}">{escape(pg.title)}</a></li>')
        else:
            out.append(f'<li{cls} lang="en"><a href="{escape(fl.PARTS[p].official(path))}" hreflang="en">'
                       f'{escape(fl.file_name(p, path))}</a> <span class="en">(English, not translated yet)</span>'
                       "</li>")
    return f'<div class="docs-toc">{"".join(out)}</ul></div>'


def lang_page(lang: str, pages: list[fl.FullPage], entries: list, by_key: dict, commit: str) -> str:
    here = f"{SITE}/{lang}"
    mine = [pg for pg in pages if pg.lang == lang]
    total = len(entries)
    absent = fp.absent_parts(pages)
    status = (f"{total} pages are translated." if len(mine) == total and not absent else
              f"<strong>Partly translated:</strong> {fp.amount(len(mine), total, absent)}."
              + (" The others link to the English page." if len(mine) < total else ""))
    title = f"CamCraft guide: {dl.LANGS[lang]} ({lang}), an unofficial translation"
    html = "\n".join([fp.home_banner(pages, [lang], here), fp.unofficial(), fp.crumbs(here, fp.top()),
                      f'<h1><span lang="{lang}">{escape(dl.LANGS[lang])}</span>: CamCraft guide</h1>',
                      f'<p lang="en">{status} {UNKNOWN} Machine translated. {fp.review(mine)}</p>',
                      f'<div class="docs-full-head">{dt.note(lang)}</div>' if dt.few(lang) else "",
                      sg.put(toc_html(lang, entries, by_key), lang),
                      f'<footer class="docs-suggest"><p>{fp.dl_footer(f"guide {lang} contents", commit)}</p></footer>'])
    return fp.shell(lang, title, fl.REPO, here, html, commit)


def memory(root: Path, lang: str) -> list[dict]:
    """The translation memory of LANG, with its texts as fl.parse leaves them on a page: without CamCraft's icons."""
    return [{**r, "text": fl.ICON.sub("", r["text"])} for r in dr.records(root, fl.PARTS["site"], lang)]


def build(out: Path, commit: str, root: Path = dl.ROOT, gh: Path | None = None,
          count: Path | None = None) -> list[str]:
    """Write OUT/docs/guide/. Returns the site folders written; [] when pilot/docs-full has no page. GH: the file of
    fetch_gh.py, for the open reports. COUNT: the file of tools/docs-i18n/behind.py."""
    behind = db.Behind.read(count)
    pages = fl.collect(root)
    if not pages:
        return []
    fl.parse_all(pages, root)
    by_key = {(pg.lang, pg.part, pg.path): pg for pg in pages}
    for pg in pages:  # titles and ids first: the links of the other pages need them
        r = docs_md.Renderer(lambda u: None, lambda s, a: "")
        r.render(pg.body)
        pg.ids, pg.title = frozenset(r.ids), pg.title or r.title or pg.path
    entries = fl.order(pages)
    langs = [lang for lang in dl.LANGS if any(pg.lang == lang for pg in pages)]
    written, states, reports = [], {}, dr.open_reports(gh) if gh else []
    for lang in langs:
        state = states[lang] = dr.State(reports=dr.reports_of(reports, fl.PARTS.values(), lang))
        records = memory(root, lang)
        seq = [by_key[(lang, *k)] for k, _ in entries if (lang, *k) in by_key]
        for pg in seq:
            links = dr.Links(pg, pg.body, records, dr.front_texts(pg.text) if pg.front else (), elsewhere=True)
            pg.read = "" if pg.notice else rv.day(links)
            late = behind.notice(pg, pg.commit)
            dl.write(out, pg.site, rv.mark(page_html(pg, seq, by_key, commit, links, late), pg.read))
            state.pages += 1
            state.segments.update(links.segments)
            written.append(pg.site)
        dl.write(out, f"{SITE}/{lang}", lang_page(lang, pages, entries, by_key, commit))
        written.append(f"{SITE}/{lang}")
    dl.write(out, SITE, ds.start_page(pages, langs, len(entries), commit, behind))
    (out / SITE / "guide.css").write_text(CSS, encoding="utf-8")
    (out / dl.SITE / dl.LANG_SCRIPT).write_text((HERE / dl.LANG_SCRIPT).read_text(encoding="utf-8"), encoding="utf-8")
    moved = dm.forward(out, pages, commit)
    ds.front(out, pages, langs, len(entries), moved, behind)
    table = dr.table("guide", "The CamCraft guide (website and user guide)", states, gh is not None)
    index = out / dr.REVIEW / "index.html"
    if dm.OLD in moved and index.is_file():  # the pilot is all in the guide: one table for both
        index.write_text(dm.without_pilot(index.read_text(encoding="utf-8")), encoding="utf-8")
    add_above_footer(index, table + ("\n" if dm.OLD in moved else REVIEW_NOTE))
    for page in (out / dl.SITE / "index.html", index):  # docs_site.py does not know which pages of the guide were read
        if page.is_file():
            page.write_text(rv.box(page.read_text(encoding="utf-8"), {pg.lang for pg in pages if pg.read}), encoding="utf-8")
    return [SITE, *written]


def add_above_footer(index: Path, part: str) -> None:
    """PART as the last part of a page that docs_site.py wrote before; nothing when it did not run."""
    if not index.is_file():
        return
    text = index.read_text(encoding="utf-8")
    at = text.rfind('<footer class="docs-suggest">')
    if at < 0:
        raise dl.DocsError(f"{index}: no footer to put the link to the guide above")
    index.write_text(text[:at] + part + text[at:], encoding="utf-8")


def main(argv: list[str]) -> int:
    args = list(argv)
    given = {"--commit": "", "--gh": "", "--behind": ""}
    for name in given:
        if name in args:
            i = args.index(name)
            given[name] = args[i + 1] if i + 1 < len(args) else ""
            del args[i:i + 2]
    commit, gh, count = given.values()
    if len(args) != 1 or not re.fullmatch(r"[0-9a-f]{7,40}", commit):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        done = build(Path(args[0]), commit, gh=Path(gh) if gh else None, count=Path(count) if count else None)
    except (dl.DocsError, OSError, UnicodeDecodeError) as e:
        print(f"docs_full: {e}", file=sys.stderr)
        return 1
    print(f"docs_full: {len(done)} pages in {Path(args[0]) / SITE}" if done else f"docs_full: no page in {fl.SOURCE}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
