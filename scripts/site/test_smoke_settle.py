"""Tests of `smoke.py --settle` (CamCraftLabs#338): a deploy that is still spreading is asked again,
and a build that never arrives still fails.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own test. No outside network: a server on 127.0.0.1 plays Cloudflare Pages.
"""

import contextlib
import http.server
import io
import re
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import smoke  # noqa: E402

CI = ROOT / ".github" / "workflows" / "labs-site.yml"
TYPES = {".html": "text/html", ".css": "text/css", ".js": "application/javascript", ".wasm": "application/wasm", ".bin": "application/octet-stream"}


class _Pages(http.server.BaseHTTPRequestHandler):
    """Serves `site`; a path in `old` gets the older build's bytes for that many requests first."""

    site = Path()
    old: dict[str, int] = {}
    asked: list[str] = []

    def do_GET(self):
        rel = self.path.lstrip("/")
        self.asked.append(rel)
        built = smoke.built_file(self.site, rel)
        body = built.read_bytes()
        if self.old.get(rel, 0) > 0:
            self.old[rel] -= 1
            body = b"older build"
        self.send_response(200)
        self.send_header("Content-Type", TYPES[built.suffix])
        self.send_header("Cache-Control", "no-cache" if built.suffix == ".html" else "max-age=31536000, immutable")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class _Time:
    """A clock that only `sleep` moves, so no test waits."""

    def __init__(self):
        self.now = 0.0
        self.slept = 0

    def clock(self) -> float:
        return self.now

    def sleep(self, seconds: float) -> None:
        self.now += seconds
        self.slept += 1


class SettleTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.site = Path(tmp.name)
        (self.site / "t").mkdir()
        for name, text in (("index.html", "page"), ("app.js", "1"), ("style.css", "a{}"), ("t.wasm", "\0asm")):
            (self.site / "t" / name).write_text(text)
        _Pages.site, _Pages.old, _Pages.asked = self.site, {}, []
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Pages)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.base = f"http://127.0.0.1:{server.server_address[1]}/"
        self.time = _Time()

    def settled(self, seconds: int) -> list[str]:
        with contextlib.redirect_stdout(io.StringIO()):
            return smoke.settled(self.base, self.site, ["t"], True, seconds, self.time.clock, self.time.sleep)

    def test_a_clean_deploy_takes_one_pass(self):
        self.assertEqual(self.settled(300), [])
        self.assertEqual(self.time.slept, 0)

    def test_files_of_the_older_build_are_asked_again_until_they_are_new(self):
        # The run of aa6c329d: the index was new, one page and one .wasm were not.
        _Pages.old = {"t/index.html": 1, "t/t.wasm": 2}
        self.assertEqual(self.settled(300), [])
        self.assertEqual(self.time.slept, 2)
        self.assertEqual(_Pages.asked.count("t/app.js"), 3, "each pass asks for every file")

    def test_an_older_style_sheet_or_script_waits_too(self):
        for name in ("t/style.css", "t/app.js"):
            with self.subTest(name=name):
                _Pages.old, self.time = {name: 1}, _Time()
                self.assertEqual(self.settled(300), [])
                self.assertEqual(self.time.slept, 1)

    def test_an_older_part_of_the_design_readers_engine_waits_too(self):
        # CamCraftLabs#430: the parts of one engine must come from one build.
        (self.site / "t" / "engine.0.bin").write_bytes(b"\x1f\x8b")
        _Pages.old = {"t/engine.0.bin": 1}
        self.assertEqual(self.settled(300), [])
        self.assertEqual(self.time.slept, 1)

    def test_a_build_that_never_arrives_fails_after_the_limit(self):
        _Pages.old = {"t/t.wasm": 10_000}
        bad = self.settled(20)
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("t/t.wasm", bad[0])
        self.assertIn("not the built file", bad[0])
        self.assertLessEqual(self.time.now, 20)
        self.assertEqual(self.time.slept, 20 // smoke.PAUSE)

    def run_main(self, *args: str) -> int:
        quiet = io.StringIO()
        with mock.patch.object(sys, "argv", ["smoke.py", *args]), mock.patch.object(smoke, "PAUSE", 0):
            with contextlib.redirect_stdout(quiet), contextlib.redirect_stderr(quiet):
                return smoke.main()

    def test_the_command_line(self):
        rest = (self.base, str(self.site), "t")
        _Pages.old = {"t/t.wasm": 1}
        self.assertEqual(self.run_main("--follow", *rest), 1, "without --settle one bad answer fails at once")
        _Pages.old = {"t/t.wasm": 1}
        self.assertEqual(self.run_main("--follow", "--settle", "60", *rest), 0)
        for wrong in ("0", "-5", "x", "1.5", "99999"):
            with self.subTest(wrong=wrong):
                self.assertEqual(self.run_main("--settle", wrong, *rest), 2)
        self.assertEqual(self.run_main("--settle"), 2)


class WorkflowTests(unittest.TestCase):
    def test_both_smoke_tests_of_the_pages_job_wait_for_the_whole_build(self):
        # On the project's address and on labs.craftydevs.org; each before the checks that need one build.
        job = CI.read_text(encoding="utf-8").partition("\n  pages:\n")[2]
        calls = re.findall(r"smoke\.py (.*)", job)
        self.assertEqual(len(calls), 2, calls)
        for call, base in zip(calls, ("$BASE", "$LABS_URL")):
            with self.subTest(base=base):
                self.assertTrue(call.startswith(f'--follow --settle 300 "{base}" target/pages '), call)


if __name__ == "__main__":
    unittest.main()
