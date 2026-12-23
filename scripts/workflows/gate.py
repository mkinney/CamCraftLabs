#!/usr/bin/env python3
"""The last job of ci.yml, the required check `rust`: green only when every needed job is (CamCraftLabs#1125).

GitHub counts a skipped required check as passed, and a job that never started has no
line in `gh pr checks`. So this job always runs, needs every other job of the workflow,
and holds each result to what the `changes` job decided:

- a job without a lane must have succeeded;
- a job of a lane that is on must have succeeded; skipped is an error;
- a job of a lane that is off may be skipped;
- a flag that is not exactly `true` or `false`, a job of the registry that this job
  does not need, a failed `changes` job: errors.

`test_gate.py` holds the `needs:` list to the jobs of the workflow. Provenance: our own
code; the behaviour of `needs` and of skipped checks is from GitHub's published
documentation of workflow syntax and of required status checks.

    NEEDS='${{ toJSON(needs) }}' python3 -I scripts/workflows/gate.py
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

from lanes import group_lanes  # noqa: E402

# The jobs of the flags of scope.py; those of the lanes are in the registry (lanes_ci.py).
SCOPE_JOBS = {
    "rust": ("rust_lint", "rust_tests", "machinability-step", "ncfacts-extract"),
    "glossary_terms": ("glossary_terms",),
}


def flag_of_job() -> dict[str, str]:
    """The flag of `changes` that starts each job; a job that is not here always runs."""
    out = {job: key for key, lane in group_lanes("ci").items() for job in lane.jobs}
    out.update({job: key for key, jobs in SCOPE_JOBS.items() for job in jobs})
    return out


def problems(needs: dict) -> list[str]:
    """One line per reason not to merge."""
    changes = needs.get("changes", {})
    if changes.get("result") != "success":
        return [f"changes: {changes.get('result', 'did not run')}; which jobs are needed is not known"]
    flags = changes.get("outputs", {})
    gated = flag_of_job()
    out = [f"{job}: not in the needs of this job" for job in sorted(gated) if job not in needs]
    for job, state in sorted(needs.items()):
        result = state.get("result", "did not run")
        flag = flags.get(gated[job], "missing") if job in gated else "true"
        if flag not in ("true", "false"):
            out.append(f"{job}: its flag {gated[job]} is {flag!r}")
        elif result != "success" and not (result == "skipped" and flag == "false"):
            out.append(f"{job}: {result}")
    return out


def main() -> int:
    needs = json.loads(os.environ["NEEDS"])
    for job, state in sorted(needs.items()):
        print(f"{state.get('result', '?'):10} {job}")
    found = problems(needs)
    for line in found:
        print(f"::error::{line}")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
