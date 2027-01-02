"""Build the translation previews of the CamCraft and SolidCraft docs into the Labs site (CamCraftLabs#768).

Provenance: our own code. It renders the committed pages of the two translation pilots
(pilot/docs-i18n/pages, pilot/scbook; made by tools/docs-i18n) into static HTML. Nothing is translated here.

    python3 -I scripts/site/docs_site.py OUT --commit SHA [--gh FILE] [--behind COUNT]

writes OUT/docs/:
    /docs/                              the index: the projects, the languages, what this is
    /docs/<project>/                    the pilot's index.md: the pages of each language
    /docs/<project>/<lang>/             the pages of one language
    /docs/<project>/<lang>/<page>/      one translated page (`guide/parameters.md` -> `guide/parameters/`)
    /docs/review/                       for reviewers: the state of each language (docs_report.py)
    /docs/solidcraft/licence/           NOTICE and the licences of the SolidCraft text (pilot/scbook)
    /docs/docs.css, docs-lang.js        the style of these pages; the reader's languages first on /docs/

docs_full.py puts the full CamCraft guide on top of /docs/ after it, and sends the old addresses of its pages there.

FILE: the issues of this repository (fetch_gh.py), for the open reports of /docs/review/. COUNT: the file of
tools/docs-i18n/behind.py, for the pages whose English page has changed (docs_behind.py).

Each page starts with the work-in-progress banner in its language and English with a link to the
official page, has a language switch and "Report a wrong translation", and ends with "Suggest a change" (both links
open the Labs issue form). Exit 1 when a pilot page has no banner or footer, or one with another text or page; docs_check.py checks the output.
Exit 2: bad arguments.
"""

from __future__ import annotations

import re
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_behind as db  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_reviewed as rv  # noqa: E402
import suggest  # noqa: E402

SITE = dl.SITE
CSS = """/* The translated docs previews (CamCraftLabs#768): scripts/site/docs_site.py. System fonts only. */
.docs{overflow-wrap:break-word}
.docs-wip{border:2px solid #7a4b00;background:#fff4dc;color:#1b1b1b;padding:.4rem .8rem;margin:0 0 .8rem}
.docs-wip p{margin:.35rem 0}
html[data-labs-page] .docs-wip{border-color:var(--labs-note-border);background:var(--labs-note-bg);
color:var(--labs-text)}
.docs-unofficial{border-inline-start:4px solid #888;padding:.1rem .8rem;margin:0 0 1rem;font-size:14px}
.docs-nav{font-size:14px;margin:0 0 1rem}.docs-nav a{white-space:nowrap}
.docs blockquote{border-inline-start:3px solid #999;margin:1rem 0;padding:0 .8rem}
.docs-table{overflow-x:auto;margin:1rem 0}.docs-table table{width:auto;min-width:50%}
.docs pre{white-space:pre;overflow-x:auto}.docs li>p{margin:.3rem 0}
.docs-media{display:inline-block;border:1px dashed #888;padding:.2rem .5rem;font-size:14px}
.al-right{text-align:right}.al-center{text-align:center}
.docs-suggest{margin-top:2rem}
html:lang(zh-CN) body,.docs [lang="zh-CN"]{font-family:system-ui,"PingFang SC","Hiragino Sans GB","Microsoft YaHei",
"Noto Sans CJK SC","Source Han Sans SC",sans-serif;line-height:1.7}
html[data-labs-page] .docs blockquote,html[data-labs-page] .docs-unofficial{border-color:var(--labs-border)}
/* The start pages, /docs/ and /docs/guide/ (CamCraftLabs#1336): large links, at least 44 px high. */
.docs-pick,.docs-pages{list-style:none;padding:0;margin:.8rem 0}
.docs-pick{display:grid;grid-template-columns:repeat(auto-fill,minmax(9.5rem,1fr));gap:.6rem}
.docs-pick a,.docs-pages a,.docs-big a{display:flex;align-items:center;box-sizing:border-box;min-height:3rem;
padding:.4rem .8rem;border:2px solid var(--labs-field-border,#767676);border-radius:8px;background:var(--labs-card,#fff);
font-size:1.1rem;font-weight:600;text-decoration:none}
.docs-pages{display:grid;grid-template-columns:repeat(auto-fill,minmax(17rem,1fr));gap:.6rem}
.docs-big a{display:inline-flex}
.docs-pick a:hover,.docs-pages a:hover,.docs-big a:hover{text-decoration:underline}
.docs-pick .docs-yours{grid-column:1/-1}.docs-pick .docs-yours a{border-color:var(--labs-accent,#2a5bd7);font-size:1.3rem}
.docs-wait .docs{visibility:hidden}
.docs-note{display:block;font-size:14px;margin:.2rem 0 0}
.docs :is(.docs-guide,.docs-project) :is(h2,h3) a{display:inline-block;min-width:44px;padding:.7rem 0;color:var(--labs-text,#1b1b1b)}
:is(.docs-guide,.docs-project) h2{margin:1rem 0 0}.docs-project h3{margin:.4rem 0 0}
@media (max-width:40rem){body{padding:0 .6rem;margin-top:.6rem}h1{font-size:1.5rem}.docs pre{font-size:12px}}
""" + dr.CSS + suggest.CSS + db.CSS


