"""Smoke test of a deployed evaluation site (CamCraftLabs#89).

Provenance: our own script over the public curl tool.

    python3 -I scripts/site/smoke.py [--follow] [--settle SECONDS] BASE_URL SITE_DIR ITEM...

BASE_URL is the public address of the labs folder. --follow (Cloudflare Pages, CamCraftLabs#338):
follow redirects and judge the last answer, as Pages sends `x.html` on to `x` and `x/index.html` to
`x/` (Pages documentation, pages/configuration/serving-pages, "Route matching"). For each ITEM ("index" or a tool folder) the
script asks `curl` for each file that the item deploys and for the folder page. Each answer must be
HTTP 200 with the content type of the file: `application/wasm` for `.wasm`, and so on. A `.wasm`
or `.bin` (a part of the design reader's engine, CamCraftLabs#430) must also be byte for byte the built file (CamCraftLabs#328: a page must never run an older checker
than its own). A page (a folder or an `.html` file) must be byte for byte the built page, so it names
the CSS, JS and WebAssembly of this build by their content hash, and its `Cache-Control` must make a
browser ask again soon: `no-cache`, `no-store` or `max-age` of at most MAX_PAGE_AGE seconds
(CamCraftLabs#329: then the next visit after a deploy gets the new page without a hard reload). One
bad answer fails the run (exit 1), and every bad answer is listed. Exit 2: bad arguments.

--settle SECONDS (Cloudflare Pages, CamCraftLabs#338): just after a deploy, Pages can serve this
build's index while another path still comes from the build before it (seen on three deploys of
`main`). So a pass with a bad answer is run again, every file of it, until one whole pass is clean or
SECONDS are over; then the last pass counts. In this mode each CSS and JS file must be the built file
too, so the checks after this one see one build, not a mix.
"""

import hashlib
import re
import subprocess
import tempfile
import time
import sys
from pathlib import Path
from urllib.parse import quote

HTML = "text/html"
TYPES = {
    ".wasm": "application/wasm",
    ".html": HTML,
    ".css": "text/css",
    ".js": ("text/javascript", "application/javascript"),
    ".mjs": ("text/javascript", "application/javascript"),
    ".json": "application/json",
}


def files_of(site: Path, item: str) -> list[str]:
    """The paths (relative to the labs folder) that deploying ITEM writes, plus the folder page."""
    if item == "index":
        # The shared top bar's files (CamCraftLabs#427) go with the index when the build made them.
        bar = [n for n in ("labs-bar.css", "labs-bar.js") if (site / n).is_file()]
        return ["", "index.html", *bar, "site.css"]
    root = site / item
    paths = sorted(p.relative_to(site).as_posix() for p in root.rglob("*") if p.is_file())
    return [f"{item}/", *paths]


MAX_PAGE_AGE = 300  # "a few minutes" (CamCraftLabs#329)
MAX_AGE = re.compile(r"\bmax-age\s*=\s*(\d+)")


def is_page(path: str) -> bool:
    return path == "" or path.endswith("/") or path.endswith(".html")


def built_file(site: Path, path: str) -> Path:
    """The built file of a site path; a folder page is its index.html."""
    return site / path / "index.html" if path == "" or path.endswith("/") else site / path


def short_cache(cache_control: str) -> bool:
    """True when a page with this Cache-Control header is asked for again within MAX_PAGE_AGE."""
    cc = cache_control.lower()
    if "no-cache" in cc or "no-store" in cc:
        return True
    m = MAX_AGE.search(cc)
    return bool(m) and int(m.group(1)) <= MAX_PAGE_AGE


def header(head: Path, name: str) -> str:
    """The value of a response header in curl's header dump (the last response, after redirects)."""
    value = ""
    if head.is_file():
        for line in head.read_text(encoding="latin-1").splitlines():
            if line.startswith("HTTP/"):
                value = ""
            key, sep, val = line.partition(":")
            if sep and key.strip().lower() == name:
                value = val.strip()
    return value


def expected(path: str):
    if path == "" or path.endswith("/"):
        return HTML
    return TYPES.get(Path(path).suffix)


def seconds_for(size: int) -> int:
    """curl's time limit for a file of SIZE bytes: 60 s, plus 1 s a megabyte, so that a large file
    can download."""
    return 60 + size // 1_000_000


