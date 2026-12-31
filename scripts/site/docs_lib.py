"""Helpers of the translated docs pages of the Labs site (CamCraftLabs#768); docs_site.py builds them.

Provenance: our own code. The pages are the committed pages of the two translation pilots
(pilot/docs-i18n/pages, pilot/scbook; made by tools/docs-i18n), rendered with docs_md.py.
"""

from __future__ import annotations

import json
import posixpath
import re
import sys
from dataclasses import dataclass
from html import escape
from pathlib import Path
from urllib.parse import parse_qsl, quote, unquote, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_md  # noqa: E402
import sitelib as sl  # noqa: E402

ROOT = HERE.parent.parent
LABS = "https://github.com/mkinney/CamCraftLabs"
FORM = LABS + "/issues/new?"  # .github/ISSUE_TEMPLATE/docs-feedback.yml
# The English banner and footer of tools/docs-i18n (additions.py BANNER, FOOTER), as the pages have them.
BANNER_EN = ("**Work in progress.** This is a translation preview, not the official documentation. For the real "
             "docs, go to <{url}>.")
FOOTER_EN = "**Suggest a change:** [fix the translation]({t}) or [fix the English text]({c})."
LANGS = {"zh-CN": "简体中文", "de": "Deutsch", "fr": "Français", "ro": "Română", "ja": "日本語",
         "sv": "Svenska", "nl": "Nederlands", "es": "Español", "pl": "Polski"}
SITE = "docs"
# The languages of the full guide only (CamCraftLabs#1150, #1155): all that tools/docs-i18n can translate into.
LANGS |= {"uk": "Українська", "cs": "Čeština", "ko": "한국어", "ru": "Русский", "pt-BR": "Português (Brasil)",
          "tr": "Türkçe", "it": "Italiano", "pl": "Polski", "hu": "Magyar", "da": "Dansk", "fi": "Suomi",
          "nb": "Norsk bokmål", "ar": "العربية", "bg": "Български", "hi": "हिन्दी", "pt-PT": "Português (Portugal)",
          "zh-TW": "繁體中文", "he": "עברית", "id": "Bahasa Indonesia", "vi": "Tiếng Việt", "bs": "Bosanski",
          "ca": "Català", "eu": "Euskara", "gl": "Galego", "hr": "Hrvatski", "ka": "ქართული", "lo": "ລາວ",
          "lv": "Latviešu", "ms": "Bahasa Melayu", "sr": "Српски", "el": "Ελληνικά", "fa": "فارسی", "th": "ไทย"}
RTL = {"ar", "he", "fa"}  # written from right to left
LANG_SCRIPT = "docs-lang.js"  # beside docs.css, on /docs/ and /docs/guide/ only (CamCraftLabs#1336)
OTHERS = re.compile(r'<section id="docs-others">.*?</section>', re.S)  # others_box


class DocsError(Exception):
    pass


def tool_tag(lang: str) -> str:
    """LANG in tools/docs-i18n and the glossary: the folder inside a part of the guide, and the form links."""
    return {"pt-BR": "pt", "pt-PT": "pt", "nb": "no"}.get(lang, lang)


@dataclass(frozen=True)
class Project:
    name: str
    title: str
    pages: str      # the pilot folder that holds index.md and one folder per language
    root: str       # the folder of the English pages in the project's repository
    repo: str       # on GitHub
    home: str       # the start of the official docs
    memory: str     # the pilot folder with the translation memory, one folder per language
    book: str = ""  # the published book, when the official pages are not GitHub files
    notice: str = ""  # the pilot folder with NOTICE and the licences, when the text needs them
    check: str = ""   # the pilot's check.json (tools/docs-i18n): its `commit` is the commit of the English pages

    def official(self, page: str) -> str:
        """The official English page of PAGE (a path below `root`, with `.md`)."""
        if self.book:
            return self.book + quote(page.removesuffix(".md")) + ".html"
        return f"https://github.com/{self.repo}/blob/main/{self.root}/{quote(page)}"

    def official_file(self, path: str, folder: bool) -> str:
        """The official address of a file or folder of the repository (PATH from its root)."""
        if self.book and path.startswith(self.root + "/"):
            return self.book + quote(path[len(self.root) + 1:]) + ("/" if folder else "")
        return f"https://github.com/{self.repo}/{'tree' if folder else 'blob'}/main/{quote(path)}"


