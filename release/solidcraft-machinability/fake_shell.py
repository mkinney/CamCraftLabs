"""The fake shell of the publish.py tests (CamCraftLabs#222).

Network, GitHub, cargo and SolidCraft calls are answered by the fake; the
local file steps (make-repo.sh, git init/add/status/commit/tag/rev-parse in the
scratch repository) run for real, so the repository files are the real ones.
The plugin repository on GitHub is a real local git repository that the fake
"clones". The knobs of the package step: pkg_extra adds a file the fake zip
leaves out, no_pkg_tests drops the package's tests/ folder, zip_has_tests puts
a tests/ folder in the zip, and bad_crc damages the zip's machinability.wasm.
Original tests.
"""

import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import publish  # noqa: E402


COMMIT = "1234567890abcdef1234567890abcdef12345678"
OTHER = "abcdefabcdefabcdefabcdefabcdefabcdefabcd"
NOTES = "- First release.\n"
TODAY = "2026-12-11"
REAL = {("sh", "make-repo.sh"), ("git", "init"), ("git", "add"), ("git", "status"), ("git", "commit"),
        ("git", "tag"), ("git", "rev-parse")}


def git(cwd, *args):
    who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    return subprocess.run(["git", *who, *args], cwd=cwd, check=True, capture_output=True, text=True).stdout


