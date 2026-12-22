"""Tests of the Labs site on Cloudflare Pages (CamCraftLabs#338): the staged folder, the _headers
rules, what the deploy job reads from wrangler, the header check, and the rules of the `pages` job.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No outside network: the header check talks to a server on 127.0.0.1.
"""

import http.server
import json
import re
import sys
import tempfile
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import pages  # noqa: E402
import pages_check  # noqa: E402
import versions  # noqa: E402
from test_site import write_site  # noqa: E402

CI = ROOT / ".github" / "workflows" / "ci.yml"
LABS = ROOT / ".github" / "workflows" / "labs-site.yml"


def headers_rules(text: str) -> list[tuple[str, list[str]]]:
    """The _headers file as (URL pattern, [header lines]) in file order."""
    rules: list[tuple[str, list[str]]] = []
    for line in text.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if line[0] in " \t":
            rules[-1][1].append(line.strip())
        else:
            rules.append((line.strip(), []))
    return rules


class StageTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        self.site = self.tmp / "site"
        self.site.mkdir()
        write_site(self.site)
        (self.site / "r1" / "app.wasm").write_bytes(b"\0asm")
        self.out = self.tmp / "pages"

    def test_every_file_but_the_htaccess_plus_headers_and_404(self):
        got = pages.stage(self.site, self.out)
        built = sorted(p.relative_to(self.site).as_posix() for p in self.site.rglob("*") if p.is_file())
        self.assertIn(".htaccess", built)
        self.assertEqual(sorted(got), sorted([b for b in built if b != ".htaccess"] + ["_headers", "404.html"]))
        self.assertEqual((self.out / "_headers").read_text(), (HERE / "pages_headers").read_text())
        self.assertEqual((self.out / "r1" / "index.html").read_bytes(), (self.site / "r1" / "index.html").read_bytes())
        self.assertIn('href="/"', (self.out / "404.html").read_text())
        self.assertEqual(versions.Versions(self.out).problems(), [], "the staged links still carry their versions")

    def test_refusals(self):
        page = self.site / "r1" / "index.html"
        with self.subTest("an unversioned link"):
            text = page.read_text()
            page.write_text(re.sub(r"\?v=[0-9a-f]+", "", text))
            with self.assertRaisesRegex(pages.PagesError, "content version"):
                pages.stage(self.site, self.tmp / "a")
            page.write_text(text)
        for name in ("_redirects", "_headers", "404.html", "_worker.js"):
            with self.subTest(name=name):
                (self.site / name).write_text("x")
                with self.assertRaisesRegex(pages.PagesError, "own file"):
                    pages.stage(self.site, self.tmp / f"b-{name}")
                (self.site / name).unlink()
        with self.subTest("a file over 25 MiB"):
            big = self.site / "r1" / "big.bin"
            with big.open("wb") as f:
                f.truncate(pages.MAX_FILE + 1)
            with self.assertRaisesRegex(pages.PagesError, "25 MiB"):
                pages.stage(self.site, self.tmp / "c")
            big.unlink()
        with self.subTest("a folder that is not empty"):
            (self.tmp / "d").mkdir()
            (self.tmp / "d" / "x").write_text("x")
            with self.assertRaisesRegex(pages.PagesError, "not empty"):
                pages.stage(self.site, self.tmp / "d")
        with self.subTest("no built site"):
            with self.assertRaisesRegex(pages.PagesError, "build.sh"):
                pages.stage(self.tmp / "none", self.tmp / "e")
        self.assertEqual(pages.main(["stage", str(self.site), str(self.out)]), 0)
        self.assertEqual(pages.main(["stage", str(self.site)]), 2)


