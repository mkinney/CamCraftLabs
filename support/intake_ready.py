"""Say whether the repository is ready for the support-intake workflow, and what to change if not.

Provenance: our own tool for CamCraftLabs#105 (the report path's last step, the owner's real
report). The `support-intake` workflow turns an accepted report into its row pull request
(support/intake_pr.py). It needs three things that live in the repository settings, not in its
files: the workflow is enabled, the label `support-accepted` exists (the way a person accepts a
report), and Actions may open pull requests. This script reads the three through `gh api` with
GET requests only; it changes nothing and prints, for each one that is missing, what a person
with admin access does.

    python3 -I support/intake_ready.py [--repo OWNER/NAME]

Exit code 0 when all three are ready, 1 otherwise.
"""

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from intake_pr import run

WORKFLOW = "support-intake.yml"
LABEL = "support-accepted"
SETTING = "Settings > Actions > General > Workflow permissions > \"Allow GitHub Actions to create and approve pull requests\""


def api(runner, root, path):
    """GET one API path; return (ok, parsed JSON or None, stderr)."""
    rc, out, err = runner(["gh", "api", path], root)
    if rc != 0:
        return False, None, err.strip()
    try:
        return True, json.loads(out), ""
    except json.JSONDecodeError:
        return False, None, "the answer is not JSON"


def not_found(err):
    return "404" in err or "Not Found" in err


def check_workflow(runner, root, repo):
    ok, data, err = api(runner, root, f"repos/{repo}/actions/workflows/{WORKFLOW}")
    if ok and data.get("state") == "active":
        return "ready", f"the workflow `{WORKFLOW}` is enabled"
    if ok:
        return "missing", (f"the workflow `{WORKFLOW}` is {data.get('state', 'not active')}: "
                           f"`gh workflow enable {WORKFLOW}`")
    if not_found(err):
        return "missing", f"the workflow `{WORKFLOW}` is not on the default branch: merge it first"
    return "cannot tell", f"could not read the workflow `{WORKFLOW}` ({err or 'no reason given'})"


def check_label(runner, root, repo):
    ok, _data, err = api(runner, root, f"repos/{repo}/labels/{LABEL}")
    if ok:
        return "ready", f"the label `{LABEL}` exists"
    if not_found(err):
        return "missing", (f"the label `{LABEL}` does not exist, so a report cannot be accepted by label "
                           f"(the run by hand still works: `gh workflow run support-intake -f issue=<N>`). "
                           f"Create it: `gh label create {LABEL} --description \"A person accepted this "
                           f"support report: the support-intake workflow opens its row pull request\"`")
    return "cannot tell", f"could not read the label `{LABEL}` ({err or 'no reason given'})"


def check_pr_permission(runner, root, repo):
    ok, data, err = api(runner, root, f"repos/{repo}/actions/permissions/workflow")
    if ok and data.get("can_approve_pull_request_reviews") is True:
        return "ready", "Actions may open pull requests"
    if ok:
        return "missing", (f"Actions may not open pull requests: the workflow pushes the row branch and a "
                           f"person opens the pull request from it. To let the workflow open it, turn on "
                           f"{SETTING}")
    return "cannot tell", (f"could not read the Actions permissions ({err or 'no reason given'}); this needs "
                           f"admin access. Check {SETTING}")


CHECKS = (check_workflow, check_label, check_pr_permission)


def main(argv=None, root=None, runner=run):
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default="{owner}/{repo}",
                    help="OWNER/NAME (default: the repository of the checkout, or GH_REPO)")
    args = ap.parse_args(argv)
    if args.repo != "{owner}/{repo}" and not re.fullmatch(r"\w[\w.-]*/\w[\w.-]*", args.repo, re.ASCII):
        print(f"--repo must be OWNER/NAME, not `{args.repo}`", file=sys.stderr)
        return 2
    results = [check(runner, root, args.repo) for check in CHECKS]
    for state, line in results:
        print(f"{state}: {line}")
    ready = all(state == "ready" for state, _ in results)
    print("The support-intake workflow is ready." if ready else
          "The support-intake workflow is not fully ready: see the lines above.")
    return 0 if ready else 1


if __name__ == "__main__":
    raise SystemExit(main())
