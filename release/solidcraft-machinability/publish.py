"""One release of the machinability SolidCraft plugin, end to end (CamCraftLabs#222).

From the CamCraftLabs main commit that has the plugin at the new version:

1. refuse, before any build: a commit that is not on CamCraftLabs main, a tag
   that is not newer than every published release, and a tag the repository
   already has (unless it is this release's own tag from a run that stopped
   after its push: see 4; or it is the latest published release, which this
   finishes: see 5);
2. build the package from a snapshot of that commit (build-package.sh), package
   it with `plugin-release package` (the manifest's version must be the tag's,
   `updates.github` the plugin repository), run its test cases through SolidCraft
   headless (`plugin test --require-cases`) on the zip's unpacked files plus the
   package's `tests/` - the same files the release workflow tests - and run
   `plugin check`;
3. fill the plugin repository (repo_files.py): on the first release write it
   with make-repo.sh, on a later one clone it and replace its files with the
   reviewed ones; set `commit` in source.toml, add the CHANGELOG.md section
   (`--notes`), write solidcraft-workshop.json from the package (workshop.py,
   CamCraftLabs#558), and check that it holds only the files the owner allowed,
   with no secret or local path in them and a Workshop file within its rules;
4. with `--go` only: create the public repository on the first release
   (pre-approved by the owner on CamCraftLabs#222), push, push the tag, wait for
   the release workflow, check the published release as SolidCraft reads it
   and, when there was an earlier release, run the install/update dry run
   (dry_run.py) from the old release to the new one. When the tag is already
   there with no release (an earlier run stopped after its push, or its
   workflow failed) and the prepared repository is exactly the tagged commit,
   it pushes nothing and runs the tag's failed workflow again.
5. when the tag is the latest published release (an earlier run stopped
   after publishing, before the check and the dry run), its tag is the
   repository's main commit and its source.toml names --commit, it builds and
   pushes nothing and with `--go` only finishes the check and the dry run.

Without `--go` nothing is pushed or created; it prints what it would do (on
the finish path of 5, it runs the read-only checks and stops).

    python3 -I publish.py --commit <sha> --tag v1.0.0 --notes notes.md [--go]

A plugin whose code is in another repository (plugins.SOURCES, CamCraftLabs#1166) takes --commit from
there and the release folder and the tool from --labs-commit; each must be on its repository's main.

Original script.
"""

import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import dry_run  # noqa: E402
from release_args import bare, check_args, must_be_newer, need_tar_filters, newest  # noqa: E402
from repo_files import ALLOWED, CORE, EXTRAS, add_notes, has_section, only_allowed, refresh, set_source  # noqa: E402,F401
from repo_files import files_of as repo_files_of  # noqa: E402,F401
import source_repo  # noqa: E402
import plugins  # noqa: E402  (--plugin: one of plugins.PLUGINS, machinability by default, CamCraftLabs#371)
import workshop  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
REL, PLUGIN_REPO, PLUGIN_ID, DESCRIPTION = plugins.PLUGINS[dry_run.PLUGIN_ID]
GUIDE = plugins.GUIDES[dry_run.PLUGIN_ID]
SOURCE_REPO = source_repo.LABS


class Shell:
    """Runs commands; tests replace it with a fake."""

    def run(self, args, cwd=None, check=True):
        done = subprocess.run(args, cwd=cwd, capture_output=True, text=True, check=False)
        if check and done.returncode != 0:
            said = (done.stderr or done.stdout).strip()
            raise SystemExit(f"`{' '.join(args[:4])}` failed ({done.returncode}): {said}")
        return done

    def sleep(self, seconds):
        time.sleep(seconds)


def on_main(sh, commit):
    sh.run(["git", "-C", ROOT, "fetch", "--quiet", "origin", "main"])
    r = sh.run(["git", "-C", ROOT, "merge-base", "--is-ancestor", commit, "origin/main"], check=False)
    if r.returncode != 0:
        raise SystemExit(f"{commit} is not on CamCraftLabs main: release only merged, reviewed code")
    return f"source: CamCraftLabs {commit} is on main"


