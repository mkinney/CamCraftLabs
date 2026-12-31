"""Tests of the move from craftydevs.org/camcraft/labs/ to labs.craftydevs.org (CamCraftLabs#338): the
redirect .htaccess, the redirect check, and the switch in labs-site.yml.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No outside network: the checks talk to a server on 127.0.0.1. The redirect in a real Apache runs in
CI (scripts/site/redirect_apache.py, the `site` job), as it needs docker.
"""

import http.server
import re
import subprocess
import sys
import tempfile
import textwrap
import threading
import tomllib
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import redirect_apache  # noqa: E402
import redirect_check as rc  # noqa: E402
from test_site import write_site  # noqa: E402

WORKFLOW = ROOT / ".github" / "workflows" / "labs-site.yml"
NEW = "https://labs.craftydevs.org/"


def rule() -> tuple[re.Pattern, str]:
    """The RedirectMatch of htaccess-redirect: its pattern (Python reads this PCRE as it is) and target."""
    text = (HERE / "htaccess-redirect").read_text(encoding="utf-8")
    m = re.search(r'(?m)^RedirectMatch 301 "([^"]+)" "([^"]+)"$', text)
    if not m:
        raise AssertionError("htaccess-redirect has no RedirectMatch 301")
    return re.compile(m.group(1)), m.group(2)


def apply(path: str) -> str | None:
    pattern, target = rule()
    m = pattern.match(path)
    return None if m is None else target.replace("$1", m.group(1) or "")


class HtaccessTests(unittest.TestCase):
    def test_every_old_address_goes_to_the_same_path_on_the_new_name(self):
        for old, new in (
            ("/camcraft/labs/", NEW),
            ("/camcraft/labs", NEW),
            ("/camcraft/labs/machinability/", NEW + "machinability/"),
            ("/camcraft/labs/machinability/examples/", NEW + "machinability/examples/"),
            ("/camcraft/labs/machinability/examples/sharp_corner.html", NEW + "machinability/examples/sharp_corner.html"),
            ("/camcraft/labs/support/", NEW + "support/"),
            ("/camcraft/labs/nclint-web/app.js", NEW + "nclint-web/app.js"),
        ):
            with self.subTest(old=old):
                self.assertEqual(apply(old), new)

    def test_nothing_outside_the_labs_folder_moves(self):
        for path in ("/camcraft/status/", "/camcraft/labsx/", "/camcraft/", "/", "/x/camcraft/labs/"):
            with self.subTest(path=path):
                self.assertIsNone(apply(path))

    def test_the_heads_up_text_says_what_the_rule_does(self):
        # CamCraftLabs#338 asks for a heads-up to the CamCraft maintainer (paths agreed on #88). The
        # text in site-deploy.md is sent as it is, so its example must be what the rule really does.
        doc = (ROOT / "docs" / "site-deploy.md").read_text(encoding="utf-8")
        quote = "\n".join(line for line in doc.splitlines() if line.startswith("> **Heads-up"))
        self.assertTrue(quote, "site-deploy.md has no heads-up text")
        self.assertIn(f"moved to {NEW}", quote)
        self.assertIn("answers 301 with the same path", quote)
        # Both written without https:// (test_readme_live refuses a link to the old address).
        m = re.search(r"`craftydevs\.org(/camcraft/labs/[^`]*)` goes to `([^`]+)`", quote)
        self.assertTrue(m, "the heads-up has no example of an old and a new address")
        self.assertEqual(apply(m.group(1)), "https://" + m.group(2))
        self.assertNotRegex(quote, r"\b(he|him|his)\b")

    def test_it_is_a_permanent_redirect_only(self):
        text = (HERE / "htaccess-redirect").read_text(encoding="utf-8")
        code = [line for line in text.splitlines() if line and not line.startswith("#")]
        self.assertEqual(code[1:-1], [f'RedirectMatch 301 "{rule()[0].pattern}" "{NEW}$1"'])
        self.assertNotIn("RewriteRule", text)

    def test_the_apache_test_allows_fileinfo_for_htdocs_only(self):
        conf = (
            '<Directory />\n    AllowOverride None\n</Directory>\n'
            '<Directory "/usr/local/apache2/htdocs">\n    Options Indexes\n    AllowOverride None\n</Directory>\n'
        )
        got = redirect_apache.allow_fileinfo(conf)
        self.assertIn("<Directory />\n    AllowOverride None", got)
        self.assertIn('htdocs">\n    Options Indexes\n    AllowOverride FileInfo', got)
        with self.assertRaises(RuntimeError):
            redirect_apache.allow_fileinfo("<Directory />\n    AllowOverride None\n</Directory>\n")


