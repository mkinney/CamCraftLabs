"""Rehearsal of a plugin release before its pull request is merged (CamCraftLabs#742).

publish.py releases only a commit of CamCraftLabs main, so its own check run (without --go) comes
after the merge. This runs the same steps on any commit, for CI: the package is built from a
snapshot of the commit, tested and checked by SolidCraft headless, the plugin repository is cloned
and filled with the reviewed files, solidcraft-workshop.json is made from the zip, and the
allowed-files check runs. What differs from publish.py:

- the CamCraftLabs commit is not checked to be on main, and the report says so. The commit of a
  plugin whose code is in another repository (CamCraftLabs#1166) is checked to be on its main;
- the plugin repository's releases and tags are not looked at, so a version that is already out can
  be rehearsed again; its changelog section is then kept as it is;
- nothing is committed, and there is no --go: a command that could write to GitHub is refused.

`--out` keeps the prepared repository files, with the Workshop file, to look at.

    python3 -I rehearse.py --plugin make-parametric --commit <sha> --tag v0.1.0 --notes notes.md [--out DIR]

Original script.
"""

import argparse
import os
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402

# The only `gh` and `git` commands a rehearsal needs: they read, or work in the scratch clone.
READS = {("gh", "repo", "view"), ("gh", "repo", "clone"), ("git", "init"), ("git", "clone")}


class ReadOnlyShell(publish.Shell):
    """Refuses each `gh` and `git` command that is not in READS (and `git -C <root>` with
    `archive` or `merge-base`)."""

    def run(self, args, cwd=None, check=True):
        if args[0] in ("gh", "git"):
            looks = args[:2] == ["git", "-C"] and args[3:4] in (["archive"], ["merge-base"])
            if not (looks or tuple(args[:3]) in READS or tuple(args[:2]) in READS):
                raise SystemExit(f"a rehearsal does not run `{' '.join(args[:4])}`")
        return super().run(args, cwd=cwd, check=check)


def patch(out):
    """Points publish.py's steps at the rehearsal's (see the module text). Returns what to undo."""
    old = {name: getattr(publish, name) for name in
           ("on_main", "released_tags", "remote_tag", "commit_repo", "add_notes", "only_allowed")}

    def add_notes(repo, version, notes, today):
        with open(os.path.join(repo, "CHANGELOG.md"), encoding="utf-8") as f:
            there = publish.has_section(f.read(), version)
        old["add_notes"](repo, version, None if there else notes, today)

    def only_allowed(repo, tag=None):
        old["only_allowed"](repo, tag)
        if out:
            shutil.copytree(repo, out, ignore=shutil.ignore_patterns(".git"))

    publish.on_main = lambda sh, commit: f"rehearsal of {commit}: not checked to be on main"
    publish.released_tags = lambda sh: []
    publish.remote_tag = lambda sh, tag: None
    publish.commit_repo = lambda sh, repo, tag, commit: False
    publish.add_notes, publish.only_allowed = add_notes, only_allowed
    return old


def main(argv, sh=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0], allow_abbrev=False)
    p.add_argument("--plugin", required=True, choices=sorted(plugins.PLUGINS))
    p.add_argument("--commit", required=True, help="the commit to rehearse, of the repository with the code")
    p.add_argument("--labs-commit", help="the CamCraftLabs commit to rehearse, only when the code is elsewhere")
    p.add_argument("--tag", required=True, help="v and the version of plugin.json")
    p.add_argument("--notes", required=True, help="file with the CHANGELOG.md text for this version")
    p.add_argument("--cli", default="solidcraft-cli", help="SolidCraft's command line")
    p.add_argument("--out", help="a new folder for the prepared repository files")
    a = p.parse_args(argv)
    old = patch(a.out)
    try:
        publish.main(["--plugin", a.plugin, "--commit", a.commit, "--tag", a.tag, "--notes", a.notes,
                      "--cli", a.cli, *(["--labs-commit", a.labs_commit] if a.labs_commit else [])],
                     sh or ReadOnlyShell())
    finally:
        for name, value in old.items():
            setattr(publish, name, value)
    print("rehearsal passed: nothing was committed, pushed or published")


if __name__ == "__main__":
    main(sys.argv[1:])
