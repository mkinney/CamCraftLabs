"""Checks the cache headers that Cloudflare Pages sends for the Labs site (CamCraftLabs#338).

Provenance: our own script, Python's urllib. The rules are those of scripts/site/pages_headers.

    python3 -I scripts/site/pages_check.py [--settle SECONDS] BASE_URL STAGE_DIR

STAGE_DIR is the folder that was deployed (scripts/site/pages.py stage). Checked at BASE_URL:
- each folder page (the index and every folder with an index.html): Cache-Control has no-cache;
- each .css, .js, .mjs, .wasm and .bin file and each shared picture (labs-*.svg at the root), asked for with its content version (?v=, as the pages name
  it): Cache-Control has max-age=31536000 and immutable, and a .wasm is application/wasm;
- each file in the version folder of nc2sc and pdf2sc (tool_versions.py, CamCraftLabs#1530), asked for with ?v=<version>
  as their pages name it: byte for byte the file of the tool's release that was deployed, and Cache-Control has no-cache;
- the _headers file itself is not served, and a missing file answers 404 (the site's 404.html), not
  the index page.
Every bad answer is listed; exit 1 if there is one, exit 2 on bad arguments.

--settle SECONDS (CamCraftLabs#1197): just after a deploy, Pages can still answer a path from the
build before it. So the addresses with a bad answer, and only those, are asked again until each is
good or SECONDS are over, counted from the end of the first pass; an address that is still bad fails
the run. Not a whole new pass as in smoke.py, which runs before this and compares the content: one
pass here is thousands of requests.

AT_ONCE addresses are asked at a time (CamCraftLabs#1276): one after the other took almost 9 minutes
for 2,600 pages. The answers are still printed and listed in the order of the addresses.
"""

import hashlib
import re
import sys
import time
import urllib.error
import urllib.request
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from pathlib import Path
from urllib.parse import quote

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `python3 -I` drops the script folder from the path

import tool_versions  # noqa: E402

ASSETS = {".css", ".js", ".mjs", ".wasm", ".bin"}
YEAR = "max-age=31536000"
PAUSE = 5  # seconds between two rounds of --settle
AT_ONCE = 8  # requests at a time
BODY = ":sha256"  # beside the headers: the SHA-256 of the body (no header has a name like this)

Judge = Callable[[int, dict[str, str]], str]  # (status, headers) -> the problem, "" when good


def get(url: str) -> tuple[int, dict[str, str]]:
    """(status, lower-case headers and BODY) of URL, redirects followed; (0, {}) when nothing answers."""
    req = urllib.request.Request(url, headers={"Cache-Control": "no-cache", "User-Agent": "labs-pages-check"})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            body = hashlib.sha256(r.read()).hexdigest()
            return r.status, {k.lower(): v for k, v in r.headers.items()} | {BODY: body}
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


def judge_tool_file(want: str, status: int, headers: dict[str, str]) -> str:
    """WANT: the SHA-256 of the deployed file."""
    if status == 200 and headers.get(BODY) != want:
        return "not the file of the tool's release (an older build?)"
    return judge_page(status, headers)


def judge_missing(want: str) -> Judge:
    return lambda status, _headers: "" if status == 404 else f"HTTP {status}, want 404 ({want})"


def addresses(base: str, stage: Path) -> list[tuple[str, Judge]]:
    """Every address to ask, with the judge of its answer."""
    base = base.rstrip("/") + "/"
    out: list[tuple[str, Judge]] = []
    for rel in sorted({p.parent.relative_to(stage).as_posix() for p in stage.rglob("index.html")}):
        out.append((base + ("" if rel == "." else quote(rel) + "/"), judge_page))
    versioned = tool_versions.folders(stage)
    for folder, v in versioned.items():
        for f in sorted(p for p in (stage / folder).rglob("*") if p.is_file()):
            sha256 = hashlib.sha256(f.read_bytes()).hexdigest()
            out.append((f"{base}{quote(f.relative_to(stage).as_posix())}?v={v}", partial(judge_tool_file, sha256)))
    for f in sorted([*(p for p in stage.rglob("*") if p.is_file() and p.suffix in ASSETS), *stage.glob("labs-*.svg")]):
        rel = f.relative_to(stage).as_posix()
        if any(rel.startswith(f"{folder}/") for folder in versioned):
            continue
        out.append((f"{base}{quote(rel)}?v={version(f)}", partial(judge_asset, rel)))
    out.append((base + "_headers", judge_missing("Pages must not serve it")))
    out.append((base + "no-such-file-338.js", judge_missing("the site's 404.html")))
    return out


def ask(todo: list[tuple[str, Judge]]) -> list[tuple[str, Judge, str]]:
    """Asks each address once and prints each answer; the bad ones, with their problem."""
    bad = []
    with ThreadPoolExecutor(AT_ONCE) as pool:
        # map gives the answers in the order of TODO, whichever comes first.
        for (url, judge), answer in zip(todo, pool.map(get, [url for url, _ in todo])):
            problem = judge(*answer)
            print(f"{'FAIL' if problem else 'ok  '} {url}{': ' + problem if problem else ''}", flush=True)
            if problem:
                bad.append((url, judge, problem))
    return bad


def check(base: str, stage: Path, settle: float = 0, clock=time.monotonic, sleep=time.sleep) -> list[str]:
    """The addresses that are bad, and stay bad for SETTLE seconds after the first pass."""
    bad = ask(addresses(base, stage))
    end = clock() + settle
    while bad and clock() + PAUSE <= end:
        print(f"pages_check: {len(bad)} bad answer(s), the deploy may still be spreading; asked again in {PAUSE} s", flush=True)
        sleep(PAUSE)
        bad = ask([(url, judge) for url, judge, _ in bad])
    return [f"{url}: {problem}" for url, _, problem in bad]


def main(argv: list[str]) -> int:
    settle = 0
    if argv[:1] == ["--settle"]:
        if len(argv) < 2 or not re.fullmatch(r"[1-9][0-9]{0,3}", argv[1]):
            print("pages_check: --settle needs whole seconds, 1 to 9999", file=sys.stderr)
            return 2
        settle = int(argv[1])
        argv = argv[2:]
    if len(argv) != 2 or not Path(argv[1]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    bad = check(argv[0], Path(argv[1]), settle)
    for b in bad:
        print(f"pages_check: {b}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
