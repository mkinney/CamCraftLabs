"""Release workflows publish only from this repository's main (CamCraftLabs#376).

Runs the guard step of every release workflow (nc-lint's in this repository and
the release workflow of each public plugin repository under release/*/repo/)
against real git repositories: a tag on main passes, a tag on a side branch is
refused, and so is a tag on an unrelated history. Runs the plugin workflows'
source.toml step too: another source repository is refused. Checks that the
guard comes first and that every job that can write publishes from the
`release` environment, and shows that this check fails on edited copies that
break each rule. Original tests.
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
MACHINABILITY = os.path.join(ROOT, "release", "solidcraft-machinability", "repo", ".github", "workflows",
                             "release.yml")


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


def needs_of(job):
    """The jobs that a job `needs:`, in the one-line or the block-list form."""
    m = re.search(r"(?m)^    needs:[ \t]*(.*)$", job)
    if not m:
        return set()
    inline = m.group(1).strip()
    if inline:
        return {n.strip() for n in inline.strip("[]").split(",") if n.strip()}
    names = set()
    for line in job[m.end():].split("\n")[1:]:
        item = re.match(r"^      - ([A-Za-z0-9_-]+)\s*$", line)
        if not item:
            break
        names.add(item.group(1))
    return names


def checkout_repositories(text):
    """The `repository:` keys of the workflow's steps (comments are not keys)."""
    return re.findall(r"(?m)^\s+repository:\s*(\S.*?)\s*$", text)


def can_write(job):
    return re.search(r"(?m)^\s+(contents:\s*write|permissions:\s*write-all)\s*$", job) is not None


def problems(text, plugin):
    """Every way a release workflow breaks the #376 rules; empty when it keeps them all."""
    found = []
    all_jobs = jobs(text)
    guarded = {n for n, j in all_jobs.items() if named(j, GUARD)}
    if not guarded:
        found.append("no guard step")
    for name in guarded:
        order = steps(all_jobs[name])
        # Only the full checkout comes before the guard.
        if order.index(named(all_jobs[name], GUARD)) != 1:
            found.append(f"{name}: the guard is not the second step")
        checkout = order[0]
        if "uses: actions/checkout@" not in checkout or "fetch-depth: 0" not in checkout:
            found.append(f"{name}: the guard does not follow a fetch-depth 0 checkout")
        if "repository:" in checkout:
            found.append(f"{name}: the guard checks out another repository")
    writers = [n for n, j in all_jobs.items() if can_write(j)]
    if not writers:
        found.append("no job can write")
    for name in writers:
        job = all_jobs[name]
        if "\n    environment: release\n" not in job:
            found.append(f"{name}: writes outside the release environment")
        if name not in guarded and not needs_of(job) & guarded:
            found.append(f"{name}: writes with no guard before it")
    for name, job in all_jobs.items():
        if name not in writers and re.search(r"gh release (create|edit|upload|delete)", job):
            found.append(f"{name}: publishes without write access")
    if plugin:
        build = all_jobs.get("build", "")
        source = named(build, SOURCE) if build else None
        guard = named(build, GUARD) if build else None
        if source is None:
            found.append("build: no source.toml step")
        elif guard is None or steps(build).index(guard) > steps(build).index(source):
            found.append("build: source.toml is read before the guard")
        if "steps.source.outputs.repository" in text:
            found.append("the source repository comes from source.toml")
        if checkout_repositories(text) != [SOURCE_REPO]:
            found.append(f"checkouts of other repositories: {checkout_repositories(text)}")
    return found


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
        # A history that shares no commit with main.
        git(origin, "switch", "-q", "--orphan", "other")
        git(origin, "commit", "-q", "--allow-empty", "-m", "unrelated")
        cls.orphan = git(origin, "rev-parse", "HEAD")
        git(origin, "tag", "v8.8.8")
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

    def test_a_tag_on_an_unrelated_history_is_refused(self):
        for path, (script,) in self.scripts.items():
            r = self.run_guard(script, self.work, self.orphan)
            self.assertNotEqual(r.returncode, 0, path)
            self.assertIn(f"refused: commit {self.orphan} is not on this repository's main", r.stdout)
            self.assertNotIn("on main:", r.stdout)

    def test_no_main_branch_is_refused(self):
        for path, (script,) in self.scripts.items():
            r = self.run_guard(script, self.nomain, self.trunk)
            self.assertNotEqual(r.returncode, 0, path)
            self.assertIn("refused: this repository has no main branch", r.stdout)


