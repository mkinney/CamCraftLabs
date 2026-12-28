"""Tests of the folder for each version of a taken page (tool_versions.py) and of its check after a deploy
(pages_check.py), CamCraftLabs#1530. Synthetic pages; the only server is on 127.0.0.1. How a browser uses them:
tool-update-test.mjs and tool-pages-test.mjs.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import http.server
import re
import sys
import threading
import unittest
from pathlib import Path
from urllib.parse import urljoin

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import pages  # noqa: E402
import pages_check  # noqa: E402
import test_tool_pages as ttp  # noqa: E402
import tool_versions as tv  # noqa: E402

V = ttp.NEW[:12]
HOST = "https://labs.example.org/"
FILES = ttp.files(ttp.NEW)
INDEX = FILES["index.html"]


class Staged(ttp.Case):
    """A whole synthetic site with a taken page (test_tool_pages.py), staged for Pages."""

    build = ttp.Site.build

    def stage(self, content: dict[str, bytes] = FILES) -> Path:
        self.gh.add(ttp.NEW, 0, ttp.pack(content))
        self.site = self.build()
        pages.stage(self.site, self.tmp / "pages")
        return self.tmp / "pages"


class Split(Staged):
    def test_every_file_is_in_the_folder_of_its_version_as_the_release_has_it(self):
        out = self.stage()
        for name, data in FILES.items():
            if name != "index.html":
                self.assertEqual((out / "nc2sc" / V / name).read_bytes(), data, name)
        self.assertEqual({p.name for p in (out / "nc2sc").iterdir()}, {V, "index.html", "labs-source.json", "licences.txt"})
        self.assertEqual(tv.folders(out), {f"nc2sc/{V}": V}, "the stand-in of pdf2sc has none")
        self.assertFalse((self.site / "nc2sc" / V).exists(), "the built site stays as it is")

    def test_each_link_leads_where_it_led(self):
        page = INDEX.replace(b"</main>", b'<a href="send.html">s</a><a href="more/x.html?q#c">m</a><a href="#top">t</a></main>')
        send = INDEX.replace(b"</main>", b'<a href="index.html#a">i</a><a href="#b">b</a></main>')
        deep = send
        for name in (b"app.js", b"style.css", b"licences.txt", b"index.html#a"):
            deep = deep.replace(b'"' + name, b'"../' + name)
        out = self.stage(FILES | {"index.html": page, "send.html": send, "more/x.html": deep})
        for rel, address in (("index.html", ""), ("send.html", "send.html"), ("more/x.html", "more/x.html")):
            at = f"{HOST}nc2sc/{address}"
            old, new = ((s / "nc2sc" / rel).read_text() for s in (self.site, out))
            base = urljoin(at, re.search(r'<base href="([^"]+)">', new).group(1))
            links = [[m.group(3) for m in tv.LINK.finditer(re.sub("<base[^>]*>", "", html))] for html in (old, new)]
            self.assertGreater(len(links[0]), 10)
            for a, b in zip(*links, strict=True):
                want = urljoin(at, a)
                inside = want.removeprefix(f"{HOST}nc2sc/")
                if (out / "nc2sc" / V / re.sub(r"[?#].*", "", inside)).is_file():
                    want = f"{HOST}nc2sc/{V}/{inside}"
                with self.subTest(page=rel, link=a):
                    self.assertEqual(urljoin(base, b), want)

    def test_the_policy_changes_for_the_base_only(self):
        self.assertEqual(tv.allow_base("default-src 'none'; base-uri 'none'"), "default-src 'none'; base-uri 'self'")
        self.assertEqual(tv.allow_base("default-src 'none'"), "default-src 'none'")

    def test_a_page_that_cannot_have_a_base_is_refused(self):
        good = INDEX.decode()
        for html, why in ((good.replace("<title>", '<base href="x/"><title>'), "of its own"),
                          (good.replace("<meta charset", '<link href="style.css"><meta charset'), "before the policy")):
            with self.subTest(why), self.assertRaisesRegex(tv.ToolVersionError, why):
                tv.rebase(html, "index.html", V, {"style.css", "app.js"})

    def test_such_a_page_is_not_taken_and_the_one_before_it_is(self):
        page = INDEX.replace(b"<title>", b'<base href="licences.txt"><title>')
        self.gh.add(ttp.NEW, 0, ttp.pack(FILES | {"index.html": page}))
        self.gh.add(ttp.OLD, 1)
        self.assertEqual(self.newest(), ttp.OLD)


class AfterTheDeploy(Staged):
    def test_an_old_file_or_a_kept_one_at_the_new_address_is_found(self):
        out = self.stage()
        answer = {"cache": "no-cache", "old": ""}

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                f = out / self.path.partition("?")[0].lstrip("/")
                body = b"export const old = 1;\n" if f.name == answer["old"] else f.read_bytes()
                self.send_response(200)
                self.send_header("Cache-Control", answer["cache"])
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        base = f"http://127.0.0.1:{server.server_address[1]}/"
        todo = [(url, judge) for url, judge in pages_check.addresses(base, out) if f"/nc2sc/{V}/" in url]
        names = sorted(url.removeprefix(f"{base}nc2sc/{V}/") for url, _ in todo)
        self.assertEqual(names, sorted(f"{n}?v={V}" for n in FILES if n != "index.html"), "as the page names them, each once")
        self.assertEqual(pages_check.ask(todo), [])
        answer["old"] = "b.js"
        ((url, _, why),) = pages_check.ask(todo)
        self.assertIn("/b.js?v=", url)
        self.assertIn("not the file of the tool's release", why)
        answer.update(old="", cache="public, max-age=31536000, immutable")
        self.assertEqual(len(pages_check.ask(todo)), len(todo))


if __name__ == "__main__":
    unittest.main()
