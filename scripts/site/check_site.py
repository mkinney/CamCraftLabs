"""Check the output of the evaluation site (CamCraftLabs#88).

Provenance: our own design. Run by CI after the build, and by the unit tests.

    python3 -I scripts/site/check_site.py OUT

Checks: the index and the nclint-web page exist, every link of every page resolves inside the
output (external links go to github.com only; a script never loads from outside), every page has its own
line of sitelib.LINES (a page that no entry covers fails, and so do the old words, OLD_WORDS) and, once, the
same build commit (not "unknown"): 8 letters that link the whole commit, and no text file has a home path, an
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
CamCraft's guide under docs/guide/ has the GUIDE_ lists on top of them (CamCraftLabs#1150).
The pages of nc2sc and pdf2sc are made and checked in their own repositories (CamCraftLabs#1425): they have a notice of their own, and
tool_pages.py checks their folders, not this script.
Exit 0 when all pass, 1 otherwise.
"""

import re
import sys
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sitelib as sl  # noqa: E402
import tool_registry  # noqa: E402

EXTERNAL_TOOLS = {t["url"] for t in tool_registry.load()["tool"] if "url" in t}
TAKEN = set(tool_registry.taken())

OLD_WORDS = ("not a released tool", "evaluation build")  # true for no page any more (CamCraftLabs#1614)
COMMIT = re.compile(rf'Build commit: <a href="{re.escape(sl.LABS)}/commit/([0-9a-f]{{7,40}})"><code>([^<]*)</code></a>')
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
# attribution of the glossary's sources (CamCraftLabs#1225)
DOCS_LINK_HOSTS |= {"iate.europa.eu", "open.canada.ca", "creativecommons.org"}
DOCS_TEXT_HOSTS = DOCS_LINK_HOSTS | {"apt.solidcraft.io", "dl.flathub.org", "example.com", "example.org", "localhost",
                                     "www.apache.org"}
DOCS_HOME_PATH = re.compile(r"/home/USER(?![\w.-])|~/\.")
# CamCraft's own guide (docs/guide/ only, CamCraftLabs#1150): the hosts that its English pages link, the loopback
# address in text (never a link) and the one macOS settings file that its MCP page names, whole.
GUIDE = (DOCS, "guide")
GUIDE_LINK_HOSTS = {
    "ai.google.dev", "aistudio.google.com", "claude.com", "cli.github.com", "code.claude.com", "content.heidenhain.de",
    "cursor.com", "developers.openai.com", "docs.ollama.com", "dutchmancad.xyz", "ko-fi.com", "modelcontextprotocol.io",
    "ollama.com", "platform.claude.com", "platform.openai.com", "support.apple.com", "www.amd.com", "www.craftydevs.org",
    "www.hwinfo.com", "www.intel.com", "www.memtest86.com", "www.nvidia.com", "www.ocbase.com",
    "www.richautocontroller.com",
}
GUIDE_TEXT_HOSTS = GUIDE_LINK_HOSTS | {"127.0.0.1"}
GUIDE_HOME_PATH = re.compile(r"~/Library/Application Support/Claude/claude_desktop_config\.json(?![\w./-])")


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
    return sorted(p for p in out.rglob("*.html") if p.relative_to(out).parts[0] not in TAKEN)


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


def line_errors(folder: str, text: str) -> list[str]:
    """What is wrong with the line that the page in FOLDER says about itself."""
    errs = [f"old words: {w!r}" for w in OLD_WORDS if w in text.lower()]
    key = sl.folder_of("" if folder == "." else folder)
    if key is None:
        return errs + ["no entry of sitelib.LINES says what is true for this page"]
    line = sl.banner(key).strip()
    if text.count('class="labs-banner"') != bool(line) or line not in text:
        errs.append(f"not its line of sitelib.LINES ({key or 'home'})" if line else "a line that sitelib.LINES does not give it")
    if sl.OWN_WORDS.get(key, "") not in text:
        errs.append(f"its own notice is gone: {sl.OWN_WORDS[key]!r}")
    return errs


