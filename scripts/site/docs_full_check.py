"""Check the full translated CamCraft guide of the built Labs site (CamCraftLabs#1114).

Provenance: our own code; the "Done means" of CamCraftLabs#1114. docs_check.py already checks each page under docs/
(banner, footer, noindex, canonical, lang, no picture or script, every link inside the site); this adds what a page of
/docs/guide/ must have besides.

    python3 -I scripts/site/docs_full_check.py OUT

Each page under OUT/docs/guide/: it says that it is not a page of the CamCraft project and links the project. A
translated page (/docs/guide/<lang>/<part>/...): `lang` of its folder on <html>; its English original (the canonical
page) and the CamCraft commit it was translated from; previous and next; and both "Suggest a change" links name this
page and language; the language switch and the links "Report a wrong translation" (CamCraftLabs#1108), each for this
page and language and with nothing else in it; one title (`<h1>`), not two; and no Markdown or HTML mark that is shown to the reader as text
(`**`, `<div>`, `<!--`), outside code. A translated page and the contents of a language have the note on shop terms with
no source when the glossary says so (docs_terms.py), and only then. Each page of the CamCraft pilot that the
guide has too goes on to it. Exit 0 when all pass (or there is no guide), 1 otherwise, 2 for
bad arguments.
"""

from __future__ import annotations

import html
import re
import sys
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_check as dc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_moved as dm  # noqa: E402
import docs_terms as dt  # noqa: E402

CONTENTS = re.compile(r"docs/guide/([^/]+)/index\.html")
PAGE = re.compile(r"docs/guide/([^/]+)/(site|user-guide)/(?:(.+)/)?index\.html")
SOURCE = re.compile(r'<p class="docs-full-source" lang="en"><a href="([^"]+)" hreflang="en">English original</a>'
                    r'.*?<a href="https://github\.com/NeoTech/Camcraft/tree/([0-9a-f]{40})">')
CODE = re.compile(r"<(pre|code)\b.*?</\1>", re.S)
MARKS = re.compile(r"\*\*|&lt;/?div\b|&lt;!--|--&gt;")
FOOT = re.compile(r'<footer class="docs-suggest"><p>(.*?)</p></footer>\s*</main>', re.S)


def check_page(out: Path, page: Path) -> list[str]:
    rel = page.relative_to(out).as_posix()
    text = page.read_text(encoding="utf-8")
    errs = []
    if "not a page of the CamCraft project" not in text or f'<a href="{fl.REPO}">' not in text:
        errs.append(f"{rel}: it does not say that it is not a page of the CamCraft project, with a link to it")
    m = CONTENTS.fullmatch(rel) or PAGE.fullmatch(rel)
    if m:
        errs += dt.errors(rel, text, m.group(1))
    m = PAGE.fullmatch(rel)
    if not m:
        return errs
    lang, part, where = m.group(1), m.group(2), (m.group(3) or "") + "/"
    if not re.search(rf'<html lang="{re.escape(lang)}"[ >]', text):
        errs.append(f"{rel}: lang on <html> is not {lang}")
    canon = re.findall(r'<link rel="canonical" href="([^"]*)">', text)
    src = SOURCE.search(text)
    if not src or [html.unescape(src.group(1))] != [html.unescape(c) for c in canon]:
        errs.append(f"{rel}: no English original (the canonical page) and CamCraft commit at its head")
    titles = len(re.findall(r"<h1[ >]", text))
    if titles != 1:
        errs.append(f"{rel}: {titles} titles (<h1>), not one")
    article = re.search(r"<article>\n(.*)\n</article>", text, re.S)
    marks = MARKS.findall(CODE.sub("", article.group(1))) if article else []
    if marks:
        errs.append(f"{rel}: {len(marks)} mark(s) shown as text: {', '.join(sorted(map(html.unescape, set(marks))))}")
    if '<nav class="docs-pager"' not in text:
        errs.append(f"{rel}: no previous and next")
    foot = FOOT.search(text)
    links = [html.unescape(u) for u in re.findall(r'href="([^"]*)"', foot.group(1))] if foot else []
    root = fl.PARTS[part].root + "/"
    path = ""
    for link in links or [""]:
        q = parse_qs(urlsplit(link).query)
        page_field = (q.get("page") or [""])[0].removeprefix("camcraft: ")
        if (q.get("language") != [dl.tool_tag(lang)] or not page_field.startswith(root)
                or fl.url_path(part, page_field[len(root):]) != where.lstrip("/")):
            errs.append(f'{rel}: a "Suggest a change" link that is not for this page and language: {link}')
        else:
            path = page_field[len(root):]
    if path:  # without it the footer is wrong, which is named above
        errs += dc.report_errors(rel, text, canon, "camcraft", fl.PARTS[part].root, path, lang)
    return errs


def check(out: Path) -> list[str]:
    folder = out / fl.SITE
    if not folder.is_dir():
        return []
    return [e for page in sorted(folder.rglob("index.html")) for e in check_page(out, page)] + check_moved(out)


def check_moved(out: Path) -> list[str]:
    """Each page of the pilot that the guide has too sends the browser on to the page of the guide (CamCraftLabs#1336)."""
    errs = []
    for old in sorted((out / dm.OLD).glob("*/**/index.html")):
        lang, _, path = old.parent.relative_to(out / dm.OLD).as_posix().partition("/")
        new = out / fl.SITE / lang / "user-guide" / path if path else out / fl.SITE / lang
        to = dm.target(old.read_text(encoding="utf-8"))
        if to is None and path and (new / "index.html").is_file() or to and (old.parent / to).resolve() != new.resolve():
            errs.append(f"{old.relative_to(out).as_posix()}: the guide has this page, and the old address does not go there")
    return errs


def main(argv: list[str]) -> int:
    if len(argv) != 1 or not Path(argv[0]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    errs = check(Path(argv[0]))
    for e in errs:
        print(f"docs_full_check: {e}", file=sys.stderr)
    print(f"docs_full_check: {'FAILED, ' + str(len(errs)) + ' problem(s)' if errs else 'ok'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
