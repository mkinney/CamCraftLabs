"""Read the full translated CamCraft guide (pilot/docs-full) for the Labs site (CamCraftLabs#1114).

Provenance: our own code. The pages are the output of tools/docs-i18n `build --target labs --layout folder` (the
`labs/docs-<lang>` PRs of CamCraftLabs#768): pilot/docs-full/<lang>/site/<lang>/ holds the pages of CamCraft's Zola
site (`site/content`, TOML front matter, `@/` links; Zola's documentation, "Content" and "Internal links"), and
pilot/docs-full/<lang>/user-guide/<lang>/ the pages of `docs/user-guide`. Beside them are the pipeline's own files,
which are no pages: `index.md` of each part, `REPORT.md`, `<part>-check.json` and the translation memory
(pilot/docs-full/memory/<lang>/). docs_full.py writes the HTML.
"""

from __future__ import annotations

import posixpath
import re
import sys
import tomllib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from urllib.parse import quote, unquote, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_lib as dl  # noqa: E402

SOURCE = "pilot/docs-full"
MEMORY = f"{SOURCE}/memory"
INDEX = "index.md"  # the pipeline's own list of the pages of a part (additions.py INDEX)
SITE = f"{dl.SITE}/guide"  # the full guide in the Labs site: /docs/guide/
REPO = "https://github.com/NeoTech/Camcraft"
# The two parts of the guide, in the order of the table of contents: CamCraft's site, then its user guide.
PARTS = {
    "site": dl.Project("camcraft", "CamCraft", SOURCE, "site/content", "NeoTech/Camcraft", REPO, MEMORY),
    "user-guide": dl.Project("camcraft", "CamCraft", SOURCE, "docs/user-guide", "NeoTech/Camcraft", REPO, MEMORY),
}
BESIDE = {*PARTS, "REPORT.md", *(f"{part}-check.json" for part in PARTS)}  # what the folder of a language holds
FRONT = re.compile(r"\+\+\+\n(.*?)\n\+\+\+\n\n?", re.S)  # Zola's TOML front matter, as additions.py FRONT
ICON = re.compile(r"\{\{\s*<icon\s+name=\"[\w-]*\"\s*/>\s*\}\}[ \t]?")  # CamCraft's ribbon icon, a picture
PAIR = re.compile(r'^ {0,3}<div class="guide-pair">[ \t]*\n((?:(?!</?div\b).)*?)^ {0,3}</div>[ \t]*$', re.M | re.S)
HEADING_ID = re.compile(r"(?m)^(#{1,6} .*?)[ \t]*\{#([\w-]+)\}[ \t]*$")  # `## Title {#id}` (the suffix layout)
NOTICE = re.compile(r"\A(?:(#[^\n]*)\n\n?)?> ([^\n]+)\n\n?")  # (the title of a user-guide page) and the notice

# The English notice of tools/docs-i18n (projects.py CAMCRAFT.notice), the key of its translations in the memory.
NOTICE_EN = ("This page is a machine translation. No native speaker has checked it yet. If it differs from the English "
             "page, the English page is right.")


@dataclass
class FullPage:
    lang: str
    part: str       # "site" or "user-guide"
    path: str       # below the part's root, with `.md` (`guide/set-up/tools.md`, `guide/_index.md`)
    text: str
    site: str = ""  # its folder in the Labs site
    title: str = ""
    weight: float = 0.0
    front: dict = field(default_factory=dict)
    banner: list[str] = field(default_factory=list)  # the banner's paragraphs: the page's language, then English
    reviewed: bool = False  # a native speaker has reviewed each segment (docs_reviewed.py), from the translation memory
    notice: str = ""  # "machine translation, not natively reviewed" in the page's language; "" when all is reviewed
    body: str = ""
    foot: str = ""    # the "Suggest a change" line
    commit: str = ""  # the CamCraft commit of the English pages it was translated from
    ids: frozenset[str] = frozenset()

    @property
    def key(self) -> tuple[str, str]:
        return self.part, self.path

    @property
    def project(self) -> dl.Project:
        return PARTS[self.part]

    @property
    def english(self) -> str:
        """The English original: the file in CamCraft's repository (the page the banner names)."""
        return self.project.official(self.path)


