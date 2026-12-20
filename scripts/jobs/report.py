"""Publish structured Labs job results; our own design for CamCraftLabs#631."""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = "mkinney/CamCraftLabs"
ISSUE = 686
BASE = f"https://github.com/{REPO}"
FEED_LIMIT = 2000
WORKFLOWS = (
    'CI',
    'cl-check indexed lane',
    'cl-check multiaxis lane',
    'docs-i18n',
    'docs-i18n-pilot',
    'fold-in',
    'gcode-sim rebuild lane',
    'Hygiene scripts',
    'interpreter isolation',
    'labs-site',
    'machinability-plugin',
    'machinability-web',
    'make-parametric-plugin',
    'mold make lane',
    'moldability-plugin',
    'moldability-web',
    'nc-sim lane',
    'nc-lint lane',
    'nc-lint release',
    'nclint-web',
    'never-crash',
    'offset-check lane',
    'postcheck lane',
    'postcheck-web',
    'plugin release',
    'schema-fingerprint lane',
    'Stale pull requests',
    'support-intake',
)
JOBS = ("loop", "review", "one-off", "workflow")
NEEDS = ("none", "review", "decision", "source-access", "desktop", "access")
LINK = re.compile(re.escape(BASE) + r"/(?:pull/\d+|issues/\d+|actions/runs/\d+(?:/artifacts/\d+)?)$")


def gh(*args, data=None):
    """Use the existing gh login; never inspect or reproduce its credentials."""
    result = subprocess.run(
        ["gh", *args], input=json.dumps(data) if data is not None else None,
        text=True, capture_output=True, check=False,
    )
    if result.returncode:
        # CLI diagnostics can contain local paths; keep the public error fixed.
        raise ValueError("GitHub operation failed; check gh authentication and repository access locally")
    return json.loads(result.stdout) if result.stdout.strip() else None


def body(job, result, outputs, needs, key, workflow_name=None):
    if job not in JOBS or result not in ("done", "failed", "blocked") or needs not in NEEDS:
        raise ValueError("invalid job, result or needs-owner value")
    if not re.fullmatch(r"[0-9a-f]{16,64}|run-\d+-\d+", key):
        raise ValueError("run key must be 16–64 lowercase hex characters (or run-ID-attempt)")
    if not outputs or any(not LINK.fullmatch(url) for url in outputs):
        raise ValueError("outputs must be public Labs PR, issue, workflow or artifact links")
    if result == "blocked" and needs == "none":
        raise ValueError("a blocked result must name what needs a person")
    if job == "workflow":
        if workflow_name not in WORKFLOWS:
            raise ValueError("unknown workflow")
        identity = workflow_name
    else:
        tasks = [url.removeprefix(BASE + "/") for url in outputs
                 if re.fullmatch(re.escape(BASE) + r"/(?:pull|issues)/\d+", url)]
        if not tasks:
            raise ValueError("a local job needs an issue or PR output link to name its work")
        identity = tasks[0]
    lines = [f"<!-- labs-job:{key} -->", f"Job: {job} ({identity})", f"Result: {result}",
             "Produced: " + ", ".join(outputs)]
    if needs != "none":
        lines.append(f"needs-owner: {needs}")
    return "\n\n".join(lines) + "\n"


def publish(report):
    marker = report.splitlines()[0]
    pages = []
    while True:
        page = gh("api", f"repos/{REPO}/issues/{ISSUE}/comments?per_page=100&page={len(pages) + 1}")
        pages.append(page)
        if len(page) < 100:
            break
    for page in pages:
        for comment in page:
            if comment["body"].splitlines()[:1] == [marker]:
                if comment["body"] != report:
                    raise ValueError("run key already reports different content; choose a new key")
                return comment["html_url"]
    if sum(len(page) for page in pages) >= FEED_LIMIT:
        raise ValueError("feed reached its safety limit; configure a pinned successor issue")
    comment = gh("api", f"repos/{REPO}/issues/{ISSUE}/comments", "--method", "POST",
                 "--input", "-", data={"body": report})
    return comment["html_url"]


def workflow(path):
    event = json.loads(Path(path).read_text())
    run = event["workflow_run"]
    if event["repository"]["full_name"] != REPO:
        raise ValueError("workflow event belongs to a different repository")
    if run["path"] == ".github/workflows/job-results.yml":
        return None
    conclusion = run["conclusion"]
    # PR checks already live on the PR. Avoid burying human results in CI noise.
    if run["event"] == "pull_request":
        return None
    is_release = run["path"] == ".github/workflows/nclint-release.yml"
    if not is_release and run["event"] not in ("schedule", "release"):
        if run["head_branch"] != "main" or conclusion in ("success", "neutral", "skipped"):
            return None
    result = "done" if conclusion in ("success", "neutral", "skipped") else "failed"
    return body("workflow", result, [f"{BASE}/actions/runs/{int(run['id'])}"], "none",
                f"run-{int(run['id'])}-{int(run['run_attempt'])}", run["name"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--job", choices=JOBS)
    parser.add_argument("--result", choices=("done", "failed", "blocked"))
    parser.add_argument("--output", action="append", default=[])
    parser.add_argument("--needs-owner", choices=NEEDS, default="none")
    parser.add_argument("--key", help="unique non-private run ID; reuse it only to retry the same report")
    parser.add_argument("--workflow-event", help="GitHub workflow_run event file")
    parser.add_argument("--post", action="store_true", help="post; default prints the report for inspection")
    args = parser.parse_args()
    try:
        if args.workflow_event:
            report = workflow(args.workflow_event)
        else:
            report = body(args.job, args.result, args.output, args.needs_owner, args.key or "")
        if report is not None:
            print(publish(report) if args.post else report, end="\n" if args.post else "")
        return 0
    except (ValueError, KeyError, OSError, TypeError):
        print("Could not report job: check arguments, event data, run key and GitHub access.", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
