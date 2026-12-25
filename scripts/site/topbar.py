"""Shared Labs top bar (CamCraftLabs#427): layout idea from common site headers; our own code.

    python3 -I scripts/site/topbar.py OUT            add the bar to every page of the built site
    python3 -I scripts/site/topbar.py --check OUT    exit 1 unless every page has the bar exactly once

One source for every page of the site (the index, each tool page, the machinability examples, the
support page): the partial `topbar.html`, the style `topbar.css` and the script `topbar.js`, all
beside this file. The tool links come from the `web = true` entries of `tools.toml`, so a new web
tool shows in the bar of every page. build.sh runs this after every page is written and before
versions.py, which then gives the two shared files their content hash.

Each page gets: the bar right after <body>; in <head>, the shared style and the script (a plain
blocking script, so the saved light or dark choice is set before the first paint); and in its
Content-Security-Policy, 'self' for scripts and styles (the two shared files). A page with no
theme of its own (all but the machinability page, which has its own Light/Dark/Auto group, #270)
gets `data-labs-page` on <html>: the shared style then gives it the shared light and dark palette.
"""

import re
import sys
from html import escape
from pathlib import Path
from string import Template

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tool_registry  # noqa: E402
REPO_URL = "https://github.com/mkinney/CamCraftLabs"
CSS_NAME = "labs-bar.css"
JS_NAME = "labs-bar.js"
BAR_ID = 'id="labs-bar"'
GLOSSARY = "docs/glossary"  # a page below docs/ with a link of its own (CamCraftLabs#1225)
# A page with its own theme control (machinability web, CamCraftLabs#270) keeps its own colours.
OWN_THEME = 'id="theme"'
CSP = re.compile(r"""(<meta\s+http-equiv=["']Content-Security-Policy["']\s+content=")([^"]*)(")""", re.I)
BODY = re.compile(r"<body\b[^>]*>", re.I)
HTML_TAG = re.compile(r"<html\b[^>]*>", re.I)


class TopbarError(Exception):
    pass


def web_tools(registry: dict | None = None) -> list[tuple[str, str]]:
    """(id, label) of each web tool of tools.toml, in its order. The label is `label`, else `row`."""
    if registry is None:
        registry = tool_registry.load()
        tools = web_tools(registry)
        at = next((i for i, (key, _) in enumerate(tools) if key == "support"), len(tools))
        tools[at:at] = [("docs", "translations"), (GLOSSARY, "glossary")]
        return tools
    return [(tool_registry.external_url(t["url"]) if "url" in t else t["id"], t.get("label", t["row"])) for t in registry.get("tool", []) if t.get("web")]


def partial() -> Template:
    """topbar.html without its first line (the provenance comment)."""
    text = (HERE / "topbar.html").read_text(encoding="utf-8")
    return Template(text.split("\n", 1)[1].strip())


def page_place(rel: Path) -> tuple[int, str, bool]:
    """(depth below the site root, the tool folder or "", True when the page is that folder's index)."""
    parts = rel.parts
    depth = len(parts) - 1
    if rel.as_posix() == f"{GLOSSARY}/index.html":
        return depth, GLOSSARY, True
    tool = parts[0] if depth else ""
    return depth, tool, depth == 1 and parts[-1] == "index.html"


def render(rel: Path, tools: list[tuple[str, str]], template: Template | None = None) -> str:
    """The bar of the page at REL (a path below the site root). Every link is relative to the page,
    so the site works at any address. The current tool has aria-current: "page" on its own page,
    "true" on a page below it (the machinability examples)."""
    depth, here_tool, is_index = page_place(rel)
    up = "../" * depth
    items = []
    for tool_id, label in tools:
        current = ""
        if tool_id == here_tool:
            current = ' aria-current="page"' if is_index else ' aria-current="true"'
        href = tool_id if tool_id.startswith("https://") else f"{up}{tool_id}/"
        items.append(f'<li><a href="{escape(href, quote=True)}"{current}>{escape(label)}</a></li>')
    return (template or partial()).substitute(
        home=up or "./",
        home_current=' aria-current="page"' if rel.as_posix() == "index.html" else "",
        tools="\n".join(items),
        repo=REPO_URL,
    )


