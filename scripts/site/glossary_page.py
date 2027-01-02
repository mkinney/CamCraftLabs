"""Build the glossary page of the Labs site, /docs/glossary/ (CamCraftLabs#1225).

Provenance: our own code. The words are those of data/glossary (glossary_data.py); nothing is translated here.

    python3 -I scripts/site/glossary_page.py OUT --commit SHA    after docs_site.py and docs_full.py
    python3 -I scripts/site/glossary_page.py --check OUT         exit 1 when the page or a link to it is wrong

writes OUT/docs/glossary/ (index.html, glossary.css, glossary.js, glossary-data.js) and links it from the pages that
the two docs builds wrote: /docs/, /docs/review/, and each page of a guide, there with the guide's language chosen.
The home page (home.py) and the top bar (topbar.py) have their own link. Each page of a guide also gets the button
"Got suggestions?" (suggest.py, CamCraftLabs#1256).

The page works without a server: its script draws the table from glossary-data.js, and the CSP allows no request to
another site. What a reader marks stays in the browser until the reader copies it or opens the issue form.
"""

from __future__ import annotations

import re
import sys
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402
import docs_moved as dm  # noqa: E402
import glossary_data as gd  # noqa: E402
import sitelib as sl  # noqa: E402
import suggest  # noqa: E402
import topbar  # noqa: E402

SITE = f"{dl.SITE}/glossary"
FILES = ("glossary.css", "glossary.js")
DATA = "glossary-data.js"
MAX_BYTES = 2_000_000  # of the whole folder (CamCraftLabs#1225)
OVERVIEWS = (dl.SITE, f"{dl.SITE}/review")
LINK = 'class="docs-glossary"'
FOOT = '<footer class="docs-suggest">'
SWITCH = re.compile(r'<nav class="docs-nav docs-langs".*?</nav>', re.S)
CRUMBS = re.compile(r'<nav class="docs-nav".*?</nav>', re.S)
LEGEND = ((4, "★", "checked by a native reader"), (3, "●", "book, termbase, school, maker or reviewed catalog"),
          (2, "◐", "weak source"), (1, "○", "model only: nobody has checked it"))
SOURCES = f"""<h2 id="sources">Sources and licences</h2>
<ul>
<li>Terminology from IATE, © European Union, <a href="https://iate.europa.eu">https://iate.europa.eu</a> (Download IATE, European Union, 2019).</li>
<li>TERMIUM Plus®, Public Services and Procurement Canada: Contains information licensed under the
<a href="https://open.canada.ca/en/open-government-licence-canada">Open Government Licence – Canada</a>.</li>
<li>Program labels from SolidCraft, © SolidCraft contributors, MIT OR Apache-2.0
(<a href="../solidcraft/licence/">licences and notices</a>), and from CamCraft, Apache-2.0
(<a href="https://github.com/NeoTech/Camcraft">source</a>).</li>
<li>Labels from Wikidata, CC0.</li>
<li>Technical glossary (English-Hindi) of the Bureau of Indian Standards.</li>
<li>Open web pages of schools, universities, ministries, journals and makers: single words only. Each word gives the
page, the day it was read and the file with its address and its licence as the page states it. Among them: TERMCAT, Centre
de Terminologia (Terminologia Oberta; Indústria, update of 20/12/2026, and Robòtica industrial), <a href="https://creativecommons.org/licenses/by/3.0/">CC BY 3.0</a>; the journal Mašinstvo,
University of Zenica, <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>; the dictionary ZTH of Elhuyar,
<a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a>; decrees of the Xunta de Galicia.</li>
<li>Books, dictionaries and makers' manuals: only the word and its page are given, never their text.</li>
</ul>
<p>None of these sources endorses this page. The files, with every row:
<a href="{dl.LABS}/tree/main/data/glossary">data/glossary</a>.</p>"""