def guide_title(n: int) -> str:
    """The name of the guide on the home page, /docs/ and /docs/guide/; N: how many languages it has."""
    return f"The CamCraft guide in {n} language{'' if n == 1 else 's'}"


def languages(root: Path) -> list[str]:
    """The languages that have a page under pilot/docs-full, in the order of dl.LANGS."""
    return [lang for lang in dl.LANGS if any((root / SOURCE / lang).glob("*/*/**/*.md"))]


def url_path(part: str, path: str, front: dict | None = None) -> str:
    """The address of a page below the root of its part, as Zola makes it (`guide/set-up/` for
    `guide/set-up/_index.md`, `guide/set-up/tools/` for `guide/set-up/tools.md`); "" for the root section."""
    if front and isinstance(front.get("path"), str):
        return front["path"].strip("/") + "/"
    if part == "site" and posixpath.basename(path) == "_index.md":
        folder = posixpath.dirname(path)
        return folder + "/" if folder else ""
    return path.removesuffix(".md") + "/"


def site_dir(lang: str, part: str, path: str, front: dict | None = None) -> str:
    return f"{SITE}/{lang}/{part}/{url_path(part, path, front)}".rstrip("/")


def file_name(part: str, path: str) -> str:
    """What the contents of a language call a page that it lacks. The pages do not hold the English title, so this is
    the page's place in CamCraft's docs: `guide/set-up/tools`, `guide/set-up` for its `_index.md`."""
    return url_path(part, path).rstrip("/") or "start page"


def collect(root: Path) -> list[FullPage]:
    """Each page under pilot/docs-full, in the order of dl.LANGS, then part, then path. [] when there is none."""
    folder = root / SOURCE
    if not folder.is_dir():
        return []
    langs = sorted(d.name for d in folder.iterdir()
                   if d.is_dir() and d.name != Path(MEMORY).name and any(d.rglob("*.md")))
    unknown = [lang for lang in langs if lang not in dl.LANGS]
    if unknown:
        raise dl.DocsError(f"{SOURCE}: no language name for {', '.join(unknown)} (LANGS in docs_lib.py)")
    # A page at another place would be left out without a word, so anything else than the known files stops the build.
    found = [(f, BESIDE) for lang in langs for f in (folder / lang).iterdir()]
    found += [(f, (INDEX, dl.tool_tag(lang))) for lang in langs for part in PARTS if (folder / lang / part).is_dir()
              for f in (folder / lang / part).iterdir()]
    extra = sorted(f.relative_to(folder).as_posix() for f, known in found if f.name not in known)
    if extra:
        raise dl.DocsError(f"{SOURCE}: not a part of the guide (<lang>/<part>/<lang>/, <part>: {', '.join(PARTS)}): "
                           f"{', '.join(extra)}")
    pages = []
    for lang in (lang for lang in dl.LANGS if lang in langs):
        for part in PARTS:
            inner = folder / lang / part / dl.tool_tag(lang)
            for f in sorted(inner.rglob("*.md")):
                path = f.relative_to(inner).as_posix()
                pages.append(FullPage(lang, part, path, f.read_text(encoding="utf-8")))
    return pages


def split_front(text: str, where: str) -> tuple[dict, str]:
    m = FRONT.match(text)
    if not m:
        return {}, text
    try:
        return tomllib.loads(m.group(1)), text[m.end():]
    except tomllib.TOMLDecodeError as e:
        raise dl.DocsError(f"{where}: the front matter is not TOML ({e})") from e