CAMCRAFT = Project("camcraft", "CamCraft", "pilot/docs-i18n/pages", "docs/user-guide", "NeoTech/Camcraft",
                   "https://github.com/NeoTech/Camcraft", "pilot/docs-i18n/memory",
                   check="pilot/docs-i18n/check.json")
SOLIDCRAFT = Project("solidcraft", "SolidCraft", "pilot/scbook", "docs/book/src", "tangency-labs/solidcraft",
                     "https://docs.solidcraft.io/", "pilot/scbook/memory", book="https://docs.solidcraft.io/",
                     notice="pilot/scbook", check="pilot/scbook/check.json")
PROJECTS = (CAMCRAFT, SOLIDCRAFT)
LICENCE_FILES = ("NOTICE", "LICENSE-MIT", "LICENSE-APACHE", "LICENSE-BRAND")


@dataclass
class Page:
    project: Project
    lang: str       # "" for an English page of the site (an index, the licences)
    path: str       # below the project's `root` (`guide/parameters.md`), or "" for a site page
    site: str       # the folder of the page in the site, `docs/camcraft/de/work-origin`
    text: str = ""  # the Markdown of the pilot page
    title: str = ""
    ids: frozenset[str] = frozenset()


def site_dir(project: Project, lang: str, path: str) -> str:
    return f"{SITE}/{project.name}/{lang}/{path.removesuffix('.md')}"


def collect(root: Path, projects=PROJECTS) -> list[Page]:
    """Each translated page of each pilot, in the order of LANGS and then of the path."""
    pages = []
    for p in projects:
        folder = root / p.pages
        langs = sorted(d.name for d in folder.iterdir() if (d / "index.md").exists() or any(d.rglob("*.md")))
        langs = [lang for lang in langs if lang != "memory"]
        unknown = [lang for lang in langs if lang not in LANGS]
        if unknown:
            raise DocsError(f"{p.pages}: no language name for {', '.join(unknown)} (LANGS in docs_site.py)")
        for lang in (lang for lang in LANGS if lang in langs):
            for f in sorted((folder / lang).rglob("*.md")):
                path = f.relative_to(folder / lang).as_posix()
                pages.append(Page(p, lang, path, site_dir(p, lang, path), f.read_text(encoding="utf-8")))
    if not pages:
        raise DocsError("no translated page in the pilots")
    return pages


def split_banner(text: str, where: str) -> tuple[list[str], str]:
    """The paragraphs of the quote that starts the page, and the page after it."""
    lines = text.split("\n")
    n = 0
    while n < len(lines) and lines[n].startswith(">"):
        n += 1
    if n == 0:
        raise DocsError(f"{where}: the page does not start with its work-in-progress banner")
    body = "\n".join(re.sub(r"^> ?", "", line) for line in lines[:n])
    return [p.strip() for p in body.split("\n\n") if p.strip()], "\n".join(lines[n:])


def native_texts(root: Path, p: Project, langs: list[str], source: str, parts: tuple[str, ...]) -> dict[str, str]:
    """Language -> its translation of SOURCE, an English text that tools/docs-i18n adds to the pages, from the
    translation memory of the pilot. Left out: a language without one, or with one that is English or does not match
    each pattern of PARTS; check_banner and split_footer refuse its pages."""
    out = {}
    for lang in langs:
        for f in sorted((root / p.memory / lang).glob("*.jsonl")):
            for n, line in enumerate(f.read_text(encoding="utf-8").split("\n"), 1):
                if not line:
                    continue
                try:
                    record = json.loads(line)
                    if record["source"] == source:
                        out[lang] = record["text"]
                except (ValueError, KeyError, TypeError) as e:
                    raise DocsError(f"{p.memory}/{lang}/{f.name} line {n}: not a memory record") from e
    return {lang: text for lang, text in out.items() if text != source and all(re.search(x, text) for x in parts)}


