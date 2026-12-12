"""Open the support-row pull request for an accepted support-report issue.

Provenance: our own tool for CamCraftLabs#105 (the report path: /report or the page form, the
issue, then this); the row itself is made by support/intake.py (CamCraftLabs#39, #40).
A person accepts a report (the `support-accepted` label, or a run of the `support-intake`
workflow); this script then reads the issue, makes the row with intake.accept (every rule is
checked before anything is written), commits it on the branch `support-report/<N>`, pushes it
and opens the pull request that a second person reviews and merges. When the report is not
accepted, or the pull request cannot be opened, it says so on the issue.

    python3 -I support/intake_pr.py --issue <N> [--older-post] [--dry-run]

It needs `git` and `gh` (GH_TOKEN, GH_REPO), and runs from the root of a checkout of main.
The issue body is untrusted text: it reaches git and gh only as a file or one argument of a
list (never through a shell), and the row is written by intake's json-quoting TOML writer.
"""

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake
from formlib import IntakeError

ROOT = Path(__file__).resolve().parent.parent
SUPPORT = Path("data/support/support.toml")
CANDIDATES = Path("data/support/candidates.toml")
STATUS = Path("data/support/status.toml")
BOT = ["-c", "user.name=github-actions[bot]",
       "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]


class Stop(Exception):
    """The run ends: `message` goes on the issue, `ok` says whether the run is a success."""

    def __init__(self, message, ok):
        super().__init__(message)
        self.message, self.ok = message, ok


def run(cmd, cwd, stdin=None):
    """Run one command (an argument list, no shell); return (exit code, stdout, stderr)."""
    p = subprocess.run(cmd, cwd=cwd, input=stdin, capture_output=True, text=True, check=False)
    return p.returncode, p.stdout, p.stderr


def branch_name(issue):
    return f"support-report/{issue}"


def plan(issue, body, root, older_post=False):
    """Return what the pull request is: the files to write, its title, body and commit message.

    Raises IntakeError with every problem when the report cannot be a row.
    """
    d = Path(root) / "data" / "support"
    new, cands, row, notes = intake.accept(body, issue, older_post, d / "support.toml", d)
    files = {SUPPORT: new}
    if cands is not None:
        files[CANDIDATES] = cands
    status = intake.status_text(new, row["post"], d)
    if status is not None:
        files[STATUS] = status
        notes = [*notes, f"the status row of {row['post']} in status.toml follows this report (stage, missing, date)"]
    title = f"support: {row['post']} / {row['feature']} on {row['machine']} - {row['tier']} (CamCraftLabs#{issue})"
    lines = [
        f"Adds the support row of the accepted report #{issue}, made by `support/intake.py` "
        f"(the `support-intake` workflow, CamCraftLabs#105).",
        "",
        f"Closes #{issue}",
        "",
        "```toml",
        intake.toml_block(row).rstrip("\n"),
        "```",
        "",
    ]
    if notes:
        lines += ["For the reviewer:", ""] + [f"- {n}" for n in notes] + [""]
    lines += [
        "A second person reviews the row: the tier is the report's proposal, and the person who merges accepts it.",
        "A pull request opened by the workflow does not start the other checks by itself: "
        "close and reopen it to run CI before merging.",
    ]
    msg = f"support: add the row of report #{issue} ({row['post']} / {row['feature']}, {row['tier']})"
    return {"branch": branch_name(issue), "title": title, "body": "\n".join(lines) + "\n",
            "message": msg, "files": files, "row": row}


def read_issue(issue, root, runner):
    rc, out, err = runner(["gh", "issue", "view", str(issue), "--json", "body,state"], root)
    if rc != 0:
        raise Stop(f"could not read issue #{issue}: {err.strip()}", ok=False)
    data = json.loads(out)
    if data.get("state") != "OPEN":
        raise Stop(f"issue #{issue} is {data.get('state', 'not open').lower()}: no row is made", ok=False)
    return data.get("body") or ""


def comment(issue, root, runner, text):
    runner(["gh", "issue", "comment", str(issue), "--body-file", "-"], root, text)


def git(root, runner, *args):
    rc, out, err = runner(["git", *args], root)
    if rc != 0:
        raise Stop(f"`git {args[0]}` failed: {err.strip()}", ok=False)
    return out


def open_pr(issue, root, runner, older_post=False, dry_run=False):
    """Make the row pull request for one issue. Return the line to say on the issue."""
    body = read_issue(issue, root, runner)
    try:
        p = plan(issue, body, root, older_post)
    except IntakeError as e:
        raise Stop(f"Not accepted as a support row yet:\n\n```\n{e}\n```\n\n"
                   "Edit the report and run the intake again (a person with write access).", ok=False) from e
    if dry_run:
        return f"would open `{p['branch']}`: {p['title']}\n\n{p['body']}"
    rc, out, _ = runner(["git", "ls-remote", "--heads", "origin", p["branch"]], root)
    if rc == 0 and out.strip():
        raise Stop(f"The branch `{p['branch']}` already exists: its pull request is open or was made, "
                   "or it could not be opened (then a person opens it from the branch). "
                   "Delete the branch to make the row again.", ok=True)
    git(root, runner, "switch", "-c", p["branch"])
    for rel, text in p["files"].items():
        (Path(root) / rel).write_text(text, encoding="utf-8")
    git(root, runner, "add", *[str(rel) for rel in p["files"]])
    git(root, runner, *BOT, "commit", "-q", "-m", p["message"])
    git(root, runner, "push", "-q", "origin", p["branch"])
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
        f.write(p["body"])
    try:
        rc, out, err = runner(["gh", "pr", "create", "--base", "main", "--head", p["branch"],
                               "--title", p["title"], "--body-file", f.name], root)
    finally:
        Path(f.name).unlink(missing_ok=True)
    if rc != 0:
        raise Stop(f"The row is on the branch `{p['branch']}`, but the workflow could not open the pull "
                   f"request ({err.strip() or 'no reason given'}). A person with write access opens it from "
                   f"the branch; the repository setting \"Allow GitHub Actions to create and approve pull "
                   f"requests\" lets the workflow do it next time.", ok=False)
    return f"The support row of this report is in a pull request for review: {out.strip()}"


def main(argv=None, root=ROOT, runner=run):
    ap = argparse.ArgumentParser()
    ap.add_argument("--issue", type=int, required=True)
    ap.add_argument("--older-post", action="store_true", help="the report's post file is an older one: a person decided")
    ap.add_argument("--dry-run", action="store_true", help="print the pull request; push nothing, say nothing")
    args = ap.parse_args(argv)
    try:
        said = open_pr(args.issue, root, runner, args.older_post, args.dry_run)
        ok = True
    except Stop as s:
        said, ok = s.message, s.ok
    print(said)
    if not args.dry_run:
        comment(args.issue, root, runner, said)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
