"""Check the output of the evaluation site (CamCraftLabs#88).

Provenance: our own design. Run by CI after the build, and by the unit tests.

    python3 -I scripts/site/check_site.py OUT

Checks: the index and the nclint-web page exist, every link of every page resolves inside the
output (external links go to github.com only; a script never loads from outside), every page has the
evaluation banner and the same build commit (not "unknown"), and no text file has a home path, an
e-mail address, a `user@host:` target or a host name other than github.com (in a URL or bare).
A bare dotted name in prose is a host name unless its last label is a known file extension (the
CamCraft `.cps` posts and `.mch` machines included). In code (`.js`, `.mjs`, `.css` files and the
<script>/<style> parts of a page), `object.member` is code, so a bare name counts only when it ends
in a common real top-level domain; URLs, e-mail addresses and `user@host:` targets are caught there too.
Exit 0 when all pass, 1 otherwise.
"""

import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

BANNER = "Labs evaluation build - not a released tool"
COMMIT = re.compile(r"Build commit: <code>([^<]+)</code>")
LINK = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"']*)["']""", re.I)
TEXT_SUFFIXES = {".html", ".css", ".js", ".mjs", ".nc", ".txt", ".json", ".md", ".toml"}
ALLOWED_HOSTS = {"github.com"}
HOME_PATH = re.compile(r"(/Users/[^\s/<\"']+|/home/[^\s/<\"']+|[A-Za-z]:\\Users\\|~/[A-Za-z.])")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
URL = re.compile(r"https?://([^/\s\"'<>:]+)", re.I)
# A protocol-relative URL (//cdn.example.net/x): a dotted name right after "//" with no scheme.
REL_URL = re.compile(r"(?<![:/\w])//((?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,})\b")
SCRIPT_SRC = re.compile(r"""<script\b[^>]*?\bsrc\s*=\s*["']?([^"'\s>]+)""", re.I)
SSH_TARGET = re.compile(r"\b[\w.-]+@[\w.-]+:")  # user@host:path, the form of an rsync or scp target
# A bare dotted name, e.g. buildbox.example.net. In prose it is a host name unless its last label is a
# file extension. In code (CODE_SUFFIXES files, <script> and <style> parts) it is a host name only when
# its last label is in CODE_TLDS: there `object.member` (d.type, r.hidden) is code, not a host.
DOTTED = re.compile(r"(?<![\w@./-])((?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,})\b(?![\w-]*\()")
FILE_EXT = {
    "nc", "ngc", "tap", "gcode", "css", "js", "mjs", "html", "htm", "json", "toml", "md", "txt", "wasm",
    "rs", "py", "sh", "yml", "yaml", "svg", "png", "ico", "csv", "map", "xml", "pdf", "zip", "lock",
    "cps", "mch",  # CamCraft post files and machine files (the support page lists them by name)
}
CODE_TLDS = {
    "com", "org", "net", "io", "dev", "edu", "gov", "info", "biz", "cloud", "xyz", "eu", "uk", "de", "se",
    "local", "lan", "internal", "localdomain", "corp",
}
CODE_SUFFIXES = {".js", ".mjs", ".css"}
CODE_BLOCK = re.compile(r"<(script|style)\b[^>]*>(.*?)</\1\s*>", re.I | re.S)


def bare_hosts(text: str, suffix: str) -> list[str]:
    """The bare dotted names of a text file that look like host names (see DOTTED)."""
    if suffix in CODE_SUFFIXES:
        prose, code = "", text
    elif suffix == ".html":
        prose = CODE_BLOCK.sub(" ", text)
        code = "\n".join(m.group(2) for m in CODE_BLOCK.finditer(text))
    else:
        prose, code = text, ""
    found = []
    for name in DOTTED.findall(prose):
        if name.lower() not in ALLOWED_HOSTS and name.rsplit(".", 1)[1].lower() not in FILE_EXT:
            found.append(name)
    for name in DOTTED.findall(code):
        if name.lower() not in ALLOWED_HOSTS and name.rsplit(".", 1)[1].lower() in CODE_TLDS:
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
        for link in LINK.findall(text):
            if not link or link.startswith("#"):
                continue
            parts = urlsplit(link)
            if parts.scheme or link.startswith("//"):
                if parts.scheme != "https" or parts.hostname not in ALLOWED_HOSTS:
                    errs.append(f"{rel}: external link not allowed: {link}")
            elif resolve(page, link, out) is None:
                errs.append(f"{rel}: link does not resolve inside the output: {link}")
    if len(commits) > 1:
        errs.append(f"pages name different build commits: {sorted(commits)}")

    for f in sorted(out.rglob("*")):
        if not f.is_file() or f.suffix not in TEXT_SUFFIXES:
            continue
        rel = f.relative_to(out)
        try:
            text = f.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            errs.append(f"{rel}: not UTF-8 text")
            continue
        for rx, what in ((HOME_PATH, "home path"), (EMAIL, "e-mail address")):
            m = rx.search(text)
            if m:
                errs.append(f"{rel}: {what}: {m.group(0)!r}")
        rel_hosts = [h for h in REL_URL.findall(text) if h.rsplit(".", 1)[1].lower() not in FILE_EXT]
        for host in URL.findall(text) + rel_hosts:
            if host.lower() not in ALLOWED_HOSTS:
                errs.append(f"{rel}: host name {host!r}")
        for m in SSH_TARGET.finditer(text):
            errs.append(f"{rel}: user@host target: {m.group(0)!r}")
        for name in bare_hosts(text, f.suffix):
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