def native_banners(root: Path, p: Project, langs: list[str]) -> dict[str, str]:
    """Language -> its banner, with `{{url}}` for the address."""
    return native_texts(root, p, langs, BANNER_EN.replace("{url}", "{{url}}"), (r"<\{\{url\}\}>",))


def native_footers(root: Path, p: Project, langs: list[str]) -> dict[str, str]:
    """Language -> its "Suggest a change" footer, with `{{translation}}` and `{{content}}` for the two links, each
    with a word in its label."""
    source = FOOTER_EN.replace("{t}", "{{translation}}").replace("{c}", "{{content}}")
    return native_texts(root, p, langs, source, tuple(
        r"\[[^\[\]]*\w[^\[\]]*\]\(\{\{%s\}\}\)" % name for name in ("translation", "content")))


def check_banner(paras: list[str], url: str, langs: list[str], natives: dict[str, str], where: str) -> None:
    """Each language's line is its banner of NATIVES for URL, and the last line is the English banner for URL."""
    if len(paras) != len(langs) + 1 or paras[-1] != BANNER_EN.format(url=url):
        raise DocsError(f"{where}: the work-in-progress banner is not in {', '.join(langs + ['en'])}, "
                        f"or its English line does not send the reader to {url}")
    for para, lang in zip(paras, langs):
        if lang not in natives:
            raise DocsError(f"{where}: the translation memory has no {lang} banner to compare with")
        if para != natives[lang].replace("{{url}}", url):
            raise DocsError(f"{where}: the {lang} line of the banner is not the one of the translation memory "
                            f"with a link to {url}")


def source_commit(root: Path, p: Project) -> str:
    """The commit of the English pages that the pilot translated: `commit` of its check.json."""
    try:
        commit = json.loads((root / p.check).read_text(encoding="utf-8")).get("commit") if p.check else None
    except (OSError, ValueError, AttributeError) as e:
        raise DocsError(f"{p.check or p.pages}: no source commit ({e})") from e
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise DocsError(f"{p.check or p.pages}: no 40-digit source commit in its `commit`")
    return commit


def form_fields(url: str) -> dict[str, str] | None:
    """The fields that a link to the Labs form fills in; None when it is no such link, or names a field twice."""
    if not url.startswith(FORM):
        return None
    pairs = parse_qsl(url[len(FORM):], keep_blank_values=True)
    fields = dict(pairs)
    return fields if len(fields) == len(pairs) else None


def page_fields(page: Page, what: str, source: str) -> dict[str, str]:
    """What tools/docs-i18n (additions.py `_form`) fills in for PAGE, translated from the English pages at SOURCE."""
    p = page.project
    return {"template": "docs-feedback.yml", "title": f"docs {what}: {p.name} {page.path} ({page.lang})",
            "what": what, "page": f"{p.name}: {p.root}/{page.path}", "language": page.lang, "commit": source}


