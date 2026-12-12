"""Checks the cache headers that Cloudflare Pages sends for the Labs site (CamCraftLabs#338).

Provenance: our own script, Python's urllib. The rules are those of scripts/site/pages_headers.

    python3 -I scripts/site/pages_check.py BASE_URL STAGE_DIR

STAGE_DIR is the folder that was deployed (scripts/site/pages.py stage). Checked at BASE_URL:
- each folder page (the index and every folder with an index.html): Cache-Control has no-cache;
- each .css, .js, .mjs, .wasm and .bin file, asked for with its content version (?v=, as the pages name
  it): Cache-Control has max-age=31536000 and immutable, and a .wasm is application/wasm;
- the _headers file itself is not served, and a missing file answers 404 (the site's 404.html), not
  the index page.
Every bad answer is listed; exit 1 if there is one, exit 2 on bad arguments.
"""

import hashlib
import sys
import urllib.error
import urllib.request
from pathlib import Path
from urllib.parse import quote

ASSETS = {".css", ".js", ".mjs", ".wasm", ".bin"}
YEAR = "max-age=31536000"


def get(url: str) -> tuple[int, dict[str, str]]:
    """(status, lower-case headers) of URL, redirects followed; (0, {}) when nothing answers."""
    req = urllib.request.Request(url, headers={"Cache-Control": "no-cache", "User-Agent": "labs-pages-check"})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            r.read()
            return r.status, {k.lower(): v for k, v in r.headers.items()}
    except urllib.error.HTTPError as e:
        headers = {k.lower(): v for k, v in (e.headers or {}).items()}
        e.close()
        return e.code, headers
    except (urllib.error.URLError, OSError):
        return 0, {}


def version(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()[:12]


def judge_page(status: int, headers: dict[str, str]) -> str:
    cc = headers.get("cache-control", "")
    if status != 200:
        return f"HTTP {status}, want 200"
    return "" if "no-cache" in cc.lower() else f"Cache-Control '{cc or 'none'}', want no-cache"


def judge_asset(path: str, status: int, headers: dict[str, str]) -> str:
    cc = headers.get("cache-control", "").lower()
    if status != 200:
        return f"HTTP {status}, want 200"
    if YEAR not in cc or "immutable" not in cc or "no-cache" in cc:
        return f"Cache-Control '{cc or 'none'}', want {YEAR}, immutable"
    ctype = headers.get("content-type", "").split(";")[0].strip().lower()
    if path.endswith(".wasm") and ctype != "application/wasm":
        return f"Content-Type '{ctype}', want application/wasm"
    return ""


def check(base: str, stage: Path) -> list[str]:
    base = base.rstrip("/") + "/"
    bad = []

    def note(url: str, problem: str) -> None:
        print(f"{'FAIL' if problem else 'ok  '} {url}{': ' + problem if problem else ''}")
        if problem:
            bad.append(f"{url}: {problem}")

    pages = sorted({p.parent.relative_to(stage).as_posix() for p in stage.rglob("index.html")})
    for rel in pages:
        url = base + ("" if rel == "." else quote(rel) + "/")
        note(url, judge_page(*get(url)))
    for f in sorted(p for p in stage.rglob("*") if p.is_file() and p.suffix in ASSETS):
        rel = f.relative_to(stage).as_posix()
        url = f"{base}{quote(rel)}?v={version(f)}"
        note(url, judge_asset(rel, *get(url)))
    status, _ = get(base + "_headers")
    note(base + "_headers", "" if status == 404 else f"HTTP {status}, want 404 (Pages must not serve it)")
    status, _ = get(base + "no-such-file-338.js")
    note(base + "no-such-file-338.js", "" if status == 404 else f"HTTP {status}, want 404 (the site's 404.html)")
    return bad


def main(argv: list[str]) -> int:
    if len(argv) != 2 or not Path(argv[1]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    bad = check(argv[0], Path(argv[1]))
    for b in bad:
        print(f"pages_check: {b}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
