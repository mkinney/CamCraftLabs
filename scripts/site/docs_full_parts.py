"""What the pages of the full translated CamCraft guide share (CamCraftLabs#1114): docs_full.py writes the pages of each
language, docs_start.py the start pages, docs_moved.py the old addresses of the pilot.

Provenance: our own code, split from docs_full.py (CamCraftLabs#1336).
"""

from __future__ import annotations

import re
import sys
from functools import lru_cache
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402
import sitelib as sl  # noqa: E402

SITE = fl.SITE
RELEASES = HERE.parents[1] / "tools" / "docs-i18n" / "releases.d"
PART_NAMES = {"site": "website", "user-guide": "user guide"}
UNOFFICIAL = ("This is CamCraft Labs' translation of CamCraft's documentation, not a page of the CamCraft project, "
              "and CamCraft does not endorse it. A model translated it; the English page is right where they differ.")


def shell(lang: str, title: str, canonical: str, here: str, body: str) -> str:
    up = "../" * len(here.split("/"))
    html = dl.shell(lang, title, canonical, here, body)
    return html.replace("</head>", f'\n<link rel="stylesheet" href="{up}{SITE}/guide.css"></head>', 1)


def unofficial(commit: str) -> str:
    return (f'<div class="docs-unofficial" lang="en"><p><strong>Unofficial.</strong> {escape(UNOFFICIAL)} '
            f'The CamCraft project: <a href="{fl.REPO}">{fl.REPO.removeprefix("https://")}</a>.</p>'
            f"{sl.banner(commit)}</div>")


@lru_cache(maxsize=None)
def releases(folder: Path = RELEASES) -> dict[str, str]:
    """Commit -> the CamCraft release that it is. One file for each release: `v0.34.0.txt` holds the 40-digit commit."""
    out = {}
    for f in sorted(folder.glob("*.txt")):
        commit = f.read_text(encoding="utf-8").strip()
        if not re.fullmatch(r"v\d+\.\d+\.\d+", f.stem) or not re.fullmatch(r"[0-9a-f]{40}", commit):
            raise dl.DocsError(f"{f.name}: not the 40-digit commit of a release vN.N.N")
        out[commit] = f.stem
    return out


def source_link(commit: str) -> str:
    """The CamCraft that a page was translated from: the commit, and the name of the release when it is one."""
    name = releases().get(commit)
    link = f'<a href="{fl.REPO}/tree/{commit}"><code>{commit[:10]}</code></a>'
    return f"{escape(name)} ({link})" if name else link


def crumbs(here: str, items: list[tuple[str, str, str]], more: str = "") -> str:
    """(site folder, label, lang) of each step to this page. MORE: more classes."""
    links = " › ".join(f'<a href="{escape(dl.relative(h + "/", here))}" lang="{lang}">{escape(t)}</a>'
                       for h, t, lang in items)
    return f'<nav class="docs-nav{more}" aria-label="Docs">{links}</nav>'


def top(lang: str = "") -> list[tuple[str, str, str]]:
    out = [(dl.SITE, "Docs previews", "en"), (SITE, "CamCraft guide", "en")]
    return out + ([(f"{SITE}/{lang}", dl.LANGS[lang], lang)] if lang else [])


def home_banner(pages: list[fl.FullPage], langs: list[str], here: str) -> str:
    """The banner of a start or contents page: each language's line of its first page, sent to CamCraft's docs."""
    lines = [home_line(pages, lang) for lang in langs]
    return dl.banner_html(lines + [dl.BANNER_EN.format(url=fl.REPO)], langs, here)


def home_line(pages: list[fl.FullPage], lang: str) -> str:
    pg = next(p for p in pages if p.lang == lang)
    return pg.banner[0].replace(f"<{pg.english}>", f"<{fl.REPO}>")


def amount(have: int, total: int, absent: list[str]) -> str:
    """How much a language has. ABSENT: the parts of CamCraft's docs that no language has a page of."""
    count = f"{have} of {total} pages" if have < total else f"{total} pages"  # never "all": see UNKNOWN
    return count + "".join(f", nothing of the {PART_NAMES[p]} yet" for p in absent)


def review(pages: list[fl.FullPage]) -> str:
    """What is known of the review of PAGES. A reviewed page has no notice, so only the pages that have one are
    called unreviewed."""
    n = sum(bool(pg.notice) for pg in pages)
    if n == len(pages):
        return "No native speaker has reviewed it."
    some = f"{n} of {len(pages)} pages are not reviewed yet. " if n else ""
    return f"{some}A page that no native speaker has reviewed says so at its start."


def dl_footer(label: str, commit: str) -> str:
    return docs_md.Renderer(lambda u: u if u.startswith(dl.FORM) else None, dl.media_html).inline(
        dl.labs_footer(label, commit))


def absent_parts(pages: list[fl.FullPage]) -> list[str]:
    return [part for part in fl.PARTS if all(pg.part != part for pg in pages)]