def widen_csp(policy: str) -> str:
    """The policy with 'self' allowed for scripts and styles (added to the directive, or a new one)."""
    parts = [p.strip() for p in policy.split(";") if p.strip()]
    for name in ("script-src", "style-src"):
        for i, p in enumerate(parts):
            words = p.split()
            if words[0].lower() == name:
                if "'self'" not in words:
                    parts[i] = f"{p} 'self'"
                break
        else:
            parts.append(f"{name} 'self'")
    return "; ".join(parts)


def inject(html: str, rel: Path, tools: list[tuple[str, str]], template: Template | None = None) -> str:
    """The page with the bar, the shared style and script, and the wider CSP. Refuses a page that
    already has the bar or has no <head>/<body> to put it in."""
    if BAR_ID in html:
        raise TopbarError(f"{rel}: the page already has the top bar")
    if html.lower().count("</head>") != 1 or len(BODY.findall(html)) != 1:
        raise TopbarError(f"{rel}: no single </head> and <body> to put the top bar in")
    up = "../" * page_place(rel)[0]
    html = CSP.sub(lambda m: m.group(1) + widen_csp(m.group(2)) + m.group(3), html, count=1)
    head = f'<link rel="stylesheet" href="{up}{CSS_NAME}">\n<script src="{up}{JS_NAME}"></script>\n'
    i = html.lower().index("</head>")
    html = html[:i] + head + html[i:]
    if OWN_THEME not in html:
        m = HTML_TAG.search(html)
        if m is None:
            raise TopbarError(f"{rel}: no <html> tag")
        html = html[: m.end() - 1] + " data-labs-page" + html[m.end() - 1 :]
    m = BODY.search(html)
    return html[: m.end()] + "\n" + render(rel, tools, template) + html[m.end() :]


def inject_site(out: Path, tools: list[tuple[str, str]] | None = None) -> int:
    """Add the bar to every page of OUT and write the two shared files. Returns the number of pages."""
    tools = web_tools() if tools is None else tools
    template = partial()
    pages = sorted(out.rglob("*.html"))
    for page in pages:
        rel = page.relative_to(out)
        page.write_text(inject(page.read_text(encoding="utf-8"), rel, tools, template), encoding="utf-8")
    (out / CSS_NAME).write_text((HERE / "topbar.css").read_text(encoding="utf-8"), encoding="utf-8")
    (out / JS_NAME).write_text((HERE / "topbar.js").read_text(encoding="utf-8"), encoding="utf-8")
    return len(pages)


def bar_of(html: str) -> str:
    """The text of the page's bar (from its <nav> to the next </nav>), or ""."""
    i = html.find(BAR_ID)
    j = html.find("</nav>", i)
    return html[i:j] if i >= 0 and j >= 0 else ""


def problems(out: Path, tools: list[tuple[str, str]] | None = None) -> list[str]:
    """Each page without the bar exactly once, a link to every web tool, the shared style and script."""
    tools = web_tools() if tools is None else tools
    bad = [f"no {name}" for name in (CSS_NAME, JS_NAME) if not (out / name).is_file()]
    for page in sorted(out.rglob("*.html")):
        rel = page.relative_to(out)
        html = page.read_text(encoding="utf-8")
        n = html.count(BAR_ID)
        if n != 1:
            bad.append(f"{rel}: the top bar {n} times, want once")
            continue
        up = "../" * page_place(rel)[0]
        bar = bar_of(html)
        for tool_id, _ in tools:
            href = tool_id if tool_id.startswith("https://") else f"{up}{tool_id}/"
            if f'href="{escape(href, quote=True)}"' not in bar:
                bad.append(f"{rel}: the top bar has no link to {tool_id}")
        for what, rx in (("style", rf'href="{re.escape(up + CSS_NAME)}(\?v=[0-9a-f]+)?"'), ("script", rf'src="{re.escape(up + JS_NAME)}(\?v=[0-9a-f]+)?"')):
            if not re.search(rx, html):
                bad.append(f"{rel}: no shared top bar {what}")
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
