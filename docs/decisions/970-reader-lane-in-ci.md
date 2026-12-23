---
issue: 970
summary: "The example parts' reader lane runs in the CI machinability-step job, verified first with a host reader of the image's own OpenCascade pin"
---

## CamCraftLabs#970 - The example parts' reader lane runs in CI

**Decided.** The CI `machinability-step` job gains one step: `cargo test -p mold --test
examples_970` with `MOLD_DOCKER_TESTS=1`, so the example parts' reader lane
(`stored_reader_output_matches_the_step`: the stored reader output against a fresh read of each
STEP) runs in every CI, beside the same lane for the CamCraftLabs#232 parts that the job already
runs. The lane was verified before the wiring: on this host with `MACHINABILITY_READER` naming a
venv of cadquery-ocp 7.9.3.1.1 — the Dockerfile's own pin — running the image's own
`tools/step-reader/step_to_json.py`; `examples_970` 5 of 5 and `step_reader` 2 of 2 pass. The docs
page and the test's comment now say CI runs the lane.

**Why.** The lane was left out of CI by the decisions of CamCraftLabs#970's first two PRs for one
reason: "this host has no docker and no host reader, so it could not be verified before merging,
and main stays green". This run had a host reader of the image's own pinned version, ran the lane
green with it, and so removed the reason for the deferral; the stored-output check the `rust` job
already runs stays, and the lane adds the fresh-read comparison of the eight parts' STEPs. The step
is the job's established shape: the job builds the reader image and runs the same lane for the
#232 parts (CamCraftLabs#232) and the Discord bot's container test (CamCraftLabs#378), each added
by its own PR. The no-shared-lists rule of AGENTS.md scopes to the one-file-per-entry lists of
docs/layout.md — a decision's index line, a changelog entry, a rule, a source, a sketch, a check,
a rule's guide text; a CI step is not one of them, and the repo adds them per PR, so the earlier
citation of the rule here was over-read.

**Dropped.** Running the lane against the Docker container on this host: colima, the headless
Docker CLI, cannot create its VM directory in this sandbox (`~/.colima` is not writable and the
approval policy never), and starting Docker.app is a desktop app the owner's rules forbid, so the
host reader of the same pinned version stands in; it runs the image's own script, and the
container itself is what CI builds and runs, as it does for the #232 parts today. Making the pipe
spool a checked part in the same PR: the material table has no cast iron, and a gray-iron row
needs cited values (the pour temperature's page of the Foundry Manual) this run does not have, so
the spool's published answer stays checked by `crates/mold/tests/pipe_spool_970.rs` and the row
remains a follow-up for a run with the manual's page.

**Cost to change.** Removing the step is deleting four lines from the job; the lane stays runnable
by hand (`MOLD_DOCKER_TESTS=1` with a reader, as `docs/mold-examples.md` says). If the container
and a host reader ever disagree on a part, the test names the part and the numbers. A cast-iron
row in the material table would let the spool join `data/mold/examples/expected.json` as a checked
sand-casting part, the way the first PR's decision file recorded.
