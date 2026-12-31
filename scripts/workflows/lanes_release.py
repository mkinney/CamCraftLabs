#!/usr/bin/env python3
"""The path lists of the plugin-release.yml lanes (CamCraftLabs#860).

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
    "nclint_build": Lane(
        group="plugin_release",
        source="nclint-release.yml",
        jobs=['build'],
        events=['pull_request', 'tag'],
        pull_request=[
            ".github/workflows/plugin-release.yml",
            "Cargo.*",
            "crates/nc-lint/**",
            "crates/ncfacts/src/**",
            "crates/findings/**",
            "rules/generated/*.toml",
        ],
        push=[
        ],
    ),
    "tooling": Lane(
        group="plugin_release",
        source="plugin-release.yml",
        jobs=['tooling', 'nc2sc_rehearsal'],
        events=['pull_request', 'push'],
        pull_request=[
            ".github/workflows/plugin-release.yml",
            "Cargo.*",
            "crates/plugin-release/**",
            "crates/machinability-plugin/**",
            "docs/machinability-plugin.md",
            "release/solidcraft-machinability/**",
            "release/solidcraft-moldability/**",
            "release/solidcraft-make-parametric/**",
            "release/solidcraft-nc2sc/**",
            "crates/make-parametric-plugin/locales/en.json",
            "tools/solidcraft-cli/**",
            "tools/solidcraft-parts/plugin-examples/**",
            "crates/machinability-web/tests/plugin_example_designs.rs",
        ],
        push=[
            ".github/workflows/plugin-release.yml",
            "crates/plugin-release/**",
            "release/solidcraft-machinability/**",
            "release/solidcraft-moldability/**",
            "release/solidcraft-make-parametric/**",
            "release/solidcraft-nc2sc/**",
            "crates/make-parametric-plugin/locales/en.json",
            "tools/solidcraft-cli/**",
            "tools/solidcraft-parts/plugin-examples/**",
            "crates/machinability-web/tests/plugin_example_designs.rs",
        ],
    ),
}
