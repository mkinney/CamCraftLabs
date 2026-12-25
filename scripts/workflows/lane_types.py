#!/usr/bin/env python3
"""The lane type of the workflow fold (CamCraftLabs#860).

One entry per job group of a folded workflow: the paths it started on before
the fold, and the jobs and triggers it had. `lanes.py` merges the lists of
`lanes_ci.py`, `lanes_nightly.py` and `lanes_release.py` and answers the
`changes` job of each folded workflow. Provenance: our own code.
"""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Lane:
    """One job group of a folded workflow, and the paths that start it."""

    group: str
    source: str  # the workflow file it came from (for the mapping and the tests); "": a newer lane
    jobs: tuple[str, ...]
    events: tuple[str, ...]  # the triggers it had: pull_request, push, schedule, tag
    pull_request: tuple[str, ...] = field(default_factory=tuple)
    push: tuple[str, ...] = field(default_factory=tuple)
