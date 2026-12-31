"""The Labs home page for visitors (CamCraftLabs#997). Provenance: our own design.

    python3 -I scripts/site/home.py --check OUT    exit 1 when a web tool, a plugin or a docs language
                                                   is live but missing from OUT/index.html

build_site.py writes the page with render(). Each entry is one file of home.d/ (a plain name, one
line for a machinist or designer, a group, and what it links): a web tool of the site registry
(`tool`), or a SolidCraft plugin of release/solidcraft-<name>/ (`plugin`). A plugin links the
repository that its README names for downloads, and shows the tag of that repository's latest
release, which fetch_gh.py reads at build time. The lines about the translated docs count the languages of
the full CamCraft guide and name those of the SolidCraft book from their pages, so a new language shows by itself. The status
of each tool and the issue and PR numbers behind it are on status/, linked at the bottom.
"""

import re
import sys
import tomllib
from html import escape
from pathlib import Path
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import sitelib as sl  # noqa: E402
import tool_registry  # noqa: E402

GROUPS = (
    ("check", "Check G-code"),
    ("model", "G-code to a model"),
    ("part", "Check a part"),
    ("drawing", "Shop drawings"),
    ("plugins", "SolidCraft plugins"),
    ("formulas", "Formulas"),
    ("docs", "Docs in your language"),
    ("support", "Support for your machine"),
)
# The download link of a plugin README: its repository's latest release.
RELEASE_LINK = re.compile(r"https://github\.com/([A-Za-z0-9-]+/[A-Za-z0-9._-]+)/releases/latest")
TAG = re.compile(r"v?[0-9]+(?:\.[0-9]+)*(?:-[0-9A-Za-z.]+)?")
NOTE = "Labs evaluation build - not a released tool: results can be wrong, so check them."
# The page of all plugins (CamCraftLabs#1258, plugins_page.py), first in their group.
PLUGINS_LINK = ('<p><a href="plugins/">All plugins on one page</a>: a picture of each, its version, what it asks for '
                "and how to install it.</p>\n")
# The big picture (CamCraftLabs#1494): the name on the site, and the drawing that build_site.py copies there.
PICTURE = "labs-home.svg"
DRAWING = HERE / "brand" / "fox-mill.svg"
LABELS = {"works": "works", "partial": "pilot", "planned": "planned", "unknown": "unknown"}


class HomeError(Exception):
    pass


def entries(folder: Path = HERE / "home.d") -> list[dict]:
    """The entries of home.d/*.toml, in their `order`, then by name."""
    out = []
    for path in sorted(folder.glob("*.toml")):
        e = tomllib.loads(path.read_text(encoding="utf-8"))
        if e.get("group") not in dict(GROUPS):
            raise HomeError(f"home.d/{path.name}: group must be one of {', '.join(dict(GROUPS))}")
        if not all(isinstance(e.get(k), str) and e[k].strip() for k in ("name", "line")):
            raise HomeError(f"home.d/{path.name}: needs a name and a line")
        if ("tool" in e) == ("plugin" in e):
            raise HomeError(f"home.d/{path.name}: give either tool or plugin")
        out.append(e | {"file": path.name})
    return sorted(out, key=lambda e: (e.get("order", 0), e["name"]))


def own_plugins(root: Path = ROOT) -> dict[str, str]:
    """name -> owner/repo of each plugin that is released from the repository of its own tool and has no release
    folder here: the `repo` of its file in plugins.d/ (CamCraftLabs#1615)."""
    found = {p.stem: tomllib.loads(p.read_text(encoding="utf-8")).get("repo")
             for p in sorted((root / "scripts" / "site" / "plugins.d").glob("*.toml"))}
    for name, repo in found.items():
        if repo is not None and not tool_registry.REPO.fullmatch(str(repo)):
            raise HomeError(f"plugins.d/{name}.toml: repo is not a repository of the project: {repo}")
    return {name: repo for name, repo in found.items() if repo}


