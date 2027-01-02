#!/usr/bin/env python3
"""The path lists of the nightly.yml lanes (CamCraftLabs#860).

One entry per lane: the paths it started on before the fold (the `paths:`
lists of the workflow file it had), and the jobs and triggers it had.
`lanes.py` merges this list with the others; `test_lanes.py` holds the lists
of the folded workflows to them, so no check loses its trigger. The mapping
of every old file to its new place is in
docs/decisions/860-ci-workflow-fold.md. Provenance: our own code, the lists
copied from this repository's own workflow files before the fold.
"""

from lane_types import Lane

LANES: dict[str, Lane] = {
    # CamCraftLabs#1491: the translated docs whose English page has changed. On a pull request only with a new count.
    "docs_behind": Lane(
        group="nightly",
        source="",  # added after the fold
        jobs=['docs-behind'],
        events=['pull_request'],
        pull_request=[
            "tools/docs-i18n/behind.py",
            "tools/docs-i18n/newest.py",
        ],
        push=[
        ],
    ),
    "foldin": Lane(
        group="nightly",
        source="foldin.yml",
        jobs=['foldin'],
        events=['pull_request', 'push'],
        pull_request=[
            "crates/camcraft-*/**",
            "scripts/foldin-check.sh",
            ".github/workflows/nightly.yml",
            "docs/fold-in.md",
        ],
        push=[
            "crates/camcraft-*/**",
            "scripts/foldin-check.sh",
            ".github/workflows/nightly.yml",
        ],
    ),
    "multiaxis": Lane(
        group="nightly",
        source="clcheck-multiaxis-lane.yml",
        jobs=['multiaxis'],
        events=['pull_request', 'push-sched'],
        pull_request=[
            ".github/workflows/nightly.yml",
            "Cargo.*",
            "crates/cl-check/**",
            "crates/camproj-cache/**",
            "crates/camcraft-clcheck/**",
            "pilot/clcheck/multiaxis/**",
        ],
        push=[
        ],
    ),
    "nc_sim": Lane(
        group="nightly",
        source="nc-sim-lane.yml",
        jobs=['nc_sim'],
        events=['pull_request', 'push-sched'],
        pull_request=[
            "lane/interpreter-container.sh",
            "lane/extract-interpreter.py",
            ".github/workflows/nightly.yml",
            "Cargo.*",
            "crates/nc-sim/**",
            "crates/ncfacts/**",
            "crates/findings/**",
            "crates/nc-lint/src/canon.rs",
            "crates/nc-lint/src/token.rs",
            "data/ncfacts/tormach-pathpilot.jsonl",
            "lane/nc-sim*",
            "machines/**",
        ],
        push=[
        ],
    ),
    "nclint_lane": Lane(
        group="nightly",
        source="nclint-lane.yml",
        jobs=['lint', 'readback', 'grbl-readback'],
        events=['pull_request', 'push-sched'],
        pull_request=[
            "lane/interpreter-container.sh",
            "lane/extract-interpreter.py",
            ".github/workflows/nightly.yml",
            "Cargo.*",
            "crates/nc-lint/**",
            "data/ncfacts/**",
            "lane/**",
            "pilot/rs274-noise.toml",
            "pilot/grbl-noise.toml",
            "rules/**",
        ],
        push=[
        ],
    ),
    "never_crash": Lane(
        group="nightly",
        source="never-crash.yml",
        jobs=['short', 'fuzz', 'long'],
        events=['pull_request', 'push-sched'],
        pull_request=[
            ".github/workflows/nightly.yml",
            "harness/never-crash/**",
        ],
        push=[
        ],
    ),
    "offset_check": Lane(
        group="nightly",
        source="offset-check-lane.yml",
        jobs=['offset_check'],
        events=['pull_request', 'push-sched'],
        pull_request=[
            ".github/workflows/nightly.yml",
            "Cargo.*",
            "crates/offset-check/**",
            "crates/camproj-cache/**",
            "lane/offset-check.toml",
        ],
        push=[
        ],
    ),
    "stale_prs": Lane(
        group="nightly",
        source="stale-prs.yml",
        jobs=['stale'],
        events=[],
        pull_request=[
        ],
        push=[
        ],
    ),
    # CamCraftLabs#1132: nightly and by hand only, never on a pull request.
    "windows": Lane(
        group="nightly",
        source="",  # added after the fold
        jobs=['windows'],
        events=[],
        pull_request=[
        ],
        push=[
        ],
    ),
}
