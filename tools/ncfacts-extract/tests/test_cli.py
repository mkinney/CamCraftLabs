"""Tests: the ncfacts-extract CLI end to end against a fake OpenAI-compatible HTTP server. Provenance: our own tests."""

from __future__ import annotations

import contextlib
import io
import json
import os
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from unittest import mock

from ncfacts_extract import adapter, cli, intake
from ncfacts_extract.backend import BackendError, OpenAICompatible, from_env
from tests.helpers import EXTRACT_ANSWERS, HAVE_POPPLER, make_pdf, page_of

KEY = "test-key-Xy7Xy7Xy7"


class FakeServer(BaseHTTPRequestHandler):
    seen: list = []

    def log_message(self, *a):  # keep test output clean
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        FakeServer.seen.append((self.path, self.headers.get("Authorization"), body["model"]))
        if body["model"] == "broken":
            self.send_response(500)
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        system, user = body["messages"][0]["content"], body["messages"][1]["content"]
        if "return the facts it states" in system:
            content = json.dumps({"facts": EXTRACT_ANSWERS.get(page_of(user), [])})
        elif "Facts:\n" not in user:
            content = "{}"
        else:
            listing = json.loads(user.split("Facts:\n", 1)[1].split("\n\n", 1)[0])
            content = json.dumps({"checks": [{"id": f["id"], "verdict": "yes"} for f in listing]})
        data = json.dumps({"choices": [{"message": {"role": "assistant", "content": content}}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def start_server() -> tuple[ThreadingHTTPServer, str]:
    """A fake OpenAI-compatible server on a free port, and its /v1 URL."""
    srv = ThreadingHTTPServer(("127.0.0.1", 0), FakeServer)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, f"http://127.0.0.1:{srv.server_address[1]}/v1"


def run_cli(*args) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = cli.main(list(args))
    return code, out.getvalue(), err.getvalue()


class TestCli(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srv, cls.url = start_server()

    @classmethod
    def tearDownClass(cls):
        cls.srv.shutdown()
        cls.srv.server_close()

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.d = self.tmp.name
        FakeServer.seen = []
        env = {"NCFACTS_EXTRACT_LOCAL_BASE_URL": self.url, "NCFACTS_EXTRACT_LOCAL_MODEL": "small-local",
               "NCFACTS_EXTRACT_API_BASE_URL": self.url, "NCFACTS_EXTRACT_API_MODEL": "big-hosted", "NCFACTS_EXTRACT_API_API_KEY": KEY,
               "NCFACTS_EXTRACT_BAD_BASE_URL": self.url, "NCFACTS_EXTRACT_BAD_MODEL": "broken"}
        for p in (mock.patch.dict(os.environ, env), mock.patch("ncfacts_extract.backend.time.sleep")):
            p.start()
            self.addCleanup(p.stop)

    def intake_folder(self) -> str:
        """A hand-made intake folder (no PDF tools needed) with one page of text."""
        work = os.path.join(self.d, "work")
        os.makedirs(os.path.join(work, "pages"))
        with open(os.path.join(work, intake.INTAKE_FILE), "w", encoding="utf-8") as f:
            json.dump({"control": "demo-1", "pages": 1}, f)
        with open(intake.page_path(work, 1), "w", encoding="utf-8") as f:
            f.write("G83 is the peck drilling cycle in modal group 09.\n")
        return work

    def test_extract_every_page_failed_exits_2(self):
        work, out = self.intake_folder(), os.path.join(self.d, "x.facts.jsonl")
        code, _, err = run_cli("extract", work, "--backend", "bad", "--out", out)
        self.assertEqual(code, 2, err)
        self.assertIn("every page failed", err)
        self.assertIn("HTTP 500", err)
        self.assertFalse(os.path.exists(out))

    def test_verify_backend_http_500_writes_nothing(self):
        work, facts = self.intake_folder(), os.path.join(self.d, "x.facts.jsonl")
        code, _, err = run_cli("extract", work, "--backend", "local", "--out", facts)
        self.assertEqual(code, 0, err)
        out = os.path.join(self.d, "x.verified.jsonl")
        code, _, err = run_cli("verify", facts, "--work", work, "--backend", "bad", "--out", out)
        self.assertEqual(code, 2, err)
        self.assertIn("nothing passed and some facts could not be checked", err)
        self.assertFalse(os.path.exists(out))  # fail closed: no unverified fact leaves verify

    def test_backend_sends_key_only_as_header(self):
        b = from_env("api")
        self.assertEqual(b.ident, "big-hosted@api")
        self.assertNotIn(KEY, repr(b))
        b.complete("sys", "Page 1:\nx")
        self.assertEqual(FakeServer.seen[-1], ("/v1/chat/completions", f"Bearer {KEY}", "big-hosted"))
        from_env("local").complete("sys", "x")
        self.assertIsNone(FakeServer.seen[-1][1])  # no key set: no Authorization header

    def test_backend_missing_env(self):
        with self.assertRaises(BackendError):
            from_env("nothere")
        code, _, err = run_cli("verify", "x.jsonl", "--work", self.d, "--backend", "nothere")
        self.assertEqual(code, 2)

    def test_backend_unreachable(self):
        b = OpenAICompatible("dead", "http://127.0.0.1:9/v1", "m", retries=1, timeout=2)
        with self.assertRaises(BackendError):
            b.complete("s", "u")

    @unittest.skipUnless(HAVE_POPPLER, "needs pdftotext and pdfinfo (poppler)")
    def test_end_to_end(self):
        pdf, work = os.path.join(self.d, "demo.pdf"), os.path.join(self.d, "work")
        make_pdf(pdf)
        facts = os.path.join(self.d, "demo-1.facts.jsonl")
        code, _, err = run_cli("extract", pdf, "--control", "demo-1", "--doc", "DEMO-1 notes", "--work", work,
                               "--ocr", "never", "--backend", "local", "--out", facts)
        self.assertEqual(code, 0, err)
        self.assertEqual(len(list(adapter.read_draft(facts))), 7)  # extract writes a local draft

        code, _, err = run_cli("verify", facts, "--work", work, "--backend", "local")
        self.assertEqual(code, 2)  # same model as the extractor
        self.assertIn("same model", err)

        cwd = os.getcwd()
        os.chdir(self.d)  # the default output name is relative to the working directory
        try:
            code, _, err = run_cli("verify", facts, "--work", work, "--backend", "api")
        finally:
            os.chdir(cwd)
        self.assertEqual(code, 0, err)
        verified = os.path.join(self.d, "demo-1.jsonl")  # the default name the loader wants
        self.assertTrue(os.path.exists(verified), err)
        got = list(adapter.read_jsonl(verified))  # an ncfacts v0 file: the shareable record
        self.assertEqual(len(got), 7)
        self.assertTrue(all(f.verified == "yes" and f.extractor == "small-local@local" and f.doc == "DEMO-1 notes"
                            for f in got))

        clean = os.path.join(self.d, "clean.jsonl")
        code, out, err = run_cli("audit", verified, "--work", work, "--strict", "--pass-out", clean)
        self.assertEqual((code, out), (0, ""), err)
        with open(clean, encoding="utf-8") as f:
            text = f.read()
        self.assertNotIn(self.d, text)  # no local path in the output
        self.assertNotIn(self.url, text)  # no server address in the output
        self.assertNotIn(KEY, text)
        self.assertNotIn("peck drilling cycle in modal group", text)  # no page text in the output

    def test_audit_exit_code_on_findings(self):
        from ncfacts_extract.facts import Fact
        p = os.path.join(self.d, "f.jsonl")
        adapter.write_draft(p, [Fact(control="demo-1", subject="G65", predicate="note", object="x", page=1,
                                     note="run the Renishaw macro")])
        code, out, err = run_cli("audit", p)
        self.assertEqual(code, 1)
        self.assertEqual(json.loads(out.splitlines()[0])["check"], "cleanroom")
        self.assertIn("wording check NOT run", err)
        code, _, _ = run_cli("audit", p, "--strict")
        self.assertEqual(code, 1)

    def test_bad_control_id(self):
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            cli.main(["intake", "x.pdf", "--control", "Bad/Id"])


if __name__ == "__main__":
    unittest.main()
