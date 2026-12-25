"""The one-file uploads of deploy.sh are tried again when ssh fails (CamCraftLabs#1280).

A stub `ssh` in front of PATH fails as told, under a stub `rsync` or the real one, so no network and
no real wait are needed.
"""

import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKFLOW = HERE.parents[1] / ".github/workflows/labs-site.yml"
# Each call takes the next line of the file "codes" ("0 0" when none is left): the exit code of ssh and
# the one of rsync. It starts ssh as rsync does and logs what it got: -t -- <file> <target>.
RSYNC = """#!/bin/sh
cat "$3" >> "$STUB_DIR/sent"
echo "$4" >> "$STUB_DIR/calls"
$RSYNC_RSH u@h rsync --server . ./
read -r _ code < "$STUB_DIR/codes"
sed 1d "$STUB_DIR/codes" > "$STUB_DIR/rest"
mv "$STUB_DIR/rest" "$STUB_DIR/codes"
exit "${code:-0}"
"""
# Logs one argument on each line.
SSH = """#!/bin/sh
printf '%s\\n' "$@" >> "$STUB_DIR/args"
read -r code _ < "$STUB_DIR/codes"
exit "${code:-0}"
"""
# Under the real rsync: fails with 255 as many times as "fails" has lines, then runs the server side
# in the folder "remote".
REAL_SSH = """#!/bin/sh
echo call >> "$STUB_DIR/calls"
if [ -s "$STUB_DIR/fails" ]; then
  sed 1d "$STUB_DIR/fails" > "$STUB_DIR/rest"
  mv "$STUB_DIR/rest" "$STUB_DIR/fails"
  exit 255
fi
while [ "$1" != rsync ]; do shift; done
cd "$STUB_DIR/remote" && exec "$@"
"""


def program(path, text):
    path.write_text(text)
    path.chmod(0o755)


class RetryTests(unittest.TestCase):
    def deploy(self, tmp, item, **env):
        path = f"{tmp}{os.pathsep}{os.environ['PATH']}"
        return subprocess.run(
            ["sh", str(HERE / "deploy.sh"), "--rrsync", "u@h:", item],
            env={"PATH": path, "STUB_DIR": str(tmp), "SITE_DEPLOY_WAITS": "0 0", **env},
            capture_output=True, text=True, timeout=60,
        )

    def run_deploy(self, item, codes, **env):
        """The finished run, the targets of the rsync calls, and all that they sent."""
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            program(tmp / "rsync", RSYNC)
            program(tmp / "ssh", SSH)
            (tmp / "codes").write_text("".join(f"{s} {r}\n" for s, r in codes) + "0 0\n")
            for name in ("calls", "sent", "args"):
                (tmp / name).write_text("")
            run = self.deploy(tmp, item, **env)
            self.ssh_args = (tmp / "args").read_text().splitlines()
            return run, (tmp / "calls").read_text().split(), (tmp / "sent").read_text()

    def test_a_failed_connection_is_tried_again_with_the_same_file(self):
        for item, name in (("redirect", "htaccess-redirect"), ("cache-rules", "htaccess")):
            with self.subTest(item=item):
                run, calls, sent = self.run_deploy(item, [(255, 255), (255, 12), (0, 0)])
                self.assertEqual(run.returncode, 0, run.stderr)
                self.assertEqual(calls, ["u@h:./"] * 3)
                self.assertEqual(sent, (HERE / name).read_text() * 3)
                self.assertEqual(run.stderr.count("ssh failed"), 2)

    def test_a_good_upload_is_sent_once(self):
        run, calls, _ = self.run_deploy("redirect", [(0, 0)])
        self.assertEqual((run.returncode, len(calls)), (0, 1), run.stderr)

    def test_a_server_that_never_answers_fails_the_run(self):
        run, calls, _ = self.run_deploy("redirect", [(255, 12)] * 9)
        self.assertEqual((run.returncode, len(calls)), (12, 3), run.stderr)

    def test_another_error_fails_at_once(self):
        for ssh, rsync in ((0, 1), (1, 12), (0, 23), (127, 127)):
            with self.subTest(ssh=ssh, rsync=rsync):
                run, calls, _ = self.run_deploy("redirect", [(ssh, rsync), (0, 0)])
                self.assertEqual((run.returncode, len(calls)), (rsync, 1), run.stderr)

    def test_the_ssh_command_of_the_caller_is_kept(self):
        rest = ["u@h", "rsync", "--server", ".", "./"]
        for rsh, args in (("", []), ("ssh -i k -o A=b", ["-i", "k", "-o", "A=b"]),
                          ("ssh -i 'my key'", ["-i", "my key"])):
            with self.subTest(rsh=rsh):
                run, _, _ = self.run_deploy("redirect", [(0, 0)], RSYNC_RSH=rsh)
                self.assertEqual((run.returncode, self.ssh_args), (0, args + rest), run.stderr)

    @unittest.skipUnless(shutil.which("rsync"), "no rsync")
    def test_the_real_rsync_is_tried_again_each_time_ssh_ends_with_255(self):
        # rsync itself ends with 255 or 12 here, as it happens, so one run would prove little.
        for turn in range(10):
            with self.subTest(turn=turn), tempfile.TemporaryDirectory() as t:
                tmp = Path(t)
                program(tmp / "ssh", REAL_SSH)
                (tmp / "remote").mkdir()
                (tmp / "fails").write_text("x\nx\n")
                run = self.deploy(tmp, "redirect")
                self.assertEqual(run.returncode, 0, run.stderr)
                self.assertEqual(len((tmp / "calls").read_text().split()), 3)
                self.assertEqual([f.name for f in (tmp / "remote").iterdir()], [".htaccess"])
                self.assertEqual((tmp / "remote/.htaccess").read_text(),
                                 (HERE / "htaccess-redirect").read_text())

    def test_bad_waits_are_refused(self):
        for waits in ("x", "1;2", "-1", "*"):
            with self.subTest(waits=waits):
                run, calls, _ = self.run_deploy("redirect", [], SITE_DEPLOY_WAITS=waits)
                self.assertEqual((run.returncode, calls), (2, []), run.stderr)

    def test_the_redirect_job_has_a_connect_timeout_and_time_for_every_try(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        job = text[text.index("\n  redirect:\n"):text.index("\n  pages:\n")]
        limits = [int(s) for s in re.findall(r"ssh -i [^\n]* -o ConnectTimeout=(\d+) ", job)]
        self.assertEqual(len(limits), 2, "the upload and the way back")
        script = (HERE / "deploy.sh").read_text(encoding="utf-8")
        waits = [int(s) for s in re.search(r"SITE_DEPLOY_WAITS-([\d ]+)\}", script).group(1).split()]
        uploads = sum(limit * (len(waits) + 1) + sum(waits) for limit in limits)
        minutes = int(re.search(r"timeout-minutes: (\d+)", job).group(1))
        # 10 minutes for the other steps: the ones before the upload took 5.5 on 2026-12-25.
        self.assertGreaterEqual(minutes * 60, uploads + 10 * 60)


if __name__ == "__main__":
    unittest.main()
