"""The language switch, "Report a wrong translation" and the reviewers' page of the translated docs (CamCraftLabs#1108).

Provenance: our own code. Which segment of the translation memory a text of a page comes from, the issue form and
its links are in tools/docs-i18n/report.py; this module puts them on the pages that docs_site.py builds.

The links are plain links: no script, and nothing is sent before the reader sends the form on GitHub.
"""

from __future__ import annotations

import json
import re
import sys
from dataclasses import dataclass, field
from html import escape
from pathlib import Path

import docs_lib as dl

# At the end: this folder has a `pages.py` too, and it must stay the one that `import pages` finds here.
sys.path.append(str(dl.ROOT / "tools" / "docs-i18n"))

import report  # noqa: E402
import segment  # noqa: E402
from memory import key  # noqa: E402
from projects import PROJECTS as I18N  # noqa: E402
from protect import has_words, hide  # noqa: E402

FLAG = "⚑"
REVIEW = f"{dl.SITE}/review"
# One private character per segment stands for its link while the page is rendered: no letter, so a heading keeps its id
FIRST, LAST = 0xF0000, 0xFFFFD
MARK = re.compile(f"[{chr(FIRST)}-{chr(LAST)}]")

CSS = """.docs-report{text-decoration:none;font-size:.8em;padding:.35rem .4rem}
.docs-report-page{white-space:nowrap}
.docs-langs strong{white-space:nowrap}
@media print{.docs-report,.docs-report-page{display:none}}
"""


@dataclass
class State:
    """What is known of one language of one project."""
    pages: int = 0
    segments: dict[str, bool] = field(default_factory=dict)  # id (or text, when it has none) -> reviewed
    reports: list[int] = field(default_factory=list)


def records(root: Path, p: dl.Project, lang: str) -> list[dict]:
    """The translation memory of a language: what the links and the review state need of each record."""
    out = []
    for f in sorted((root / p.memory / lang).glob("*.jsonl")):
        for n, line in enumerate(f.read_text(encoding="utf-8").split("\n"), 1):
            try:
                r = json.loads(line) if line else {}
                if r:
                    out.append({"hash": key(r["source"]), "source": r["source"], "text": r["text"],
                                "reviewed": r.get("reviewed") == "yes"})
            except (ValueError, KeyError, TypeError) as e:
                raise dl.DocsError(f"{p.memory}/{lang}/{f.name} line {n}: not a memory record") from e
    return out


def page_link(pg: dl.Page) -> str:
    """The link of the whole page: the reader copies the sentence into the form."""
    text, lang = report.label(pg.lang)
    href = report.link(pg.project.name, pg.project.root, pg.path, pg.lang)
    return f'<a class="docs-report-page" lang="{escape(lang)}" href="{escape(href)}">{FLAG} {escape(text)}</a>'


def segment_link(pg: dl.Page, h: str) -> str:
    text, lang = report.label(pg.lang)
    href = report.link(pg.project.name, pg.project.root, pg.path, pg.lang, h)
    return (f'<a class="docs-report" lang="{escape(lang)}" href="{escape(href)}" title="{escape(text)}" '
            f'aria-label="{escape(text)}">{FLAG}</a>')


class Links:
    """The report links of one page: `text` is its Markdown with a mark after each segment, `put` turns the marks of the
    rendered page into links. The machine translation notice gets the link of the page; without a notice it is on top."""

    def __init__(self, pg: dl.Page, body: str, memory: list[dict]):
        self.page, self.links, self.on_top = pg, [], True
        self.segments: dict[str, bool] = {}
        self.text = body
        if MARK.search(body):
            raise dl.DocsError(f"{pg.project.pages}/{pg.lang}/{pg.path}: a private character that the links need")
        parts = segment.parse(body)
        texts = [p.text for p in parts if isinstance(p, segment.Seg)]
        ids = iter(report.match(texts, memory, pg.project.official(pg.path)))
        reviewed = {r["hash"]: r["reviewed"] for r in memory}
        notice = key(I18N[pg.project.name].notice)

        def one(s: segment.Seg) -> str:
            h = next(ids)
            if h or has_words(hide(s.text, {})[0]):
                self.segments[h or s.text] = reviewed.get(h, False)
            if h == notice and self.on_top:
                self.on_top = False
                return s.text + self._mark(" " + page_link(pg))
            # A line that starts with a tag can be a picture or an anchor, which the renderer reads as a whole
            return s.text + self._mark(segment_link(pg, h)) if h and not s.text.startswith("<") else s.text

        self.text = segment.render(parts, one)

    def _mark(self, html: str) -> str:
        self.links.append(html)
        return chr(FIRST + len(self.links) - 1)

    def put(self, article: str) -> str:
        article = MARK.sub(lambda m: self.links[ord(m.group(0)) - FIRST], article)
        return f"<p>{page_link(self.page)}</p>\n{article}" if self.on_top else article


