"""Workflow hygiene: no job that a pull request can start names a Cloudflare secret.

CamCraftLabs#759. GitHub runs the workflow file of the pull request's own branch, so a
secret that a pull request job can read is readable before any review. This check
reads each workflow and each local action of this repository and reports:

- a job that names `CLOUDFLARE_*` (any letter case) without both the exact
  `if:` of GUARD (a push to main, or a run by hand on main) and the environment
  `labs-pages`, which GitHub opens to `main` only;
- `CLOUDFLARE_*` outside a job (a workflow-level `env:` reaches every job) or in
  a local action (any job can use it);
- a use of `secrets` that does not name one secret (`toJSON(secrets)`,
  `secrets[...]`, `secrets: inherit`), because it can carry the token;
- the trigger `pull_request_target`.

The rule holds in every workflow, whatever its triggers, so a trigger that is added
later, or a call from another workflow, opens nothing. It guards against mistakes. A
branch can change this file too: what stops a hostile branch is the branch rule of
the environment, together with no repository secret of the same name. Usage:

    python3 -I scripts/workflows/pr_secrets.py [repository root]

Exit 0 when nothing is found, 1 with one line per finding. Our own code; the
rules follow GitHub's published documentation of Actions secrets and environments.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

GUARD = ("github.ref == 'refs/heads/main' && "
         "(github.event_name == 'push' || github.event_name == 'workflow_dispatch')")
ENVIRONMENT = "labs-pages"

GLOBS = (
    ".github/workflows/*.yml",
    ".github/workflows/*.yaml",
    ".github/actions/**/action.yml",
    ".github/actions/**/action.yaml",
)

CLOUDFLARE = re.compile(r"cloudflare_", re.IGNORECASE)
TARGET = re.compile(r"\bpull_request_target\b")
EXPRESSION = re.compile(r"\$\{\{.*?\}\}", re.DOTALL)
WHOLE_SECRETS = re.compile(r"\bsecrets\b(?!\s*\.\s*[a-z_])", re.IGNORECASE)
INHERIT = re.compile(r"^\s*[\"']?secrets[\"']?\s*:\s*[\"']?inherit\b")
JOBS = re.compile(r"^jobs:\s*$")
JOB_START = re.compile(r"^  [^\s#]")
IF_LINE = re.compile(r"^    if:\s*(.*?)\s*$")
ENVIRONMENT_LINE = re.compile(r"^    environment:\s*(.*?)\s*$")
ENVIRONMENT_NAME = re.compile(r"^      name:\s*(.*?)\s*$")


def job_blocks(lines: list[str]) -> list[tuple[int, int]]:
    """The line ranges [start, end) of the jobs, as written in this repository
    (`jobs:` at the margin, each job at two spaces)."""
    blocks: list[tuple[int, int]] = []
    start = None
    inside = False
    for at, line in enumerate(lines):
        top_level = bool(line) and not line[0].isspace()
        if not (top_level or (inside and JOB_START.match(line))):
            continue
        if start is not None:
            blocks.append((start, at))
            start = None
        if top_level:
            inside = bool(JOBS.match(line))
        else:
            start = at
    if start is not None:
        blocks.append((start, len(lines)))
    return blocks


def guarded(job: list[str]) -> bool:
    """The job has the exact `if:` and the environment, each once."""
    ifs = [m[1] for m in map(IF_LINE.match, job) if m]
    environments = []
    for at, line in enumerate(job):
        m = ENVIRONMENT_LINE.match(line)
        if not m:
            continue
        name = m[1]
        if not name:
            for below in job[at + 1 :]:
                if below.strip() and not below.startswith("      "):
                    break
                inner = ENVIRONMENT_NAME.match(below)
                if inner:
                    name = inner[1]
                    break
        environments.append(name)
    return ifs == [GUARD] and environments == [ENVIRONMENT]


def problems(text: str) -> list[tuple[int, str]]:
    """Findings of one workflow or action file, as (line number, text)."""
    # A comment line becomes an empty line, so the line numbers stay.
    lines = ["" if line.lstrip().startswith("#") else line for line in text.splitlines()]
    allowed: set[int] = set()
    for start, end in job_blocks(lines):
        if guarded(lines[start:end]):
            allowed.update(range(start, end))
    found: list[tuple[int, str]] = []
    for at, line in enumerate(lines):
        if CLOUDFLARE.search(line) and at not in allowed:
            found.append((at + 1, f"a Cloudflare secret outside a job with `if: {GUARD}` "
                                  f"and `environment: {ENVIRONMENT}`"))
        if TARGET.search(line):
            found.append((at + 1, "pull_request_target gives a pull request the secrets of main"))
        if INHERIT.match(line):
            found.append((at + 1, "secrets: inherit passes every secret; name each one"))
    joined = "\n".join(lines)
    for m in EXPRESSION.finditer(joined):
        if WHOLE_SECRETS.search(m[0]):
            found.append((joined.count("\n", 0, m.start()) + 1,
                          "secrets used as a whole; write secrets.NAME"))
    return sorted(found)


def check(root: Path) -> tuple[int, list[str]]:
    """The number of files read and one line per finding."""
    files = sorted({path for pattern in GLOBS for path in root.glob(pattern)})
    report: list[str] = []
    for path in files:
        name = path.relative_to(root)
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as err:
            report.append(f"{name}: cannot read: {err}")
            continue
        report.extend(f"{name}:{number}: {what}" for number, what in problems(text))
    return len(files), report


def main(argv: list[str]) -> int:
    root = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parents[2]
    count, report = check(root)
    if count == 0:
        print(f"no workflow files under {root}", file=sys.stderr)
        return 1
    for line in report:
        print(line)
    if report:
        print(f"{len(report)} finding(s) in {count} files", file=sys.stderr)
        return 1
    print(f"{count} files: no job of a pull request names a Cloudflare secret")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