def snapshot(sh, commit, dest, root=ROOT):
    """The files of `commit`, without touching any checkout."""
    archive = dest + ".tar"
    sh.run(["git", "-C", root, "archive", "--format=tar", "-o", archive, commit])
    os.makedirs(dest)
    with tarfile.open(archive) as t:
        t.extractall(dest, filter="data")
    os.remove(archive)


def plugin_release(sh, src, *args):
    manifest = os.path.join(src, "Cargo.toml")
    cmd = ["cargo", "run", "--quiet", "--locked", "--manifest-path", manifest, "-p", "plugin-release", "--"]
    return sh.run(cmd + list(args)).stdout


def build(sh, src, work, tag, cli, code=None):
    """`src` has the release folder and the tool; `code` is the plugin's code when it is elsewhere."""
    pkg, dist = os.path.join(work, "package"), os.path.join(work, "dist")
    sh.run(["sh", os.path.join(src, REL, "build-package.sh"), pkg, *([code] if code else [])])
    out = plugin_release(sh, src, "package", "--dir", pkg, "--tag", tag, "--repo", PLUGIN_REPO, "--out", dist)
    info = dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
    missing = [k for k in ("id", "version", "asset", "sha256") if k not in info]
    if missing:
        raise SystemExit(f"plugin-release package did not report {', '.join(missing)}")
    if info["id"] != PLUGIN_ID:
        raise SystemExit(f"the package id is {info['id']!r}, not {PLUGIN_ID!r}")
    zip_path = os.path.join(dist, info["asset"])
    # Integrity first (the workflow's `unzip -t`), so a damaged member is named
    # here rather than failing inside the unpack.
    with zipfile.ZipFile(zip_path) as z:
        bad = z.testzip()
    if bad:
        raise SystemExit(f"the zip is damaged at {bad!r}")
    # The workflow's test, on the workflow's files: the zip's unpacked files
    # plus the package's tests/ (the zip leaves out tests/ and hidden files),
    # so a file the plugin needs and the zip lacks fails here too.
    shipped = os.path.join(work, "shipped")
    unpack(zip_path, shipped)
    cases = os.path.join(pkg, "tests")
    if not os.path.isdir(cases):
        raise SystemExit(f"the package has no tests/ folder to test with: {cases}")
    if os.path.exists(os.path.join(shipped, "tests")):
        raise SystemExit("the zip has a tests/ folder: `plugin-release package` must leave it out, "
                         "because the release workflow copies the package's tests/ there")
    shutil.copytree(cases, os.path.join(shipped, "tests"))
    sh.run([cli, "plugin", "test", shipped, "--require-cases"])
    sh.run([cli, "plugin", "check", zip_path])
    info["zip"] = zip_path
    return info


def unpack(zip_path, dest):
    """Unpack the zip into dest; a member must not escape it, as `unzip` in the
    workflow does, so absolute paths and `..` are refused."""
    os.makedirs(dest)
    with zipfile.ZipFile(zip_path) as z:
        for name in z.namelist():
            if name.startswith("/") or ".." in name.split("/"):
                raise SystemExit(f"the zip has a member outside the folder: {name!r}")
        z.extractall(dest)


def repo_exists(sh):
    return sh.run(["gh", "repo", "view", PLUGIN_REPO, "--json", "name"], check=False).returncode == 0


def released_tags(sh):
    out = sh.run(["gh", "release", "list", "-R", PLUGIN_REPO, "--exclude-drafts", "--exclude-pre-releases",
                  "--limit", "1000", "--json", "tagName", "--jq", ".[].tagName"]).stdout
    return [t.strip() for t in out.splitlines() if t.strip()]


