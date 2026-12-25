"""The one-file uploads of deploy.sh are tried again when ssh fails (CamCraftLabs#1280).

A stub `rsync` in front of PATH fails as told, so no ssh, no network and no real wait are needed.
"""

import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKFLOW = HERE.parents[1] / ".github/workflows/labs-site.yml"
# Each call takes the next exit code of the file "codes" (0 when none is left) and logs what it got:
# the arguments are -t -- <file> <target>.
STUB = """#!/bin/sh
cat "$3" >> "$STUB_DIR/sent"
echo "$4" >> "$STUB_DIR/calls"
code=$(sed -n 1p "$STUB_DIR/codes")
sed 1d "$STUB_DIR/codes" > "$STUB_DIR/rest"
mv "$STUB_DIR/rest" "$STUB_DIR/codes"
exit "${code:-0}"
"""


class RetryTests(unittest.TestCase):
    def run_deploy(self, item, codes, waits="0 0"):
        """The finished run, the targets of the rsync calls, and all that they sent."""
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            (tmp / "rsync").write_text(STUB)
            (tmp / "rsync").chmod(0o755)
            (tmp / "codes").write_text("".join(f"{c}\n" for c in codes))
            for name in ("calls", "sent"):
                (tmp / name).write_text("")
            path = f"{tmp}{os.pathsep}{os.environ['PATH']}"
            run = subprocess.run(
                ["sh", str(HERE / "deploy.sh"), "--rrsync", "u@h:", item],
                env={"PATH": path, "STUB_DIR": t, "SITE_DEPLOY_WAITS": waits},
                capture_output=True, text=True, timeout=60,
            )
            return run, (tmp / "calls").read_text().split(), (tmp / "sent").read_text()

    def test_a_failed_connection_is_tried_again_with_the_same_file(self):
        for item, name in (("redirect", "htaccess-redirect"), ("cache-rules", "htaccess")):
            with self.subTest(item=item):
                run, calls, sent = self.run_deploy(item, [255, 255, 0])
                self.assertEqual(run.returncode, 0, run.stderr)
                self.assertEqual(calls, ["u@h:./"] * 3)
                self.assertEqual(sent, (HERE / name).read_text() * 3)
                self.assertEqual(run.stderr.count("ssh failed"), 2)

    def test_a_good_upload_is_sent_once(self):
        run, calls, _ = self.run_deploy("redirect", [0])
        self.assertEqual((run.returncode, len(calls)), (0, 1), run.stderr)

    def test_a_server_that_never_answers_fails_the_run(self):
        run, calls, _ = self.run_deploy("redirect", [255] * 9)
        self.assertEqual((run.returncode, len(calls)), (255, 3), run.stderr)

    def test_another_error_fails_at_once(self):
        for code in (1, 12, 23):
            with self.subTest(code=code):
                run, calls, _ = self.run_deploy("redirect", [code, 0])
                self.assertEqual((run.returncode, len(calls)), (code, 1), run.stderr)

    def test_bad_waits_are_refused(self):
        for waits in ("x", "1;2", "-1", "*"):
            with self.subTest(waits=waits):
                run, calls, _ = self.run_deploy("redirect", [0], waits)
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
