"""Check the output of the evaluation site (CamCraftLabs#88).

Provenance: our own design. Run by CI after the build, and by the unit tests.

    python3 -I scripts/site/check_site.py OUT

Checks: the index and the nclint-web page exist, every link of every page resolves inside the
output (external links go to github.com only; a script never loads from outside), every page has the
evaluation banner and the same build commit (not "unknown"), and no text file has a home path, an
e-mail address, a `user@host:` target or a host name other than github.com (in a URL or bare).
A bare dotted name in a page or other text file is a host name unless its last label is a known file
extension or it is exactly the file name of a CamCraft post or machine (`data/support/posts.toml`,
`machines.toml`) or a SolidCraft command that a report prints (COMMANDS). A whole `.html` file is checked this way, inline <script>/<style> included. Only in
`.js`, `.mjs` and `.css` files, where `object.member` is code, does a bare name count only when it ends
in a real top-level domain (CODE_TLDS); URLs, e-mail addresses and `user@host:` targets are caught
everywhere. The one exception: a URL in text whose host is the host of a source URL in the
machinability or mold data (SOURCE_HOSTS; the cited public pages that the example reports of
CamCraftLabs#256 and CamCraftLabs#428 show). Links (href, src) still go to github.com only, except
an <a href> with rel="noopener" to an https URL on one of those hosts: the source links of the
finding cards (CamCraftLabs#269). The script link.js, which gets a part from a link
(CamCraftLabs#429), may name the two public sites it knows (LINK_HOSTS); no other file may.
The translated docs under docs/ (CamCraftLabs#768) have their own lists: DOCS_LINK_HOSTS, DOCS_TEXT_HOSTS and
DOCS_HOME_PATH, and no bare-name rule (docs_check.py checks their banner, footer and links).
A tool can have its own web address (the `url` of tools.toml, CamCraftLabs#994): the check tests
that every such address is a well-formed https URL, and the pages may link to those addresses
exactly (not to another path of the same host) and name their hosts, and only those.
Exit 0 when all pass, 1 otherwise.
"""

import re
import sys
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

BANNER = "Labs evaluation build - not a released tool"
COMMIT = re.compile(r"Build commit: <code>([^<]+)</code>")
LINK = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"']*)["']""", re.I)
TEXT_SUFFIXES = {".html", ".css", ".js", ".mjs", ".nc", ".txt", ".json", ".md", ".toml"}
ALLOWED_HOSTS = {"github.com"}
LINK_SCRIPT = "link.js"
LINK_HOSTS = {"raw.githubusercontent.com", "workshop.solidcraft.io"}
HOME_PATH = re.compile(r"(/Users/[^\s/<\"']+|/home/[^\s/<\"']+|[A-Za-z]:\\Users\\|~/[A-Za-z.])")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
URL = re.compile(r"https?://([^/\s\"'<>:]+)", re.I)
# A protocol-relative URL (//cdn.example.net/x): a dotted name right after "//" with no scheme.
REL_URL = re.compile(r"(?<![:/\w])//((?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,})\b")
SCRIPT_SRC = re.compile(r"""<script\b[^>]*?\bsrc\s*=\s*["']?([^"'\s>]+)""", re.I)
SSH_TARGET = re.compile(r"\b[\w.-]+@[\w.-]+:")  # user@host:path, the form of an rsync or scp target
# A bare dotted name, e.g. buildbox.example.net. In a page or other text file it is a host name unless its
# last label is a file extension or it is a known CamCraft file name. In CODE_SUFFIXES files it is a host
# name only when its last label is in CODE_TLDS: there `object.member` (d.type, r.hidden) is code.
DOTTED = re.compile(r"(?<![\w@./-])((?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,})\b(?![\w-]*\()")
FILE_EXT = {
    "nc", "ngc", "tap", "gcode", "css", "js", "mjs", "html", "htm", "json", "toml", "md", "txt", "wasm",
    "rs", "py", "sh", "yml", "yaml", "svg", "png", "ico", "csv", "map", "xml", "pdf", "zip", "lock",
    "sc", "solidcraft",  # SolidCraft designs, named by the machinability example reports (CamCraftLabs#256)
    "step", "stp", "stl",  # CAD files, named by the mold example reports (CamCraftLabs#428)
}
# The SolidCraft command that the draft fix of the mold reports prints as a step (CamCraftLabs#428):
# this exact name only.
COMMANDS = {"solid.draft"}
CODE_TLDS = {
    "com", "org", "net", "io", "dev", "edu", "gov", "info", "biz", "cloud", "xyz", "eu", "uk", "de", "se",
    "local", "lan", "internal", "localdomain", "corp", "arpa", "home", "lab", "co", "me", "app", "ai", "ch",
    "nl", "fr", "us", "ca", "au",
}
CODE_SUFFIXES = {".js", ".mjs", ".css"}
SUPPORT_DATA = Path(__file__).resolve().parent.parent.parent / "data" / "support"
# The translated docs previews (CamCraftLabs#768, docs_site.py) under docs/: public text of the CamCraft and SolidCraft
# docs, full of command names (`solid.box`) and file names, so the bare-name rule does not apply there. Their links
# may go to the official SolidCraft book and the sites the pages link (https only), and their text may name the
# hosts of the pages and of the SolidCraft licences, and the placeholder home folders of the install steps. A new
# host in a later pilot fails the build until it is added here.
DOCS = "docs"
DOCS_LINK_HOSTS = {"docs.solidcraft.io", "rustup.rs", "bugzilla.mozilla.org", "discord.gg"}
DOCS_TEXT_HOSTS = DOCS_LINK_HOSTS | {"apt.solidcraft.io", "dl.flathub.org", "example.com", "example.org", "localhost",
                                     "www.apache.org"}
