"""Checks of the move of the Labs site to its own name (CamCraftLabs#338).

Provenance: our own script, Python's urllib.

    python3 -I scripts/site/redirect_check.py moved [--retry SECONDS] OLD_BASE NEW_BASE PATH...
        Each OLD_BASE + PATH answers 301 with Location NEW_BASE + PATH (the redirect is not followed).
        With --retry, a failed pass is checked once more after SECONDS, and only the second pass
        counts: a brief 5xx or network error does not start the way back (review of PR #406).
        Exit 3 when no address gave a wrong HTTP answer but some gave no answer at all (a timeout):
        that says nothing about the redirect, so labs-site.yml leaves it up (CamCraftLabs#1301).
    python3 -I scripts/site/redirect_check.py live NEW_BASE PATH...
        Each NEW_BASE + PATH answers 200 (redirects followed): the new site serves the page. The
        DreamHost redirect is uploaded only after this passes, so no old address ever points to a
        name that does not answer yet.
    python3 -I scripts/site/redirect_check.py restored OLD_BASE PATH...
        Each OLD_BASE + PATH answers 200 itself (no redirect): after the way back from a failed
        redirect (deploy.sh item cache-rules), the old host serves its pages again.
    python3 -I scripts/site/redirect_check.py paths SITE_DIR
        The paths to check for a built site: the index, each tool folder and each examples folder.

PATH is relative to the base ("." is the base itself, "machinability/" a tool). Every bad answer is
listed; exit 1 if there is one (3: see moved), exit 2 on bad arguments.
"""

import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

TIMEOUT = 30
NO_ANSWER = 3  # the exit code of `moved` when the old host did not answer; labs-site.yml reads it


class NoAnswer(str):
    """A line of the list of bad answers for an address that gave no HTTP answer."""


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def answer(url: str, follow: bool) -> tuple[int, str]:
    """(HTTP status, Location) of URL; status 0 and the error text when nothing answers."""
    handlers = [] if follow else [_NoRedirect()]
    req = urllib.request.Request(url, headers={"Cache-Control": "no-cache", "User-Agent": "labs-redirect-check"})
    try:
        r = urllib.request.build_opener(*handlers).open(req, timeout=TIMEOUT)
        r.close()
        return r.status, r.headers.get("Location", "")
    except urllib.error.HTTPError as e:
        location = e.headers.get("Location", "") if e.headers else ""
        e.close()
        return e.code, location
    except (urllib.error.URLError, OSError) as e:
        return 0, str(getattr(e, "reason", e))


def _base(url: str) -> str:
    return url.rstrip("/") + "/"


def _rel(path: str) -> str:
    """A PATH argument: "." is the base itself (an empty argument is lost in a shell list)."""
    return "" if path == "." else path


def moved(old: str, new: str, paths: list[str]) -> list[str]:
    bad = []
    for p in map(_rel, paths):
        url, want = _base(old) + p, _base(new) + p
        status, location = answer(url, follow=False)
        ok = status == 301 and location == want
        if not ok:
            line = f"{url}: HTTP {status} to '{location}', want 301 to {want}"
            bad.append(line if status else NoAnswer(f"{url}: no answer ({location}), want 301 to {want}"))
        print(f"{'ok  ' if ok else 'FAIL'} {status} {url} -> {location or '-'}")
    return bad


def moved_retry(old: str, new: str, paths: list[str], wait: float, sleep=time.sleep) -> list[str]:
    """moved(), and once more after WAIT seconds if it failed; the second pass decides. An
    address that gives no answer in that pass keeps its wrong answer of the first: the last one known."""
    bad = moved(old, new, paths)
    if bad and wait > 0:
        print(f"{len(bad)} bad answer(s); checking again in {wait:g} s", file=sys.stderr)
        sleep(wait)
        wrong = {b.split(": ")[0]: b for b in bad if not isinstance(b, NoAnswer)}
        bad = [wrong.get(b.split(": ")[0], b) if isinstance(b, NoAnswer) else b for b in moved(old, new, paths)]
    return bad


def silent(bad: list[str]) -> bool:
    """Something is bad, and each bad line is an address that gave no answer."""
    return bool(bad) and all(isinstance(b, NoAnswer) for b in bad)


def live(new: str, paths: list[str], follow: bool = True) -> list[str]:
    bad = []
    for p in map(_rel, paths):
        url = _base(new) + p
        status, location = answer(url, follow=follow)
        if status != 200:
            to = f" to '{location}'" if location else ""
            bad.append(f"{url}: HTTP {status}{to}, want 200{'' if follow else ' with no redirect'}")
        print(f"{'ok  ' if status == 200 else 'FAIL'} {status} {url}")
    return bad


def paths(site: Path) -> list[str]:
    """The index ("."), every folder with an index.html (tools, examples), sorted."""
    out = {"."}
    for page in site.rglob("index.html"):
        rel = page.parent.relative_to(site).as_posix()
        if rel != ".":
            out.add(rel + "/")
    return sorted(out)


def main(argv: list[str]) -> int:
    cmd = argv[0] if argv else ""
    if cmd == "paths" and len(argv) == 2:
        print("\n".join(paths(Path(argv[1]))))
        return 0
    wait = 0.0
    if cmd == "moved" and len(argv) >= 3 and argv[1] == "--retry":
        try:
            wait = float(argv[2])
        except ValueError:
            wait = -1.0
        if not 1 <= wait <= 600:
            print(f"redirect: --retry wants seconds from 1 to 600, not '{argv[2]}'", file=sys.stderr)
            return 2
        argv = [cmd, *argv[3:]]
    if cmd == "moved" and len(argv) >= 4:
        bad = moved_retry(argv[1], argv[2], argv[3:], wait)
    elif cmd == "live" and len(argv) >= 3:
        bad = live(argv[1], argv[2:])
    elif cmd == "restored" and len(argv) >= 3:
        bad = live(argv[1], argv[2:], follow=False)
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for b in bad:
        print(f"redirect: {b}", file=sys.stderr)
    if silent(bad):
        print("redirect: no wrong answer, only missing ones: this says nothing about the redirect", file=sys.stderr)
        return NO_ANSWER
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