class Layout(unittest.TestCase):
    """Every release workflow here keeps the rules: the guard first, the source
    repository fixed, every writing job in the `release` environment."""

    def test_every_release_workflow_keeps_the_rules(self):
        for path in plugin_workflows():
            self.assertEqual(problems(read(path), plugin=True), [], path)
        self.assertEqual(problems(read(NCLINT), plugin=False), [], NCLINT)

    def test_the_plugin_source_checkout_names_this_repository(self):
        for path in plugin_workflows():
            self.assertIn(f"          repository: {SOURCE_REPO}\n", read(path))


class Checker(unittest.TestCase):
    """`problems` finds each broken rule in an edited copy of the machinability
    workflow, and passes the harmless edits."""

    def setUp(self):
        self.good = read(MACHINABILITY)
        self.guard = named(jobs(self.good)["build"], GUARD)

    def edit(self, old, new):
        self.assertIn(old, self.good)
        return self.good.replace(old, new, 1)

    def test_the_real_workflow_passes(self):
        self.assertEqual(problems(self.good, plugin=True), [])

    def test_a_workflow_without_the_guard_fails(self):
        self.assertIn("no guard step", problems(self.edit(self.guard, ""), plugin=True))

    def test_the_pre_376_plugin_workflow_fails(self):
        # The form of the release workflow before CamCraftLabs#376 (and of the
        # moldability copy on PR #375 when this was written): no guard, a
        # shallow checkout, the source repository read from source.toml.
        old = self.edit(self.guard, "")
        old = old.replace("          fetch-depth: 0\n          persist-credentials: false\n      - name: Tag",
                          "          persist-credentials: false\n      - name: Tag", 1)
        old = old.replace(f"          repository: {SOURCE_REPO}\n",
                          "          repository: ${{ steps.source.outputs.repository }}\n", 1)
        found = problems(old, plugin=True)
        self.assertIn("no guard step", found)
        self.assertIn("the source repository comes from source.toml", found)
        self.assertIn("build: source.toml is read before the guard", found)

    def test_the_guard_after_source_toml_fails(self):
        moved = self.edit(self.guard, "")
        at = moved.index("      - uses: dtolnay/rust-toolchain@")
        moved = moved[:at] + self.guard + moved[at:]
        found = problems(moved, plugin=True)
        self.assertIn("build: the guard is not the second step", found)
        self.assertIn("build: source.toml is read before the guard", found)

    def test_a_shallow_checkout_before_the_guard_fails(self):
        found = problems(self.edit("          fetch-depth: 0\n          persist-credentials: false\n      - name: The",
                                   "          persist-credentials: false\n      - name: The"), plugin=True)
        self.assertIn("build: the guard does not follow a fetch-depth 0 checkout", found)

    def test_a_writer_outside_the_release_environment_fails(self):
        found = problems(self.edit("    environment: release\n", ""), plugin=True)
        self.assertIn("release: writes outside the release environment", found)

    def test_a_writer_with_no_guard_before_it_fails(self):
        found = problems(self.edit("    needs: build\n", ""), plugin=True)
        self.assertIn("release: writes with no guard before it", found)

    def test_publishing_from_a_job_without_write_access_fails(self):
        found = problems(self.edit("      contents: write\n", "      contents: read\n"), plugin=True)
        self.assertIn("release: publishes without write access", found)

    def test_another_source_repository_fails(self):
        found = problems(self.edit(f"          repository: {SOURCE_REPO}\n",
                                   "          repository: someone/CamCraftLabs\n"), plugin=True)
        self.assertIn("checkouts of other repositories: ['someone/CamCraftLabs']", found)

    def test_a_block_list_needs_passes(self):
        text = self.edit("    needs: build\n", "    needs:\n      - build\n")
        self.assertEqual(problems(text, plugin=True), [])
        self.assertEqual(needs_of(jobs(text)["release"]), {"build"})

    def test_needs_forms(self):
        self.assertEqual(needs_of("  a:\n    needs: [x, y]\n    steps:\n"), {"x", "y"})
        self.assertEqual(needs_of("  a:\n    needs: x\n"), {"x"})
        self.assertEqual(needs_of("  a:\n    needs:\n      - x\n      - y\n    steps:\n"), {"x", "y"})
        self.assertEqual(needs_of("  a:\n    steps:\n"), set())

    def test_a_comment_that_mentions_repository_passes(self):
        text = self.edit("name: release\n", "# The source repository: always CamCraftLabs.\nname: release\n")
        self.assertEqual(problems(text, plugin=True), [])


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
