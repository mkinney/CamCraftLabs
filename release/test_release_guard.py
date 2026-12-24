"""Release workflows publish only from this repository's main (CamCraftLabs#376).

Runs the guard step of every release workflow (the nc-lint release jobs, in
this repository's plugin-release.yml since CamCraftLabs#860, and the release
workflow of each public plugin repository under release/*/repo/) against real
git repositories: a tag on main passes, a tag on a side branch is
refused, and so is a tag on an unrelated history. Runs the plugin workflows'
source.toml step too: another source repository is refused. Checks, with
release_rules.problems, that the guard comes first and that every job that can
write publishes from the `release` environment, and shows that this check fails
on edited copies that break each rule. Original tests.
"""

import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from release_rules import (  # noqa: E402
    GUARD, MACHINABILITY, NCLINT, OTHER_SOURCES, SOURCE, SOURCE_REPO, all_workflows, can_write,
    checkout_repositories, code, jobs, named, needs_of, plugin_workflows, problems, read, run_block, source_of,
)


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
            self.assertEqual(problems(read(path), plugin=True, source_repo=source_of(path)), [], path)
        self.assertEqual(problems(read(NCLINT), plugin=False), [], NCLINT)

    def test_the_plugin_source_checkout_names_this_repository(self):
        for path in plugin_workflows():
            self.assertIn(f"          repository: {SOURCE_REPO}\n", read(path))

    def test_only_nc2sc_has_another_source_and_its_workflow_checks_out_just_the_two(self):
        # CamCraftLabs#1166. The other plugins' workflows name CamCraftLabs alone.
        self.assertEqual(OTHER_SOURCES, {"solidcraft-nc2sc": "mkinney/nc2sc"})
        others = [path for path in plugin_workflows() if source_of(path) != SOURCE_REPO]
        self.assertEqual(len(others), 1)
        text = read(others[0])
        self.assertEqual(checkout_repositories(text), ["mkinney/nc2sc", SOURCE_REPO])
        # Held to the rule of the other plugins, or with a third repository, it fails.
        self.assertIn(f"checkouts of other repositories: ['mkinney/nc2sc', '{SOURCE_REPO}']",
                      problems(text, plugin=True))
        wrong = text.replace("repository: mkinney/nc2sc\n", "repository: someone/nc2sc\n")
        self.assertIn(f"checkouts of other repositories: ['someone/nc2sc', '{SOURCE_REPO}']",
                      problems(wrong, plugin=True, source_repo="mkinney/nc2sc"))
        # The other plugins may not take their code from nc2sc.
        labs = read(MACHINABILITY).replace(f"repository: {SOURCE_REPO}\n", "repository: mkinney/nc2sc\n")
        self.assertIn("checkouts of other repositories: ['mkinney/nc2sc']", problems(labs, plugin=True))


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

    def test_no_writer_at_all_fails(self):
        # The release job cut off: nothing can write, nothing publishes.
        text = self.good[:self.good.index("\n  release:\n") + 1]
        self.assertEqual(problems(text, plugin=True), ["no job can write"])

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

    def test_a_comment_or_blank_line_in_a_block_list_needs_passes(self):
        text = self.edit("    needs: build\n", "    needs:\n      # the guarded job\n\n      - build # guard\n")
        self.assertEqual(needs_of(jobs(text)["release"]), {"build"})
        self.assertEqual(problems(text, plugin=True), [])
        self.assertEqual(needs_of("  a:\n    needs:\n      - x\n      # y\n      - z\n    steps:\n"), {"x", "z"})

    def test_a_comment_that_mentions_repository_passes(self):
        text = self.edit("name: release\n", "# The source repository: always CamCraftLabs.\nname: release\n")
        self.assertEqual(problems(text, plugin=True), [])

    def test_an_indented_comment_that_names_the_source_output_passes(self):
        text = self.edit(f"          repository: {SOURCE_REPO}\n",
                         f"          # not repository: ${{{{ steps.source.outputs.repository }}}}\n"
                         f"          repository: {SOURCE_REPO} # fixed (CamCraftLabs#376)\n")
        self.assertEqual(checkout_repositories(text), [SOURCE_REPO])
        self.assertEqual(problems(text, plugin=True), [])

    def test_a_second_checkout_of_this_repository_passes(self):
        text = self.edit(f"          repository: {SOURCE_REPO}\n",
                         f"          repository: {SOURCE_REPO}\n          # again\n          repository: {SOURCE_REPO}\n")
        self.assertEqual(checkout_repositories(text), [SOURCE_REPO, SOURCE_REPO])
        self.assertEqual(problems(text, plugin=True), [])

    def test_no_source_checkout_fails(self):
        found = problems(self.edit(f"          repository: {SOURCE_REPO}\n", ""), plugin=True)
        self.assertIn("checkouts of other repositories: []", found)

    def test_any_write_scope_counts_as_a_writer(self):
        for scope in ("contents: write # publish", "pull-requests: write", "packages: write", "id-token: write"):
            job = f"  x:\n    permissions:\n      {scope}\n    steps:\n"
            self.assertTrue(can_write(job), scope)
        self.assertTrue(can_write("  x:\n    permissions: write-all\n"))
        self.assertFalse(can_write("  x:\n    permissions:\n      contents: read\n      # contents: write\n"))

    def test_a_writer_with_a_comment_and_no_environment_fails(self):
        # Only the comment kept the writer visible to the old check's
        # substring search: a `git push` writer with no `gh release` and no
        # environment must still be caught.
        text = self.edit("      contents: write\n", "      contents: write # git push below\n")
        text = text.replace("    environment: release\n", "", 1)
        self.assertIn("release: writes outside the release environment", problems(text, plugin=True))

    def test_code_drops_comments(self):
        self.assertEqual(code("a: 1 # x\n  # y\nb: 2"), "a: 1\n\nb: 2")