DOCS_HOME_PATH = re.compile(r"/home/USER(?![\w.-])|~/\.")


def known_files(data: Path = SUPPORT_DATA) -> set[str]:
    """The exact file names of the CamCraft posts and machines the support page lists (x.cps, x.mch).

    Only these names are exempt; any other name ending in .cps or .mch is still a host name."""
    names = set()
    for f, key in (("posts.toml", "post"), ("machines.toml", "machine")):
        path = data / f
        if path.is_file():
            names |= {e["file"].lower() for e in tomllib.loads(path.read_text(encoding="utf-8")).get(key, [])}
    return names


KNOWN_FILES = known_files()

# The machinability and mold report pages (CamCraftLabs#256, #428) cite public web pages as sources of the rules, in
# text (never as a link). Those hosts, and only those, may appear in a URL in the text of a page.
MACH_DATA = SUPPORT_DATA.parent / "machinability"
MACH_SOURCE_FILES = ("rules/*.json", "materials.json", "threads.json")
MOLD_DATA = SUPPORT_DATA.parent / "mold"
MOLD_SOURCE_FILES = ("rules.json", "rules/*.json", "sources/*.json", "open_questions/*.json", "materials.json", "processes.json")


def source_hosts(data: Path = MACH_DATA, files: tuple[str, ...] = MACH_SOURCE_FILES) -> set[str]:
    """The hosts of the source URLs in the files (glob patterns) of one data folder (public pages the rules cite)."""
    hosts = set()
    for pattern in files:
        for path in data.glob(pattern):
            hosts |= {h.lower() for h in URL.findall(path.read_text(encoding="utf-8"))}
    return hosts


SOURCE_HOSTS = source_hosts() | source_hosts(MOLD_DATA, MOLD_SOURCE_FILES)

# The finding cards of the reports (CamCraftLabs#269) link each cited web source: an
# <a> tag only (never src, a stylesheet or a script), https only, a host of SOURCE_HOSTS only, and
# opened in a new tab with rel="noopener".
ANCHOR = re.compile(r"<a\s[^>]*>", re.I)
HREF = re.compile(r"""\bhref\s*=\s*["']([^"']*)["']""", re.I)
REL_NOOPENER = re.compile(r"""\brel\s*=\s*["'][^"']*\bnoopener\b[^"']*["']""", re.I)


def source_anchor_links(text: str, hosts: set[str] | None = None) -> set[str]:
    """The hrefs of a page's <a> tags that link a cited source (see ANCHOR)."""
    hosts = SOURCE_HOSTS if hosts is None else hosts
    out = set()
    for tag in ANCHOR.findall(text):
        m = HREF.search(tag)
        if not m or not REL_NOOPENER.search(tag):
            continue
        parts = urlsplit(m.group(1))
        if parts.scheme == "https" and (parts.hostname or "").lower() in hosts:
            out.add(m.group(1))
    return out


def bare_hosts(text: str, suffix: str) -> list[str]:
    """The bare dotted names of a text file that look like host names (see DOTTED)."""
    found = []
    for name in DOTTED.findall(text):
        low = name.lower()
        if low in ALLOWED_HOSTS:
            continue
        last = low.rsplit(".", 1)[1]
        if suffix in CODE_SUFFIXES:
            if last in CODE_TLDS:
                found.append(name)
        elif last not in FILE_EXT and low not in KNOWN_FILES | COMMANDS:
            found.append(name)
    return found


def pages(out: Path) -> list[Path]:
    return sorted(out.rglob("*.html"))


def resolve(page: Path, link: str, out: Path) -> Path | None:
    """The file that an internal link names, or None when it leaves the output or is missing."""
    target = (page.parent / unquote(urlsplit(link).path)).resolve()
    if target.is_dir():
        target = target / "index.html"
    try:
        target.relative_to(out.resolve())
    except ValueError:
        return None
    return target if target.is_file() else None