def plugin_names(root: Path = ROOT) -> list[str]:
    """The plugins that have a release folder, release/solidcraft-<name>/repo/README.md, and those of own_plugins().
    A folder with a NOT-PUBLISHED.md has no public repository yet, so there is nothing to link (CamCraftLabs#1297)."""
    here = [p.parent.parent.name.removeprefix("solidcraft-") for p in root.glob("release/solidcraft-*/repo/README.md")
            if not (p.parent.parent / "NOT-PUBLISHED.md").is_file()]
    return sorted([*here, *own_plugins(root)])


def plugin_repo(name: str, root: Path = ROOT) -> str:
    """owner/repo of a plugin, from the download link of its README."""
    if name in (own := own_plugins(root)):
        return own[name]
    readme = root / "release" / f"solidcraft-{name}" / "repo" / "README.md"
    m = RELEASE_LINK.search(readme.read_text(encoding="utf-8")) if readme.is_file() else None
    if not m:
        raise HomeError(f"{readme.relative_to(root)}: no link to its latest release")
    return m.group(1)


def plugin_repos(root: Path = ROOT) -> list[str]:
    return [plugin_repo(n, root) for n in plugin_names(root)]


class Docs(NamedTuple):
    """The translated docs: how many languages the full guide has, and (code, own name) of each one of the book."""

    guide: int = 0
    book: list[tuple[str, str]] = []


def docs(root: Path = ROOT) -> Docs:
    found = {page.lang for page in dl.collect(root, (dl.SOLIDCRAFT,))}
    return Docs(len(fl.languages(root)), [(code, name) for code, name in dl.LANGS.items() if code in found])


def tool_href(tool: dict) -> str:
    return tool_registry.external_url(tool["url"]) if "url" in tool else f"{tool['id']}/"


def item(e: dict, tools: dict, statuses: dict, releases: dict, root: Path) -> str:
    extra = ""
    if "tool" in e:
        t = tools.get(e["tool"])
        if t is None:
            raise HomeError(f"home.d/{e['file']}: no web tool {e['tool']!r} in the site registry")
        href = tool_href(t)
        if t.get("issues"):  # a tool that tracks no issue here (nc2sc lives in its own repository) has no status
            label = t.get("state") or LABELS.get(statuses.get(e["tool"], "unknown"), "unknown")
            extra = f' <a class="st st-{label}" href="status/#{escape(e["tool"])}">{label}</a>'
    else:
        repo = plugin_repo(e["plugin"], root)
        href = f"https://github.com/{repo}"
        tag = releases.get(repo, "")
        if TAG.fullmatch(tag):
            extra = f' <span class="ver">{escape(tag)}</span>'
    return (f'<li><a class="tool" href="{escape(href, quote=True)}">{escape(e["name"])}</a>{extra}'
            f'<span class="what">{escape(e["line"])}</span></li>')


def docs_items(d: Docs) -> list[str]:
    """The full guide first, then the book, then the glossary."""
    rows = []
    if d.guide:
        rows.append(f'<li><a class="tool" href="docs/guide/">{fl.guide_title(d.guide)}</a><span class="what">CamCraft\'s '
                    "website and user guide, machine translated and not natively reviewed. The official docs are in "
                    "English.</span></li>")
    if d.book:
        names = ", ".join(f'<span lang="{escape(c)}">{escape(n)}</span> ({escape(c)})' for c, n in d.book)
        rows.append('<li><a class="tool" href="docs/#solidcraft">The SolidCraft book</a><span class="what">Some pages, '
                    f"machine translated and not natively reviewed: {names}. The official book is in English. "
                    '<a href="docs/">All translated docs</a>.</span></li>')
    if rows:
        rows.append('<li><a class="tool" href="docs/glossary/">Shop-term glossary</a><span class="what">The words of the '
                    "trade in many languages, each with its source.</span></li>")
    return rows