class HeadersFileTests(unittest.TestCase):
    def setUp(self):
        self.text = (HERE / "pages_headers").read_text(encoding="utf-8")
        self.rules = headers_rules(self.text)

    def test_every_answer_is_no_cache_first(self):
        self.assertEqual(self.rules[0], ("/*", ["Cache-Control: no-cache"]))

    def test_each_versioned_kind_gets_a_year_after_the_broad_rule(self):
        # Rules apply in file order and a repeated header is joined: each narrow rule must detach
        # the no-cache of /* before it sets its own (Cloudflare Pages documentation, headers).
        kinds = {pattern[2:]: lines for pattern, lines in self.rules[1:] if pattern.startswith("/*.")}
        self.assertEqual(set(kinds), versions.ASSETS, "every suffix that versions.py versions")
        self.assertEqual(pages_check.ASSETS, versions.ASSETS, "and pages_check.py asks for each")
        for suffix, lines in kinds.items():
            with self.subTest(suffix=suffix):
                self.assertEqual(lines[0], "! Cache-Control")
                self.assertIn("Cache-Control: public, max-age=31536000, immutable", lines)
        self.assertIn("Content-Type: application/wasm", kinds[".wasm"])

    def test_the_docs_previews_are_noindex(self):
        # CamCraftLabs#768: search engines must not show the translations in place of the official docs.
        self.assertIn(("/docs/*", ["X-Robots-Tag: noindex"]), self.rules)
        self.assertEqual([p for p, _ in self.rules if not p.startswith("/*.")], ["/*", "/docs/*"])

    def test_within_the_limits_of_pages(self):
        self.assertLessEqual(len(self.rules), 100)
        self.assertTrue(all(len(line) <= 2000 for line in self.text.splitlines()))


class WranglerTests(unittest.TestCase):
    LIST = "▲ [WARNING] a note\n" + json.dumps(
        [
            {"Project Name": "other", "Project Domains": "other.pages.dev"},
            {"Project Name": "camcraftlabs", "Project Domains": "camcraftlabs-7x2.pages.dev, labs.craftydevs.org"},
        ],
        indent=2,
    )

    def test_domain_of_the_project(self):
        listed = pages.projects(self.LIST)
        self.assertEqual(pages.domain(listed, "camcraftlabs"), "camcraftlabs-7x2.pages.dev")
        self.assertEqual(pages.domain(listed, "nope"), "")
        self.assertEqual(pages.domains(listed, "camcraftlabs"), ["camcraftlabs-7x2.pages.dev", "labs.craftydevs.org"])
        self.assertEqual(pages.projects("[]"), [])
        with self.assertRaises(pages.PagesError):
            pages.domain([{"Project Name": "x", "Project Domains": "x.example.org"}], "x")
        with self.assertRaises(pages.PagesError):
            pages.projects("no list")

    def test_main_prints_domain_and_custom_domain(self):
        with tempfile.TemporaryDirectory() as t:
            f = Path(t) / "list.json"
            f.write_text(self.LIST)
            self.assertEqual(pages.main(["domain", str(f), "camcraftlabs"]), 0)
            self.assertEqual(pages.main(["has-domain", str(f), "camcraftlabs", "labs.craftydevs.org"]), 0)
            self.assertEqual(pages.main(["has-domain", str(f), "camcraftlabs"]), 2)

    def test_alias_of_a_branch(self):
        self.assertEqual(pages.alias("camcraftlabs.pages.dev", "pr-390"), "https://pr-390.camcraftlabs.pages.dev/")
        for branch in ("PR-1", "fix/x", "-a", "a" * 29, ""):
            with self.subTest(branch=branch), self.assertRaises(pages.PagesError):
                pages.alias("camcraftlabs.pages.dev", branch)
        with self.assertRaises(pages.PagesError):
            pages.alias("labs.craftydevs.org", "pr-1")

    def test_deployed_reads_the_last_detailed_entry_and_checks_the_alias(self):
        entry = {"type": "pages-deploy-detailed", "version": 1, "url": "https://ab12.camcraftlabs.pages.dev",
                 "alias": "https://pr-390.camcraftlabs.pages.dev", "environment": "preview"}
        out = "\n".join([json.dumps({"type": "wrangler-session", "version": 1}),
                         json.dumps({"type": "pages-deploy", "url": "https://x"}), json.dumps(entry)])
        got = pages.deployed(out)
        self.assertEqual(got, {"url": entry["url"], "alias": entry["alias"], "environment": "preview"})
        self.assertEqual(pages.deployed(out, "https://pr-390.camcraftlabs.pages.dev/")["alias"], entry["alias"])
        with self.assertRaisesRegex(pages.PagesError, "not https://pr-391"):
            pages.deployed(out, "https://pr-391.camcraftlabs.pages.dev/")
        with self.assertRaisesRegex(pages.PagesError, "no Pages deployment"):
            pages.deployed(json.dumps({"type": "pages-deploy", "url": "https://x"}))
        prod = pages.deployed(json.dumps({**entry, "alias": None, "environment": "production"}))
        self.assertEqual((prod["alias"], prod["environment"]), ("", "production"))


