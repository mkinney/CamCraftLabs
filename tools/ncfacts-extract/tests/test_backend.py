"""Tests: the HTTP backend never sends its key to a second host, and fails cleanly. Provenance: our own tests."""

from __future__ import annotations

import json
import subprocess
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from unittest import mock

from ncfacts_extract import pdftext
from ncfacts_extract.backend import BackendError, OpenAICompatible

KEY = "test-key-Rd1Rd1Rd1"


def answer(content: str) -> bytes:
    return json.dumps({"choices": [{"message": {"role": "assistant", "content": content}}]}).encode()


class Other(BaseHTTPRequestHandler):
    """Server B: the host a redirect points to. Records every request it gets."""
    seen: list = []

    def log_message(self, *a):
        pass

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", "0")))
        Other.seen.append(self.headers.get("Authorization"))
        data = answer("from the other host")
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


class First(BaseHTTPRequestHandler):
    """Server A: redirects (/redirect/<code>) or sends a cut-off body (/short)."""
    target = ""

    def log_message(self, *a):
        pass

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", "0")))
        if self.path.startswith("/redirect/"):
            self.send_response(int(self.path.split("/")[2]))
            self.send_header("Location", First.target)
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        data = answer("cut off")
        self.send_response(200)
        self.send_header("Content-Length", str(len(data) + 100))  # promises more than it sends
        self.end_headers()
        self.wfile.write(data)


def serve(handler) -> ThreadingHTTPServer:
    srv = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv


class TestBackendHttp(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.a, cls.b = serve(First), serve(Other)
        cls.a_url = f"http://127.0.0.1:{cls.a.server_address[1]}"
        # "localhost" for B: a different host name than A's, as a real redirect to another host would be.
        First.target = f"http://localhost:{cls.b.server_address[1]}/v1/chat/completions"

    @classmethod
    def tearDownClass(cls):
        for s in (cls.a, cls.b):
            s.shutdown()
            s.server_close()

    def setUp(self):
        Other.seen = []
        p = mock.patch("ncfacts_extract.backend.time.sleep")  # no waiting between retries
        p.start()
        self.addCleanup(p.stop)

    def test_redirect_refused_and_key_not_sent(self):
        for code in (301, 302, 303, 307, 308):
            b = OpenAICompatible("api", f"{self.a_url}/redirect/{code}", "m", api_key=KEY)
            with self.assertRaises(BackendError) as cm:
                b.complete("s", "u")
            self.assertIn(f"HTTP {code}, redirect refused", str(cm.exception))
            self.assertNotIn(KEY, str(cm.exception))
        self.assertEqual(Other.seen, [])  # server B never got a request, so never the key nor a chance to answer

    def test_second_server_works_directly(self):  # the test's server B is reachable: the test above is real
        b = OpenAICompatible("api", First.target.rsplit("/chat/completions", 1)[0], "m", api_key=KEY)
        self.assertEqual(b.complete("s", "u"), "from the other host")
        self.assertEqual(Other.seen, [f"Bearer {KEY}"])

    def test_incomplete_body_is_a_backend_error(self):
        b = OpenAICompatible("api", f"{self.a_url}/short", "m", retries=1)
        with self.assertRaises(BackendError) as cm:
            b.complete("s", "u")
        self.assertIn("IncompleteRead", str(cm.exception))


class TestBackendSettings(unittest.TestCase):
    def test_key_over_plain_http_only_to_loopback(self):
        for url in ("http://models.example.org/v1", "http://192.0.2.7:8080/v1"):
            with self.assertRaises(BackendError):
                OpenAICompatible("api", url, "m", api_key=KEY)
            OpenAICompatible("local", url, "m")  # no key: allowed
        for url in ("https://models.example.org/v1", "http://127.0.0.1:8080/v1", "http://localhost:8080/v1",
                    "http://[::1]:8080/v1"):
            OpenAICompatible("api", url, "m", api_key=KEY)

    def test_bad_base_url(self):
        for url in ("file:///etc/passwd", "models.example.org/v1", "http:///v1"):
            with self.assertRaises(BackendError):
                OpenAICompatible("api", url, "m")


class TestToolVersions(unittest.TestCase):
    def test_timeout_is_reported_not_raised(self):
        with mock.patch("ncfacts_extract.pdftext.have", return_value=True), \
                mock.patch("ncfacts_extract.pdftext.subprocess.run", side_effect=subprocess.TimeoutExpired("x", 30)):
            self.assertEqual(set(pdftext.tool_versions().values()), {"unknown"})


if __name__ == "__main__":
    unittest.main()
