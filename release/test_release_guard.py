"""Release workflows publish only from this repository's main (CamCraftLabs#376).

Runs the guard step of every release workflow (nc-lint's in this repository and
the release workflow of each public plugin repository under release/*/repo/)
against real git repositories: a tag on main passes, a tag on a side branch is
refused. Runs the plugin workflows' source.toml step too: another source
repository is refused. Checks that the guard comes first and that every job
that can write publishes from the `release` environment. Original tests.
"""

import glob
import os
import re
import subprocess
import tempfile
import textwrap
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GUARD = "The tagged commit is on this repository's main"
SOURCE = "Source commit"
SOURCE_REPO = "mkinney/CamCraftLabs"
NCLINT = os.path.join(ROOT, ".github", "workflows", "nclint-release.yml")


def plugin_workflows():
    return sorted(glob.glob(os.path.join(ROOT, "release", "*", "repo", ".github", "workflows", "release.yml")))


def all_workflows():
    return plugin_workflows() + [NCLINT]


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def jobs(text):
    """{job name: its text}, for the jobs of a workflow file."""
    body = text[text.index("\njobs:\n") + 1:]
    starts = [(m.group(1), m.start()) for m in re.finditer(r"(?m)^  ([A-Za-z0-9_-]+):\n", body)]
    ends = [s for _, s in starts[1:]] + [len(body)]
    return {name: body[start:end] for (name, start), end in zip(starts, ends)}


def steps(job):
    """The job's steps, each as its own text, in order."""
    at = job.index("    steps:\n")
    body = job[at:]
    starts = [m.start() for m in re.finditer(r"(?m)^      - ", body)]
    return [body[s:e] for s, e in zip(starts, starts[1:] + [len(body)])]


def run_block(step):
    """The shell script of a step's `run: |`."""
    lines = step.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"^(\s*)run: \|$", line)
        if m:
            indent = len(m.group(1))
            block = []
            for rest in lines[i + 1:]:
                if rest.strip() and len(rest) - len(rest.lstrip()) <= indent:
                    break
                block.append(rest)
            return textwrap.dedent("\n".join(block)).strip() + "\n"
    raise AssertionError(f"no `run: |` in step:\n{step}")


def named(job, name):
    found = [s for s in steps(job) if re.search(rf"(?m)^      - name: {re.escape(name)}$", s)]
    return found[0] if found else None


def git_env():
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", GIT_AUTHOR_NAME="t",
               GIT_AUTHOR_EMAIL="t@example.invalid", GIT_COMMITTER_NAME="t",
               GIT_COMMITTER_EMAIL="t@example.invalid")
    return env


def git(cwd, *args):
    return subprocess.run(["git", "-C", cwd, *args], check=True, capture_output=True, text=True,
                          env=git_env()).stdout.strip()