HEADINGS = {"camcraft": "The CamCraft user guide: pilot pages", "solidcraft": "The SolidCraft book"}


def nav(here: str, crumbs: list[tuple[str, str]], others: list[tuple[str, str, str]]) -> str:
    """The path of the page (site path, label) and the same page in the other languages (href, lang, label)."""
    path = " › ".join(f'<a href="{escape(dl.relative(h, here))}">{escape(t)}</a>' for h, t in crumbs)
    langs = " · ".join(f'<a href="{escape(dl.relative(h, here))}" hreflang="{escape(lang)}" lang="{escape(lang)}">'
                       f"{escape(t)}</a>" for h, lang, t in others)
    return (f'<nav class="docs-nav" lang="en" aria-label="Docs previews">{path}'
            + (f"<br>Other languages: {langs}" if langs else "") + "</nav>")


def footer(markdown_line: str, here: str) -> str:
    r = docs_md.Renderer(lambda u: u if u.startswith(dl.FORM) else None, dl.media_html)
    return f'<footer class="docs-suggest"><p>{r.inline(markdown_line)}</p></footer>'


def crumbs(p: dl.Project, lang: str = "") -> list[tuple[str, str]]:
    out = [(f"{SITE}/", "Docs previews"), (f"{SITE}/{p.name}/", p.title)]
    return out + ([(f"{SITE}/{p.name}/{lang}/", dl.LANGS[lang])] if lang else [])


def translated(pg: dl.Page, parsed: dict, pages: dict, commit: str, links: dr.Links, late: str) -> str:
    """LATE: the notice that the English page has changed, or nothing."""
    paras, _, foot = parsed[id(pg)]
    p, here = pg.project, pg.site
    article = links.put(dl.render(pg, links.text, pages, here)[0])
    read, about = rv.day(links), dl.unofficial([p], len(here.split("/")))
    if read:  # then the notice does not say that no one has
        about = about.replace("no one has reviewed it, and the English", "the English") + rv.line(pg.lang, read)
    html = "\n".join([dl.banner_html(paras, [pg.lang], here) + late, about,
                      nav(here, crumbs(p, pg.lang), []), dr.switch(pg, pages, here),
                      f"<article>\n{article}\n</article>", footer(foot, here)])
    return dl.shell(pg.lang, f"{pg.title} ({p.title}, {pg.lang}, unofficial translation)", p.official(pg.path),
                    here, html, commit)


def index_langs(text: str) -> list[str]:
    return [lang for lang in re.findall(r"(?m)^## (\S+)$", text) if lang in dl.LANGS]