class _Old(http.server.BaseHTTPRequestHandler):
    """The old host: every /labs/... answers as htaccess-redirect says, unless `broken`."""

    broken = ""

    def do_GET(self):
        path = self.path
        if path.startswith("/new/"):
            self.send_response(404 if self.broken == "new-missing" else 200)
            self.end_headers()
            return
        target = apply(path.replace("/labs", "/camcraft/labs", 1))
        if target is None:
            self.send_response(404)
            self.end_headers()
            return
        if self.broken == "302":
            self.send_response(302)
        elif self.broken == "root":
            self.send_response(301)
            target = NEW
        else:
            self.send_response(301)
        self.send_header("Location", target)
        self.end_headers()

    def log_message(self, *args):
        pass


class RedirectCheckTests(unittest.TestCase):
    def setUp(self):
        _Old.broken = ""
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Old)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.host = f"http://127.0.0.1:{self.server.server_address[1]}"
        self.paths = [".", "machinability/", "machinability/examples/"]

    def test_moved_passes_and_each_wrong_answer_fails(self):
        self.assertEqual(rc.moved(self.host + "/labs/", NEW, self.paths), [])
        for broken in ("302", "root"):
            with self.subTest(broken=broken):
                _Old.broken = broken
                bad = rc.moved(self.host + "/labs/", NEW, self.paths)
                self.assertEqual(len(bad), 3 if broken == "302" else 2, bad)
        self.server.shutdown()
        self.assertEqual(len(rc.moved(self.host + "/labs/", NEW, ["."])), 1)

    def test_moved_retry_checks_a_failed_pass_once_more(self):
        # Review of PR #406: a brief 5xx must not start the way back. The second pass decides.
        old = self.host + "/labs/"
        waits = []

        def heal(seconds):
            waits.append(seconds)
            _Old.broken = ""

        _Old.broken = "302"
        self.assertEqual(rc.moved_retry(old, NEW, self.paths, 30, sleep=heal), [])
        self.assertEqual(waits, [30])
        # Still wrong on the second pass: it fails, after one wait only.
        waits.clear()
        _Old.broken = "root"
        self.assertEqual(len(rc.moved_retry(old, NEW, self.paths, 30, sleep=waits.append)), 2)
        self.assertEqual(waits, [30])
        # A pass that is right at once does not wait; no --retry means no second pass.
        waits.clear()
        _Old.broken = ""
        self.assertEqual(rc.moved_retry(old, NEW, self.paths, 30, sleep=waits.append), [])
        _Old.broken = "302"
        self.assertEqual(len(rc.moved_retry(old, NEW, self.paths, 0, sleep=waits.append)), 3)
        self.assertEqual(waits, [])

    def test_no_answer_is_told_apart_from_a_wrong_answer(self):
        # CamCraftLabs#1301: the runner got no answer, and the job took a good redirect down.
        old = self.host + "/labs/"
        dead = "http://127.0.0.1:1/labs/"
        self.assertEqual(rc.main(["moved", dead, NEW, *self.paths]), 3)
        _Old.broken = "302"
        self.assertEqual(rc.main(["moved", old, NEW, *self.paths]), 1)
        # One wrong answer is enough for the way back, whatever the others say.
        silent, wrong = rc.moved(dead, NEW, ["."]), rc.moved(old, NEW, ["."])
        self.assertEqual([rc.silent(b) for b in (silent, wrong, silent + wrong, [])], [True, False, False, False])
        self.assertIn("no answer (", silent[0])
        # `restored` has one exit code: no page is no page.
        self.assertEqual(rc.main(["restored", dead, "."]), 1)

    def test_a_wrong_answer_counts_when_the_second_pass_gets_no_answer(self):
        old = self.host + "/labs/"

        def die(_):
            self.server.shutdown()
            self.server.server_close()

        _Old.broken = "302"
        bad = rc.moved_retry(old, NEW, ["."], 30, sleep=die)
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("HTTP 302", bad[0])
        self.assertFalse(rc.silent(bad))

    def test_a_wrong_answer_that_healed_does_not_count(self):
        answers = iter([(503, ""), (0, "timed out"), (301, NEW), (0, "timed out")])
        with mock.patch.object(rc, "answer", lambda url, follow: next(answers)):
            bad = rc.moved_retry("http://old/", NEW, [".", "support/"], 30, sleep=lambda _: None)
        self.assertEqual(len(bad), 1, bad)
        self.assertTrue(rc.silent(bad))

    def test_moved_retry_arguments(self):
        old = self.host + "/labs/"
        self.assertEqual(rc.main(["moved", "--retry", "1", old, NEW, "."]), 0)
        self.assertEqual(rc.main(["moved", "--retry", "600", old, NEW, "."]), 0)
        # The message says "from 1 to 600", so less than one second is refused too (review of #409).
        for bad in ("0", "0.5", "-5", "601", "600.5", "x", "nan", "inf"):
            with self.subTest(bad=bad):
                self.assertEqual(rc.main(["moved", "--retry", bad, old, NEW, "."]), 2)
        self.assertEqual(rc.main(["moved", "--retry", "5", old, NEW]), 2)

    def test_live_needs_a_200_for_each_page(self):
        self.assertEqual(rc.live(self.host + "/new/", self.paths), [])
        _Old.broken = "new-missing"
        self.assertEqual(len(rc.live(self.host + "/new/", self.paths)), 3)

    def test_restored_needs_a_200_with_no_redirect(self):
        # The way back from a failed redirect: a 301 that ends on a page that answers is not enough.
        self.assertEqual(rc.main(["restored", self.host + "/new/", *self.paths]), 0)
        bad = rc.live(self.host + "/labs/", self.paths, follow=False)
        self.assertEqual(len(bad), 3, bad)
        self.assertIn("HTTP 301 to 'https://labs.craftydevs.org/machinability/'", bad[1])
        self.assertIn("with no redirect", bad[1])
        self.assertEqual(rc.main(["restored", self.host + "/labs/", "."]), 1)
        self.assertEqual(rc.main(["restored", "x"]), 2)

    def test_paths_of_a_built_site_and_arguments(self):
        with tempfile.TemporaryDirectory() as t:
            site = Path(t)
            write_site(site)
            (site / "nclint-web" / "examples").mkdir()
            (site / "nclint-web" / "examples" / "index.html").write_text("x")
            self.assertEqual(rc.paths(site), [".", "docs/", "nclint-web/", "nclint-web/examples/", "status/"])
            self.assertEqual(rc.main(["paths", t]), 0)
        self.assertEqual(rc.main(["moved", "x"]), 2)
        self.assertEqual(rc.main([]), 2)


