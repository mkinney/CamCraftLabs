"""Tests of the deploy workflow and its two helper scripts (CamCraftLabs#89).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No outside network: the smoke test talks to a server on 127.0.0.1. The rrsync mode of deploy.sh is
tested in test_deploy.py.
"""

import http.server
import re
import shutil
import sys
import tempfile
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import items as it  # noqa: E402
import smoke  # noqa: E402
import sitelib as sl  # noqa: E402
from test_site import write_site  # noqa: E402

WORKFLOW = ROOT / ".github" / "workflows" / "labs-site.yml"


class WorkflowTests(unittest.TestCase):
    """The text of labs-site.yml holds the safety rules of the issue."""

    def setUp(self):
        self.text = WORKFLOW.read_text(encoding="utf-8")
        self.code = "\n".join(
            line for line in self.text.splitlines() if not line.lstrip().startswith("#")
        )

    def test_never_runs_on_pull_request(self):
        self.assertNotIn("pull_request", self.code.replace("pull-requests", ""))
        self.assertIn("workflow_dispatch", self.code)
        self.assertRegex(self.code, r"(?m)^  push:\n    branches: \[main\]")
        self.assertNotIn("schedule", self.code)

    def test_permissions_are_read_only(self):
        self.assertRegex(self.code, r"(?m)^permissions:\n  contents: read\n")
        perms = re.findall(r"(?m)^\s+([a-z-]+): (read|write|none)\b", self.code)
        self.assertTrue(perms)
        for name, level in perms:
            self.assertEqual(level, "read", name)

    def test_every_action_is_pinned_by_commit_sha(self):
        uses = re.findall(r"(?m)^\s*- uses: (\S+)", self.code)
        self.assertTrue(uses)
        # The actions of this repository (CamCraftLabs#430, #860): the actions that they use are pinned too.
        local = [u for u in uses if u.startswith("./")]
        self.assertEqual(local, ["./.github/actions/design-reader", "./.github/actions/rust-cache"])
        inner = []
        for name in local:
            action = (ROOT / name / "action.yml").read_text(encoding="utf-8")
            inner += re.findall(r"(?m)^\s*(?:- )?uses: (\S+)", action)
            self.assertNotIn("secrets.", action)
        self.assertEqual(len(inner), 3)  # the design reader's two, the cache action's one
        for u in [u for u in uses if u not in local] + inner:
            self.assertRegex(u, r"^[\w.-]+/[\w./-]+@[0-9a-f]{40}$", u)

    def test_job_uses_the_environment_and_only_main(self):
        self.assertIn("environment: labs-site", self.code)
        self.assertIn("github.ref == 'refs/heads/main'", self.code)

    def test_secrets_are_the_ones_the_owner_makes_and_no_path_secret(self):
        names = set(re.findall(r"secrets\.([A-Z_]+)", self.code))
        # The DreamHost key trio, and the two Cloudflare secrets of the `pages` job
        # (CamCraftLabs#338, #759, #860): scripts/workflows/pr_secrets.py holds their guard.
        self.assertEqual(names, {"DEPLOY_KEY", "KNOWN_HOSTS", "DEPLOY_HOST",
                                 "CLOUDFLARE_API_TOKEN", "CLOUDFLARE_ACCOUNT_ID"})
        self.assertNotIn("DEPLOY_PATH", self.text)
        # The one variable is the owner's switch to the redirect (CamCraftLabs#338, test_redirect.py).
        self.assertEqual(set(re.findall(r"vars\.([A-Z_]+)", self.code)), {"LABS_PAGES_REDIRECT"})

    def test_secrets_and_inputs_reach_the_shell_only_through_env(self):
        for block in re.findall(r"(?ms)^\s+run: (?:\|\n(.*?)(?=^\s+- |\Z)|(.*?)$)", self.code):
            run = block[0] or block[1]
            self.assertNotIn("${{", run)

    def test_deploy_sends_every_asset_before_any_page(self):
        # CamCraftLabs#329: the outer loop is the part, assets first; the inner loop the items.
        m = re.search(r"for part in (\w+) (\w+); do\n\s+for item in \$ITEMS; do\n(.*?)\n\s+done\n\s+done", self.code, re.S)
        self.assertTrue(m, "the deploy loops over the parts, then the items")
        self.assertEqual(m.group(1, 2), ("assets", "pages"))
        self.assertIn('SITE_DEPLOY_PART=$part sh scripts/site/deploy.sh --rrsync "$DEPLOY_HOST:" "$item"', m.group(3))

    def test_deploy_uses_rrsync_mode_and_never_delete(self):
        self.assertIn('deploy.sh --rrsync "$DEPLOY_HOST:"', self.code)
        for word in ("--delete", "--del ", "--remove-source", "set -x"):
            self.assertNotIn(word, self.code)

    def test_ssh_checks_the_host_key(self):
        self.assertIn("StrictHostKeyChecking=yes", self.code)
        self.assertNotIn("StrictHostKeyChecking=no", self.code)
        self.assertIn("umask 077", self.code)

    def test_build_remaps_paths_and_the_steps_run_in_order(self):
        self.assertIn("--remap-path-prefix", self.code)
        self.assertIn("wasm32-unknown-unknown", self.code)
        order = [
            "./.github/actions/design-reader",
            "scripts/site/build.sh",
            "scripts/site/check_site.py",
            "scripts/site/items.py",
            "scripts/site/deploy.sh",
            "scripts/site/smoke.py",
        ]
        at = [self.code.index(s) for s in order]
        self.assertEqual(at, sorted(at))

    def test_the_live_page_is_checked_in_one_browser_profile_around_the_deploy(self):
        # CamCraftLabs#329: a snapshot of the old page before the deploy (never fails), then after the
        # smoke test a normal load in the same profile must show this build and a working toggle.
        before = self.code.index("live-test.mjs before")
        after = self.code.index("live-test.mjs after")
        self.assertLess(self.code.index("scripts/site/items.py"), before)
        self.assertLess(before, self.code.index("scripts/site/deploy.sh"))
        self.assertLess(self.code.index("scripts/site/smoke.py"), after)
        profile = '--profile "$RUNNER_TEMP/live-profile"'
        line_before = self.code[before:self.code.index("\n", before)]
        line_after = self.code[after:self.code.index("\n", after)]
        self.assertIn(profile, line_before)
        self.assertTrue(line_before.rstrip(" ;").endswith("|| true"), line_before)
        self.assertIn(profile, line_after)
        self.assertIn('--commit "$GITHUB_SHA"', line_after)
        self.assertNotIn("|| true", line_after)
        self.assertIn('"${SITE_URL}machinability/"', line_after)

    def test_no_server_host_user_or_path_in_the_repo_files_of_this_change(self):
        text = self.text + (ROOT / "docs" / "site-deploy.md").read_text(encoding="utf-8")
        # user@host.tld; an npm version pin such as `wrangler@4.173.1` is not an address.
        self.assertNotRegex(text, r"[\w.-]+@[\w-]+\.[A-Za-z]{2,}")
        self.assertNotRegex(text, r"/Users/|/home/(?!runner)")


class ItemsTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.site = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        for tool in it.web_tools():
            (self.site / tool).mkdir()
            (self.site / tool / "index.html").write_text("x")

    def test_all_web_tools_then_the_index_last(self):
        got = it.items(self.site)
        self.assertEqual(got[-1], "index")
        self.assertEqual(got[:-1], it.web_tools())
        self.assertIn("nclint-web", got)
        self.assertLess(got.index("support"), got.index("index"))

    def test_one_tool(self):
        # CamCraftLabs#329: the index item (site.css, .htaccess) goes with it; its pages name site.css.
        self.assertEqual(it.items(self.site, "nclint-web"), ["nclint-web", "index"])

    def test_bad_tools_are_refused(self):
        for tool in ("nc-lint", "../x", "index", "nclint-web/", "nope", "NCLINT-WEB"):
            with self.subTest(tool=tool), self.assertRaises(ValueError):
                it.items(self.site, tool)

    def test_a_web_tool_without_a_built_page_fails(self):
        shutil.rmtree(self.site / "support")
        with self.assertRaises(ValueError):
            it.items(self.site)
        with self.assertRaises(ValueError):
            it.items(self.site, "support")


class _Handler(http.server.BaseHTTPRequestHandler):
    types = {}  # path -> content type; a path that is missing answers 404
    bodies = {}  # path -> body; any other path answers its file of `site` (a folder: its index.html)
    site = Path()
    cache = {}  # path -> Cache-Control; a page (a folder or .html) gets "no-cache" unless named here
    no_cache = []  # the paths asked for with "Cache-Control: no-cache"

    def do_GET(self):
        ctype = self.types.get(self.path)
        if ctype is None:
            self.send_response(404)
            self.end_headers()
            return
        if self.headers.get("Cache-Control") == "no-cache":
            self.no_cache.append(self.path)
        body = self.bodies.get(self.path)
        if body is None:
            rel = self.path.removeprefix("/labs/")
            body = smoke.built_file(self.site, rel).read_bytes()
        page = self.path.endswith("/") or self.path.endswith(".html")
        cache = self.cache.get(self.path, "no-cache" if page else "max-age=2592000")
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        if cache:
            self.send_header("Cache-Control", cache)
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class SmokeTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.site = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        write_site(self.site)
        (self.site / "nclint-web" / "nclint_web.wasm").write_bytes(b"\0asm")
        (self.site / "nclint-web" / "app.js").write_text("1")
        self.types = {
            "/labs/": "text/html",
            "/labs/index.html": "text/html; charset=utf-8",
            "/labs/site.css": "text/css",
            "/labs/nclint-web/": "text/html",
            "/labs/nclint-web/index.html": "text/html",
            "/labs/nclint-web/nclint_web.wasm": "application/wasm",
            "/labs/nclint-web/app.js": "text/javascript",
        }
        _Handler.types = self.types
        _Handler.bodies = {}
        _Handler.site = self.site
        _Handler.cache = {}
        _Handler.no_cache = []
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}/labs/"

    def test_all_good(self):
        self.assertEqual(smoke.check(self.base, self.site, ["nclint-web", "index"]), [])

    def test_wrong_content_type_for_wasm_fails(self):
        self.types["/labs/nclint-web/nclint_web.wasm"] = "application/octet-stream"
        bad = smoke.check(self.base, self.site, ["nclint-web"])
        self.assertEqual(len(bad), 1)
        self.assertIn("nclint_web.wasm", bad[0])

    def test_wasm_of_another_build_fails(self):
        # CamCraftLabs#328: the server (or a cache) gives an older module than the built one.
        _Handler.bodies["/labs/nclint-web/nclint_web.wasm"] = b"\0asm old"
        bad = smoke.check(self.base, self.site, ["nclint-web"])
        self.assertEqual(len(bad), 1)
        self.assertIn("nclint_web.wasm", bad[0])
        self.assertIn("not the built file", bad[0])

    def test_an_engine_part_of_another_build_fails(self):
        # CamCraftLabs#430: the engine of the design reader comes in parts; one old part breaks it.
        (self.site / "nclint-web" / "engine.0.bin").write_bytes(b"new")
        self.types["/labs/nclint-web/engine.0.bin"] = "application/octet-stream"
        self.assertEqual(smoke.check(self.base, self.site, ["nclint-web"]), [])
        _Handler.bodies["/labs/nclint-web/engine.0.bin"] = b"old"
        bad = smoke.check(self.base, self.site, ["nclint-web"])
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("engine.0.bin", bad[0])
        self.assertIn("not the built file", bad[0])

    def test_a_page_of_another_build_fails(self):
        # CamCraftLabs#329: the server gives an older page, which names older CSS and JS.
        _Handler.bodies["/labs/nclint-web/"] = b"<html>old</html>"
        bad = smoke.check(self.base, self.site, ["nclint-web"])
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("/labs/nclint-web/", bad[0])
        self.assertIn("not the built file", bad[0])

    def test_a_page_with_a_long_cache_fails(self):
        # CamCraftLabs#329: the 30-day cache that hid a deploy, or no header at all (the server's
        # heuristic cache), fails; no-cache, no-store and a few minutes pass.
        for cc in ("max-age=2592000", "public, max-age=301", ""):
            with self.subTest(cc=cc):
                _Handler.cache = {"/labs/index.html": cc}
                bad = smoke.check(self.base, self.site, ["index"])
                self.assertEqual(len(bad), 1, bad)
                self.assertIn("/labs/index.html", bad[0])
                self.assertIn("Cache-Control", bad[0])
        for cc in ("no-cache", "no-store, max-age=0", "max-age=300", "private, max-age=60, must-revalidate"):
            with self.subTest(cc=cc):
                _Handler.cache = {"/labs/": cc, "/labs/index.html": cc}
                self.assertEqual(smoke.check(self.base, self.site, ["index"]), [])

    def test_an_asset_keeps_its_long_cache(self):
        # The versioned CSS, JS and wasm are not asked to change their cache.
        _Handler.cache = {"/labs/site.css": "max-age=2592000"}
        self.assertEqual(smoke.check(self.base, self.site, ["index"]), [])

    def test_header_of_the_last_response(self):
        with tempfile.TemporaryDirectory() as t:
            head = Path(t) / "h"
            head.write_text(
                "HTTP/1.1 301 Moved\r\nCache-Control: max-age=9\r\n\r\nHTTP/1.1 200 OK\r\ncache-control:  no-cache \r\n\r\n"
            )
            self.assertEqual(smoke.header(head, "cache-control"), "no-cache")
            head.write_text("HTTP/1.1 301 Moved\r\nCache-Control: max-age=9\r\n\r\nHTTP/1.1 200 OK\r\n\r\n")
            self.assertEqual(smoke.header(head, "cache-control"), "")
            self.assertEqual(smoke.header(Path(t) / "none", "cache-control"), "")

    def test_every_request_asks_for_a_fresh_answer(self):
        self.assertEqual(smoke.check(self.base, self.site, ["nclint-web"]), [])
        self.assertIn("/labs/nclint-web/nclint_web.wasm", _Handler.no_cache)
        self.assertIn("/labs/nclint-web/app.js", _Handler.no_cache)

    def test_missing_file_fails(self):
        del self.types["/labs/site.css"]
        bad = smoke.check(self.base, self.site, ["index"])
        self.assertEqual(len(bad), 1)
        self.assertIn("HTTP 404", bad[0])

    def test_nothing_listening_fails(self):
        self.server.shutdown()
        self.server.server_close()
        self.assertTrue(smoke.check(self.base, self.site, ["index"]))

    def test_files_of_an_item(self):
        self.assertEqual(smoke.files_of(self.site, "index"), ["", "index.html", "site.css"])
        files = smoke.files_of(self.site, "nclint-web")
        self.assertEqual(files[0], "nclint-web/")
        self.assertIn("nclint-web/nclint_web.wasm", files)
        self.assertEqual(smoke.expected("a/b.wasm"), "application/wasm")

    def test_a_large_file_gets_time_to_download(self):
        # CamCraftLabs#255: the design reader of the machinability page is over 100 MB.
        self.assertEqual(smoke.seconds_for(0), 60)
        self.assertEqual(smoke.seconds_for(999_999), 60)
        self.assertEqual(smoke.seconds_for(140_000_000), 200)


if __name__ == "__main__":
    unittest.main()
