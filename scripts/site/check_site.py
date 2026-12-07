"""Check the output of the evaluation site (CamCraftLabs#88).

Provenance: our own design. Run by CI after the build, and by the unit tests.

    python3 -I scripts/site/check_site.py OUT [--min-reports 4]

Checks: the index and the nclint-web page exist, enough report pages exist, every link of every
page resolves inside the output (external links go to github.com only), every page has the
evaluation banner and the same build commit, and no text file has a home path, a host name
other than github.com or an e-mail address. Exit 0 when all pass, 1 otherwise.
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


def check(out: Path, min_reports: int = 4) -> list[str]:
    errs: list[str] = []
    if not (out / "index.html").is_file():
        return [f"{out}: no index.html"]
    live = out / "nclint-web" / "index.html"
    if not live.is_file():
        errs.append("no nclint-web page")
    reports = [p for p in out.glob("*/index.html") if p.parent.name != "nclint-web"]
    if len(reports) < min_reports:
        errs.append(f"{len(reports)} report pages, at least {min_reports} needed")

    commits = set()
    for page in pages(out):
        rel = page.relative_to(out)
        text = page.read_text(encoding="utf-8")
        if BANNER not in text:
            errs.append(f"{rel}: no evaluation banner")
        m = COMMIT.search(text)
        if not m or not m.group(1).strip():
            errs.append(f"{rel}: no build commit")
        else:
            commits.add(m.group(1).strip())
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
        for host in URL.findall(text):
            if host.lower() not in ALLOWED_HOSTS:
                errs.append(f"{rel}: host name {host!r}")
    return errs


def main(argv: list[str]) -> int:
    min_reports, args = 4, list(argv)
    if "--min-reports" in args:
        i = args.index("--min-reports")
        try:
            min_reports = int(args[i + 1])
        except (IndexError, ValueError):
            print(__doc__, file=sys.stderr)
            return 2
        del args[i : i + 2]
    if len(args) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    errs = check(Path(args[0]), min_reports)
    for e in errs:
        print(f"check_site: {e}", file=sys.stderr)
    print(f"check_site: {'FAILED, ' + str(len(errs)) + ' problem(s)' if errs else 'ok'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