def split_footer(text: str, page: Page, source: str, natives: dict[str, str], where: str) -> tuple[str, str]:
    """The page without its "Suggest a change" footer, and the footer's paragraph. SOURCE: the commit of the
    English pages (source_commit). NATIVES: native_footers; the paragraph must be the one of the page's language."""
    m = re.search(r"\n---\n\n([^\n]+)\n*\Z", text)
    if not m:
        raise DocsError(f'{where}: the page does not end with its "Suggest a change" footer')
    links = re.findall(r"\]\(([^)\s]+)\)", m.group(1))
    if [form_fields(u) for u in links] != [page_fields(page, w, source) for w in ("translation", "English text")]:
        raise DocsError(f'{where}: the "Suggest a change" footer does not have two links to the Labs form '
                        f"for this page and language, at the source commit {source}")
    if page.lang not in natives:
        raise DocsError(f"{where}: the translation memory has no {page.lang} footer to compare with")
    if m.group(1) != natives[page.lang].replace("{{translation}}", links[0]).replace("{{content}}", links[1]):
        raise DocsError(f'{where}: the text of the "Suggest a change" footer is not the one of the translation memory')
    return text[: m.start()], m.group(1)


def labs_footer(label: str, commit: str) -> str:
    """The footer of an English page of the site (an index, the licences): both links to the Labs form."""
    def form(what: str) -> str:
        q = {"template": "docs-feedback.yml", "title": f"docs {what}: site {label}", "what": what,
             "page": f"Labs site: {label}", "language": "en", "commit": commit}
        return FORM + "&".join(f"{k}={quote(v, safe='')}" for k, v in q.items())
    return FOOTER_EN.format(t=form("translation"), c=form("English text"))


def official_link(p: Project, page_lang: str, page_path: str, url: str, pages: dict) -> str | None:
    """Where a relative link of a pilot page goes: the translated page when there is one in the same
    language (and its anchor exists), else the official English page or file. PAGE_PATH "" is the
    pilot's index.md, whose links start with the language."""
    parts = urlsplit(url)
    if parts.scheme or parts.netloc:
        return url if parts.scheme == "https" and parts.netloc else None
    frag = "#" + parts.fragment if parts.fragment else ""
    if not page_path:
        lang, _, rel = unquote(parts.path).partition("/")
        target = pages.get((p.name, lang, rel))
        return target and target.site
    repo = posixpath.normpath(posixpath.join(posixpath.dirname(f"{p.root}/{page_path}"), unquote(parts.path)))
    if not parts.path:
        repo = f"{p.root}/{page_path}"
    if repo.startswith(".."):
        return None
    if repo.startswith(p.root + "/") and repo.endswith(".md"):
        rel = repo[len(p.root) + 1:]
        target = pages.get((p.name, page_lang, rel))
        if target and (not parts.fragment or parts.fragment in target.ids):
            return target.site + "/" + frag
        return p.official(rel) + frag
    return p.official_file(repo, parts.path.endswith("/")) + frag


def relative(href: str, here: str) -> str:
    """A link to a site path (`docs/a/b/` or `docs/a/b/#x`) from the folder HERE, or an absolute URL."""
    if urlsplit(href).scheme:
        return href
    path, sep, frag = href.partition("#")
    rel = posixpath.relpath(path.rstrip("/") or ".", here)
    out = "./" if rel == "." else rel + "/"
    return out + (sep + frag if sep else "")


def media_html(href: str | None, alt: str) -> str:
    kind = "Video" if re.search(r"\.(mp4|webm|mov)$", urlsplit(href or "").path) else "Picture"
    name = posixpath.basename(urlsplit(href or "").path)
    label = escape(f"{alt} ({name})" if alt and name else alt or name or kind.lower(), quote=False)
    if not href:
        return f'<span class="docs-media"><span lang="en">{kind} left out:</span> {label}</span>'
    return (f'<span class="docs-media"><span lang="en">{kind} not shown here, on the official site:</span> '
            f'<a href="{escape(href)}">{label}</a></span>')


def render(page: Page, text: str, pages: dict, here: str) -> tuple[str, docs_md.Renderer]:
    p = page.project

    def link(url: str) -> str | None:
        href = official_link(p, page.lang, page.path, url, pages)
        return None if href is None else relative(href, here)

    def media(src: str, alt: str) -> str:
        href = official_link(p, page.lang, page.path or "index.md", src, {})
        return media_html(href if href and urlsplit(href).scheme == "https" else None, alt)

    r = docs_md.Renderer(link, media)
    return r.render(text), r