def project_index(root: Path, p: dl.Project, pages: dict, natives: dict[str, str],
                  commit: str, read: set[str]) -> tuple[str, list[str], list[str]]:
    """(html, banner paragraphs, languages) of /docs/<project>/ from the pilot's index.md. READ: the languages with a
    page that a native speaker has read."""
    where = f"{p.pages}/index.md"
    text = (root / where).read_text(encoding="utf-8")
    langs = index_langs(text)
    paras, rest = dl.split_banner(text, where)
    dl.check_banner(paras, p.home, langs, natives, where)
    here = f"{SITE}/{p.name}"
    page = dl.Page(p, "", "", here)
    article, r = dl.render(page, rest, pages, here)
    others = [(f"{here}/{lang}/", lang, dl.LANGS[lang]) for lang in langs]
    html = "\n".join([dl.banner_html(paras, langs, here), dl.unofficial([p], 2),
                      nav(here, crumbs(p), others), f"<article>\n{article}\n</article>",
                      footer(dl.labs_footer(f"{p.name} index", commit), here)])
    return rv.box(dl.shell("en", r.title or p.title, p.home, here, html, commit), read), paras, langs


def lang_index(p: dl.Project, lang: str, paras: list[str], langs: list[str], pages: dict, commit: str) -> str:
    here = f"{SITE}/{p.name}/{lang}"
    mine = [pg for pg in pages.values() if pg.project is p and pg.lang == lang]
    items = "".join(f'<li><a href="{escape(dl.relative(pg.site + "/", here))}">{escape(pg.title)}</a></li>\n'
                    for pg in mine)
    title = f"{p.title} docs: translation preview, {dl.LANGS[lang]}"
    html = "\n".join([dl.banner_html([paras[langs.index(lang)], paras[-1]], [lang], here),
                      dl.unofficial([p], 3), nav(here, crumbs(p, lang), []),
                      f'<h1 lang="en">{escape(title)}</h1>\n<ul>\n{items}</ul>',
                      footer(dl.labs_footer(f"{p.name} {lang} index", commit), here)])
    return dl.shell(lang, title, p.home, here, html, commit)


def licence_page(root: Path, p: dl.Project, commit: str) -> str:
    here = f"{SITE}/{p.name}/licence"
    files = [(n, (root / p.notice / n).read_text(encoding="utf-8")) for n in dl.LICENCE_FILES]
    toc = ", ".join(f'<a href="#{n.lower()}">{n}</a>' for n, _ in files)
    parts = "\n".join(f'<h2 id="{n.lower()}">{n}</h2>\n<pre>{escape(t, quote=False)}</pre>' for n, t in files)
    src = f"{dl.LABS}/tree/main/{p.notice}"
    intro = (
        f"<p>The pages under <a href=\"../\">/docs/{p.name}/</a> are translations of the {p.title} book, Copyright (c) "
        f"2026 {p.title} contributors, under the MIT License or the Apache License 2.0, at your option. The files "
        f'below are copied unchanged from the {p.title} repository at the commit of the pilot '
        f'(<a href="{src}">{escape(p.notice)}</a> in the Labs repository): {toc}.</p>\n'
        f"<p>The {p.title} name is used only to name the source, as LICENSE-BRAND 2c allows. No logo, icon or "
        "other Brand Material is used, and these pages do not copy the look of the official site.</p>")
    html = "\n".join([dl.banner_html([dl.BANNER_EN.format(url=p.home)], [], here), dl.unofficial([p], 3),
                      nav(here, crumbs(p), []), f"<h1>{p.title} book: licences and notices</h1>\n{intro}\n{parts}",
                      footer(dl.labs_footer(f"{p.name} licence", commit), here)])
    return dl.shell("en", f"{p.title} book: licences and notices", p.home, here, html, commit)


def joint_banner(projects, banners: dict) -> tuple[list[str], list[str]]:
    """The banner of /docs/: one line per language that sends the reader to every project's official docs."""
    first = projects[0]
    links = ", ".join(f"<{p.home}> ({p.title})" for p in projects)
    langs = [lang for lang in dl.LANGS if all(lang in banners[p.name][1] for p in projects)]
    paras = []
    for lang in langs:
        line = banners[first.name][0][banners[first.name][1].index(lang)]
        for p in projects[1:]:
            other = banners[p.name][0][banners[p.name][1].index(lang)]
            if other != line.replace(f"<{first.home}>", f"<{p.home}>"):
                raise dl.DocsError(f"{p.pages}/index.md: the {lang} banner differs from the one of {first.pages}")
        paras.append(line.replace(f"<{first.home}>", links))
    return paras + [dl.BANNER_EN.format(url=first.home).replace(f"<{first.home}>", links)], langs