def check(out: Path) -> list[str]:
    errs: list[str] = []
    if not (out / "index.html").is_file():
        return [f"{out}: no index.html"]
    live = out / "nclint-web" / "index.html"
    if not live.is_file():
        errs.append("no nclint-web page")

    commits = set()
    for page in pages(out):
        rel = page.relative_to(out)
        text = page.read_text(encoding="utf-8")
        errs += [f"{rel}: {e}" for e in line_errors(rel.parent.as_posix(), text)]
        found = COMMIT.findall(text)  # none with "unknown", which commit_id gives when git fails
        if not found:
            errs.append(f"{rel}: no build commit")
        elif len(found) > 1 or found[0][1] != found[0][0][:8]:
            errs.append(f"{rel}: not one build commit of 8 letters that links the whole one")
        commits |= {whole for whole, _ in found}
        for src in SCRIPT_SRC.findall(text):
            if urlsplit(src).scheme or src.startswith("//"):
                errs.append(f"{rel}: external script not allowed: {src}")
        source_links = source_anchor_links(text)
        tool_links = {m.group(1) for tag in ANCHOR.findall(text)
                      if (m := HREF.search(tag)) and m.group(1) in EXTERNAL_TOOLS}
        docs = rel.parts[0] == DOCS
        for link in LINK.findall(text):
            if not link or link.startswith("#"):
                continue
            parts = urlsplit(link)
            if parts.scheme or link.startswith("//"):
                if link in source_links or link in tool_links:
                    continue
                allowed = ALLOWED_HOSTS | (DOCS_LINK_HOSTS if docs else set())
                if rel.parts[:2] == GUIDE:
                    allowed = allowed | GUIDE_LINK_HOSTS
                if parts.scheme != "https" or parts.hostname not in allowed:
                    errs.append(f"{rel}: external link not allowed: {link}")
            elif resolve(page, link, out) is None:
                errs.append(f"{rel}: link does not resolve inside the output: {link}")
    if len(commits) > 1:
        errs.append(f"pages name different build commits: {sorted(commits)}")

    for f in sorted(out.rglob("*")):
        rel = f.relative_to(out)
        if not f.is_file() or f.suffix not in TEXT_SUFFIXES or rel.parts[0] in TAKEN:
            continue
        docs, guide = rel.parts[0] == DOCS, rel.parts[:2] == GUIDE
        try:
            text = f.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            errs.append(f"{rel}: not UTF-8 text")
            continue
        for rx, what in ((HOME_PATH, "home path"), (EMAIL, "e-mail address")):
            for m in rx.finditer(text):
                if guide and rx is HOME_PATH and GUIDE_HOME_PATH.match(text, m.start()):
                    continue
                if not (docs and rx is HOME_PATH and DOCS_HOME_PATH.match(m.group(0))):
                    errs.append(f"{rel}: {what}: {m.group(0)!r}")
                    break
        # External tool addresses are allowed only as exact anchor destinations.
        if f.suffix == ".html":
            text = ANCHOR.sub(lambda m: m.group(0).replace(HREF.search(m.group(0)).group(1), "")
                              if HREF.search(m.group(0)) and HREF.search(m.group(0)).group(1) in EXTERNAL_TOOLS
                              else m.group(0), text)
        known = LINK_HOSTS if f.name == LINK_SCRIPT else DOCS_TEXT_HOSTS if docs else set()
        if guide:
            known = known | GUIDE_TEXT_HOSTS
        rel_hosts = [h for h in REL_URL.findall(text) if h.rsplit(".", 1)[1].lower() not in FILE_EXT]
        for host in URL.findall(text) + rel_hosts:
            if host.lower() not in ALLOWED_HOSTS | SOURCE_HOSTS | known:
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