def latest_tag(sh):
    r = sh.run(["gh", "api", f"repos/{PLUGIN_REPO}/releases/latest", "--jq", ".tag_name"], check=False)
    return r.stdout.strip() if r.returncode == 0 and r.stdout.strip() else None


def remote_tag(sh, tag):
    """The commit of `tag` in the plugin repository, or None."""
    url = f"https://github.com/{PLUGIN_REPO}.git"
    out = sh.run(["git", "ls-remote", "--tags", url, f"refs/tags/{tag}"]).stdout.split()
    return out[0] if out else None


def fill_repo(sh, src, repo, exists):
    """Returns the files removed because they are not allowed."""
    if exists:
        sh.run(["gh", "repo", "clone", PLUGIN_REPO, repo])
        return refresh(repo, os.path.join(src, REL, "repo"), os.path.join(src, "LICENSE"))
    sh.run(["sh", os.path.join(src, REL, "make-repo.sh"), repo])
    sh.run(["git", "init", "--quiet", "-b", "main"], cwd=repo)
    return []


def commit_repo(sh, repo, tag, commit):
    """Commits the prepared files; nothing when they are already committed."""
    sh.run(["git", "add", "-A"], cwd=repo)
    if not sh.run(["git", "status", "--porcelain"], cwd=repo).stdout.strip():
        return False
    user = json.loads(sh.run(["gh", "api", "user"]).stdout)
    # GitHub's private address for the account, so no e-mail goes public.
    email = f"{user['id']}+{user['login']}@users.noreply.github.com"
    message = f"Release {tag} from {source_repo.name_of(SOURCE_REPO)} {commit[:12]}"
    who = ["-c", f"user.name={user['login']}", "-c", f"user.email={email}"]
    sh.run(["git", *who, "commit", "--quiet", "-m", message], cwd=repo)
    return True


def push(sh, repo, tag, exists):
    if exists:
        sh.run(["git", "push", "--quiet", "origin", "HEAD:main"], cwd=repo)
    else:
        sh.run(["gh", "repo", "create", PLUGIN_REPO, "--public", "--source", repo,
                "--remote", "origin", "--push", "--description", DESCRIPTION])
    sh.run(["git", "tag", tag], cwd=repo)
    sh.run(["git", "push", "--quiet", "origin", tag], cwd=repo)


def source_commit(sh, tag, key="commit"):
    """The commit that the plugin repository's source.toml names at `tag` as
    `commit` or `labs_commit`, or None."""
    out = sh.run(["gh", "api", "-H", "Accept: application/vnd.github.raw",
                  f"repos/{PLUGIN_REPO}/contents/source.toml?ref={tag}"]).stdout
    m = re.search(rf'(?m)^{key} = "([0-9a-f]{{40}})"$', out)
    return m.group(1) if m else None


def wait_for_release(sh, tag, again=False, tries=60, pause=10):
    query = ["gh", "run", "list", "-R", PLUGIN_REPO, "--workflow", "release.yml", "--branch", tag,
             "--event", "push", "--json", "databaseId,status,conclusion", "--limit", "1"]
    for _ in range(tries):
        runs = json.loads(sh.run(query).stdout or "[]")
        if runs:
            break
        sh.sleep(pause)
    else:
        raise SystemExit(f"no release workflow run started for {tag}")
    run_id = str(runs[0]["databaseId"])
    url = f"https://github.com/{PLUGIN_REPO}/actions/runs/{run_id}"
    if again and runs[0].get("status") == "completed" and runs[0].get("conclusion") != "success":
        sh.run(["gh", "run", "rerun", run_id, "-R", PLUGIN_REPO, "--failed"])
    if sh.run(["gh", "run", "watch", run_id, "-R", PLUGIN_REPO, "--exit-status"], check=False).returncode:
        raise SystemExit(f"the release workflow failed, so nothing was published: {url}")
    return url