class SwitchTests(unittest.TestCase):
    """labs-site.yml: DreamHost gets the site until the owner turns the redirect on, then only the
    redirect, and only after the new name serves every page."""

    def setUp(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        self.code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
        self.deploy = self.code[self.code.index("\n  deploy:"):self.code.index("\n  redirect:")]
        # The redirect job ends at the next job key (the `pages` job follows it since CamCraftLabs#860).
        start = self.code.index("\n  redirect:")
        mark = re.search(r"(?m)^  [a-z][\w-]*:\n", self.code[start + len("\n  redirect:"):])
        end = start + len("\n  redirect:") + mark.start() if mark else len(self.code)
        self.redirect = self.code[start:end]

    def test_the_two_jobs_exclude_each_other_on_one_variable(self):
        self.assertIn("if: github.ref == 'refs/heads/main' && vars.LABS_PAGES_REDIRECT != 'on'", self.deploy)
        self.assertIn("if: github.ref == 'refs/heads/main' && vars.LABS_PAGES_REDIRECT == 'on'", self.redirect)
        self.assertEqual(set(re.findall(r"vars\.([A-Z_]+)", self.code)), {"LABS_PAGES_REDIRECT"})

    def test_the_redirect_goes_up_only_after_the_new_name_answers_and_is_checked_after(self):
        order = ["redirect_check.py live", 'deploy.sh --rrsync "$DEPLOY_HOST:" redirect', "redirect_check.py moved"]
        at = [self.redirect.index(s) for s in order]
        self.assertEqual(at, sorted(at))
        self.assertIn("environment: labs-site", self.redirect)
        self.assertNotIn("build.sh", self.redirect)

    def test_a_failed_check_after_the_upload_puts_the_cache_rules_back(self):
        # Review of PR #392: if the 301 check fails after the redirect went up (for example the host
        # answers 500 to the rule), the cache rules go back and the old pages must answer again.
        upload = self.redirect.index('deploy.sh --rrsync "$DEPLOY_HOST:" redirect')
        self.assertIn("id: upload", self.redirect[self.redirect.rindex("- name:", 0, upload):upload])
        moved = self.redirect.index("redirect_check.py moved")
        # One more pass after 30 s before the way back (review of PR #406).
        self.assertIn('redirect_check.py moved --retry 30 "$SITE_URL" "$LABS_URL" $PATHS', self.redirect)
        back = self.redirect.index('deploy.sh --rrsync "$DEPLOY_HOST:" cache-rules')
        restored = self.redirect.index('redirect_check.py restored "$SITE_URL" $PATHS')
        self.assertLess(moved, back)
        self.assertLess(back, restored)
        # Not when the old host gave no answer (CamCraftLabs#1301). An empty code starts it.
        guard = f"if: failure() && steps.upload.outcome == 'success' && steps.moved.outputs.code != '{rc.NO_ANSWER}'\n"
        self.assertEqual(self.redirect.count(guard), 2)
        for at in (back, restored):
            step = self.redirect[self.redirect.rindex("- name:", 0, at):at]
            self.assertIn(guard, step)
        self.assertIn("StrictHostKeyChecking=yes", self.redirect[self.redirect.rindex("- name:", 0, back):back])

    def test_the_check_step_hands_on_its_exit_code(self):
        # The step as the runner runs it (bash -e), with a stub for python3.
        at = self.redirect.index("redirect_check.py moved")
        step = self.redirect[self.redirect.rindex("- name:", 0, at):self.redirect.index("- name:", at)]
        self.assertIn("id: moved\n", step)
        script = textwrap.dedent(step[step.index("run: |\n") + len("run: |\n"):].rstrip(" "))
        for code in (0, 1, 3):
            with self.subTest(code=code), tempfile.TemporaryDirectory() as t:
                stub = Path(t) / "python3"
                stub.write_text(f"#!/bin/sh\nexit {code}\n")
                stub.chmod(0o755)
                env = {"PATH": f"{t}:/usr/bin:/bin", "GITHUB_OUTPUT": f"{t}/out", "SITE_URL": "o", "LABS_URL": "n", "PATHS": "."}
                run = subprocess.run(["bash", "-e", "-c", script], env=env, capture_output=True, text=True)
                self.assertEqual((run.returncode, Path(t, "out").read_text()), (code, f"code={code}\n"), run.stderr)

    def test_the_paths_cover_every_web_tool_and_the_examples(self):
        m = re.search(r'PATHS: "([^"]+)"', self.redirect)
        self.assertTrue(m)
        paths = m.group(1).split()
        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        want = {".", "machinability/examples/", "moldability/examples/"} | {t["id"] + "/" for t in reg["tool"] if t.get("web")}
        self.assertEqual(set(paths), want)
        self.assertIn("SITE_URL: https://craftydevs.org/camcraft/labs/", self.redirect)
        self.assertIn(f"LABS_URL: {NEW}", self.redirect)


if __name__ == "__main__":
    unittest.main()
