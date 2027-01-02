"""Shared Labs top bar (CamCraftLabs#427): layout idea from common site headers; our own code.

    python3 -I scripts/site/topbar.py OUT            add the bar to every page of the built site
    python3 -I scripts/site/topbar.py --check OUT    exit 1 unless every page has the bar exactly once

One source for every page of the site (the index, each tool page, the machinability examples, the
support page): the partial `topbar.html`, the style `topbar.css` and the script `topbar.js`, all
beside this file. The tool links come from the `web = true` entries of `tools.toml`, so a new web
tool shows in the bar of every page, in the group that its `menu` names (MENU). build.sh runs this after every page is written and before
versions.py, which then gives the shared files their content hash.

Each page gets: the bar right after <body>; in <head>, the shared style and the script (a plain
blocking script, so the saved light or dark choice is set before the first paint) and the fox as the icon of
the browser tab, in place of an icon that the page brings (CamCraftLabs#1494); and in its
Content-Security-Policy, 'self' for scripts, styles and pictures (the shared files). A page with no
theme of its own (all but the machinability page, which has its own Light/Dark/Auto group, #270)
gets `data-labs-page` on <html>: the shared style then gives it the shared light and dark palette.
A page taken from another repository (tool_pages.py, CamCraftLabs#1425) gets `data-labs-tool` and `labs-tool.css`
instead: its own look stays, in the colours of the choice, and its open menu lies over the page.
"""

import re
import shutil
import sys
from html import escape
from pathlib import Path
from string import Template
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tool_registry  # noqa: E402
REPO_URL = "https://github.com/mkinney/CamCraftLabs"
CSS_NAME = "labs-bar.css"
JS_NAME = "labs-bar.js"
TOOL_CSS = "labs-tool.css"
LOGO = "labs-fox.svg"
ICON = "labs-icon.svg"
# The shared pictures (CamCraftLabs#1494): the name on the site -> the drawing in brand/.
PICTURES = {LOGO: "fox-logo.svg", ICON: "fox-icon.svg"}
ICON_LINK = re.compile(r"""<link\b[^>]*\brel=["']?(?:shortcut )?icon\b[^>]*>\n?""", re.I)
BAR_ID = 'id="labs-bar"'
GLOSSARY = "docs/glossary"  # a page below docs/ with a link of its own (CamCraftLabs#1225)
# A page with its own theme control (machinability web, CamCraftLabs#270) keeps its own colours.
OWN_THEME = 'id="theme"'
CSP = re.compile(r"""(<meta\s+http-equiv=["']Content-Security-Policy["']\s+content=")([^"]*)(")""", re.I)
BODY = re.compile(r"<body\b[^>]*>", re.I)
HTML_TAG = re.compile(r"<html\b[^>]*>", re.I)


# The groups of the menu, in their order (CamCraftLabs#1258): key -> the name that a narrow screen shows. A page with a
# language list shows the bar in the chosen language (CamCraftLabs#1704), but not the names: translate="no".
MENU = {"program": "Check a program", "part": "Check a part", "drawing": "Shop drawings", "plugins": "SolidCraft",
        "language": "Language", "help": "Help"}


class TopbarError(Exception):
    pass


class Entry(NamedTuple):
    """One link of the bar: a folder of the site or an https address, its text, its group, a longer text or "", and
    whether its text is words ("glossary") and not a name ("nc-lint")."""

    id: str
    label: str
    group: str = "help"
    title: str = ""
    words: bool = False


# The pages of the menu that are no web tool of the registry.
PAGES = [Entry("plugins", "plugins", "plugins", "Plugins for SolidCraft", True), Entry("docs", "translations", "language", words=True),
         Entry(GLOSSARY, "glossary", "language", words=True)]


def web_tools(registry: dict | None = None) -> list[Entry]:
    """The links of the menu, group by group: each web tool of the registry (its text is `label`, else
    `row`), and for the site's own registry also PAGES."""
    pages = [] if registry is not None else PAGES
    registry = tool_registry.load() if registry is None else registry
    tools = [Entry(tool_registry.external_url(t["url"]) if "url" in t else t["id"], t.get("label", t["row"]),
                   t.get("menu", "help"), t.get("title", ""), t.get("words", False)) for t in registry.get("tool", []) if t.get("web")]
    for t in tools:
        if t.group not in MENU:
            raise TopbarError(f"{t.id}: menu must be one of {', '.join(MENU)}, not {t.group!r}")
    return sorted([*tools, *pages], key=lambda t: list(MENU).index(t.group))