def check_published(sh, src, work, tag):
    down = os.path.join(work, "published")
    sh.run(["gh", "release", "download", tag, "-R", PLUGIN_REPO, "-p", "*.zip", "-D", down])
    zips = [n for n in os.listdir(down) if n.endswith(".zip")]
    if len(zips) != 1:
        raise SystemExit(f"release {tag} has {len(zips)} .zip assets, SolidCraft needs exactly one")
    fields = "tagName,isDraft,isPrerelease,assets"
    view = sh.run(["gh", "release", "view", tag, "-R", PLUGIN_REPO, "--json", fields]).stdout
    release_json = os.path.join(work, "release.json")
    with open(release_json, "w") as f:
        f.write(view)
    latest = latest_tag(sh) or ""
    # The downloaded zip against GitHub's listed digest: what users get. The
    # workflow already checked that this is the zip it tested.
    return plugin_release(sh, src, "check-release", "--release", release_json, "--zip",
                          os.path.join(down, zips[0]), "--id", PLUGIN_ID, "--tag", tag,
                          "--stage", "published", "--latest-tag", latest).strip()


def finish_published(sh, a, work, released, labs_commit):
    """The tag is the repository's latest published release: an earlier run
    stopped after the release job published it, before this script checked the
    release and ran the dry run. The release is out and a pushed tag is never
    moved, so this finishes those steps only - nothing is built, pushed or
    created. The tag must point at the repository's main commit, the commit a
    stopped run prepared; any other answer means this is not a run that stopped
    after publishing, and the release is checked by hand instead. Its
    source.toml must name --commit, as on the normal path. These checks only
    read, so they run without --go too."""
    main_head = sh.run(["gh", "api", f"repos/{PLUGIN_REPO}/git/ref/heads/main",
                        "--jq", ".object.sha"]).stdout.strip()
    tagged = remote_tag(sh, a.tag)
    if tagged != main_head:
        raise SystemExit(f"{a.tag} is published at {tagged}, which is not the repository's main "
                         f"{main_head}: this is not a run that stopped after publishing; check the "
                         f"release by hand ({GUIDE})")
    built_from = source_commit(sh, a.tag)
    if built_from != a.commit:
        raise SystemExit(f"{a.tag} is published from {source_repo.name_of(SOURCE_REPO)} {built_from}, not --commit "
                         f"{a.commit}: a pushed tag is never moved, so raise the version for another commit")
    if SOURCE_REPO != source_repo.LABS and source_commit(sh, a.tag, "labs_commit") != labs_commit:
        raise SystemExit(f"{a.tag} is published with another CamCraftLabs commit than --labs-commit {labs_commit}: "
                         "a pushed tag is never moved, so raise the version for another commit")
    if not a.go:
        raise SystemExit(f"{a.tag} is already published from {a.commit}: run again with --go to finish "
                         "its check and the dry run")
    src = os.path.join(work, "src")
    snapshot(sh, labs_commit, src)
    report = [f"{a.tag} is the latest published release from {a.commit} and its tag is the "
              "repository's main: finishing the check and the dry run"]
    if a.notes:
        report.append(f"--notes not used: {a.tag}'s CHANGELOG.md section is already published")
    return report + check_and_dry_run(sh, a, src, work, newest([t for t in released if t != a.tag]))


def check_and_dry_run(sh, a, src, work, previous):
    report = [f"published release checked (downloaded zip, GitHub digest): {check_published(sh, src, work, a.tag)}"]
    if not previous:
        return report + ["dry run: needs an earlier release; it runs with the next one"]
    steps = dry_run.dry_run(a.cli, PLUGIN_REPO, previous, a.tag, os.path.join(work, "dry-run"))
    return report + [f"dry run: {s}" for s in steps]


