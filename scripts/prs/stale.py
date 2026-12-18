#!/usr/bin/env python3
# Flags stale and conflicting pull requests (CamCraftLabs#630). Sources: git-merge-tree(1), the GitHub CLI manual.
"""Run from a full clone. `--dry-run` prints what would change and changes nothing."""

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timedelta, timezone

MARKER = "<!-- stale-prs -->"
BOT = "github-actions[bot]"
LABEL = "stale"
MAX_AGE = timedelta(days=3)
MAX_QUIET = timedelta(days=2)
RED = {"FAILURE", "ERROR", "TIMED_OUT", "STARTUP_FAILURE", "ACTION_REQUIRED"}
MAX_FILES = 20
# Attributes are read from this tree: GitHub's merge ignores the merge=union of our .gitattributes.
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"


def run(*args, ok=(0,)):
    done = subprocess.run(args, capture_output=True, text=True, errors="replace")
    if done.returncode not in ok:
        raise RuntimeError(f"{' '.join(args[:3])}: exit {done.returncode}: {done.stderr.strip()}")
    return done


def when(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def conflicts(base, head):
    """Files that do not merge. Reads git objects only: no code of the PR runs."""
    done = run("git", f"--attr-source={EMPTY_TREE}", "merge-tree", "--write-tree", "--name-only", "--no-messages", "-z",
               base, head, ok=(0, 1))
    if done.returncode == 0:
        return []
    # A bad ref also exits 1, but it writes no tree.
    if not done.stdout:
        raise RuntimeError(f"git merge-tree {head}: {done.stderr.strip()}")
    return [name for name in done.stdout.split("\0")[1:] if name]


def red_checks(rollup):
    names = {c.get("name") or c.get("context") or "?"
             for c in rollup if (c.get("conclusion") or c.get("state")) in RED}
    return sorted(names)


def quoted(name):
    """A name from a PR, as inline code, so that it cannot mention or format."""
    return "`" + re.sub(r"[`\x00-\x1f]", "?", name) + "`"


def reasons(pr, files, red):
    out = []
    if files:
        shown = ", ".join(quoted(f) for f in files[:MAX_FILES])
        more = f" and {len(files) - MAX_FILES} more" if len(files) > MAX_FILES else ""
        out.append(f"conflict with `main` in {shown}{more}; the author resolves it")
    if red:
        out.append("red check: " + ", ".join(quoted(n) for n in red[:MAX_FILES]))
    if "needs-owner" in pr["labels"]:
        out.append("waiting on a person (label `needs-owner`)")
    elif pr["draft"]:
        out.append("draft: waiting on the author")
    return out


def is_stale(created, last_activity, now):
    return now - created > MAX_AGE or now - last_activity > MAX_QUIET


def comment_body(why, stale):
    if not why and not stale:
        return f"{MARKER}\nStale-PR check: no conflict with `main` and not stale now."
    why = why or ["no conflict or red check: waiting on a review or a merge"]
    head = "Stale-PR check: this pull request is stale." if stale else "Stale-PR check:"
    return "\n".join([MARKER, head, ""] + [f"- {w}" for w in why])


def plan(pr, files, red, now):
    """What to do for one PR: (new comment body or None, label change or None)."""
    stale = is_stale(pr["created"], pr["activity"], now)
    why = reasons(pr, files, red)
    body = None
    if stale or files:
        body = comment_body(why, stale)
    elif pr["comment"]:
        body = comment_body([], False)
    if body == (pr["comment"] or {}).get("body"):
        body = None
    label = None
    if stale != (LABEL in pr["labels"]):
        label = "add" if stale else "remove"
    return body, label


def read_pr(repo, number):
    view = json.loads(run("gh", "pr", "view", str(number), "--repo", repo, "--json",
                          "createdAt,headRefOid,isDraft,labels,reviews,statusCheckRollup").stdout)
    lines = run("gh", "api", "--paginate", f"repos/{repo}/issues/{number}/comments?per_page=100",
                "--jq", ".[] | {id, body, created_at, user: .user.login}").stdout.splitlines()
    comments = [json.loads(line) for line in lines if line]
    ours = [c for c in comments
            if c["user"] == BOT and c["body"].startswith(MARKER)]
    head = view["headRefOid"]
    run("git", "fetch", "--quiet", "--no-tags", "origin", f"refs/pull/{number}/head")
    # Our own comment and label must not count as activity, so updatedAt is not used.
    dates = [run("git", "show", "-s", "--format=%cI", head).stdout.strip()]
    dates += [c["created_at"] for c in comments if c["user"] != BOT]
    dates += [r["submittedAt"] for r in view["reviews"] if r.get("submittedAt")]
    return {
        "created": when(view["createdAt"]),
        "activity": max([when(view["createdAt"])] + [when(d) for d in dates]),
        "head": head,
        "draft": view["isDraft"],
        "labels": {label["name"] for label in view["labels"]},
        "rollup": view["statusCheckRollup"] or [],
        "comment": ours[0] if ours else None,
    }


def apply(repo, number, pr, body, label):
    if body:
        if pr["comment"]:
            run("gh", "api", "--method", "PATCH",
                f"repos/{repo}/issues/comments/{pr['comment']['id']}", "-f", f"body={body}")
        else:
            run("gh", "api", f"repos/{repo}/issues/{number}/comments", "-f", f"body={body}")
    if label:
        flag = "--add-label" if label == "add" else "--remove-label"
        run("gh", "pr", "edit", str(number), "--repo", repo, flag, LABEL)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=True, help="owner/name")
    parser.add_argument("--base", default="origin/main")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    now = datetime.now(timezone.utc)
    numbers = [p["number"] for p in json.loads(run(
        "gh", "pr", "list", "--repo", args.repo, "--state", "open", "--base", "main",
        "--limit", "200", "--json", "number").stdout)]
    if not args.dry_run:
        run("gh", "label", "create", LABEL, "--repo", args.repo, "--force",
            "--color", "ededed", "--description", "Open over 3 days or quiet for 2")
    failed = 0
    for number in numbers:
        try:
            pr = read_pr(args.repo, number)
            body, label = plan(pr, conflicts(args.base, pr["head"]), red_checks(pr["rollup"]), now)
            if args.dry_run:
                print(f"#{number}: label {label or 'unchanged'}\n{body or '(comment unchanged)'}\n")
            else:
                apply(args.repo, number, pr, body, label)
                print(f"#{number}: label {label or 'unchanged'}, comment {'written' if body else 'unchanged'}")
        except RuntimeError as error:
            failed += 1
            print(f"#{number}: {error}", file=sys.stderr)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