def tool_urls() -> list[str]:
    """The web addresses of the tools that have their own page (the `url` of tools.toml, #994)."""
    registry = tomllib.loads((Path(__file__).resolve().parent / "tools.toml").read_text(encoding="utf-8"))
    return [t["url"] for t in registry.get("tool", []) if t.get("url")]


def url_problems(urls: list[str]) -> list[str]:
    """A problem for each address that is not a well-formed https URL (CamCraftLabs#994)."""
    errs = []
    for u in urls:
        parts = urlsplit(u)
        try:
            parts.port  # the port must be a number in range; urlsplit itself does not test it
        except ValueError:  # e.g. :99999 or :abc (PR #1003 review)
            bad_port = True
        else:
            bad_port = False
        if (
            parts.scheme != "https"
            or not parts.hostname
            or parts.query
            or parts.fragment
            or bad_port
            or any(c.isspace() for c in u)
        ):
            errs.append(f"tools.toml: the tool url {u!r} is not a well-formed https address")
    return errs


def tool_hosts(urls: list[str]) -> set[str]:
    """The hosts of the well-formed tool urls; a malformed address allows no host."""
    return {host.lower() for u in urls for host in [urlsplit(u).hostname] if host and not url_problems([u])}


def check(out: Path) -> list[str]:
    urls = tool_urls()
    errs: list[str] = url_problems(urls)
    if not (out / "index.html").is_file():
        errs.append(f"{out}: no index.html")
        return errs
    url_hosts = tool_hosts(urls)
    tool_addrs = {u for u in urls if not url_problems([u])}
    live = out / "nclint-web" / "index.html"
    if not live.is_file():
        errs.append("no nclint-web page")

    commits = set()
    for page in pages(out):
        rel = page.relative_to(out)
        text = page.read_text(encoding="utf-8")
        if BANNER not in text:
            errs.append(f"{rel}: no evaluation banner")
        m = COMMIT.search(text)
        if not m or m.group(1).strip() in ("", "unknown"):  # "unknown" is what commit_id gives when git fails
            errs.append(f"{rel}: no build commit")
        else:
            commits.add(m.group(1).strip())
        for src in SCRIPT_SRC.findall(text):
            if urlsplit(src).scheme or src.startswith("//"):
                errs.append(f"{rel}: external script not allowed: {src}")
        source_links = source_anchor_links(text)
        docs = rel.parts[0] == DOCS
        for link in LINK.findall(text):
            if not link or link.startswith("#"):
                continue
            parts = urlsplit(link)
            if parts.scheme or link.startswith("//"):
                if link in source_links or link in tool_addrs:
                    continue
                # A tool host allows only its registered address, not another path of it (PR #1003 review).
                allowed = ALLOWED_HOSTS | (DOCS_LINK_HOSTS if docs else set())
                if parts.scheme != "https" or parts.hostname not in allowed:
                    errs.append(f"{rel}: external link not allowed: {link}")
            elif resolve(page, link, out) is None:
                errs.append(f"{rel}: link does not resolve inside the output: {link}")
    if len(commits) > 1:
        errs.append(f"pages name different build commits: {sorted(commits)}")

    for f in sorted(out.rglob("*")):
        if not f.is_file() or f.suffix not in TEXT_SUFFIXES:
            continue
        rel = f.relative_to(out)
        docs = rel.parts[0] == DOCS
        try:
            text = f.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            errs.append(f"{rel}: not UTF-8 text")
            continue
        for rx, what in ((HOME_PATH, "home path"), (EMAIL, "e-mail address")):
            for m in rx.finditer(text):
                if not (docs and rx is HOME_PATH and DOCS_HOME_PATH.match(m.group(0))):
                    errs.append(f"{rel}: {what}: {m.group(0)!r}")
                    break
        known = LINK_HOSTS if f.name == LINK_SCRIPT else DOCS_TEXT_HOSTS if docs else set()
        rel_hosts = [h for h in REL_URL.findall(text) if h.rsplit(".", 1)[1].lower() not in FILE_EXT]
        for host in URL.findall(text) + rel_hosts:
            if host.lower() not in ALLOWED_HOSTS | SOURCE_HOSTS | url_hosts | known:
                errs.append(f"{rel}: host name {host!r}")
        for m in SSH_TARGET.finditer(text):
            errs.append(f"{rel}: user@host target: {m.group(0)!r}")
        for name in [] if docs else bare_hosts(text, f.suffix):
            if name.lower() not in known:
                errs.append(f"{rel}: host name {name!r}")
    return errs


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    errs = check(Path(argv[0]))
    for e in errs:
        print(f"check_site: {e}", file=sys.stderr)
    print(f"check_site: {'FAILED, ' + str(len(errs)) + ' problem(s)' if errs else 'ok'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