def release(sh, a, work, today):
    need_tar_filters()
    check_args(a.commit, a.tag)
    notes = None
    if a.notes:
        with open(a.notes) as f:
            notes = f.read()
    labs_commit, clone = source_repo.labs_commit_of(SOURCE_REPO, a.commit, a.labs_commit), None
    report = [on_main(sh, labs_commit)]
    if SOURCE_REPO != source_repo.LABS:
        clone = source_repo.clone_on_main(sh, SOURCE_REPO, a.commit, work)
        report.append(f"code: {SOURCE_REPO} {a.commit} is on its main")
    exists = repo_exists(sh)
    released = released_tags(sh) if exists else []
    if newest(released) == a.tag:
        # Already published: finish it, not "raise the version", which would
        # hide a public release whose check and dry run never ran.
        return finish_published(sh, a, work, released, labs_commit)
    must_be_newer(a.tag, released)
    previous = newest(released)
    tagged = remote_tag(sh, a.tag) if exists else None
    if tagged:
        report.append(f"{a.tag} is already pushed with no release: finishing that release")
    src = os.path.join(work, "src")
    snapshot(sh, labs_commit, src)
    code = os.path.join(work, "code") if clone else None
    if clone:
        snapshot(sh, a.commit, code, clone)
    info = build(sh, src, work, a.tag, a.cli, code)
    report.append(f"built and tested here: {info['asset']} sha256:{info['sha256']} (plugin test, plugin check)")
    repo = os.path.join(work, "repo")
    dropped = fill_repo(sh, src, repo, exists)
    if dropped:
        report.append(f"removed from {PLUGIN_REPO}, not allowed there: {', '.join(dropped)}")
    set_source(repo, a.commit)
    if clone:
        set_source(repo, labs_commit, "labs_commit")
    add_notes(repo, bare(a.tag), notes, today)
    plugin_release(sh, src, "notes", "--changelog", os.path.join(repo, "CHANGELOG.md"), "--tag", a.tag)
    workshop.write_for(repo, PLUGIN_ID, info["zip"], info["asset"], a.tag)
    only_allowed(repo, a.tag)
    committed = commit_repo(sh, repo, a.tag, a.commit)
    if tagged:
        head = sh.run(["git", "rev-parse", "HEAD"], cwd=repo).stdout.strip()
        if committed or head != tagged:
            raise SystemExit(f"{PLUGIN_REPO} has the tag {a.tag} at another commit than this release "
                             f"(another --commit, notes or reviewed files): a pushed tag is never moved, so raise the version")
    where = PLUGIN_REPO if exists else f"{PLUGIN_REPO} (new public repository)"
    report.append(f"repository files ready for {where}: only the allowed files, no secrets or local paths")
    if not a.go:
        report.append(f"not pushed: run again with --go to publish {a.tag}")
        return report
    if tagged:
        report.append(f"nothing to push: {a.tag} is the prepared commit")
    else:
        push(sh, repo, a.tag, exists)
        report.append(f"pushed {a.tag} to {PLUGIN_REPO}")
    report.append(f"release workflow passed: {wait_for_release(sh, a.tag, again=bool(tagged))}")
    return report + check_and_dry_run(sh, a, src, work, previous)


def main(argv, sh=None, today=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--commit", required=True, help="the main commit to release, of the repository with the code")
    p.add_argument("--labs-commit", help="the CamCraftLabs main commit, only when the code is elsewhere")
    p.add_argument("--tag", required=True, help="the release tag, v1.2.3; plugin.json's version must be 1.2.3")
    p.add_argument("--notes", help="file with the CHANGELOG.md text for this version")
    p.add_argument("--cli", default="solidcraft-cli", help="SolidCraft's command line")
    p.add_argument("--go", action="store_true", help="push, create the repository if needed, and publish")
    p.add_argument("--plugin", default="machinability", choices=sorted(plugins.PLUGINS), help="the plugin")
    a = p.parse_args(argv)
    plugins.use(sys.modules[__name__], a.plugin)
    today = today or datetime.date.today().isoformat()
    with tempfile.TemporaryDirectory(prefix="plugin-publish-") as work:
        for line in release(sh or Shell(), a, work, today):
            print(line)


if __name__ == "__main__":
    main(sys.argv[1:])
