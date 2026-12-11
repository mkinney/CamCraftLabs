"""Unit tests for pilot/clcheck/containers.sh (CamCraftLabs#19, the review of
PR #140 NIT 4): the hex-commit guard and the `-` local mode, over a stub
`docker` and `ssh` on PATH that record their calls, so the tests run without a
docker host and prove what would reach the shell."""

import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
CONTAINERS = os.path.normpath(
    os.path.join(HERE, "..", "..", "clcheck", "containers.sh"))


class ContainersShTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.bin = os.path.join(self.tmp.name, "bin")
        os.makedirs(self.bin)
        self.log = os.path.join(self.tmp.name, "calls.log")
        for tool in ("docker", "ssh"):
            path = os.path.join(self.bin, tool)
            with open(path, "w") as fh:
                # One NUL-separated record per call: the commands the script
                # builds carry newlines of their own.
                fh.write('#!/bin/sh\n'
                         'printf \'%s\\0\' "$*" >> "' + self.log + '"\n')
            os.chmod(path, 0o755)

    def tearDown(self):
        self.tmp.cleanup()

    def run_sh(self, *args, suffix=None):
        env = dict(os.environ)
        env["PATH"] = self.bin + os.pathsep + env["PATH"]
        env.pop("CLCHECK_SUFFIX", None)
        if suffix is not None:
            env["CLCHECK_SUFFIX"] = suffix
        return subprocess.run(["sh", CONTAINERS, *args],
                              capture_output=True, text=True, env=env)

    def calls(self):
        if not os.path.exists(self.log):
            return []
        with open(self.log, "rb") as fh:
            raw = fh.read()
        return [part.decode() for part in raw.split(b"\0") if part]

    def test_a_non_hex_commit_is_refused_before_any_docker_call(self):
        for bad in ("", "deadbeef;", "HEAD", "a6270d8ad extra", "zz", "../etc"):
            proc = self.run_sh("up", "-", bad)
            self.assertEqual(proc.returncode, 2, bad)
            self.assertIn("hex commit", proc.stderr)
        self.assertEqual(self.calls(), [])

    def test_local_mode_runs_the_commands_on_the_local_docker(self):
        proc = self.run_sh("up", "-", "a6270d8ad")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        calls = self.calls()
        self.assertTrue(calls)
        # The docker stub was called directly: no call went through ssh, and
        # the commit reached the clone inside the container.
        self.assertFalse(any(c.startswith("-o BatchMode") for c in calls), calls)
        self.assertIn("volume create labs-clcheck-w", calls)
        self.assertTrue(any(c.startswith("run -d ") and "--name labs-clcheck-ocl " in c
                            for c in calls), calls)
        self.assertTrue(any(c.startswith("run -d ") and "--name labs-clcheck-cam " in c
                            for c in calls), calls)
        self.assertTrue(any("git checkout -q a6270d8ad" in c for c in calls), calls)

    def test_an_ssh_host_sends_the_commands_to_the_host(self):
        proc = self.run_sh("up", "build-host", "a6270d8ad")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        calls = self.calls()
        self.assertTrue(calls)
        self.assertTrue(all(c.startswith("-o BatchMode=yes build-host ")
                            for c in calls), calls)
        self.assertTrue(any("git checkout -q a6270d8ad" in c for c in calls), calls)

    def test_down_needs_no_commit_and_removes_containers_and_volume(self):
        proc = self.run_sh("down", "-")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(self.calls(), [
            "rm -f labs-clcheck-ocl labs-clcheck-cam",
            "volume rm labs-clcheck-w",
        ])

    def test_a_suffix_names_a_set_of_its_own(self):
        proc = self.run_sh("up", "-", "a6270d8ad", suffix="-r184")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        calls = self.calls()
        self.assertIn("volume create labs-clcheck-w-r184", calls)
        self.assertTrue(any("--name labs-clcheck-ocl-r184 -v labs-clcheck-w-r184:/w" in c
                            for c in calls), calls)
        self.assertTrue(any("--name labs-clcheck-cam-r184 -v labs-clcheck-w-r184:/w" in c
                            for c in calls), calls)
        self.assertFalse(any("--name labs-clcheck-ocl " in c for c in calls), calls)
        os.remove(self.log)
        proc = self.run_sh("down", "-", suffix="-r184")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        # Down with a suffix never names the unsuffixed set of another run.
        self.assertEqual(self.calls(), [
            "rm -f labs-clcheck-ocl-r184 labs-clcheck-cam-r184",
            "volume rm labs-clcheck-w-r184",
        ])

    def test_a_suffix_outside_the_safe_letters_is_refused(self):
        for bad in ("; rm -rf /", "A", "x y", "$(id)"):
            proc = self.run_sh("down", "-", suffix=bad)
            self.assertEqual(proc.returncode, 2, bad)
            self.assertIn("CLCHECK_SUFFIX", proc.stderr)
        self.assertEqual(self.calls(), [])


if __name__ == "__main__":
    unittest.main()