def docs_index(projects, pages: dict, banners: dict, sources: dict, commit: str, behind: db.Behind, read: dict) -> str:
    """SOURCES: project -> a footer line of its pages (it names the commit of the English pages). READ: project -> its
    languages with a page that a native speaker has read."""
    here = SITE
    paras, langs = joint_banner(projects, banners)
    out = ["<h1>Translated docs: an unofficial preview</h1>"]
    about = ["<h2>About these pages</h2>",
             "<p>CamCraft Labs tries a translation pipeline "
             f'(<a href="{dl.LABS}/tree/main/tools/docs-i18n">tools/docs-i18n</a>) on '
             "CamCraft's guide and on pages of the SolidCraft book. A model translated them; no native speaker has "
             "reviewed most of them yet. They are here so that readers of these languages can say what is wrong: a flag after each paragraph "
             'opens an issue form in the Labs repository. <a href="review/">The state of each language, for '
             "reviewers</a>.</p>",
             "<p>The official documentation is in English: "
             + ", ".join(f'<a href="{escape(p.home)}">{escape(p.title)}</a>' for p in projects)
             + ". Use it for real work. Search engines are asked not to list these pages.</p>"]
    for p in projects:
        mine = [pg for pg in pages.values() if pg.project is p]
        src = re.search(r"commit=([0-9a-f]{7,40})", sources.get(p.name, ""))
        out.append(f'<section class="docs-project">\n<h2 id="{p.name}"><a href="{p.name}/">{HEADINGS[p.name]}</a></h2>')
        state = rv.SAYS[0].upper() + rv.SAYS[1:] if read[p.name] else "No native speaker has reviewed it"
        out.append(f'<p class="docs-review">Unofficial and machine translated. {state}.</p>')
        out += [behind.about("book")] if p is dl.SOLIDCRAFT else []
        source = (f"<p>Pages of <code>{escape(p.root)}</code> in the {escape(p.title)} repository"
                   + (f", at commit <code>{src.group(1)[:10]}</code>" if src else "")
                   + f'. The pilot folder: <a href="{dl.LABS}/tree/main/{escape(p.pages)}">{escape(p.pages)}</a>.'
                   + (f' <a href="{p.name}/licence/">Licences and notices</a>.' if p.notice else "") + "</p>")
        for lang in (lang for lang in dl.LANGS if any(pg.lang == lang for pg in mine)):
            items = "".join(f'<li><a href="{escape(dl.relative(pg.site + "/", here))}">{escape(pg.title)}</a></li>'
                            for pg in mine if pg.lang == lang)
            n = behind.amount([(p.root, pg.path, src.group(1)) for pg in mine if pg.lang == lang]) if src else ""
            out.append(f'<h3 lang="{lang}"><a href="{p.name}/{lang}/">{escape(dl.LANGS[lang])}</a> '
                       f'<span lang="en">({lang})</span>{db.note(n)}</h3>\n<ul class="docs-pages" lang="{lang}">{items}</ul>')
        out.append(f"{source}\n</section>")
    html = "\n".join([dl.banner_html(paras[-1:], [], here), *out, dl.unofficial(list(projects), 1), *about,
                      dl.others_html(list(zip(langs, paras)), here),
                      footer(dl.labs_footer("docs index", commit), here)])
    return dl.with_lang_script(dl.shell("en", "Translated docs: an unofficial preview", "", here, html, commit), here)


def review_page(projects, states: dict, banners: dict, known: bool, commit: str) -> str:
    here = dr.REVIEW
    paras, langs = joint_banner(projects, banners)
    html = "\n".join([dl.banner_html(paras, langs, here), dl.unofficial(list(projects), 2),
                      nav(here, [(f"{SITE}/", "Docs previews")], []), dr.review_article(projects, states, known),
                      footer(dl.labs_footer("docs review", commit), here)])
    return dl.shell("en", "Translated docs: the state for reviewers", "", here, html, commit)