def partial() -> Template:
    """topbar.html without its first line (the provenance comment)."""
    text = (HERE / "topbar.html").read_text(encoding="utf-8")
    return Template(text.split("\n", 1)[1].strip())


def said(text: str, words: bool) -> str:
    """A text of the bar: words as they are, a name with the mark that keeps it in every language."""
    return escape(text) if words else f'<span translate="no">{escape(text)}</span>'


def page_place(rel: Path) -> tuple[int, str, bool]:
    """(depth below the site root, the tool folder or "", True when the page is that folder's index)."""
    parts = rel.parts
    depth = len(parts) - 1
    if rel.as_posix() == f"{GLOSSARY}/index.html":
        return depth, GLOSSARY, True
    tool = parts[0] if depth else ""
    return depth, tool, depth == 1 and parts[-1] == "index.html"


def render(rel: Path, tools: list[Entry], template: Template | None = None) -> str:
    """The bar of the page at REL (a path below the site root). Every link is relative to the page,
    so the site works at any address. The current tool has aria-current: "page" on its own page,
    "true" on a page below it (the machinability examples). Its name also stands beside the button of
    the folded list (CamCraftLabs#1457)."""
    depth, here_tool, is_index = page_place(rel)
    up = "../" * depth
    items = []
    here = ""
    for key, name in MENU.items():
        rows = []
        for tool in (t for t in tools if t.group == key):
            current = ""
            if tool.id == here_tool:
                current = ' aria-current="page"' if is_index else ' aria-current="true"'
                here = f'<span class="labs-here"><span class="labs-unseen">Open now:</span> {said(tool.label, False)}</span>\n'
            href = tool.id if tool.id.startswith("https://") else f"{up}{tool.id}/"
            title = f' title="{escape(tool.title, quote=True)}"' if tool.title else ""
            rows.append(f'<li><a href="{escape(href, quote=True)}"{current}{title}>{said(tool.label, tool.words)}</a></li>')
        if rows:
            items.append(f'<li class="labs-group"><span class="labs-group-name" id="labs-group-{key}">{said(name, name != "SolidCraft")}</span>\n'
                         f'<ul aria-labelledby="labs-group-{key}">\n' + "\n".join(rows) + "\n</ul></li>")
    return (template or partial()).substitute(
        home=up or "./",
        logo=up + LOGO,
        home_current=' aria-current="page"' if rel.as_posix() == "index.html" else "",
        here=here,
        tools="\n".join(items),
        repo=REPO_URL,
    )


def widen_csp(policy: str) -> str:
    """The policy with 'self' allowed for scripts, styles and pictures (added to the directive, or a new one)."""
    parts = [p.strip() for p in policy.split(";") if p.strip()]
    for name in ("script-src", "style-src", "img-src"):
        for i, p in enumerate(parts):
            words = p.split()
            if words[0].lower() == name:
                if "'self'" not in words:
                    parts[i] = " ".join([w for w in words if w.lower() != "'none'"] + ["'self'"])
                break
        else:
            parts.append(f"{name} 'self'")
    return "; ".join(parts)


def inject(html: str, rel: Path, tools: list[Entry], template: Template | None = None) -> str:
    """The page with the bar, the shared style, script and tab icon, and the wider CSP. Refuses a page that
    already has the bar or has no <head>/<body> to put it in."""
    if BAR_ID in html:
        raise TopbarError(f"{rel}: the page already has the top bar")
    if html.lower().count("</head>") != 1 or len(BODY.findall(html)) != 1:
        raise TopbarError(f"{rel}: no single </head> and <body> to put the top bar in")
    up = "../" * page_place(rel)[0]
    html = CSP.sub(lambda m: m.group(1) + widen_csp(m.group(2)) + m.group(3), html, count=1)
    html = ICON_LINK.sub("", html)
    head = (f'<link rel="icon" href="{up}{ICON}" type="image/svg+xml">\n'
            f'<link rel="stylesheet" href="{up}{CSS_NAME}">\n<script src="{up}{JS_NAME}"></script>\n')
    taken = rel.parts[0] in tool_registry.taken()
    if taken:
        head += f'<link rel="stylesheet" href="{up}{TOOL_CSS}">\n'
    i = html.lower().index("</head>")
    html = html[:i] + head + html[i:]
    if OWN_THEME not in html:
        m = HTML_TAG.search(html)
        if m is None:
            raise TopbarError(f"{rel}: no <html> tag")
        html = html[: m.end() - 1] + (" data-labs-tool" if taken else " data-labs-page") + html[m.end() - 1 :]
    m = BODY.search(html)
    return html[: m.end()] + "\n" + render(rel, tools, template) + html[m.end() :]