class SourceStep(unittest.TestCase):
    """The plugin workflows' source.toml step, run on a few source.toml files."""

    COMMIT = "0123456789abcdef0123456789abcdef01234567"
    LABS = "89abcdef0123456789abcdef0123456789abcdef"

    def toml(self, path, repo=None, commit=COMMIT, labs=LABS):
        """A source.toml for the workflow `path`; nc2sc's has the CamCraftLabs commit too."""
        text = f'repository = "{repo or source_of(path)}"\ncommit = "{commit}"\n'
        return text if source_of(path) == SOURCE_REPO or labs is None else text + f'labs_commit = "{labs}"\n'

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

    def test_the_plugins_own_source_passes(self):
        for path in plugin_workflows():
            r, got = self.run_source(path, self.toml(path))
            self.assertEqual(r.returncode, 0, f"{path}: {r.stderr}")
            labs = "" if source_of(path) == SOURCE_REPO else f"labs_commit={self.LABS}\n"
            self.assertEqual(got, f"commit={self.COMMIT}\n{labs}")

    def test_another_repository_is_refused(self):
        for path in plugin_workflows():
            own = source_of(path)
            wrong = {"someone/CamCraftLabs", "mkinney/CamCraftLabs-fork", "mkinney/camcraftlabs", SOURCE_REPO,
                     "mkinney/nc2sc", "someone/nc2sc", "mkinney/nc2sc-fork", "mkinney/NC2SC"} - {own}
            for repo in sorted(wrong):
                r, got = self.run_source(path, self.toml(path, repo))
                self.assertNotEqual(r.returncode, 0, f"{path}: {repo}")
                self.assertIn(f"repository must be {own}", r.stderr)
                self.assertEqual(got, "")

    def test_a_commit_that_is_not_a_full_one_is_refused(self):
        for path in plugin_workflows():
            for bad in ("0" * 40, self.COMMIT[:12], "main", "v0.1.0", self.COMMIT.upper(), ""):
                r, got = self.run_source(path, self.toml(path, commit=bad))
                self.assertNotEqual(r.returncode, 0, f"{path}: {bad}")
                self.assertIn("source.toml: set commit to the full", r.stderr)
                self.assertEqual(got, "")

    def test_nc2sc_needs_the_full_camcraftlabs_commit_too(self):
        path = next(p for p in plugin_workflows() if source_of(p) != SOURCE_REPO)
        for bad in (None, "0" * 40, self.LABS[:12], "main"):
            r, got = self.run_source(path, self.toml(path, labs=bad))
            self.assertNotEqual(r.returncode, 0, bad)
            self.assertIn("set labs_commit to the full CamCraftLabs commit", r.stderr)
            self.assertEqual(got, "")

    def test_the_template_source_toml_names_the_plugins_source(self):
        for path in plugin_workflows():
            repo = os.path.dirname(os.path.dirname(os.path.dirname(path)))
            self.assertIn(f'repository = "{source_of(path)}"', read(os.path.join(repo, "source.toml")))


if __name__ == "__main__":
    unittest.main()