def split_footer(pg: FullPage, text: str, natives: dict[str, str], where: str) -> tuple[str, str, str]:
    """(the page without its footer, the footer line, the source commit). Both links must open the Labs form for
    this page and language, at one commit of the English pages; the words are those of the translation memory."""
    links = re.findall(r"\]\(([^)\s]+)\)", text.rstrip("\n").rpartition("\n")[2])
    commit = (dl.form_fields(links[0]) or {}).get("commit", "") if links else ""
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise dl.DocsError(f'{where}: the page does not end with its "Suggest a change" footer: two links to the '
                           "Labs form for this page and language, at one 40-digit commit of the English pages")
    tag = dl.tool_tag(pg.lang)
    natives = {tag: natives[pg.lang]} if pg.lang in natives else {}
    rest, foot = dl.split_footer(text, dl.Page(pg.project, tag, pg.path, ""), commit, natives, where)
    return rest, foot, commit


def parse_all(pages: list[FullPage], root: Path) -> None:
    """parse() for each page, with the banner and footer that the translation memory has for each language."""
    langs = sorted({pg.lang for pg in pages})
    project = PARTS["site"]  # both parts have one memory
    banners, footers = dl.native_banners(root, project, langs), dl.native_footers(root, project, langs)
    for pg in pages:
        parse(pg, banners, footers)
    settle_notices(pages, root)


def parse(pg: FullPage, banners: dict[str, str], footers: dict[str, str]) -> None:
    """Banner, notice, footer, title and weight of PG; DocsError when the banner or the footer is not the one of the
    translation memory (BANNERS and FOOTERS: language -> text) for this page."""
    where = f"{SOURCE}/{pg.lang}/{pg.part}/{dl.tool_tag(pg.lang)}/{pg.path}"
    pg.front, rest = split_front(pg.text, where)
    pg.site = site_dir(pg.lang, pg.part, pg.path, pg.front)
    pg.banner, rest = dl.split_banner(rest.lstrip("\n"), where)
    dl.check_banner(pg.banner, pg.english, [pg.lang], banners, where)
    rest, pg.foot, pg.commit = split_footer(pg, rest.lstrip("\n"), footers, where)
    m = NOTICE.match(rest.lstrip("\n"))
    pg.notice = m.group(2).strip() if m else ""  # a candidate: settle_notices keeps it or gives it back
    body = PAIR.sub(r"\n\1\n", ICON.sub("", rest.lstrip("\n")))  # a pair of pictures: its two links, no `<div>`
    pg.body = HEADING_ID.sub(lambda h: f'<a id="{h.group(2)}"></a>\n\n{h.group(1)}', body)
    title = pg.front.get("title")
    pg.title = title.strip() if isinstance(title, str) and title.strip() else ""
    weight = pg.front.get("weight", 0)
    pg.weight = float(weight) if isinstance(weight, (int, float)) and not isinstance(weight, bool) else 0.0


def settle_notices(pages: list[FullPage], root: Path) -> None:
    """The notice is the quote that tools/docs-i18n puts at the start of a page (CamCraft: under its title) while a
    segment is not reviewed. It is the same text on each page of a language: the one in the translation memory,
    when a page has that; else the first quote that most pages share, and at least two. Any other quote stays in
    the page, so a warning at the start of a reviewed page is never taken out of the text."""
    langs = sorted({pg.lang for pg in pages})
    known = dl.native_texts(root, PARTS["site"], langs, NOTICE_EN, ())
    common: dict[str, str] = {}
    for lang in langs:
        found = Counter(pg.notice for pg in pages if pg.lang == lang and pg.notice)
        text, n = found.most_common(1)[0] if found else ("", 0)
        common[lang] = known[lang] if known.get(lang) in found else text if n > 1 else ""
    for pg in pages:
        m = NOTICE.match(pg.body)
        if pg.notice and m and pg.notice == common[pg.lang]:
            pg.body = (m.group(1) + "\n\n" if m.group(1) else "") + pg.body[m.end():]
        else:
            pg.notice = ""


