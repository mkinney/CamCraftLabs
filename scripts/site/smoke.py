"""Smoke test of a deployed evaluation site (CamCraftLabs#89).

Provenance: our own script over the public curl tool.

    python3 -I scripts/site/smoke.py BASE_URL SITE_DIR ITEM...

BASE_URL is the public address of the labs folder. For each ITEM ("index" or a tool folder) the
script asks `curl` for each file that the item deploys and for the folder page. Each answer must be
HTTP 200 with the content type of the file: `application/wasm` for `.wasm`, and so on. A `.wasm`
must also be byte for byte the built file (CamCraftLabs#328: a page must never run an older checker
than its own). One bad answer fails the run (exit 1), and every bad answer is listed. Exit 2: bad
arguments.
"""

import hashlib
import subprocess
import tempfile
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
        return ["", "index.html", "site.css"]
    root = site / item
    paths = sorted(p.relative_to(site).as_posix() for p in root.rglob("*") if p.is_file())
    return [f"{item}/", *paths]


def expected(path: str):
    if path == "" or path.endswith("/"):
        return HTML
    return TYPES.get(Path(path).suffix)


def seconds_for(size: int) -> int:
    """curl's time limit for a file of SIZE bytes: 60 s, plus 1 s a megabyte, so that a large file
    (the SolidCraft design reader of the machinability page, CamCraftLabs#255) can download."""
    return 60 + size // 1_000_000


def fetch(url: str, out: str = "/dev/null", seconds: int = 60) -> tuple[str, str]:
    """(status, content type) from curl, the body written to OUT; ("000", "") when curl fails.
    The request asks every cache on the way for a fresh answer."""
    r = subprocess.run(
        [
            "curl", "-sS", "--max-time", str(seconds), "--retry", "2", "--retry-delay", "3",
            "-H", "Cache-Control: no-cache", "-o", out, "-w", "%{http_code} %{content_type}",
            "--url", url,
        ],
        capture_output=True,
        text=True,
    )
    parts = r.stdout.strip().split(" ", 1)
    return (parts[0] or "000", parts[1].strip() if len(parts) > 1 else "")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(base: str, site: Path, items: list[str]) -> list[str]:
    bad = []
    base = base.rstrip("/") + "/"
    with tempfile.TemporaryDirectory() as tmp:
        body = Path(tmp) / "body"
        for item in items:
            for path in files_of(site, item):
                url = base + quote(path)
                wasm = path.endswith(".wasm")
                body.unlink(missing_ok=True)
                local = site / path
                seconds = seconds_for(local.stat().st_size if local.is_file() else 0)
                status, ctype = fetch(url, str(body) if wasm else "/dev/null", seconds)
                want = expected(path)
                ok = status == "200"
                if ok and want:
                    wants = (want,) if isinstance(want, str) else want
                    ok = ctype.split(";")[0].strip().lower() in wants
                if not ok:
                    bad.append(f"{url}: HTTP {status}, content type '{ctype}', want 200 and {want or 'any'}")
                elif wasm and not (body.is_file() and sha256(body) == sha256(site / path)):
                    ok = False
                    bad.append(f"{url}: the server's file is not the built file (an older build?)")
                print(f"{'ok  ' if ok else 'FAIL'} {status} {ctype or '-'} {url}")
    return bad


def main() -> int:
    if len(sys.argv) < 4:
        print(__doc__, file=sys.stderr)
        return 2
    site = Path(sys.argv[2])
    items = sys.argv[3:]
    for item in items:
        if item != "index" and not (site / item).is_dir():
            print(f"smoke: {site} has no folder '{item}'", file=sys.stderr)
            return 2
    bad = check(sys.argv[1], site, items)
    for b in bad:
        print(f"smoke: {b}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