def banner_html(paras: list[str], langs: list[str], here: str) -> str:
    """The work-in-progress banner: one paragraph per language, English last."""
    r = docs_md.Renderer(lambda u: relative(u, here) if urlsplit(u).scheme == "https" else None, media_html)
    lines = "".join(f'<p lang="{escape(lang)}">{r.inline(para)}</p>' for para, lang in zip(paras, langs + ["en"]))
    return f'<div class="docs-wip" role="note">{lines}</div>'


def line_html(para: str, here: str) -> str:
    return re.sub(r"\A.*?<p[^>]*>|</p></div>\Z", "", banner_html([para], [], here))


def others_box(lines: list[tuple[str, str]]) -> str:
    """The banner in the other languages, below the list of the languages (CamCraftLabs#1336). LINES: (lang, HTML)."""
    items = "".join(f'<p lang="{escape(lang)}">{html}</p>\n' for lang, html in lines)
    return (f'<section id="docs-others">\n<h2>The same warning in other languages</h2>\n<div class="docs-wip">\n{items}</div>\n'
            "</section>")


def others_html(lines: list[tuple[str, str]], here: str) -> str:
    return others_box([(lang, line_html(para, here)) for lang, para in lines])


def other_lines(box: str) -> list[tuple[str, str]]:
    return re.findall(r'<p lang="([^"]+)">(.*)</p>\n', box)


def with_lang_script(html: str, here: str) -> str:
    """The page with docs-lang.js, which puts the languages of the reader's browser first."""
    return html.replace("</head>", f'\n<script src="{"../" * len(here.split("/"))}{SITE}/{LANG_SCRIPT}"></script></head>', 1)


def unofficial(projects: list[Project], depth: int) -> str:
    """The notice under the banner: unofficial, machine translated, not reviewed, and whose text it is.
    One project for its pages; all for /docs/."""
    up = "../" * depth
    one = len(projects) == 1
    it, them = ("it", "This page is") if one else ("them", "These pages are")
    tail = []
    for p in projects:
        if p.notice:
            tail.append(f"CamCraft Labs is not affiliated with Tangency Labs, the makers of {p.title}, and {p.title} "
                        f"does not endorse {it}. The text is a translation of the {p.title} book (MIT OR Apache-2.0): "
                        f'<a href="{up}{SITE}/{p.name}/licence/">licences and notices</a>.')
        else:
            tail.append(f"{them} not part of {p.title}'s documentation, and {p.title} does not endorse {it}.")
    return (f'<div class="docs-unofficial" lang="en"><p><strong>Unofficial.</strong> A machine translation made '
            f"by CamCraft Labs; no one has reviewed {it}, and the English page is right where they differ. "
            f"{' '.join(tail)}</p></div>")


def shell(lang: str, title: str, canonical: str, here: str, body: str, commit: str) -> str:
    up = "../" * len(here.split("/"))
    canon = f'<link rel="canonical" href="{escape(canonical)}">\n' if canonical else ""
    rtl = ' dir="rtl"' if lang in RTL else ""
    return (
        "<!doctype html>\n"
        f'<html lang="{escape(lang)}"{rtl}><head><meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
        f'<meta http-equiv="Content-Security-Policy" content="{sl.CSP}">\n'
        '<meta name="robots" content="noindex">\n'
        f"{canon}<title>{escape(title)} - CamCraft Labs</title>\n"
        f'<link rel="stylesheet" href="{up}site.css">\n<link rel="stylesheet" href="{up}{SITE}/docs.css"></head>\n'
        f'<body>\n<main class="docs">\n{body}\n</main>\n{sl.build_line(commit)}\n</body></html>\n'
    )


def write(out: Path, here: str, html: str) -> None:
    f = out / here / "index.html"
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(html, encoding="utf-8")