def inject_site(out: Path, tools: list[Entry] | None = None) -> int:
    """Add the bar to every page of OUT and write the shared files. Returns the number of pages."""
    tools = web_tools() if tools is None else tools
    template = partial()
    pages = sorted(out.rglob("*.html"))
    for page in pages:
        rel = page.relative_to(out)
        page.write_text(inject(page.read_text(encoding="utf-8"), rel, tools, template), encoding="utf-8")
    (out / CSS_NAME).write_text((HERE / "topbar.css").read_text(encoding="utf-8"), encoding="utf-8")
    (out / JS_NAME).write_text((HERE / "topbar.js").read_text(encoding="utf-8"), encoding="utf-8")
    (out / TOOL_CSS).write_text((HERE / "tool_pages.css").read_text(encoding="utf-8"), encoding="utf-8")
    for name, drawing in PICTURES.items():
        shutil.copyfile(HERE / "brand" / drawing, out / name)
    return len(pages)


def bar_of(html: str) -> str:
    """The text of the page's bar (from its <nav> to the next </nav>), or ""."""
    i = html.find(BAR_ID)
    j = html.find("</nav>", i)
    return html[i:j] if i >= 0 and j >= 0 else ""


def problems(out: Path, tools: list[Entry] | None = None) -> list[str]:
    """Each page without the bar exactly once, a link to every web tool, the shared style and script, the fox in the bar
    and in the browser tab, and a policy that lets both pictures load."""
    tools = web_tools() if tools is None else tools
    bad = [f"no {name}" for name in (CSS_NAME, JS_NAME, *PICTURES) if not (out / name).is_file()]
    for page in sorted(out.rglob("*.html")):
        rel = page.relative_to(out)
        html = page.read_text(encoding="utf-8")
        n = html.count(BAR_ID)
        if n != 1:
            bad.append(f"{rel}: the top bar {n} times, want once")
            continue
        up = "../" * page_place(rel)[0]
        bar = bar_of(html)
        for tool_id in (t.id for t in tools):
            href = tool_id if tool_id.startswith("https://") else f"{up}{tool_id}/"
            if f'href="{escape(href, quote=True)}"' not in bar:
                bad.append(f"{rel}: the top bar has no link to {tool_id}")
        for what, rx in (("style", rf'href="{re.escape(up + CSS_NAME)}(\?v=[0-9a-f]+)?"'), ("script", rf'src="{re.escape(up + JS_NAME)}(\?v=[0-9a-f]+)?"')):
            if not re.search(rx, html):
                bad.append(f"{rel}: no shared top bar {what}")
        if len(re.findall(rf'<img class="labs-logo" src="{re.escape(up + LOGO)}(?:\?v=[0-9a-f]+)?"[^>]* alt="">', bar)) != 1:
            bad.append(f"{rel}: the top bar has no fox")
        icons = ICON_LINK.findall(html)
        if len(icons) != 1 or not re.search(rf'href="{re.escape(up + ICON)}(\?v=[0-9a-f]+)?"', icons[0]):
            bad.append(f"{rel}: want one tab icon, the shared one: {icons}")
        policy = CSP.search(html)
        if policy and not re.search(r"(?:^|;)\s*img-src\s[^;]*'self'", policy.group(2)):
            bad.append(f"{rel}: its policy does not let the pictures load")
    return bad


def main(argv: list[str]) -> int:
    check = argv[:1] == ["--check"]
    args = argv[1:] if check else argv
    if len(args) != 1 or not Path(args[0]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    out = Path(args[0])
    try:
        if check:
            bad = problems(out)
            for b in bad:
                print(f"topbar: {b}", file=sys.stderr)
            print(f"topbar: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
            return 1 if bad else 0
        print(f"topbar: {inject_site(out)} pages")
    except (TopbarError, OSError, KeyError, ValueError) as e:
        print(f"topbar: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