class Guard(unittest.TestCase):
    """The guard step, run as the workflow runs it after its full checkout."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        origin = os.path.join(cls.tmp.name, "origin")
        os.makedirs(origin)
        git(origin, "init", "-q", "-b", "main")
        git(origin, "commit", "-q", "--allow-empty", "-m", "one")
        cls.old_main = git(origin, "rev-parse", "HEAD")
        git(origin, "commit", "-q", "--allow-empty", "-m", "two")
        cls.main = git(origin, "rev-parse", "HEAD")
        git(origin, "switch", "-q", "-c", "side")
        git(origin, "commit", "-q", "--allow-empty", "-m", "edited workflow")
        cls.side = git(origin, "rev-parse", "HEAD")
        git(origin, "tag", "v9.9.9")
        git(origin, "switch", "-q", "main")
        # What actions/checkout with fetch-depth 0 leaves: every branch under
        # refs/remotes/origin/, the tag checked out detached.
        cls.work = os.path.join(cls.tmp.name, "work")
        subprocess.run(["git", "clone", "-q", origin, cls.work], check=True, env=git_env())
        git(cls.work, "checkout", "-q", "--detach", "v9.9.9")
        # A repository with no main branch at all.
        cls.nomain = os.path.join(cls.tmp.name, "nomain")
        os.makedirs(cls.nomain)
        git(cls.nomain, "init", "-q", "-b", "trunk")
        git(cls.nomain, "commit", "-q", "--allow-empty", "-m", "one")
        cls.trunk = git(cls.nomain, "rev-parse", "HEAD")
        cls.scripts = {}
        for path in all_workflows():
            hits = [named(j, GUARD) for j in jobs(read(path)).values()]
            cls.scripts[path] = [run_block(s) for s in hits if s]

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def run_guard(self, script, cwd, sha):
        env = git_env()
        env["SHA"] = sha
        return subprocess.run(["bash", "-e", "-c", script], cwd=cwd, env=env, capture_output=True, text=True)

    def test_every_release_workflow_has_the_same_guard(self):
        self.assertIn(NCLINT, self.scripts)
        self.assertTrue(plugin_workflows(), "no release/*/repo workflow found")
        texts = set()
        for path, found in self.scripts.items():
            self.assertEqual(len(found), 1, f"{path}: one guard step")
            texts.add(found[0])
        self.assertEqual(len(texts), 1, "the guard steps differ")

    def test_a_tag_on_main_passes(self):
        for path, (script,) in self.scripts.items():
            for sha in (self.main, self.old_main):
                r = self.run_guard(script, self.work, sha)
                self.assertEqual(r.returncode, 0, f"{path}: {r.stdout}{r.stderr}")
                self.assertIn(f"on main: {sha}", r.stdout)

    def test_a_tag_on_a_side_branch_is_refused(self):
        for path, (script,) in self.scripts.items():
            r = self.run_guard(script, self.work, self.side)
            self.assertNotEqual(r.returncode, 0, path)
            self.assertIn(f"refused: commit {self.side} is not on this repository's main", r.stdout)
            self.assertNotIn("on main:", r.stdout)

    def test_no_main_branch_is_refused(self):
        for path, (script,) in self.scripts.items():
            r = self.run_guard(script, self.nomain, self.trunk)
            self.assertNotEqual(r.returncode, 0, path)
            self.assertIn("refused: this repository has no main branch", r.stdout)


class Layout(unittest.TestCase):
    """Where the guard sits, and the `release` environment."""

    def test_the_guard_runs_before_anything_else(self):
        for path in all_workflows():
            for name, job in jobs(read(path)).items():
                guard = named(job, GUARD)
                if not guard:
                    continue
                order = steps(job)
                at = order.index(guard)
                # Only the full checkout comes before it.
                self.assertEqual(at, 1, f"{path} {name}: the guard must be the second step")
                checkout = order[0]
                self.assertIn("uses: actions/checkout@", checkout)
                self.assertIn("fetch-depth: 0", checkout)
                self.assertNotIn("repository:", checkout)

    def test_every_job_that_can_write_runs_in_the_release_environment_after_the_guard(self):
        for path in all_workflows():
            all_jobs = jobs(read(path))
            guarded = {n for n, j in all_jobs.items() if named(j, GUARD)}
            writers = [n for n, j in all_jobs.items() if "contents: write" in j]
            self.assertTrue(writers, path)
            for name in writers:
                job = all_jobs[name]
                self.assertIn("\n    environment: release\n", job, f"{path} {name}")
                needs = re.search(r"(?m)^    needs: \[?([A-Za-z0-9_, -]+)\]?$", job)
                before = {n.strip() for n in needs.group(1).split(",")} if needs else set()
                self.assertTrue(name in guarded or before & guarded, f"{path} {name}: no guard before it")
            for name, job in all_jobs.items():
                if name not in writers:
                    self.assertNotIn("gh release create", job, f"{path} {name}")

    def test_the_plugin_source_is_always_this_repository(self):
        for path in plugin_workflows():
            text = read(path)
            build = jobs(text)["build"]
            order = steps(build)
            source = named(build, SOURCE)
            self.assertIsNotNone(source, path)
            self.assertLess(order.index(named(build, GUARD)), order.index(source), path)
            self.assertNotIn("steps.source.outputs.repository", text)
            self.assertIn(f"          repository: {SOURCE_REPO}\n", text)
            self.assertEqual(text.count("repository:"), 1, f"{path}: one checkout of another repository")


class SourceStep(unittest.TestCase):
    """The plugin workflows' source.toml step, run on a few source.toml files."""

    COMMIT = "0123456789abcdef0123456789abcdef01234567"

    def run_source(self, path, toml):
        script = run_block(named(jobs(read(path))["build"], SOURCE))
        with tempfile.TemporaryDirectory() as tmp:
            with open(os.path.join(tmp, "source.toml"), "w") as f:
                f.write(toml)
            out = os.path.join(tmp, "out")
            env = dict(os.environ, GITHUB_OUTPUT=out)
            r = subprocess.run(["bash", "-e", "-c", script], cwd=tmp, env=env, capture_output=True, text=True)
            got = read(out) if os.path.exists(out) else ""
        return r, got

    def test_this_repository_passes(self):
        for path in plugin_workflows():
            r, got = self.run_source(path, f'repository = "{SOURCE_REPO}"\ncommit = "{self.COMMIT}"\n')
            self.assertEqual(r.returncode, 0, f"{path}: {r.stderr}")
            self.assertEqual(got, f"commit={self.COMMIT}\n")

    def test_another_repository_is_refused(self):
        for path in plugin_workflows():
            for repo in ("someone/CamCraftLabs", "mkinney/CamCraftLabs-fork", "mkinney/camcraftlabs"):
                r, got = self.run_source(path, f'repository = "{repo}"\ncommit = "{self.COMMIT}"\n')
                self.assertNotEqual(r.returncode, 0, f"{path}: {repo}")
                self.assertIn("repository must be mkinney/CamCraftLabs", r.stderr)
                self.assertEqual(got, "")

    def test_the_template_source_toml_names_this_repository(self):
        for path in plugin_workflows():
            repo = os.path.dirname(os.path.dirname(os.path.dirname(path)))
            self.assertIn(f'repository = "{SOURCE_REPO}"', read(os.path.join(repo, "source.toml")))


if __name__ == "__main__":
    unittest.main()