def page(data: dict, commit: str) -> str:
    legend = "".join(f'<li class="g{g}"><span class="gl-sign" aria-hidden="true">{s}</span>{t}</li>' for g, s, t in LEGEND)
    foot = docs_md.Renderer(lambda u: u if u.startswith(dl.FORM) else None, dl.media_html).inline(
        dl.labs_footer("glossary", commit))
    up = "../" * len(SITE.split("/"))
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="{sl.CSP}">
<meta name="robots" content="noindex">
<title>Shop-term glossary - CamCraft Labs</title>
<link rel="stylesheet" href="{up}site.css">
<link rel="stylesheet" href="{up}{dl.SITE}/docs.css">
<link rel="stylesheet" href="glossary.css">
<script src="{DATA}" defer></script>
<script src="glossary.js" defer></script></head>
<body class="glossary" data-commit="{escape(commit)}">
<main class="docs">
<nav class="docs-nav" aria-label="Docs previews"><a href="../">Docs previews</a></nav>
<h1>Shop-term glossary</h1>
<p>{len(data["terms"])} terms of the machine shop and of CAD in {len(data["langs"])} languages; {len(gd.open_terms(data))} of them are open: no
language has a word yet. Choose languages; the number is the share of the terms with a good source. Tap a word for
its source, its page and the other words, and to say that it is right or that you know a better one. Tap a – to
suggest a word.</p>
<p><a id="gl-ideas" class="gl-suggest" href="{escape(suggest.link(SITE))}" target="_blank"
rel="noopener">{suggest.LABEL}</a> {suggest.SAYS}</p>
<ul class="gl-legend" aria-label="How sure a word is">{legend}</ul>
<noscript><p>The table needs JavaScript. The same words are in the files of
<a href="{dl.LABS}/tree/main/data/glossary">data/glossary</a>.</p></noscript>
<div id="gl-app" hidden>
<p><input id="gl-search" type="search" placeholder="Search in English or any language"
aria-label="Search in English or any language" autocomplete="off"></p>
<div id="gl-langs" class="gl-langs" role="group" aria-label="Languages"></div>
<p><label class="gl-check"><input id="gl-open" type="checkbox"> Only the open terms: no word in any language yet</label></p>
<section id="gl-marks" class="gl-marks" aria-label="Your marks" hidden>
<p><strong id="gl-number" role="status"></strong>. They are only in this browser: this page sends nothing. You send
them yourself, as text or as a public GitHub issue.</p>
<p><label><input id="gl-native" type="checkbox"> I am a native speaker of the languages I marked</label></p>
<p><label>Name to thank, public (optional) <input id="gl-name" type="text" maxlength="60" autocomplete="off"></label></p>
<p class="gl-act"><button id="gl-copy" type="button">Copy as text</button>
<span id="gl-issues" class="gl-links"></span>
<button id="gl-clear" type="button">Clear my marks</button></p>
<p id="gl-said" role="status"></p>
<textarea id="gl-text" rows="6" readonly hidden aria-label="Your marks as text"></textarea>
</section>
<p id="gl-count" class="gl-small" role="status"></p>
<div class="gl-box" tabindex="0" role="region" aria-label="The words"><table><thead id="gl-head"></thead>
<tbody id="gl-rows"></tbody></table></div>
</div>
{SOURCES}
<div class="docs-unofficial"><p><strong>Unofficial.</strong> A word list made by CamCraft Labs. It is not part of
CamCraft or SolidCraft, and neither project endorses it. Most words have had no check by a native reader: ask one
before you use a word for real work.</p></div>
<footer class="docs-suggest"><p>{foot}</p></footer>
</main>
{sl.build_line(commit)}
</body></html>
"""


def link(here: str, lang: str, langs) -> str:
    """The link to the glossary on the page at HERE; LANG is the language of a guide page, or ""."""
    href, tag = dl.relative(f"{SITE}/", here), dl.tool_tag(lang)
    if tag not in langs:
        return f'<p {LINK} lang="en"><a href="{href}">Shop-term glossary</a>: the words of the trade, with their sources</p>'
    return (f'<p {LINK} lang="en"><a href="{href}?lang={tag}">Shop-term glossary: '
            f'<span lang="{escape(lang)}">{escape(dl.LANGS[lang])}</span></a></p>')


def targets(out: Path) -> list[tuple[Path, str, str]]:
    """(file, its site folder, its language or "") of each page that gets a link."""
    found = []
    for f in sorted((out / dl.SITE).rglob("index.html")):
        here = f.parent.relative_to(out).as_posix()
        parts = here.split("/")
        if here in OVERVIEWS or here == f"{dl.SITE}/guide":
            found.append((f, here, ""))
        elif len(parts) > 2 and parts[2] in dl.LANGS and not (
                here.startswith(dm.OLD + "/") and dm.target(f.read_text(encoding="utf-8"))):  # an old address goes on
            found.append((f, here, parts[2]))
    return found


def add_links(out: Path, langs, commit: str) -> int:
    done = targets(out)
    for f, here, lang in done:
        text = f.read_text(encoding="utf-8")
        nav = SWITCH.search(text) or CRUMBS.search(text)
        others = dl.OTHERS.search(text)  # a start page: above the banner in the other languages
        at = nav.end() if lang and nav else others.start() if others else text.rfind(FOOT)
        if at < 0 or LINK in text:
            raise dl.DocsError(f"{here}: no place for the link to the glossary, or it has one already")
        added = link(here, lang, langs) + (f"\n{suggest.button(here, lang, commit)}" if lang else "")
        f.write_text(f"{text[:at]}\n{added}\n{text[at:]}", encoding="utf-8")
    return len(done)


def build(out: Path, commit: str, root: Path = dl.ROOT) -> int:
    """Write OUT/docs/glossary/ and the links to it. Returns the number of pages that link it."""
    data = gd.load(root)
    dl.write(out, SITE, page(data, commit))
    for name in FILES:
        (out / SITE / name).write_text((HERE / name).read_text(encoding="utf-8"), encoding="utf-8")
    (out / SITE / DATA).write_text(gd.script(data), encoding="utf-8")
    return add_links(out, data["langs"], commit)


def problems(out: Path) -> list[str]:
    index = out / SITE / "index.html"
    if not index.is_file():
        return [f"{SITE}: no page"]
    html = index.read_text(encoding="utf-8")
    bad = [f"{SITE}: the page lacks {what}" for what in (
        '<meta name="robots" content="noindex">', "<strong>Unofficial.</strong>", "Most words have had no check by a native reader", 'id="sources"',
        'class="gl-legend"', 'id="gl-ideas"', suggest.SAYS, FOOT) if what not in html]
    for m in re.findall(r"<script\b([^>]*)>", html):
        if not re.search(r'src="(?:glossary(?:-data)?|(?:\.\./)+labs-bar)\.js', m):
            bad.append(f"{SITE}: a script that is not of this page or the top bar: <script{m}>")
    if re.search(r"\sstyle=|\son[a-z]+\s*=|<(?:style|iframe|img|form)\b", html.replace(topbar.bar_of(html), "")):
        bad.append(f"{SITE}: an inline style or handler, a frame, a picture or a form")
    size = sum(f.stat().st_size for f in (out / SITE).iterdir())
    if size >= MAX_BYTES:
        bad.append(f"{SITE}: {size} bytes, more than {MAX_BYTES}")
    for f, here, lang in targets(out):
        text = f.read_text(encoding="utf-8")
        if text.count(LINK) != 1:
            bad.append(f"{here}: not one link to the glossary")
        bad += suggest.problems(here, lang, text)
    return bad


def main(argv: list[str]) -> int:
    try:
        if len(argv) == 2 and argv[0] == "--check":
            bad = problems(Path(argv[1]))
            for b in bad:
                print(f"glossary_page: {b}", file=sys.stderr)
            print(f"glossary_page: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
            return 1 if bad else 0
        if len(argv) != 3 or argv[1] != "--commit" or not re.fullmatch(r"[0-9a-f]{7,40}", argv[2]):
            print(__doc__, file=sys.stderr)
            return 2
        n = build(Path(argv[0]), argv[2])
    except (dl.DocsError, OSError, ValueError, KeyError) as e:
        print(f"glossary_page: {e}", file=sys.stderr)
        return 1
    print(f"glossary_page: {SITE}/, linked from {n} docs pages")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