def switch(pg: dl.Page, pages: dict, here: str) -> str:
    """The same page in each language that has it, this one marked, and in English (the official page)."""
    out = []
    for o in pages.values():
        if o.project is not pg.project or o.path != pg.path:
            continue
        name = escape(dl.LANGS[o.lang])
        out.append(f'<strong lang="{o.lang}" aria-current="page">{name}</strong>' if o.lang == pg.lang else
                   f'<a href="{escape(dl.relative(o.site + "/", here))}" hreflang="{o.lang}" lang="{o.lang}">{name}</a>')
    out.append(f'<a href="{escape(pg.project.official(pg.path))}" hreflang="en" lang="en">English (official)</a>')
    return f'<nav class="docs-nav docs-langs" lang="en" aria-label="Language">Language: {" · ".join(out)}</nav>'


def open_reports(gh: Path) -> dict[tuple[str, str], list[int]]:
    """(project, language) -> the open issues about a wrong translation, from the file of fetch_gh.py."""
    out: dict[tuple[str, str], list[int]] = {}
    try:
        for issue in json.loads(gh.read_text(encoding="utf-8"))["issues"]:
            about = report.about(issue["body"] or "") if issue["state"] == "OPEN" else None
            if about:
                out.setdefault(about, []).append(int(issue["number"]))
    except (ValueError, KeyError, TypeError) as e:
        raise dl.DocsError(f"{gh.name}: not the issues of fetch_gh.py ({e})") from e
    return {k: sorted(v) for k, v in out.items()}


def review_article(projects, states: dict[tuple[str, str], State], known: bool) -> str:
    """The reviewers' page. KNOWN: the build had the issues of the repository; else the reports are not known."""
    how = f"{dl.LABS}/blob/main/tools/docs-i18n/README.md#feedback-from-a-reader"
    out = ["<h1>Translated docs: the state for reviewers</h1>",
           "<p>A model translated these pages. If one of these languages is yours, read a page and press "
           f"{FLAG} after a sentence that is wrong: it opens an issue form in the Labs repository with the page, the "
           "language and the segment filled in, and you add the better wording. You need a GitHub account, and the issue is public. This site sends nothing "
           "itself.</p>",
           "<p>A <strong>segment</strong> is a paragraph, a heading, a list item or a table cell. It counts as reviewed "
           "when a native speaker has read it and it is stored so. "
           f'<a href="{how}">How a report gets into the pages</a>.</p>']
    for p in projects:
        rows = []
        for lang in (lang for lang in dl.LANGS if (p.name, lang) in states):
            s = states[p.name, lang]
            reports = " ".join(f'<a href="{dl.LABS}/issues/{n}">#{n}</a>' for n in s.reports)
            count = (f"{len(s.reports)}" + (f" ({reports})" if reports else "")) if known else "not known"
            rows.append(f'<tr><td><a href="../{p.name}/{lang}/" lang="{lang}" hreflang="{lang}">'
                        f'{escape(dl.LANGS[lang])}</a> ({lang})</td><td class="al-right">{s.pages}</td>'
                        f'<td class="al-right">{sum(s.segments.values())} of {len(s.segments)}</td><td>{count}</td></tr>')
        out.append(f'<h2 id="{p.name}">{escape(p.title)}</h2>\n<div class="docs-table"><table><thead><tr>'
                   "<th>Language</th><th>Pages</th><th>Segments reviewed by a native speaker</th><th>Open reports</th>"
                   "</tr></thead>\n<tbody>\n" + "\n".join(rows) + "\n</tbody></table></div>")
    return "\n".join(out)