def render(items: list[dict], registry: dict, statuses: dict, releases: dict, translated: Docs,
           repo: str, commit: str, root: Path = ROOT) -> str:
    """The home page. STATUSES: web tool id -> computed status; RELEASES: owner/repo -> latest tag."""
    tools = {t["id"]: t for t in registry.get("tool", []) if t.get("web")}
    sections = []
    for key, title in GROUPS:
        rows = [item(e, tools, statuses, releases, root) for e in items if e["group"] == key]
        if key == "docs":
            rows += docs_items(translated)
        if rows:
            intro = PLUGINS_LINK if key == "plugins" else ""
            sections.append(f'<section><h2>{escape(title)}</h2>\n{intro}<ul class="tool-list">\n' + "\n".join(rows) + "\n</ul></section>")
    short = escape(commit[:12])
    body = (
        f'<p class="labs-banner">{escape(NOTE)}</p>\n<div class="home-top"><div><h1>CamCraft Labs</h1>\n'
        '<p class="lead">Free tools for people who use CamCraft, the open-source CAM program, and SolidCraft, '
        "the CAD program. The web tools run in your browser; nothing is uploaded.</p></div>\n"
        f'<img src="{PICTURE}" width="280" height="257" alt="A fox with safety glasses beside a CNC mill"></div>\n'
        + "\n".join(sections)
        + '\n<footer class="muted"><p><a href="status/">Status of each tool, with the issues and pull requests</a>'
        f' · <a href="https://github.com/{escape(repo)}">Source code</a> · Build commit: <code>{short}</code></p></footer>'
    )
    return (
        "<!doctype html>\n"
        '<html lang="en"><head><meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
        f'<meta http-equiv="Content-Security-Policy" content="{sl.CSP}">\n'
        "<title>CamCraft Labs</title>\n"
        f'<link rel="stylesheet" href="site.css"></head>\n<body class="home-page">\n{body}\n</body></html>\n'
    )


def problems(out: Path, root: Path = ROOT, registry: dict | None = None) -> list[str]:
    """What is live but not on the home page: a web tool, a plugin, a language of the docs."""
    registry = tool_registry.load() if registry is None else registry
    home = out / "index.html"
    if not home.is_file():
        return [f"{out}: no index.html"]
    html = home.read_text(encoding="utf-8")
    bad = []
    for t in (t for t in registry.get("tool", []) if t.get("web")):
        if f'class="tool" href="{escape(tool_href(t), quote=True)}"' not in html:
            bad.append(f"index.html: no link to the web tool {t['id']}")
    for name in plugin_names(root):
        if f'class="tool" href="https://github.com/{plugin_repo(name, root)}"' not in html:
            bad.append(f"index.html: no link to the plugin {name}")
    d = docs(root)
    if d.guide and f'class="tool" href="docs/guide/">{fl.guide_title(d.guide)}</a>' not in html:
        bad.append(f"index.html: no link to the CamCraft guide in {d.guide} languages")
    for code, _ in d.book:
        if f'<span lang="{code}">' not in html:
            bad.append(f"index.html: the line of the SolidCraft book does not name {code}")
    if (d.guide or d.book) and 'href="docs/glossary/"' not in html:
        bad.append("index.html: no link to the glossary")
    if f'<img src="{PICTURE}' not in html or not (out / PICTURE).is_file():
        bad.append("index.html: no big picture")
    if not (out / "status" / "index.html").is_file():
        bad.append("status/index.html: missing (the home page links it)")
    return bad


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[0] != "--check":
        print(__doc__, file=sys.stderr)
        return 2
    try:
        bad = problems(Path(argv[1]))
    except (HomeError, dl.DocsError, ValueError, OSError) as e:
        bad = [str(e)]
    for b in bad:
        print(f"home: {b}", file=sys.stderr)
    print(f"home: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
