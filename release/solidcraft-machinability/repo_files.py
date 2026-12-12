"""The plugin repository's files for one release (CamCraftLabs#222).

Writes or refreshes the public repository's working copy from the reviewed
release/solidcraft-machinability/repo/ files, sets source.toml, adds the
CHANGELOG.md section, and checks the owner's conditions on what goes public:
only the allowed files - the core every plugin repository holds plus what that
plugin's reviewed template ships - and no secret or local path in them. Each step can run
again on a copy it already prepared (a release that stopped after its push),
and then changes nothing. publish.py runs these. Original script.
"""

import os
import re
import shutil

# The owner's first condition: every plugin repository holds these files.
CORE = {
    ".github/workflows/release.yml",
    "CHANGELOG.md",
    "LICENSE",
    "README.md",
    "ci/install-tools.sh",
    "source.toml",
}
# What each plugin's own template ships besides the core, by plugin id; no
# repository is asked for them. CamCraftLabs#222: the machinability README's
# screenshots and the issue forms. CamCraftLabs#431: the moldability README's
# screenshots, all or none (the template tests), taken as
# docs/moldability-plugin.md says.
EXTRAS = {
    "machinability": {
        ".github/ISSUE_TEMPLATE/bug.yml",
        ".github/ISSUE_TEMPLATE/config.yml",
        ".github/ISSUE_TEMPLATE/idea.yml",
        "docs/images/02-install-from-github.png",
        "docs/images/03-permission-screen.png",
        "docs/images/05-rated-score-and-findings.png",
        "docs/images/06-findings-marked-on-model.png",
        "docs/images/07-apply-fix-result.png",
        "docs/images/08-clean-part-no-problems.png",
    },
    "moldability": {
        "docs/images/02-install-from-github.png",
        "docs/images/03-permission-screen.png",
        "docs/images/05-checked-count-and-findings.png",
        "docs/images/06-draft-marked-on-model.png",
        "docs/images/07-undercut-marked-on-model.png",
        "docs/images/08-thin-wall-marked-on-model.png",
        "docs/images/09-clean-part-no-problems.png",
    },
}
# What a plugin repository may hold: the core plus the templates' extras. A
# repository gets only its own template's files: refresh() removes the rest.
ALLOWED = CORE.union(*EXTRAS.values())
# Kept from the repository on each release: its history. Everything else is
# replaced by the reviewed copy, so a file the template drops or renames goes.
KEPT = {"CHANGELOG.md", "source.toml"}
EXECUTABLE = "ci/install-tools.sh"
# The owner's second condition, checked on the contents: what a token, a key or
# a local path looks like. The files come from reviewed sources; this is the
# last look before they go public.
SECRETS = [
    (re.compile(r"\bgh[pousr]_[A-Za-z0-9]{20,}"), "a GitHub token"),
    (re.compile(r"\bgithub_pat_[A-Za-z0-9_]{20,}"), "a GitHub token"),
    (re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"), "a private key"),
    (re.compile(r"\bAKIA[0-9A-Z]{16}\b"), "an AWS key"),
    (re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}"), "a Slack token"),
    (re.compile(r"(?<![\w$])(/Users/|/home/)[A-Za-z0-9._-]+"), "a local path"),
]


def files_of(repo):
    found = set()
    for top, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if not (top == repo and d == ".git")]
        for name in files:
            found.add(os.path.relpath(os.path.join(top, name), repo).replace(os.sep, "/"))
    return found


def refresh(repo, template, license_path):
    """Replaces everything but KEPT with the reviewed copy and the LICENSE.
    A KEPT file the repository does not have yet (a repository created empty,
    as the owner made mkinney/solidcraft-moldability for CamCraftLabs#371) is
    taken from the reviewed copy. Returns the files that were there and are not
    allowed (now removed)."""
    dropped = sorted(files_of(repo) - ALLOWED)
    have = files_of(repo)
    for rel in KEPT - have:
        shutil.copyfile(os.path.join(template, rel), os.path.join(repo, rel))
    for rel in have - KEPT:
        os.remove(os.path.join(repo, rel))
    for top, dirs, files in os.walk(repo, topdown=False):
        if top != repo and ".git" not in os.path.relpath(top, repo).split(os.sep) and not os.listdir(top):
            os.rmdir(top)
    for rel in files_of(template) - KEPT:
        dest = os.path.join(repo, rel)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copyfile(os.path.join(template, rel), dest)
    shutil.copyfile(license_path, os.path.join(repo, "LICENSE"))
    os.chmod(os.path.join(repo, EXECUTABLE), 0o755)
    return dropped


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


def section_text(log, version):
    m = re.search(rf"(?ms)^## \[?{re.escape(version)}\]?[^\n]*\n(.*?)(?=^## |\Z)", log)
    return m.group(1).strip() if m else None


def add_notes(repo, version, notes, today):
    path = os.path.join(repo, "CHANGELOG.md")
    with open(path) as f:
        log = f.read()
    if has_section(log, version):
        # Run again after a push: the same notes are already there.
        if notes is not None and section_text(log, version) != notes.strip():
            raise SystemExit(f"CHANGELOG.md already has a different section for {version}; drop --notes "
                             "or give the same text")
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
    found = files_of(repo)
    extra, missing = sorted(found - ALLOWED), sorted(CORE - found)
    if extra or missing:
        raise SystemExit(f"the plugin repository must hold the core files and only its "
                         f"template's files: extra {extra}, missing {missing}")
    for rel in sorted(found):
        with open(os.path.join(repo, rel), encoding="utf-8", errors="replace") as f:
            for n, line in enumerate(f, 1):
                for pattern, what in SECRETS:
                    if pattern.search(line):
                        raise SystemExit(f"{rel}:{n} looks like {what}; nothing goes public until it is removed")
