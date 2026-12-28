"""A folder of its own for each version of a page taken from another repository (CamCraftLabs#1530).

Provenance: our own design; the HTML standard on <base> and on how scripts, workers and modules resolve an address.

pages.py calls split() on the folder that goes to Cloudflare Pages. While a deploy spreads, Pages can answer one address
from the new build and another from the old one. A page that is new and names `save.js?v=<new commit>` then got the old
script under the new address. So the files of a taken page move to <tool>/<first 12 digits of its commit>/:

    pdf2sc/index.html                 the page at its usual address, with <base href="<version>/">
    pdf2sc/<version>/app.js ...       every file but the pages, byte for byte as the tool's release has it

The build before has no such folder, so it can answer "not found" but never an old file. The browser resolves each
address that the page or its scripts name from <base>, so no script is changed. A link that leaves the folder is
written again to lead where it led. The page's policy gets `base-uri 'self'`: the tools say 'none', which stops <base>.
Files that are no CSS, script or WebAssembly (a licence, an example) also stay at their old address.
"""

import posixpath
import re
import shutil
from pathlib import Path

import tool_registry
import topbar
from versions import ASSETS

LINK = re.compile(r"""(\b(?:href|src)\s*=\s*)(["'])([^"']*)\2""", re.I)
OUTSIDE = re.compile(r"[a-z][a-z0-9+.-]*:|/", re.I)  # https:, mailto:, //host, /path: <base> does not move them
BASE = re.compile(r"<base\b", re.I)
HEAD = re.compile(r"<head\b[^>]*>", re.I)


class ToolVersionError(Exception):
    pass


def version(site: Path, tool: str) -> str:
    """The folder name of the taken page's version, "" when the tool has no taken page (or a stand-in) in SITE."""
    return str((tool_registry.source(site, tool) or {}).get("commit", ""))[:12]


def folders(site: Path) -> dict[str, str]:
    """<tool>/<version> -> <version>, for each taken page of a staged site."""
    return {f"{tool}/{v}": v for tool in tool_registry.taken() if (v := version(site, tool))}


def allow_base(policy: str) -> str:
    """The policy with <base> allowed for addresses of this site. With no base-uri it is allowed already."""
    parts = [p.strip() for p in policy.split(";") if p.strip()]
    return "; ".join("base-uri 'self'" if p.split()[0].lower() == "base-uri" else p for p in parts)


def way(target: str, start: str) -> str:
    """The relative path from the folder START to TARGET, both from the tool's folder (TARGET may lead out of it)."""
    root = "/site/tool"  # any place deep enough: relpath must not depend on the working folder
    return posixpath.relpath(posixpath.join(root, target), posixpath.join(root, start))


def rebase(html: str, rel: str, v: str, moved: set[str]) -> str:
    """The page REL (its path in the tool's folder) with <base>. MOVED: the files in the version folder."""
    if BASE.search(html):
        raise ToolVersionError(f"{rel}: the page has a <base> of its own")
    here = posixpath.dirname(rel)
    base = way(posixpath.join(v, here), here) + "/"

    def link(m: re.Match) -> str:
        path, tail = re.match(r"([^?#]*)(.*)", m.group(3), re.S).groups()
        if OUTSIDE.match(path):
            return m.group(0)
        # A link with no path is one into this page itself.
        target = posixpath.normpath(posixpath.join(here, path)) if path else ("." if rel == "index.html" else rel)
        if target in moved:
            return m.group(0)
        new = way(target, posixpath.join(v, here))
        if path.endswith("/") or target == "." or target.endswith(".."):
            new += "/"
        return f"{m.group(1)}{m.group(2)}{new}{tail}{m.group(2)}"

    html = LINK.sub(link, html)
    html = topbar.CSP.sub(lambda m: m.group(1) + allow_base(m.group(2)) + m.group(3), html, count=1)
    # Right after the policy, which must come first to hold for it, and before every link.
    at = topbar.CSP.search(html) or HEAD.search(html)
    end = html.find(">", at.end() - 1) + 1 if at else 0
    if not end:
        raise ToolVersionError(f"{rel}: no <head> to put <base> in")
    if LINK.search(html[:end]):
        raise ToolVersionError(f"{rel}: a link before the policy, so before <base>")
    return f'{html[:end]}\n<base href="{base}">{html[end:]}'


def split(site: Path) -> None:
    """Give each taken page of the staged SITE its version folder."""
    for tool in tool_registry.taken():
        v = version(site, tool)
        if not v:
            continue
        root = site / tool
        if (root / v).exists():
            raise ToolVersionError(f"{tool}: the page has a file {v}")
        files = [p.relative_to(root).as_posix() for p in sorted(root.rglob("*")) if p.is_file()]
        pages = [f for f in files if f.endswith(".html")]
        moved = {f for f in files if f not in pages and f != tool_registry.SOURCE}
        for f in sorted(moved):
            (root / v / f).parent.mkdir(parents=True, exist_ok=True)
            if Path(f).suffix in ASSETS:
                shutil.move(root / f, root / v / f)
            else:
                shutil.copy2(root / f, root / v / f)
        for f in pages:
            page = root / f
            page.write_text(rebase(page.read_text(encoding="utf-8"), f, v, moved), encoding="utf-8")