def build(out: Path, commit: str, root: Path = dl.ROOT, projects=dl.PROJECTS, gh: Path | None = None,
          count: Path | None = None) -> list[str]:
    """Write OUT/docs/. Returns the site folders written. GH: the file of fetch_gh.py, for the open reports. COUNT: the
    file of tools/docs-i18n/behind.py."""
    behind = db.Behind.read(count)
    pages = dl.collect(root, projects)
    by_key = {(pg.project.name, pg.lang, pg.path): pg for pg in pages}
    langs_of = {p.name: sorted({pg.lang for pg in pages if pg.project is p}) for p in projects}
    natives = {p.name: dl.native_banners(root, p, langs_of[p.name]) for p in projects}
    footers = {p.name: dl.native_footers(root, p, langs_of[p.name]) for p in projects}
    parsed, sources = {}, {}
    commits = {p.name: dl.source_commit(root, p) for p in projects}
    for pg in pages:  # first the banners, footers, titles and ids of all pages: the links need them
        where = f"{pg.project.pages}/{pg.lang}/{pg.path}"
        paras, rest = dl.split_banner(pg.text, where)
        dl.check_banner(paras, pg.project.official(pg.path), [pg.lang], natives[pg.project.name], where)
        body, foot = dl.split_footer(rest, pg, commits[pg.project.name], footers[pg.project.name], where)
        _, r = dl.render(pg, body, {}, pg.site)
        pg.ids, pg.title = frozenset(r.ids), r.title or pg.path
        parsed[id(pg)] = (paras, body, foot)
        sources.setdefault(pg.project.name, foot)
    written, reports = [], dr.open_reports(gh) if gh else []
    read: dict[str, set[str]] = {p.name: set() for p in projects}
    memory = {(p.name, lang): dr.records(root, p, lang) for p in projects for lang in langs_of[p.name]}
    states = {(p.name, lang): dr.State(reports=dr.reports_of(reports, [p], lang)) for p in projects
              for lang in langs_of[p.name]}
    for pg in pages:
        links = dr.Links(pg, parsed[id(pg)][1], memory[pg.project.name, pg.lang])
        late = behind.notice(pg, commits[pg.project.name])
        dl.write(out, pg.site, rv.mark(translated(pg, parsed, by_key, commit, links, late), rv.day(links)))
        read[pg.project.name] |= {pg.lang} if rv.day(links) else set()
        written.append(pg.site)
        state = states[pg.project.name, pg.lang]
        state.pages += 1
        state.segments.update(links.segments)
    banners = {}
    for p in projects:
        html, paras, langs = project_index(root, p, by_key, natives[p.name], commit, read[p.name])
        dl.write(out, f"{SITE}/{p.name}", html)
        banners[p.name] = (paras, langs)
        written.append(f"{SITE}/{p.name}")
        for lang in langs:
            dl.write(out, f"{SITE}/{p.name}/{lang}", rv.box(lang_index(p, lang, paras, langs, by_key, commit), read[p.name] & {lang}))
            written.append(f"{SITE}/{p.name}/{lang}")
        if p.notice:
            dl.write(out, f"{SITE}/{p.name}/licence", licence_page(root, p, commit))
            written.append(f"{SITE}/{p.name}/licence")
    some = set().union(*read.values())
    dl.write(out, dr.REVIEW, rv.box(review_page(projects, states, banners, gh is not None, commit), some))
    written.append(dr.REVIEW)
    dl.write(out, SITE, rv.box(docs_index(projects, by_key, banners, sources, commit, behind, read), some))
    (out / SITE / "docs.css").write_text(CSS, encoding="utf-8")
    (out / SITE / dl.LANG_SCRIPT).write_text((HERE / dl.LANG_SCRIPT).read_text(encoding="utf-8"), encoding="utf-8")
    return [SITE, *written]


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
        print(f"docs_site: {e}", file=sys.stderr)
        return 1
    print(f"docs_site: {len(done)} pages in {Path(args[0]) / SITE}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
