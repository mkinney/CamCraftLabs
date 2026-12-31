#!/usr/bin/env python3
"""Opens one issue when SolidCraft has a newer stable release than pin.env (CamCraftLabs#1338).

GitHub's "latest release" is the newest one that is no pre-release and no draft, so a nightly never
counts. The issue has the lines for pin.env, with the SHA-256 that GitHub lists for each file. An issue
that is open already is brought up to date; nothing else is written, and no code is changed. Our own
code; sources: the GitHub REST API's documentation (releases, issues).

    python3 -I tools/solidcraft-cli/newest.py --repo owner/name [--dry-run]
"""

import argparse
import json
import pathlib
import re
import subprocess
import sys

PIN = pathlib.Path(__file__).resolve().parent / "pin.env"
SOURCE = "tangency-labs/solidcraft"
MARKER = "<!-- solidcraft-newest -->"
BOT = "github-actions[bot]"
LABEL = "enhancement"
VERSION = re.compile(r"v?(\d+)\.(\d+)\.(\d+)")
SUM = re.compile(r"sha256:([0-9a-f]{64})")
# The line of pin.env, and the end of the file's name in the release.
FILES = (
    ("SOLIDCRAFT_SHA256_LINUX_X86_64", "linux-x86_64.tar.gz"),
    ("SOLIDCRAFT_SHA256_LINUX_AARCH64", "linux-aarch64.tar.gz"),
    ("SOLIDCRAFT_SHA256_MACOS_X86_64", "macos-x86_64.zip"),
    ("SOLIDCRAFT_SHA256_MACOS_AARCH64", "macos-aarch64.zip"),
    ("SOLIDCRAFT_SHA256_WINDOWS_X64", "windows-x64.zip"),
)


def gh(*args, data=None):
    done = subprocess.run(["gh", "api", *args], input=data, capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError(f"gh api {args[0]}: exit {done.returncode}: {done.stderr.strip()}")
    return json.loads(done.stdout)


def number(version):
    """`v1.2.3` as numbers to compare; an error for anything that is no stable version."""
    match = VERSION.fullmatch(version)
    if not match:
        raise RuntimeError(f"not a stable version: {version[:40]!r}")
    return tuple(int(n) for n in match.groups())


def pinned(text):
    first = text.split("\n", 1)[0]
    if not first.startswith("SOLIDCRAFT_VERSION="):
        raise RuntimeError("pin.env: the first line is not the version")
    return first.partition("=")[2]


def lines(release):
    """The lines for pin.env, from the release as the API gives it."""
    version = release["tag_name"].removeprefix("v")
    sums = {a["name"]: SUM.fullmatch(a.get("digest") or "") for a in release["assets"]}
    out = [f"SOLIDCRAFT_VERSION={version}"]
    for key, end in FILES:
        name = f"solidcraft-cli-{version}-{end}"
        if not sums.get(name):
            raise RuntimeError(f"the release has no {name} with a sha256")
        out.append(f"{key}={sums[name].group(1)}")
    return out


def issue(release, now):
    """The title and the body of the issue."""
    version = release["tag_name"].removeprefix("v")
    page = f"https://github.com/{SOURCE}/releases/tag/v{version}"
    body = "\n".join([
        MARKER,
        f"The newest stable SolidCraft is [{version}]({page}). We test with {now}.",
        "",
        "Put these lines at the top of `tools/solidcraft-cli/pin.env`, in place of the same six:",
        "",
        "```",
        *lines(release),
        "```",
        "",
        "The CI, the install scripts and `min_host_version` of the plugins read that file. The tests then name the texts "
        "that still have the old version; each plugin also needs a changelog fragment. Read the release's notes for what "
        "a plugin sees, and mend what differs: no test gets weaker.",
    ])
    return f"Test the plugins with SolidCraft {version}", body


def ours(issues):
    """The open issue that this script wrote, if any. Someone else's text with the marker does not count."""
    found = [i for i in issues if "pull_request" not in i and i["user"]["login"] == BOT
             and (i["body"] or "").startswith(MARKER)]
    return min(found, key=lambda i: i["number"], default=None)


def plan(pin, release, issues):
    """What to write: (issue number or None for a new one, title, body), or None for nothing."""
    now = pinned(pin)
    if number(release["tag_name"]) <= number(now):
        return None
    title, body = issue(release, now)
    old = ours(issues)
    if old and (old["title"], old["body"].replace("\r\n", "\n")) == (title, body):
        return None
    return (old["number"] if old else None), title, body


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", required=True, help="owner/name of the repository that gets the issue")
    parser.add_argument("--dry-run", action="store_true", help="print the issue and write nothing")
    args = parser.parse_args(argv)
    release = gh(f"repos/{SOURCE}/releases/latest")
    issues = gh(f"repos/{args.repo}/issues?state=open&creator={BOT}&per_page=100")
    todo = plan(PIN.read_text(encoding="utf-8"), release, issues)
    if todo is None:
        print(f"nothing to write: the newest stable release is {release['tag_name']}")
        return 0
    at, title, body = todo
    if args.dry_run:
        print(f"{'update #' + str(at) if at else 'new issue'}: {title}\n\n{body}")
    elif at:
        gh(f"repos/{args.repo}/issues/{at}", "--method", "PATCH", "--input", "-",
           data=json.dumps({"title": title, "body": body}))
        print(f"updated #{at}: {title}")
    else:
        made = gh(f"repos/{args.repo}/issues", "--method", "POST", "--input", "-",
                  data=json.dumps({"title": title, "body": body, "labels": [LABEL]}))
        print(f"opened #{made['number']}: {title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
