"""Tests of the header check of the Labs site on Cloudflare Pages (pages_check.py, CamCraftLabs#338,
#1197 and #1276).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No outside network: the check talks to a server on 127.0.0.1.
"""

import http.server
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pages  # noqa: E402
import pages_check  # noqa: E402
from test_site import write_site  # noqa: E402


class _Pages(http.server.BaseHTTPRequestHandler):
    """Answers like Pages with the _headers rules; `broken` names what to get wrong."""

    stage = Path()
    broken = ""
    late: dict[str, int] = {}  # path -> how many more times it answers 404, as from the older build
    asked: list[str] = []

    def do_GET(self):
        path = self.path.partition("?")[0]
        self.asked.append(path)
        if self.late.get(path, 0) > 0:
            self.late[path] -= 1
            self.send_response(404)
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        rel = path.lstrip("/")
        f = self.stage / rel / "index.html" if path.endswith("/") else self.stage / rel
        status = 200
        if (rel == "_headers" and self.broken != "headers-served") or not f.is_file():
            # Pages serves its 404.html; the broken "spa" case falls back to the root index.html.
            f, status = (self.stage / "index.html", 200) if self.broken == "spa" else (self.stage / "404.html", 404)
        body = f.read_bytes()
        self.send_response(status)
        suffix = Path(path).suffix
        cc = "no-cache"
        if suffix in pages_check.ASSETS and self.broken != "asset-no-year":
            cc = "public, max-age=31536000, immutable"
        if path.endswith("/") and self.broken == "page-cached":
            cc = "public, max-age=31536000, immutable"
        self.send_header("Cache-Control", cc)
        ctype = "application/wasm" if suffix == ".wasm" and self.broken != "wasm-type" else "application/octet-stream"
        self.send_header("Content-Type", "text/html" if path.endswith("/") else ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class PagesCheckTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        tmp = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        (tmp / "site").mkdir()
        write_site(tmp / "site")
        (tmp / "site" / "status" / "app.wasm").write_bytes(b"\0asm")
        (tmp / "site" / "status" / "engine.0.bin").write_bytes(b"\x1f\x8b")
        self.stage = tmp / "pages"
        pages.stage(tmp / "site", self.stage)
        _Pages.stage = self.stage
        _Pages.broken = ""
        _Pages.late = {}
        _Pages.asked = []
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Pages)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}/"

    def test_the_rules_of_pages_headers_pass(self):
        self.assertEqual(pages_check.check(self.base, self.stage), [])

    def test_each_wrong_answer_fails(self):
        for broken, word in (
            ("page-cached", "want no-cache"),
            ("asset-no-year", "max-age=31536000"),
            ("wasm-type", "application/wasm"),
            ("headers-served", "_headers"),
            ("spa", "no-such-file"),
        ):
            with self.subTest(broken=broken):
                _Pages.broken = broken
                bad = pages_check.check(self.base, self.stage)
                self.assertTrue(bad, broken)
                self.assertTrue(any(word in b for b in bad), bad)

    def settled(self, seconds: float) -> tuple[list[str], float]:
        """(bad answers, seconds slept) of a check with --settle SECONDS on a clock of its own."""
        now = [0.0]

        def sleep(s: float) -> None:
            now[0] += s

        return pages_check.check(self.base, self.stage, seconds, clock=lambda: now[0], sleep=sleep), now[0]

    def test_a_late_answer_passes_with_settle_and_only_it_is_asked_again(self):
        # CamCraftLabs#1197: one 404 among 1,700 addresses, good a moment later, made main red.
        _Pages.late = {"/status/": 2, "/site.css": 1}
        bad, slept = self.settled(300)
        self.assertEqual((bad, slept), ([], 2 * pages_check.PAUSE))
        count = {path: _Pages.asked.count(path) for path in set(_Pages.asked)}
        self.assertEqual((count.pop("/status/"), count.pop("/site.css")), (3, 2))
        self.assertEqual(set(count.values()), {1}, count)

    def test_without_settle_a_late_answer_fails(self):
        _Pages.late = {"/status/": 1}
        self.assertEqual(self.settled(0), ([f"{self.base}status/: HTTP 404, want 200"], 0))

    def test_an_answer_that_stays_bad_fails_when_the_time_is_over(self):
        _Pages.late = {"/status/": 10**6}
        self.assertEqual(self.settled(20), ([f"{self.base}status/: HTTP 404, want 200"], 20))
        for broken in ("page-cached", "asset-no-year", "wasm-type", "headers-served", "spa"):
            with self.subTest(broken=broken):
                _Pages.late, _Pages.broken = {}, broken
                self.assertTrue(self.settled(20)[0])

    def test_addresses_are_asked_at_the_same_time_and_listed_in_order(self):
        # CamCraftLabs#1276. No answer comes before AT_ONCE requests wait together: one request
        # after the other breaks the barrier. In each group the first address answers last.
        n = pages_check.AT_ONCE
        together = threading.Barrier(n, timeout=10)

        def get(url: str) -> tuple[int, dict[str, str]]:
            together.wait()
            time.sleep((n - int(url) % n) * 0.01)
            return (404 if int(url) % 2 else 200), {"cache-control": "no-cache"}

        with mock.patch.object(pages_check, "get", get):
            bad = pages_check.ask([(str(i), pages_check.judge_page) for i in range(2 * n)])
        self.assertEqual([url for url, _, _ in bad], [str(i) for i in range(1, 2 * n, 2)])

    def test_arguments(self):
        stage = str(self.stage)
        self.assertEqual(pages_check.main([self.base, stage]), 0)
        self.assertEqual(pages_check.main(["--settle", "300", self.base, stage]), 0)
        for args in (["--settle"], ["--settle", "0", self.base, stage], ["--settle", "x", self.base, stage],
                     ["--settle", "5", self.base], [self.base, stage + "/none"]):
            with self.subTest(args=args):
                self.assertEqual(pages_check.main(args), 2)

    def test_judges(self):
        self.assertEqual(pages_check.judge_page(200, {"cache-control": "no-cache"}), "")
        self.assertIn("HTTP 404", pages_check.judge_page(404, {}))
        self.assertIn("no-cache", pages_check.judge_asset("a.js", 200, {"cache-control": "no-cache, max-age=31536000, immutable"}))
        self.assertEqual(pages_check.judge_asset("a.js", 200, {"cache-control": "public, max-age=31536000, immutable"}), "")


if __name__ == "__main__":
    unittest.main()
