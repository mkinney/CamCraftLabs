"""wiring_check.py's unit tests (CamCraftLabs#93, #162): the real helper over
small git trees shaped like CamCraft's `crates/app/src/mcp`, one commit as
CamCraft main 7c5feac has it (not wired) and one with the wiring."""

import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import wiring_check as wc  # noqa: E402  (the helper's own directory)

HELPER = os.path.join(HERE, "..", "wiring_check.py")

# The shape of provider.rs on CamCraft main 7c5feac (2026-12-10), in our words.
UNWIRED = """\
pub fn tools(provider: Provider) -> Vec<Value> {
    tools_in(provider, ToolSet::Full)
}

pub fn tools_in(provider: Provider, set: ToolSet) -> Vec<Value> {
    tools_with_external(provider, set, &[])
}

pub fn tools_with_external(provider: Provider, set: ToolSet, external: &[ExternalTool]) -> Vec<Value> {
    if set == ToolSet::Full { vec![] } else { vec![] }
}
"""

WIRED = """\
pub fn tools_in(provider: Provider, set: ToolSet) -> Vec<Value> {
    let external = running_external_tools();
    if external.is_empty() { return tools_with_external(provider, set, &[]); }
    tools_with_external(provider, set, &external)
}
"""

CLIENT = "impl ExternalClient { pub fn connect() {} }\nfn t() { ExternalClient::connect(); }\n"
CALLER = "fn start() { let c = ExternalClient::connect(); }\n"


def git(cwd, *args):
    return subprocess.run(["git", "-C", cwd, *args], check=True,
                          capture_output=True, text=True).stdout.strip()


class HelpersTest(unittest.TestCase):
    def test_body_of_tools_in(self):
        body = wc.tools_in_body(UNWIRED)
        self.assertIn("tools_with_external(provider, set, &[])", body)
        self.assertNotIn("ToolSet::Full", body)

    def test_no_tools_in(self):
        self.assertIsNone(wc.tools_in_body("pub fn tools() {}\n"))

    def test_empty_list_is_not_wired(self):
        self.assertFalse(wc.passes_external(wc.tools_in_body(UNWIRED)))
        self.assertFalse(wc.passes_external("tools_with_external(p, s, & [ ])"))
        self.assertFalse(wc.passes_external("vec![]"))

    def test_a_list_is_wired(self):
        self.assertTrue(wc.passes_external(wc.tools_in_body(WIRED)))
        self.assertTrue(wc.passes_external(
            "tools_with_external(provider, set, &external_tools(prefs))"))

    def test_callers_leave_out_the_client_and_tests(self):
        paths = ["crates/app/src/mcp/external_client.rs",
                 "crates/app/src/mcp/external_client/tests.rs",
                 "crates/app/tests/mcp.rs",
                 "crates/app/src/mcp/provider_tests.rs",
                 "crates/app/src/chat/session.rs"]
        self.assertEqual(wc.connect_callers(paths), ["crates/app/src/chat/session.rs"])


class GuideTest(unittest.TestCase):
    def test_guide_gives_the_command(self):
        guide = os.path.join(HERE, "..", "..", "..", "docs", "camcraft-audit.md")
        with open(guide, encoding="utf-8") as fh:
            text = fh.read()
        self.assertIn("python3 pilot/camcraft-audit/wiring_check.py --camcraft", text)


class CommitTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.camcraft = os.path.join(self.tmp.name, "camcraft")
        git(self.tmp.name, "init", "-q", self.camcraft)
        self.write("crates/app/src/mcp/provider.rs", UNWIRED)
        self.write("crates/app/src/mcp/external_client.rs", CLIENT)
        self.unwired = self.commit("unwired")
        self.write("crates/app/src/mcp/provider.rs", WIRED)
        self.half = self.commit("tools_in only")
        self.write("crates/app/src/chat/session.rs", CALLER)
        self.wired = self.commit("wired")

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel, text):
        path = os.path.join(self.camcraft, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text)

    def commit(self, msg):
        git(self.camcraft, "add", ".")
        git(self.camcraft, "-c", "user.name=t", "-c", "user.email=t@example.invalid",
            "commit", "-q", "-m", msg)
        return git(self.camcraft, "rev-parse", "HEAD")

    def run_helper(self, commit):
        return subprocess.run([sys.executable, HELPER, "--camcraft", self.camcraft,
                               "--commit", commit], capture_output=True, text=True)

    def test_unwired_commit_exits_1(self):
        run = self.run_helper(self.unwired)
        self.assertEqual(run.returncode, 1, run.stderr)
        self.assertIn("tools_in passes external tools: no", run.stdout)
        self.assertIn("called outside its module: no", run.stdout)
        self.assertIn("waits for CamCraft #3813", run.stdout)

    def test_tools_in_alone_is_not_enough(self):
        code, lines = wc.check(self.camcraft, self.half)
        self.assertEqual(code, 1)
        self.assertIn("tools_in passes external tools: yes", lines)

    def test_wired_commit_exits_0(self):
        run = self.run_helper(self.wired)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("crates/app/src/chat/session.rs", run.stdout)
        self.assertIn("go on with step 2", run.stdout)
        # The checkout is only read: still on the last commit, nothing changed.
        self.assertEqual(git(self.camcraft, "status", "--porcelain"), "")

    def test_bad_commit_exits_2(self):
        run = self.run_helper("no-such-rev")
        self.assertEqual(run.returncode, 2)
        self.assertIn("cannot read commit", run.stderr)

    def test_missing_tools_in_exits_2(self):
        self.write("crates/app/src/mcp/provider.rs", "pub fn tools() {}\n")
        code, lines = wc.check(self.camcraft, self.commit("renamed"))
        self.assertEqual(code, 2)
        self.assertIn("no fn tools_in", lines[0])


if __name__ == "__main__":
    unittest.main()
