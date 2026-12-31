"""Tests of tools/solidcraft-cli (CamCraftLabs#1338): the one SolidCraft pin, the scripts that read it and
the daily look for a newer release. No network: the release and the issues are made here. Original tests.
"""

import hashlib
import os
import re
import stat
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.path.join(ROOT, "tools", "solidcraft-cli")
sys.path.insert(0, TOOLS)
import newest  # noqa: E402

# The four systems the pin covers, with the asset name of each program on it (CamCraftLabs#1484).
SYSTEMS = (("Linux", "x86_64", "linux-x86_64.tar.gz", "x86_64-linux.tar.gz"),
           ("Linux", "aarch64", "linux-aarch64.tar.gz", "aarch64-linux.tar.gz"),
           ("Darwin", "x86_64", "macos-x86_64.zip", "x86_64-macos.tar.gz"),
           ("Darwin", "arm64", "macos-aarch64.zip", "aarch64-macos.tar.gz"))

SHIMS = ["crates/machinability-plugin/ci/install-tools.sh", "tools/mold-make/install-solidcraft.sh",
         *(f"release/solidcraft-{p}/repo/ci/install-tools.sh"
           for p in ("machinability", "moldability", "make-parametric", "nc2sc", "shop-recipes"))]


def text(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        return f.read()


def release(version="9.8.7", drop=None):
    assets = [{"name": f"solidcraft-cli-{version}-{end}", "digest": f"sha256:{k:064x}"}
              for k, (_, end) in enumerate(newest.FILES)]
    return {"tag_name": f"v{version}", "assets": [a for a in assets if a["name"] != drop]}


def written(number, title, body, login=newest.BOT):
    return {"number": number, "title": title, "body": body, "user": {"login": login}}


class Newest(unittest.TestCase):
    PIN = "SOLIDCRAFT_VERSION=1.2.3\nX=1\n"

    def test_a_newer_release_gives_one_issue_with_the_lines_of_the_pin(self):
        number, title, body = newest.plan(self.PIN, release(), [])
        self.assertIsNone(number)
        self.assertIn("9.8.7", title)
        keys = [line.split("=")[0] for line in text("tools/solidcraft-cli/pin.env").splitlines()[:6]]
        self.assertEqual([line.split("=")[0] for line in newest.lines(release())], keys)
        for line in newest.lines(release()):
            self.assertIn(f"\n{line}\n", body)

    def test_the_same_or_an_older_release_gives_nothing(self):
        for version in ("1.2.3", "1.2.2", "0.99.99"):
            self.assertIsNone(newest.plan(self.PIN, release(version), []))
        self.assertIsNotNone(newest.plan(self.PIN, release("1.10.0"), []))

    def test_an_open_issue_is_updated_once(self):
        _, title, body = newest.plan(self.PIN, release("2.0.0"), [])
        old = [written(7, title, body)]
        self.assertIsNone(newest.plan(self.PIN, release("2.0.0"), old))
        number, title, body = newest.plan(self.PIN, release("2.0.1"), old)
        self.assertEqual(number, 7)
        self.assertIsNone(newest.plan(self.PIN, release("2.0.1"), [written(7, title, body.replace("\n", "\r\n"))]))

    def test_an_issue_of_someone_else_is_never_changed(self):
        other = [written(5, "x", newest.MARKER, "someone"), written(6, "x", "text"),
                 dict(written(4, "x", newest.MARKER), pull_request={})]
        self.assertIsNone(newest.plan(self.PIN, release(), other)[0])

    def test_a_nightly_or_a_release_without_a_sum_is_an_error(self):
        for bad in (release("9.8.7-nightly.1"), release(drop="solidcraft-cli-9.8.7-macos-x86_64.zip")):
            with self.assertRaises(RuntimeError):
                newest.plan(self.PIN, bad, [])


class OnePlace(unittest.TestCase):
    def test_no_other_script_or_workflow_names_a_solidcraft_release(self):
        files = subprocess.run(["git", "-C", ROOT, "ls-files", "*.sh", "*.yml"], capture_output=True, text=True,
                               check=True).stdout.split()
        self.assertGreater(len(files), 20)
        for rel in files:
            if rel == "tools/solidcraft-cli/install.sh":
                continue
            for line in text(rel).splitlines():
                self.assertNotIn("solidcraft/releases/download", line, rel)
                self.assertIsNone(re.search(r"SOLIDCRAFT_(VERSION|SHA256\w*)=", line), rel)

    def test_each_install_script_hands_over_to_the_one_script(self):
        for rel in SHIMS:
            self.assertRegex(text(rel), r'(?m)^exec sh ".*solidcraft-cli/install\.sh" ', rel)

    def test_the_daily_workflow_may_write_issues_and_nothing_else(self):
        flow = text(".github/workflows/solidcraft-newest.yml")
        self.assertEqual(re.findall(r"(?m)^ +([a-z-]+): (?:write|read)$", flow), ["contents", "issues"])
        self.assertIn("\npermissions: {}\n", flow)
        self.assertIn("      contents: read\n      issues: write\n", flow)
        self.assertNotIn("pull_request", flow)


class Scripts(unittest.TestCase):
    """The two shell scripts, with stand-ins for SolidCraft and for the download."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.bin = os.path.join(self.tmp.name, "bin")
        os.mkdir(self.bin)

    def program(self, name, body):
        path = os.path.join(self.bin, name)
        with open(path, "w", encoding="utf-8") as f:
            f.write(f"#!/bin/sh\n{body}\n")
        os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
        return path

    def sh(self, *args):
        env = {"PATH": f"{self.bin}:/usr/bin:/bin:/usr/sbin:/sbin"}
        return subprocess.run(["sh", *args], capture_output=True, text=True, env=env, check=False)

    def test_only_the_pinned_solidcraft_is_taken(self):
        require = os.path.join(TOOLS, "require.sh")
        version = newest.pinned(text("tools/solidcraft-cli/pin.env"))
        self.assertIn("not on PATH", self.sh(require).stderr)
        for said, ok in ((f"solidcraft-cli {version}", True), (f"SolidCraft v{version} (abc)", True),
                         (version, True), (f"solidcraft-cli {version}1", False),
                         (f"solidcraft-cli {version}-nightly.1", False), ("solidcraft-cli 0.60.2", False)):
            self.program("solidcraft-cli", f"echo '{said}'")
            done = self.sh(require)
            self.assertEqual(done.returncode == 0, ok, (said, done.stderr))

    def test_a_download_with_another_sum_is_refused_and_not_unpacked(self):
        self.program("uname", 'case "$1" in -s) echo Linux ;; *) echo x86_64 ;; esac')
        # curl -fsSL --retry 3 -o <file> <url>
        self.program("curl", 'echo "$6" >> "$(dirname "$0")/asked"; echo other > "$5"')
        self.program("sha256sum", 'read -r sum file; [ "$(python3 -I "$(dirname "$0")/sum.py" "$file")" = "$sum" ]')
        self.program("tar", 'touch "$(dirname "$0")/unpacked"')
        with open(os.path.join(self.bin, "sum.py"), "w", encoding="utf-8") as f:
            f.write("import hashlib, sys\nprint(hashlib.sha256(open(sys.argv[1], 'rb').read()).hexdigest())\n")
        self.assertNotIn(hashlib.sha256(b"other\n").hexdigest(), text("tools/solidcraft-cli/pin.env"))
        done = self.sh(os.path.join(TOOLS, "install.sh"), os.path.join(self.tmp.name, "out"))
        self.assertNotEqual(done.returncode, 0)
        with open(os.path.join(self.bin, "asked"), encoding="utf-8") as f:
            asked = f.read().split()
        self.assertEqual(len(asked), 1)
        self.assertTrue(asked[0].startswith("https://github.com/tangency-labs/solidcraft/releases/download/v"), asked)
        self.assertFalse(os.path.exists(os.path.join(self.bin, "unpacked")))



    # The few tools install.sh runs that are not stand-ins (CamCraftLabs#1484).
    # touch is for the stand-ins: without it an unpacker that did run would leave no trace.
    CORE = ("rm", "mkdir", "find", "head", "chmod", "basename", "dirname", "touch")

    def isolated_env(self, bindir=None, extra=()):
        """A PATH of one folder: the stand-ins of the test, plus links to the core tools. Nothing
        else is on the PATH, so a test can leave a checksum tool out, as a Mac has no sha256sum."""
        bindir = bindir or self.bin
        for name in self.CORE + tuple(extra):
            link = os.path.join(bindir, name)
            if not os.path.lexists(link):
                for directory in ("/bin", "/usr/bin", "/usr/sbin", "/sbin"):
                    candidate = os.path.join(directory, name)
                    if os.path.exists(candidate):
                        os.symlink(candidate, link)
                        break
        return {"PATH": bindir}

    def test_the_default_installs_both_programs_on_every_pinned_system(self):
        install = os.path.join(TOOLS, "install.sh")
        version = newest.pinned(text("tools/solidcraft-cli/pin.env"))
        wasm = text("tools/solidcraft-cli/install.sh")
        wasm_version = re.search(r"(?m)^WASM_TOOLS_VERSION=(\S+)$", wasm).group(1)
        for osname, machine, sc_asset, wt_asset in SYSTEMS:
            with self.subTest(system=f"{osname}-{machine}"):
                tmp = tempfile.TemporaryDirectory()
                self.addCleanup(tmp.cleanup)
                bin = os.path.join(tmp.name, "bin")
                os.mkdir(bin)

                def program(name, body):
                    path = os.path.join(bin, name)
                    with open(path, "w", encoding="utf-8") as f:
                        f.write(f"#!/bin/sh\n{body}\n")
                    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)

                program("uname", f'case "$1" in -s) echo {osname} ;; *) echo {machine} ;; esac')
                program("curl", 'echo "$6" >> "$(dirname "$0")/asked"; echo other > "$5"')
                # The sums here always agree, so the test sees which files each system asks for.
                # The macOS stand-in has shasum and no sha256sum, as a stock Mac does; the
                # isolated PATH keeps the machine's own sha256sum out of the way.
                if osname == "Linux":
                    program("sha256sum", "read -r sum file; exit 0")
                else:
                    program("shasum", "read -r sum file; exit 0")
                for unpacker in ("tar", "unzip"):
                    program(unpacker, 'case "$2" in *solidcraft-cli*) : > "$4/solidcraft-cli";; '
                                     '*) : > "$4/wasm-tools";; esac')
                out = os.path.join(tmp.name, "out")
                done = subprocess.run(["/bin/sh", install, out], capture_output=True, text=True,
                                      env=self.isolated_env(bin), check=False)
                self.assertEqual(done.returncode, 0, done.stderr)
                with open(os.path.join(bin, "asked"), encoding="utf-8") as f:
                    asked = f.read().split()
                self.assertEqual(asked, [
                    f"https://github.com/tangency-labs/solidcraft/releases/download/v{version}"
                    f"/solidcraft-cli-{version}-{sc_asset}",
                    f"https://github.com/bytecodealliance/wasm-tools/releases/download/v{wasm_version}"
                    f"/wasm-tools-{wasm_version}-{wt_asset}"])
                for prog in ("solidcraft-cli", "wasm-tools"):
                    path = os.path.join(out, prog, prog)
                    self.assertTrue(os.access(path, os.X_OK), path)

    def test_windows_gets_solidcraft_alone_and_its_path_as_windows_writes_it(self):
        self.program("uname", 'case "$1" in -s) echo MINGW64_NT-10.0-26100 ;; *) echo x86_64 ;; esac')
        self.program("curl", 'echo "$6" >> "$(dirname "$0")/asked"; echo other > "$5"')
        self.program("sha256sum", "read -r sum file; exit 0")
        # The runners have no unzip in the shell of Git.
        self.program("unzip", "exit 127")
        self.program("tar.exe", ': > "$4/solidcraft-cli.exe"')
        windows = os.path.join(self.tmp.name, "windows")
        os.makedirs(windows)
        os.symlink(self.bin, os.path.join(windows, "System32"))
        self.program("cygpath", 'echo "windows:$2"')
        out, added = os.path.join(self.tmp.name, "out"), os.path.join(self.tmp.name, "path")
        env = dict(self.isolated_env(), GITHUB_PATH=added, SYSTEMROOT=windows)
        for programs, ok in ((["solidcraft-cli"], True), ([], False)):
            done = subprocess.run(["/bin/sh", os.path.join(TOOLS, "install.sh"), out, *programs],
                                  capture_output=True, text=True, env=env, check=False)
            self.assertEqual(done.returncode == 0, ok, done.stderr)
        with open(os.path.join(self.bin, "asked"), encoding="utf-8") as f:
            self.assertTrue(all(a.endswith("-windows-x64.zip") for a in f.read().split()))
        with open(added, encoding="utf-8") as f:
            self.assertEqual(f.readline().strip(), f"windows:{out}/solidcraft-cli")

    def test_a_system_without_sha256sum_refuses_another_sum_with_shasum(self):
        # As test_a_download_with_another_sum_is_refused_and_not_unpacked, on a machine whose
        # checksum tool is shasum -a 256 and which has no sha256sum at all (CamCraftLabs#1484).
        self.program("uname", 'case "$1" in -s) echo Darwin ;; *) echo arm64 ;; esac')
        self.program("curl", 'echo "$6" >> "$(dirname "$0")/asked"; echo other > "$5"')
        self.program("shasum", 'echo "$*" > "$(dirname "$0")/summed"; read -r sum file; '
                               '[ "$(python3 -I "$(dirname "$0")/sum.py" "$file")" = "$sum" ]')
        self.program("unzip", 'touch "$(dirname "$0")/unpacked"')
        with open(os.path.join(self.bin, "sum.py"), "w", encoding="utf-8") as f:
            f.write("import hashlib, sys\nprint(hashlib.sha256(open(sys.argv[1], 'rb').read()).hexdigest())\n")
        done = subprocess.run(
            ["/bin/sh", os.path.join(TOOLS, "install.sh"), os.path.join(self.tmp.name, "out"), "solidcraft-cli"],
            capture_output=True, text=True, env=self.isolated_env(extra=("python3",)), check=False)
        self.assertNotEqual(done.returncode, 0)
        with open(os.path.join(self.bin, "asked"), encoding="utf-8") as f:
            asked = f.read().split()
        self.assertEqual(len(asked), 1, asked)
        self.assertTrue(asked[0].endswith("-macos-aarch64.zip"), asked)
        # shasum itself ran, as SHA-256: a missing checksum tool also stops the script.
        with open(os.path.join(self.bin, "summed"), encoding="utf-8") as f:
            self.assertEqual(f.read().strip(), "-a 256 -c -")
        self.assertFalse(os.path.exists(os.path.join(self.bin, "unpacked")))

    def test_every_pinned_digest_is_a_sha256(self):
        sums = re.findall(r"(?m)^(?:SOLIDCRAFT|WASM_TOOLS)_SHA256_\w+=([0-9a-f]+)$",
                          text("tools/solidcraft-cli/pin.env") + text("tools/solidcraft-cli/install.sh"))
        self.assertGreaterEqual(len(sums), 8)
        for digest in sums:
            self.assertEqual(len(digest), 64, digest)

if __name__ == "__main__":
    unittest.main()