class _Pages(http.server.BaseHTTPRequestHandler):
    """Answers like Pages with the _headers rules; `broken` names what to get wrong."""

    stage = Path()
    broken = ""

    def do_GET(self):
        path = self.path.partition("?")[0]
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
        (tmp / "site" / "r1" / "app.wasm").write_bytes(b"\0asm")
        (tmp / "site" / "r1" / "engine.0.bin").write_bytes(b"\x1f\x8b")
        self.stage = tmp / "pages"
        pages.stage(tmp / "site", self.stage)
        _Pages.stage = self.stage
        _Pages.broken = ""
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

    def test_judges(self):
        self.assertEqual(pages_check.judge_page(200, {"cache-control": "no-cache"}), "")
        self.assertIn("HTTP 404", pages_check.judge_page(404, {}))
        self.assertIn("no-cache", pages_check.judge_asset("a.js", 200, {"cache-control": "no-cache, max-age=31536000, immutable"}))
        self.assertEqual(pages_check.judge_asset("a.js", 200, {"cache-control": "public, max-age=31536000, immutable"}), "")


class PagesJobTests(unittest.TestCase):
    """The text of labs-site.yml's `pages` job holds the rules of CamCraftLabs#338
    and of the owner's comments. Since CamCraftLabs#860 the job builds the site
    itself (it was the `pages` job of ci.yml, deploying the artifact of the `site`
    job); the `site` job of ci.yml stays the build-only check of every pull
    request and push."""

    def setUp(self):
        text = LABS.read_text(encoding="utf-8")
        m = re.search(r"(?ms)^  pages:\n(.*?)(?=^  [a-z][\w-]*:\n|\Z)", text)
        self.assertTrue(m, "labs-site.yml has a pages job")
        self.job = "\n".join(line for line in m.group(1).splitlines() if not line.lstrip().startswith("#"))
        self.text = text

    def test_it_deploys_the_site_it_builds_from_main_only(self):
        self.assertIn("sh scripts/site/build.sh target/site", self.job)
        self.assertIn("pages.py stage target/site target/pages", self.job)
        # CamCraftLabs#759: never on a pull request; scripts/workflows/pr_secrets.py holds the exact rule.
        self.assertIn(
            "    if: github.ref == 'refs/heads/main' && "
            "(github.event_name == 'push' || github.event_name == 'workflow_dispatch')\n",
            self.job,
        )
        self.assertNotIn("pull_request", self.job)
        self.assertNotIn("pull_request_target", self.text)
        self.assertIn("name: labs-pages\n", self.job)

    def test_secrets_are_the_two_of_the_environment_and_reach_the_shell_only_through_env(self):
        self.assertEqual(set(re.findall(r"secrets\.([A-Z_]+)", self.job)), {"CLOUDFLARE_API_TOKEN", "CLOUDFLARE_ACCOUNT_ID"})
        self.assertNotIn("environment: labs-site", self.job)
        for block in re.findall(r"(?ms)^\s+run: (?:\|\n(.*?)(?=^\s+- |\Z)|(.*?)$)", self.job):
            self.assertNotIn("${{", block[0] or block[1])
        for word in ("set -x", "echo $CLOUDFLARE", "printenv", "env |"):
            self.assertNotIn(word, self.job)
        self.assertEqual(self.job.count("CLOUDFLARE_API_TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}"), 2)

    def test_the_token_steps_run_wrangler_and_no_script_of_the_checkout(self):
        # Review of PR #392: scripts/site/pages.py (branch code) reads wrangler's files in steps of
        # their own, so the token is only in the env of the two steps that run wrangler.
        steps = re.split(r"(?m)^      - ", self.job)[1:]
        token = [s for s in steps if "secrets.CLOUDFLARE_API_TOKEN" in s]
        self.assertEqual(len(token), 2)
        self.assertIn("pages project create", token[0])
        self.assertIn("pages deploy", token[1])
        for step in token:
            self.assertIn('npx --yes "$WRANGLER"', step)
            for word in (r"scripts/", r"\bpython", r"\bnode\s", r"(?<![\w-])(ba)?sh\s", r"\./", r"GITHUB_OUTPUT", r"GITHUB_ENV"):
                self.assertNotRegex(step, word)
        for need in ("pages.py domain", "pages.py has-domain", "pages.py deployed"):
            (step,) = [s for s in steps if need in s]
            self.assertNotIn("secrets.", step)
        self.assertLess(self.job.index("pages project create"), self.job.index("pages.py domain"))
        self.assertLess(self.job.index("pages deploy"), self.job.index("pages.py deployed"))

    def test_read_only_and_every_action_pinned(self):
        self.assertRegex(self.job, r"(?m)^    permissions:\n      contents: read\n(      [a-z-]+: read( .*)?\n)*")
        self.assertNotRegex(self.job, r":\s*write\b")
        uses = re.findall(r"(?m)^\s*- uses: (\S+)", self.job)
        self.assertTrue(uses)
        for u in uses:
            if u.startswith("./"):
                continue  # this repository's own actions (rust-cache, CamCraftLabs#860); pinned.py checks the workflows
            self.assertRegex(u, r"^[\w.-]+/[\w.-]+@[0-9a-f]{40}$", u)
        self.assertRegex(self.job, r"WRANGLER: wrangler@\d+\.\d+\.\d+\n")

    def test_the_project_is_made_on_the_first_run_as_the_owner_asked(self):
        # The owner's comment on CamCraftLabs#338: a Pages project (the token is Pages: Edit only),
        # created by the workflow when it does not exist, production branch main.
        self.assertIn('pages project create "$PROJECT" --production-branch main', self.job)
        self.assertIn("PROJECT: camcraftlabs", self.job)
        self.assertIn('pages deploy "$GITHUB_WORKSPACE/target/pages" --project-name "$PROJECT"', self.job)
        self.assertNotIn("wrangler deploy", self.job.replace("wrangler pages", ""))
        self.assertIn("BRANCH: main\n", self.job)

    def test_the_checks_run_in_order_around_the_deploy(self):
        order = ["live-test.mjs before", "pages deploy", "serves this build", "smoke.py --follow", "pages_check.py", "live-test.mjs after"]
        at = [self.job.index(s) for s in order]
        self.assertEqual(at, sorted(at))
        self.assertIn('--commit "$GITHUB_SHA"', self.job)
        self.assertTrue(self.job[self.job.index("live-test.mjs before"):].split("\n", 1)[0].endswith("|| true"))

    def test_the_job_builds_a_path_free_site_before_it_deploys(self):
        # CamCraftLabs#860: the build steps come before the first deploy step,
        # with the runner's paths remapped away as in the `site` job of ci.yml.
        order = ["--remap-path-prefix", "scripts/site/build.sh", 'grep -rla -e "$GITHUB_WORKSPACE"',
                 "pages.py stage target/site target/pages", "pages project create"]
        at = [self.job.index(s) for s in order]
        self.assertEqual(at, sorted(at))

    def test_the_site_job_of_ci_still_builds_and_stages_without_secrets(self):
        text = CI.read_text(encoding="utf-8")
        m = re.search(r"(?ms)^  site:\n(.*?)(?=^  [a-z][\w-]*:\n|\Z)", text)
        self.assertTrue(m, "ci.yml has a site job")
        site = "\n".join(line for line in m.group(1).splitlines() if not line.lstrip().startswith("#"))
        order = ["--remap-path-prefix", "scripts/site/build.sh", 'grep -rla -e "$GITHUB_WORKSPACE"',
                 "redirect_apache.py", "pages.py stage target/site target/pages", "name: labs-pages"]
        at = [site.index(s) for s in order]
        self.assertEqual(at, sorted(at))
        self.assertNotIn("secrets.", site)


if __name__ == "__main__":
    unittest.main()