def order(pages: list[FullPage]) -> list[tuple[tuple[str, str], int]]:
    """Every page that any language has, in the order of the original: ((part, path), depth). The site follows
    Zola's sections (`_index.md` first, then its pages and subsections by `weight`, then name); the user guide has no
    menu, so its pages are in the order of the folder (by name)."""
    first: dict[tuple[str, str], FullPage] = {}
    for pg in pages:
        first.setdefault(pg.key, pg)
    site = {path: pg for (part, path), pg in first.items() if part == "site"}

    def weight(path: str) -> tuple[float, str]:
        return (site[path].weight if path in site else 0.0), path

    def walk(folder: str, depth: int) -> list:
        prefix = folder + "/" if folder else ""
        index = prefix + "_index.md"
        out = [(("site", index), depth)] if index in site else []
        below = {p[len(prefix):].split("/")[0] for p in site if p.startswith(prefix) and p != index}
        items = []
        for name in below:
            if name.endswith(".md"):
                items.append((weight(prefix + name), prefix + name, False))
            else:
                items.append((weight(prefix + name + "/_index.md"), prefix + name, True))
        for _, path, is_folder in sorted(items):
            out += walk(path, depth + (1 if index in site else 0)) if is_folder else [(("site", path), depth + 1)]
        return out

    guide = sorted(path for part, path in first if part == "user-guide")
    return walk("", 0) + [(("user-guide", path), 0) for path in guide]


def resolve(pg: FullPage, url: str, by_key: dict) -> str | None:
    """Where a link of PG goes: the translated page of the same language (with its `#part`, when the page has it),
    else the English original; https links stay; any other scheme is dropped (None)."""
    parts = urlsplit(url)
    if parts.scheme or parts.netloc:
        return url if parts.scheme == "https" and parts.netloc else None
    frag = "#" + parts.fragment if parts.fragment else ""
    path = unquote(parts.path)
    if not path:
        return (pg.site + "/" + frag) if not parts.fragment or parts.fragment in pg.ids else pg.english + frag
    if path.startswith("@/"):
        return page_link(pg.lang, "site", path[2:], parts.fragment, by_key)
    if pg.part == "user-guide":
        repo = posixpath.normpath(posixpath.join(posixpath.dirname(f"{pg.project.root}/{pg.path}"), path))
        if repo.startswith(".."):
            return None
        for part, p in PARTS.items():
            if repo.startswith(p.root + "/") and repo.endswith(".md"):
                return page_link(pg.lang, part, repo[len(p.root) + 1:], parts.fragment, by_key)
        return pg.project.official_file(repo, path.endswith("/")) + frag
    # A relative address of a site page goes from the page's address, as in a browser.
    there = posixpath.normpath(posixpath.join("/" + url_path("site", pg.path, pg.front), path))
    there = there.lstrip("/") + ("/" if path.endswith("/") and there != "/" else "")
    if there.endswith("/") or not posixpath.splitext(there)[1]:  # an address of a page, not a file
        return page_link(pg.lang, "site", page_at(there.strip("/"), by_key), parts.fragment, by_key)
    return f"{REPO}/blob/main/site/static/{quote(there)}" + frag  # a file of the site (a picture): the original


def page_at(address: str, by_key: dict) -> str:
    """The file of the website page at ADDRESS (`guide/set-up/tools`), also when no language has it yet: Zola makes the
    address from the file name, and a folder that has pages is a section."""
    site = {path: target for (_, part, path), target in by_key.items() if part == "site"}
    for path, target in site.items():
        if url_path("site", path, target.front).strip("/") == address:
            return path
    if not address:
        return "_index.md"
    return address + ("/_index.md" if any(path.startswith(address + "/") for path in site) else ".md")


def page_link(lang: str, part: str, path: str, fragment: str, by_key: dict) -> str:
    """The translated page of LANG when there is one (and it has FRAGMENT), else the English original."""
    target = by_key.get((lang, part, path))
    frag = "#" + fragment if fragment else ""
    if target and (not fragment or fragment in target.ids):
        return target.site + "/" + frag
    return PARTS[part].official(path) + frag