class FakeShell:
    """released: tags with a published release. tagged: a version whose tag is
    pushed with no release, its commit made as publish.py makes it from
    `tagged_commit`. run_state: the tag's last workflow run."""

    def __init__(self, tmp, exists=False, released=(), on_main=True, plugin_test_ok=True, workflow_ok=True,
                 version="1.0.0", clone_extra=None, package_id="machinability", zips=1, tagged=None,
                 tagged_commit=COMMIT, run_state=("completed", "success"), pkg_extra=None,
                 no_pkg_tests=False, zip_has_tests=False, bad_crc=False):
        self.calls = []
        self.exists, self.released, self.on_main = exists, list(released), on_main
        self.plugin_test_ok, self.workflow_ok, self.version = plugin_test_ok, workflow_ok, version
        self.package_id, self.zips, self.run_state = package_id, zips, run_state
        self.pkg_extra, self.no_pkg_tests = pkg_extra, no_pkg_tests
        self.zip_has_tests, self.bad_crc = zip_has_tests, bad_crc
        self.tag_sha = {}
        self.remote = os.path.join(tempfile.mkdtemp(dir=tmp), "remote")
        if exists:
            self.make_remote(clone_extra, tagged, tagged_commit)

    def make_remote(self, extra, tagged, tagged_commit):
        publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), self.remote])
        git(self.remote, "init", "--quiet", "-b", "main")
        with open(os.path.join(self.remote, "CHANGELOG.md"), "a") as f:
            f.write("\n## [1.0.0] - 2026-12-10\n\nFirst release.\n")
        if not tagged:
            with open(os.path.join(self.remote, "README.md"), "w") as f:
                f.write("old readme\n")
        if extra:
            open(os.path.join(self.remote, extra), "w").close()
        git(self.remote, "add", "-A")
        git(self.remote, "commit", "--quiet", "-m", "1.0.0")
        if tagged:
            publish.set_source(self.remote, tagged_commit)
            publish.add_notes(self.remote, tagged, NOTES, TODAY)
            git(self.remote, "add", "-A")
            git(self.remote, "commit", "--quiet", "-m", tagged)
            self.tag_sha["v" + tagged] = git(self.remote, "rev-parse", "HEAD").strip()
        self.main_sha = git(self.remote, "rev-parse", "HEAD").strip()

    def sleep(self, seconds):
        self.calls.append(["sleep", str(seconds)])

    def done(self, out="", rc=0):
        return subprocess.CompletedProcess([], rc, out, "")

    def run(self, args, cwd=None, check=True):
        args = [str(a) for a in args]
        self.calls.append(args)
        rest = args[1:]
        while rest and rest[0] == "-c":  # git -c name=value <subcommand>
            rest = rest[2:]
        key = (args[0], os.path.basename(rest[0]) if args[0] == "sh" else rest[0])
        if key in REAL:
            return publish.Shell().run(args, cwd=cwd, check=check)
        r = self.answer(args)
        if check and r.returncode:
            raise SystemExit(f"fake: {' '.join(args[:4])} failed")
        return r

    def has(self, *words):
        def match(w, c):
            return any(x == w or x.endswith("/" + w) for x in c)
        return any(all(match(w, c) for w in words) for c in self.calls)

    def index(self, *words):
        return next(i for i, c in enumerate(self.calls) if all(w in c for w in words))

    def answer(self, a):
        head = a[:2]
        if a[0] == "git" and "merge-base" in a:
            return self.done(rc=0 if self.on_main else 1)
        if a[0] == "git" and "archive" in a:
            with tarfile.open(a[a.index("-o") + 1], "w") as t:
                t.add(os.path.join(publish.ROOT, "LICENSE"), "LICENSE")
                t.add(os.path.join(publish.ROOT, publish.REL), publish.REL)
            return self.done()
        if a[0] == "git" and "ls-remote" in a:
            tag = a[-1].rsplit("/", 1)[1]
            sha = self.tag_sha.get(tag) or ("f" * 40 if tag in self.released else None)
            return self.done(f"{sha}\trefs/tags/{tag}\n" if sha else "")
        if a[0] == "sh":  # build-package.sh writes the package folder
            names = ["plugin.json", "machinability.wasm"]
            if not self.no_pkg_tests:
                names.append("tests/case.json")
            if self.pkg_extra:
                names.append(self.pkg_extra)
            for name in names:
                os.makedirs(os.path.dirname(os.path.join(a[-1], name)), exist_ok=True)
                open(os.path.join(a[-1], name), "w").close()
            return self.done()
        if a[0] == "solidcraft-cli":
            if a[2] != "test":
                return self.done()
            if not self.plugin_test_ok:
                return self.done(rc=1)
            # The test runs on the files that ship: the zip's unpacked files
            # plus the package's tests/. A folder with any other set of files -
            # the package folder, a folder without tests/, one that does not
            # exist - fails here, as the real plugin test fails on them.
            found = set()
            for top, _, files in os.walk(a[3]):
                for n in files:
                    found.add(os.path.relpath(os.path.join(top, n), a[3]).replace(os.sep, "/"))
            want = {"plugin.json", "machinability.wasm", "tests/case.json"}
            return self.done(rc=0 if found == want else 1)
        if a[0] == "cargo":
            sub = a[a.index("--") + 1]
            if sub == "package":
                v, out = self.version, a[a.index("--out") + 1]
                asset = f"machinability-{v}.zip"  # a real zip, without tests/ and hidden files
                os.makedirs(out, exist_ok=True)
                zip_path = os.path.join(out, asset)
                with zipfile.ZipFile(zip_path, "w") as z:
                    z.writestr("plugin.json", "{}")
                    z.writestr("machinability.wasm", "wasm")
                    if self.zip_has_tests:
                        z.writestr("tests/case.json", "{}")
                if self.bad_crc:
                    self.corrupt(zip_path)
                return self.done(f"id={self.package_id}\nversion={v}\nasset={asset}\nsha256={'ab' * 32}\n")
            if sub == "notes":
                with open(a[a.index("--changelog") + 1]) as f:
                    log = f.read()
                return self.done("notes", 0 if publish.has_section(log, publish.bare(a[-1])) else 1)
            return self.done("ok (published): machinability-1.0.0.zip")
        if head == ["gh", "repo"] and a[2] == "view":
            return self.done(rc=0 if self.exists else 1)
        if head == ["gh", "repo"] and a[2] == "clone":
            shutil.copytree(self.remote, a[4])
            return self.done()
        if head == ["gh", "api"] and a[2] == "user":
            return self.done(json.dumps({"login": "someone", "id": 42}))
        if head == ["gh", "api"] and any(x.endswith("/git/ref/heads/main") for x in a):
            return self.done(self.main_sha)
        if head == ["gh", "api"] and any("/contents/" in x for x in a):
            name = next(x for x in a if "/contents/" in x).split("/contents/", 1)[1].split("?", 1)[0]
            with open(os.path.join(self.remote, name), encoding="utf-8") as f:
                return self.done(f.read())
        if head == ["gh", "api"]:
            top = publish.newest(self.released)
            return self.done(top or "", 0 if top else 1)
        if head == ["gh", "run"] and a[2] == "list":
            status, conclusion = self.run_state
            return self.done(json.dumps([{"databaseId": 7, "status": status, "conclusion": conclusion}]))
        if head == ["gh", "run"] and a[2] == "watch":
            return self.done(rc=0 if self.workflow_ok else 1)
        if head == ["gh", "release"] and a[2] == "list":
            return self.done("".join(t + "\n" for t in self.released))
        if head == ["gh", "release"] and a[2] == "download":
            down = a[a.index("-D") + 1]
            os.makedirs(down)
            for n in range(self.zips):
                open(os.path.join(down, f"machinability-1.0.{n}.zip"), "wb").close()
            return self.done()
        if head == ["gh", "release"]:
            return self.done("{}")
        return self.done()  # git push, git fetch, gh repo create, gh run rerun

    @staticmethod
    def corrupt(path):
        """Flip a bit in the stored machinability.wasm data, so its CRC fails."""
        with zipfile.ZipFile(path) as z:
            info = z.getinfo("machinability.wasm")
            offset = info.header_offset + 30 + len(info.filename.encode())
        with open(path, "r+b") as f:
            f.seek(offset)
            byte = f.read(1)
            f.seek(offset)
            f.write(bytes([byte[0] ^ 0x01]))


