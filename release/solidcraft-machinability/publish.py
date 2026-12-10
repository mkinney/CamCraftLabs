"""One release of the machinability SolidCraft plugin, end to end (CamCraftLabs#222).

From the CamCraftLabs main commit that has the plugin at the new version:

1. refuse a commit that is not on CamCraftLabs main, or a tag that exists;
2. build the package from a snapshot of that commit (build-package.sh), run
   its test cases through SolidCraft headless (`plugin test --require-cases`),
   package it with `plugin-release package` (the manifest's version must be
   the tag's, `updates.github` the plugin repository) and run `plugin check`;
3. fill the plugin repository: on the first release write it with
   make-repo.sh, on a later one clone it and copy the reviewed files over it;
   set `commit` in source.toml, add the CHANGELOG.md section (`--notes`), and
   check that it holds only the files the owner allowed;
4. with `--go` only: create the public repository on the first release
   (pre-approved by the owner on CamCraftLabs#222), push, push the tag, wait for
   the release workflow, check the published release as SolidCraft reads it
   and, when there was an earlier release, run the install/update dry run
   (dry_run.py) from the old release to the new one.

Without `--go` nothing is pushed or created; it prints what it would do.

    python3 -I publish.py --commit <sha> --tag v1.0.0 --notes notes.md [--go]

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

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import dry_run  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
REL = "release/solidcraft-machinability"
PLUGIN_REPO = "mkinney/solidcraft-machinability"
PLUGIN_ID = dry_run.PLUGIN_ID
DESCRIPTION = "Machinability rating for SolidCraft (plugin releases)"
# The owner's first condition: the repository holds only these files.
ALLOWED = {
    ".github/workflows/release.yml",
    "CHANGELOG.md",
    "LICENSE",
    "README.md",
    "ci/install-solidcraft-cli.sh",
    "source.toml",
}
# Files copied from the reviewed release/solidcraft-machinability/repo/ on each
# release; source.toml and CHANGELOG.md keep the repository's history.
SYNCED = sorted(ALLOWED - {"CHANGELOG.md", "source.toml", "LICENSE"})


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


def bare(tag):
    return tag[1:] if tag.startswith("v") else tag


def check_args(commit, tag):
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise SystemExit(f"--commit must be a full 40-character commit, not {commit!r}")
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise SystemExit(f"--tag must be a stable version tag like v1.2.3, not {tag!r}")


def on_main(sh, commit):
    sh.run(["git", "-C", ROOT, "fetch", "--quiet", "origin", "main"])
    r = sh.run(["git", "-C", ROOT, "merge-base", "--is-ancestor", commit, "origin/main"], check=False)
    if r.returncode != 0:
        raise SystemExit(f"{commit} is not on CamCraftLabs main: release only merged, reviewed code")


def snapshot(sh, commit, dest):
    """The files of `commit`, without touching any checkout."""
    archive = dest + ".tar"
    sh.run(["git", "-C", ROOT, "archive", "--format=tar", "-o", archive, commit])
    os.makedirs(dest)
    with tarfile.open(archive) as t:
        t.extractall(dest, filter="data")
    os.remove(archive)


def plugin_release(sh, src, *args):
    manifest = os.path.join(src, "Cargo.toml")
    cmd = ["cargo", "run", "--quiet", "--locked", "--manifest-path", manifest, "-p", "plugin-release", "--"]
    return sh.run(cmd + list(args)).stdout


def build(sh, src, work, tag, cli):
    pkg, dist = os.path.join(work, "package"), os.path.join(work, "dist")
    sh.run(["sh", os.path.join(src, REL, "build-package.sh"), pkg])
    sh.run([cli, "plugin", "test", pkg, "--require-cases"])
    out = plugin_release(sh, src, "package", "--dir", pkg, "--tag", tag, "--repo", PLUGIN_REPO, "--out", dist)
    info = dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
    missing = [k for k in ("id", "version", "asset", "sha256") if k not in info]
    if missing:
        raise SystemExit(f"plugin-release package did not report {', '.join(missing)}")
    if info["id"] != PLUGIN_ID:
        raise SystemExit(f"the package id is {info['id']!r}, not {PLUGIN_ID!r}")
    sh.run([cli, "plugin", "check", os.path.join(dist, info["asset"])])
    info["zip"] = os.path.join(dist, info["asset"])
    return info


def repo_exists(sh):
    return sh.run(["gh", "repo", "view", PLUGIN_REPO, "--json", "name"], check=False).returncode == 0


def latest_tag(sh):
    r = sh.run(["gh", "api", f"repos/{PLUGIN_REPO}/releases/latest", "--jq", ".tag_name"], check=False)
    return r.stdout.strip() if r.returncode == 0 and r.stdout.strip() else None


def tag_is_free(sh, tag):
    url = f"https://github.com/{PLUGIN_REPO}.git"
    if sh.run(["git", "ls-remote", "--tags", url, f"refs/tags/{tag}"]).stdout.strip():
        raise SystemExit(f"{PLUGIN_REPO} already has the tag {tag}: raise the version")


def fill_repo(sh, src, repo, exists):
    if exists:
        sh.run(["gh", "repo", "clone", PLUGIN_REPO, repo])
        for rel in SYNCED:
            os.makedirs(os.path.dirname(os.path.join(repo, rel)) or repo, exist_ok=True)
            shutil.copyfile(os.path.join(src, REL, "repo", rel), os.path.join(repo, rel))
        shutil.copyfile(os.path.join(src, "LICENSE"), os.path.join(repo, "LICENSE"))
    else:
        sh.run(["sh", os.path.join(src, REL, "make-repo.sh"), repo])
        sh.run(["git", "init", "--quiet", "-b", "main"], cwd=repo)
    os.chmod(os.path.join(repo, "ci/install-solidcraft-cli.sh"), 0o755)


def set_source(repo, commit):
    path = os.path.join(repo, "source.toml")
    with open(path) as f:
        text = f.read()
    new, n = re.subn(r'(?m)^commit = "[0-9a-f]{40}"$', f'commit = "{commit}"', text, count=1)
    if n != 1:
        raise SystemExit('source.toml has no `commit = "<40 hex>"` line')
    with open(path, "w") as f:
        f.write(new)


def has_section(log, version):
    return re.search(rf"(?m)^## \[?{re.escape(version)}\]?(\s|$)", log) is not None


def add_notes(repo, version, notes, today):
    path = os.path.join(repo, "CHANGELOG.md")
    with open(path) as f:
        log = f.read()
    if has_section(log, version):
        if notes is not None:
            raise SystemExit(f"CHANGELOG.md already has a section for {version}; drop --notes")
        return
    if not notes or not notes.strip():
        raise SystemExit(f"CHANGELOG.md has no section for {version}: give --notes <file> with what changed")
    marker = "## [Unreleased]\n"
    if marker not in log:
        raise SystemExit("CHANGELOG.md has no `## [Unreleased]` heading")
    section = f"\n## [{version}] - {today}\n\n{notes.strip()}\n"
    with open(path, "w") as f:
        f.write(log.replace(marker, marker + section, 1))


def only_allowed(repo):
    found = set()
    for top, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if not (top == repo and d == ".git")]
        for name in files:
            found.add(os.path.relpath(os.path.join(top, name), repo).replace(os.sep, "/"))
    extra, missing = sorted(found - ALLOWED), sorted(ALLOWED - found)
    if extra or missing:
        raise SystemExit(f"the plugin repository must hold exactly the allowed files: extra {extra}, missing {missing}")


def commit_repo(sh, repo, tag, commit):
    user = json.loads(sh.run(["gh", "api", "user"]).stdout)
    # GitHub's private address for the account, so no e-mail goes public.
    email = f"{user['id']}+{user['login']}@users.noreply.github.com"
    sh.run(["git", "add", "-A"], cwd=repo)
    message = f"Release {tag} from CamCraftLabs {commit[:12]}"
    who = ["-c", f"user.name={user['login']}", "-c", f"user.email={email}"]
    sh.run(["git", *who, "commit", "--quiet", "-m", message], cwd=repo)


def push(sh, repo, tag, exists):
    if exists:
        sh.run(["git", "push", "--quiet", "origin", "HEAD:main"], cwd=repo)
    else:
        sh.run(["gh", "repo", "create", PLUGIN_REPO, "--public", "--source", repo,
                "--remote", "origin", "--push", "--description", DESCRIPTION])
    sh.run(["git", "tag", tag], cwd=repo)
    sh.run(["git", "push", "--quiet", "origin", tag], cwd=repo)


def wait_for_release(sh, tag, tries=60, pause=10):
    query = ["gh", "run", "list", "-R", PLUGIN_REPO, "--workflow", "release.yml", "--branch", tag,
             "--event", "push", "--json", "databaseId", "--limit", "1"]
    for _ in range(tries):
        runs = json.loads(sh.run(query).stdout or "[]")
        if runs:
            break
        sh.sleep(pause)
    else:
        raise SystemExit(f"no release workflow run started for {tag}")
    run_id = str(runs[0]["databaseId"])
    url = f"https://github.com/{PLUGIN_REPO}/actions/runs/{run_id}"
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
    return plugin_release(sh, src, "check-release", "--release", release_json, "--zip",
                          os.path.join(down, zips[0]), "--id", PLUGIN_ID, "--tag", tag,
                          "--latest-tag", latest).strip()


def release(sh, a, work, today):
    check_args(a.commit, a.tag)
    notes = None
    if a.notes:
        with open(a.notes) as f:
            notes = f.read()
    report = []
    on_main(sh, a.commit)
    report.append(f"source: CamCraftLabs {a.commit} is on main")
    src = os.path.join(work, "src")
    snapshot(sh, a.commit, src)
    info = build(sh, src, work, a.tag, a.cli)
    report.append(f"built and tested: {info['asset']} sha256:{info['sha256']} (plugin test, plugin check)")
    exists = repo_exists(sh)
    previous = latest_tag(sh) if exists else None
    if exists:
        tag_is_free(sh, a.tag)
    repo = os.path.join(work, "repo")
    fill_repo(sh, src, repo, exists)
    set_source(repo, a.commit)
    add_notes(repo, bare(a.tag), notes, today)
    plugin_release(sh, src, "notes", "--changelog", os.path.join(repo, "CHANGELOG.md"), "--tag", a.tag)
    only_allowed(repo)
    commit_repo(sh, repo, a.tag, a.commit)
    where = PLUGIN_REPO if exists else f"{PLUGIN_REPO} (new public repository)"
    report.append(f"repository files ready for {where}: only the allowed files")
    if not a.go:
        report.append(f"not pushed: run again with --go to publish {a.tag}")
        return report
    push(sh, repo, a.tag, exists)
    report.append(f"pushed {a.tag} to {PLUGIN_REPO}")
    report.append(f"release workflow passed: {wait_for_release(sh, a.tag)}")
    report.append(f"published release checked: {check_published(sh, src, work, a.tag)}")
    if previous and previous != a.tag:
        steps = dry_run.dry_run(a.cli, PLUGIN_REPO, previous, a.tag, os.path.join(work, "dry-run"))
        report.extend(f"dry run: {s}" for s in steps)
    else:
        report.append("dry run: needs an earlier release; it runs with the next one")
    return report


def main(argv, sh=None, today=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--commit", required=True, help="the CamCraftLabs main commit to release")
    p.add_argument("--tag", required=True, help="the release tag, v1.2.3; plugin.json's version must be 1.2.3")
    p.add_argument("--notes", help="file with the CHANGELOG.md text for this version")
    p.add_argument("--cli", default="solidcraft-cli", help="SolidCraft's command line")
    p.add_argument("--go", action="store_true", help="push, create the repository if needed, and publish")
    a = p.parse_args(argv)
    today = today or datetime.date.today().isoformat()
    with tempfile.TemporaryDirectory(prefix="plugin-publish-") as work:
        for line in release(sh or Shell(), a, work, today):
            print(line)


if __name__ == "__main__":
    main(sys.argv[1:])
