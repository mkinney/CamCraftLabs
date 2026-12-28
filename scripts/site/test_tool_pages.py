"""Tests of the pages taken from other repositories (tool_pages.py, CamCraftLabs#1425). Our own synthetic pages and
a stand-in for gh; no network.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import hashlib
import io
import json
import re
import sys
import tarfile
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import items  # noqa: E402
import pages  # noqa: E402
import test_topbar  # noqa: E402
import tool_pages as tp  # noqa: E402
import tool_registry  # noqa: E402
import topbar  # noqa: E402
import versions  # noqa: E402

ROOT = HERE.parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
COMMIT = test_topbar.COMMIT
NEW, OLD, GONE = "a" * 40, "b" * 40, "c" * 40
POLICY = "default-src 'none'; script-src 'self' blob: 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'"


def files(commit: str) -> dict[str, bytes]:
    v = f"?v={commit[:12]}"
    html = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8">\n<meta http-equiv="Content-Security-Policy" content="{POLICY}">\n'
            f'<title>x</title><link rel="stylesheet" href="style.css{v}"></head>\n<body><main><a href="licences.txt">l</a> '
            f'<a href="https://github.com/mkinney/nc2sc">s</a></main><script type="module" src="app.js{v}"></script></body></html>\n')
    return {"index.html": html.encode(), "style.css": b"a{}", "licences.txt": b"see https://example.net/ or write to x@example.net\n",
            "app.js": f'import "./b.js{v}";\nnew Worker("w.js{v}");\n'.encode(), "b.js": b"export {};\n", "w.js": b"\n"}


def pack(content: dict[str, bytes], odd: tarfile.TarInfo | None = None) -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name, data in content.items():
            info = tarfile.TarInfo(f"./{name}")
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
        if odd:
            tar.addfile(odd)
    return out.getvalue()


class FakeGitHub:
    """What gh answers for one repository."""

    def __init__(self, repo="mkinney/nc2sc"):
        self.repo, self.tool = repo, repo.split("/")[1]
        self.data: dict[str, bytes] = {}
        self.behind: dict[str, int] = {}
        self.unproved: set[str] = set()
        self.runs: list[dict] = []
        self.calls: list[tuple] = []
        self.wrong_digest: set[str] = set()

    def add(self, commit: str, behind: int, data: bytes | None = None) -> None:
        self.data[commit] = pack(files(commit)) if data is None else data
        self.behind[commit] = behind

    def __call__(self, *a: str) -> str:
        self.calls.append(a)
        path = a[1] if a[0] == "api" else ""
        if path.endswith("/releases/tags/page"):
            if self.repo not in path or not self.data:
                raise tp.ToolPageError("gh: Not Found (HTTP 404)")
            assets = [{"name": f"{self.tool}-page-{c}.tar.gz", "state": "uploaded", "size": len(d), "updated_at": "2030-01-01T10:00:00Z",
                       "digest": "sha256:" + ("0" * 64 if c in self.wrong_digest else hashlib.sha256(d).hexdigest())} for c, d in self.data.items()]
            return json.dumps({"assets": [{"name": "notes.txt", "state": "uploaded", "size": 1}, *assets]})
        if "/compare/" in path:
            n = self.behind[re.search(r"compare/(\w+)\.\.\.main", path).group(1)]
            return json.dumps({"status": "diverged" if n < 0 else "ahead" if n else "identical", "ahead_by": max(n, 0)})
        if "/runs?" in path:
            return json.dumps({"workflow_runs": self.runs})
        if a[:2] == ("release", "download"):
            name = a[a.index("-p") + 1]
            (Path(a[a.index("-D") + 1]) / name).write_bytes(self.data[re.search(r"[0-9a-f]{40}", name).group(0)])
            return ""
        if a[:2] == ("attestation", "verify"):
            if a[a.index("--source-digest") + 1] in self.unproved:
                raise tp.ToolPageError("gh attestation verify: no attestations found")
            return ""
        raise AssertionError(a)


class Case(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.gh = FakeGitHub()

    def only_nc2sc(self):
        return mock.patch.object(tool_registry, "taken", lambda registry=None: {"nc2sc": "mkinney/nc2sc"})

    def newest(self) -> str:
        with tempfile.TemporaryDirectory() as t:
            return tp.newest("nc2sc", self.gh.repo, Path(t), self.gh, lambda s: None).commit


class Choose(Case):
    def test_the_newest_commit_of_main_wins_not_the_newest_file(self):
        self.gh.add(NEW, 0)
        self.gh.add(OLD, 3)  # put on the release later: its build took longer
        self.assertEqual(self.newest(), NEW)

    def test_the_proof_names_repository_workflow_branch_commit_and_runner(self):
        self.gh.add(NEW, 0)
        self.newest()
        (call,) = [c for c in self.gh.calls if c[0] == "attestation"]
        self.assertEqual(call[3:], ("--repo", "mkinney/nc2sc", "--signer-workflow", "mkinney/nc2sc/.github/workflows/pages.yml",
                                    "--source-ref", "refs/heads/main", "--source-digest", NEW, "--deny-self-hosted-runners"))

    def test_a_broken_newest_page_leaves_the_one_before_it(self):
        bad = files(NEW)
        no_stamp = bad | {"app.js": b'import "./b.js";\n'}
        other_commit = files("d" * 40)
        for name, data in (("no proof", None), ("wrong digest", None), ("cut", pack(bad)[:200]), ("no index", pack({"a.txt": b""})),
                           ("no stamp", pack(no_stamp)), ("a page of another commit", pack(other_commit))):
            with self.subTest(name):
                self.gh = FakeGitHub()
                self.gh.add(NEW, 0, data)
                self.gh.add(OLD, 1)
                self.gh.unproved = {NEW} if name == "no proof" else set()
                self.gh.wrong_digest = {NEW} if name == "wrong digest" else set()
                self.assertEqual(self.newest(), OLD)

    def test_a_commit_that_is_not_on_main_is_never_taken(self):
        self.gh.add(GONE, -1)
        with self.assertRaises(tp.NoPage):
            self.newest()

    def test_no_answer_of_github_stops_and_takes_no_older_page(self):
        self.gh.add(NEW, 0)
        self.gh.add(OLD, 1)
        real = self.gh.__call__

        def no_download(*a):
            if a[:2] == ("release", "download"):
                raise tp.ToolPageError("HTTP 503")
            return real(*a)

        with self.assertRaises(tp.ToolPageError) as e:
            tp.newest("nc2sc", self.gh.repo, self.tmp, no_download, lambda s: None)
        self.assertNotIsInstance(e.exception, tp.NoPage)


class Unpack(Case):
    def test_only_plain_files_inside_the_folder(self):
        def info(name, kind=tarfile.REGTYPE, link=""):
            i = tarfile.TarInfo(name)
            i.type, i.linkname = kind, link
            return i

        for odd in (info("../x"), info("/etc/x"), info("a/../../x"), info("x", tarfile.SYMTYPE, "/etc/passwd"), info("x", tarfile.LNKTYPE, "app.js"),
                    info(".htaccess"), info("app.js"), info(tp.SOURCE), info("x", tarfile.FIFOTYPE)):
            with self.subTest(odd.name, kind=odd.type), tempfile.TemporaryDirectory() as t:
                (Path(t) / "f").write_bytes(pack(files(NEW), odd))
                with self.assertRaises(tp.ToolPageError):
                    tp.unpack(Path(t) / "f", Path(t) / "page")
                self.assertEqual({p.name for p in Path(t).iterdir()}, {"f", "page"})

    def test_the_limits(self):
        (self.tmp / "f").write_bytes(pack(files(NEW)))
        for limit in ("MAX_FILE", "MAX_ALL", "MAX_FILES"):
            with self.subTest(limit), mock.patch.object(tp, limit, 5), self.assertRaises(tp.ToolPageError):
                tp.unpack(self.tmp / "f", self.tmp / limit)
        self.assertEqual(tp.MAX_FILE, pages.MAX_FILE)


class Problems(Case):
    def test_a_loose_policy_and_foreign_links_are_found(self):
        def found(old: str, new: str) -> str:
            with tempfile.TemporaryDirectory() as t:
                for name, data in files(NEW).items():
                    (Path(t) / name).write_bytes(data.replace(old.encode(), new.encode()) if name == "index.html" else data)
                return "; ".join(tp.problems_of(Path(t), NEW))

        self.assertEqual(found("x", "x"), "")
        for old, new, want in (("default-src 'none'; ", "", "default-src"), ("'wasm-unsafe-eval'", "'unsafe-inline'", "'unsafe-inline'"),
                               ("blob:", "https://cdn.example.net", "cdn.example.net"), ("connect-src 'self'", "connect-src *", "requests to *"),
                               ("</main>", "</main><script>1</script>", "in the page itself"), ("licences.txt", "gone.txt", "no file gone.txt"),
                               ("</main>", '</main><script src="//x.example.net/a.js"></script>', "link to //x.example.net")):
            with self.subTest(new):
                self.assertIn(want, found(old, new))


class Site(Case):
    """A whole synthetic site with a taken page."""

    def build(self, stand_in=False) -> Path:
        def take(out: Path) -> None:
            with self.only_nc2sc():
                tp.take(out, {}, stand_in, self.gh, lambda s: None)
            tp.stand_in(out, "pdf2sc", "a synthetic site", COMMIT)

        out = self.tmp / "site"
        out.mkdir()
        test_topbar.build(out, take=take)
        return out

    def test_every_check_passes_and_only_the_page_itself_changes(self):
        self.gh.add(NEW, 0)
        out = self.build()
        self.assertEqual(tp.problems(out), [])
        self.assertEqual(cs.check(out), [])
        self.assertEqual(topbar.problems(out), [])
        self.assertEqual(versions.Versions(out).problems(), [])
        for name, data in files(NEW).items():
            if name != "index.html":
                self.assertEqual((out / "nc2sc" / name).read_bytes(), data, name)
        html = (out / "nc2sc/index.html").read_text()
        self.assertIn("<html lang=\"en\" data-labs-tool>", html)
        self.assertRegex(html, r'href="\.\./labs-tool\.css\?v=[0-9a-f]{12}"')
        self.assertIn('href="../nc2sc/" aria-current="page"', html)
        self.assertIn(f'''content="{POLICY}; img-src 'self'"''', html)  # wider for the bar's pictures only (CamCraftLabs#1494)
        self.assertEqual(json.loads((out / "nc2sc" / tp.SOURCE).read_text())["commit"], NEW)
        self.assertIn(f"nc2sc/{NEW[:12]}/app.js", pages.stage(out, self.tmp / "pages"))
        self.assertNotIn("data-labs-tool", (out / "nclint-web/index.html").read_text())

    def test_a_changed_link_in_the_finished_site_is_found(self):
        self.gh.add(NEW, 0)
        out = self.build()
        app = out / "nc2sc/app.js"
        app.write_text(app.read_text().replace(f'b.js?v={NEW[:12]}', "b.js?v=0"))
        self.assertEqual(len(versions.Versions(out).problems()), 1)
        (out / "nc2sc" / tp.SOURCE).unlink()
        self.assertEqual(len(tp.problems(out)), 1)

    def test_no_page_stops_a_deploy_and_gives_a_test_build_a_stand_in(self):
        with self.only_nc2sc(), self.assertRaises(tp.NoPage):
            tp.take(self.tmp, {}, False, self.gh, lambda s: None)
        self.assertEqual(list(self.tmp.iterdir()), [])
        out = self.build(stand_in=True)
        self.assertIn("has not published a page yet", (out / "nc2sc/index.html").read_text())
        self.assertEqual(tp.problems(out) + cs.check(out) + topbar.problems(out) + versions.Versions(out).problems(), [])


class Due(Case):
    NOW = datetime(2030, 1, 1, 12, tzinfo=timezone.utc)

    def run_at(self, hours: float, conclusion="success", status="completed") -> dict:
        at = (self.NOW - timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")
        return {"status": status, "conclusion": conclusion, "created_at": at}

    def due(self, live: str) -> bool:
        fixed = mock.Mock(wraps=datetime)
        fixed.now.return_value = self.NOW
        with self.only_nc2sc(), mock.patch.object(tp, "datetime", fixed):
            return tp.due("https://labs.example.org/", "mkinney/CamCraftLabs", self.gh, lambda base, tool: live, lambda s: None)

    def test_a_newer_page_starts_one_deploy(self):  # the page was published at 10:00
        self.gh.add(NEW, 0)
        for name, live, runs, want in (("nothing new", NEW, [], False), ("new", OLD, [self.run_at(5)], True), ("never shown", "", [], True),
                                       ("a deploy runs", OLD, [self.run_at(0.1, None, "in_progress")], False),
                                       ("tried", OLD, [self.run_at(1, "failure")], False),
                                       ("that run was cancelled", OLD, [self.run_at(1, "cancelled")], True)):
            with self.subTest(name):
                self.gh.runs = runs
                self.assertEqual(self.due(live), want)

    def test_a_page_that_did_not_come_live_is_tried_again_after_six_hours(self):
        early = "2030-01-01T01:00:00Z"
        self.assertEqual(tp.tried([self.run_at(7, "failure")], early, self.NOW), "")
        self.assertIn("6 hours", tp.tried([self.run_at(5, "failure")], early, self.NOW))

    def test_no_page_or_no_answer_starts_nothing(self):
        self.assertFalse(self.due(""))


class Registry(unittest.TestCase):
    def test_both_tools_and_what_repo_needs(self):
        self.assertEqual(tool_registry.taken(), {"nc2sc": "mkinney/nc2sc", "pdf2sc": "mkinney/pdf2sc"})
        good = {"id": "x", "row": "x", "web": True, "repo": "mkinney/x"}
        for change in ({"id": "../x"}, {"web": False}, {"repo": "someone/x"}, {"url": "https://example.org/"}):
            with self.subTest(change), self.assertRaises(ValueError):
                tool_registry.taken({"tool": [good | change]})

    def test_the_deploy_checks_their_files(self):
        self.assertLess({"nc2sc", "pdf2sc"}, set(items.web_tools()))


class Workflows(unittest.TestCase):
    def test_only_the_pull_request_build_may_use_a_stand_in(self):
        self.assertIn("TOOL_PAGES: --stand-in", (WORKFLOWS / "ci.yml").read_text())
        self.assertNotIn("TOOL_PAGES", (WORKFLOWS / "labs-site.yml").read_text())
        script = (HERE / "build.sh").read_text()
        self.assertLess(script.index('tool_pages.py" take "$out"'), script.index('topbar.py" "$out"'))
        self.assertIn('tool_pages.py" --check "$out"', script)

    def test_the_look_can_only_read_and_start_the_deploy(self):
        text = "\n".join(line.split(" #")[0] for line in (WORKFLOWS / "tool-pages.yml").read_text().splitlines() if not line.lstrip().startswith("#"))
        self.assertEqual(re.findall(r"(?m)^\s+([a-z-]+): (read|write)\s*$", text), [("contents", "read"), ("actions", "write")])
        self.assertIn("permissions: {}\n", text)
        self.assertNotIn("secrets.", text)
        self.assertNotIn("pull_request", text)
        self.assertIn("gh workflow run labs-site.yml", text)
        for use in re.findall(r"uses: (\S+)", text):
            self.assertRegex(use, r"@[0-9a-f]{40}$")


if __name__ == "__main__":
    unittest.main()