def fetch(url: str, out: str = "/dev/null", seconds: int = 60, head: str = "/dev/null", follow: bool = False) -> tuple[str, str]:
    """(status, content type) from curl, the body written to OUT and the headers to HEAD; ("000", "")
    when curl fails. The request asks every cache on the way for a fresh answer. FOLLOW: follow
    redirects (at most 5); status and type are then those of the last answer."""
    r = subprocess.run(
        [
            "curl", "-sS", "--max-time", str(seconds), "--retry", "2", "--retry-delay", "3",
            *(["-L", "--max-redirs", "5"] if follow else []),
            "-H", "Cache-Control: no-cache", "-o", out, "-D", head, "-w", "%{http_code} %{content_type}",
            "--url", url,
        ],
        capture_output=True,
        text=True,
    )
    parts = r.stdout.strip().split(" ", 1)
    return (parts[0] or "000", parts[1].strip() if len(parts) > 1 else "")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


COMPARED = {".wasm", ".bin"}  # files that must be the built bytes, besides the pages
COMPARED_WHOLE = {".wasm", ".bin",".css", ".js", ".mjs"}  # with --settle


def check(base: str, site: Path, items: list[str], follow: bool = False, compared: set[str] = COMPARED) -> list[str]:
    """One pass over every file of ITEMS; the bad answers. COMPARED: the suffixes compared by content."""
    bad = []
    base = base.rstrip("/") + "/"
    with tempfile.TemporaryDirectory() as tmp:
        body = Path(tmp) / "body"
        head = Path(tmp) / "head"
        for item in items:
            for path in files_of(site, item):
                url = base + quote(path)
                page = is_page(path)
                compare = page or Path(path).suffix in compared
                body.unlink(missing_ok=True)
                head.unlink(missing_ok=True)
                local = built_file(site, path)
                seconds = seconds_for(local.stat().st_size if local.is_file() else 0)
                status, ctype = fetch(url, str(body) if compare else "/dev/null", seconds, str(head), follow)
                want = expected(path)
                ok = status == "200"
                if ok and want:
                    wants = (want,) if isinstance(want, str) else want
                    ok = ctype.split(";")[0].strip().lower() in wants
                if not ok:
                    bad.append(f"{url}: HTTP {status}, content type '{ctype}', want 200 and {want or 'any'}")
                elif compare and not (body.is_file() and sha256(body) == sha256(local)):
                    ok = False
                    bad.append(f"{url}: the server's file is not the built file (an older build?)")
                elif page and not short_cache(header(head, "cache-control")):
                    ok = False
                    cc = header(head, "cache-control") or "none"
                    bad.append(
                        f"{url}: Cache-Control '{cc}': a page must be sent with no-cache or a max-age of at "
                        f"most {MAX_PAGE_AGE} s (the .htaccess of the index item; CamCraftLabs#329)"
                    )
                print(f"{'ok  ' if ok else 'FAIL'} {status} {ctype or '-'} {url}")
    return bad


PAUSE = 5  # seconds between two passes of --settle


def settled(base: str, site: Path, items: list[str], follow: bool, seconds: float, clock=time.monotonic, sleep=time.sleep) -> list[str]:
    """The bad answers of the last pass: passes run until one is clean or SECONDS are over. A whole
    pass each time, because a path that was good may come from the older build on the next request."""
    end = clock() + seconds
    while True:
        bad = check(base, site, items, follow, COMPARED_WHOLE)
        if not bad or clock() + PAUSE > end:
            return bad
        print(f"smoke: {len(bad)} bad answer(s), the deploy may still be spreading; a new pass in {PAUSE} s:")
        for b in bad:
            print(f"smoke:   {b}")
        sleep(PAUSE)


def main() -> int:
    args = sys.argv[1:]
    follow = args[:1] == ["--follow"]
    if follow:
        args = args[1:]
    settle = 0
    if args[:1] == ["--settle"]:
        if len(args) < 2 or not re.fullmatch(r"[1-9][0-9]{0,3}", args[1]):
            print("smoke: --settle needs whole seconds, 1 to 9999", file=sys.stderr)
            return 2
        settle = int(args[1])
        args = args[2:]
    if len(args) < 3:
        print(__doc__, file=sys.stderr)
        return 2
    site = Path(args[1])
    items = args[2:]
    for item in items:
        if item != "index" and not (site / item).is_dir():
            print(f"smoke: {site} has no folder '{item}'", file=sys.stderr)
            return 2
    bad = settled(args[0], site, items, follow, settle) if settle else check(args[0], site, items, follow)
    for b in bad:
        print(f"smoke: {b}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
