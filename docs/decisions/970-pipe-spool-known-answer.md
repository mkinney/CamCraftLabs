---
issue: 970
summary: "The pipe spool's published volume (983.6 cm3) is a checked known answer in a gated SolidCraft test, and its three generated scripts are matched against their generator in every CI"
---

## CamCraftLabs#970 - The pipe spool's known answer is checked

**Decided.** The cast iron pipe spool of `tools/mold-examples/pipe-spool/` gets the same known-answer
treatment as the eight parts of the table, in `crates/mold/tests/pipe_spool_970.rs`: the casting's
built volume is checked against the published 983.6 cm3 in the SolidCraft build lane
(`MOLD_SOLIDCRAFT_TESTS=1`, the lane of the eight parts), all three scripts build in that lane, and
in every CI the three generated scripts are compared byte for byte with what `make_pipe_spool.py`
writes and are kept within the known SolidCraft commands. The known answer lives with the test, not
in `data/mold/examples/expected.json`. The reader lane stays out of the CI's `machinability-step`
job, as the decision of CamCraftLabs#970's first PR recorded.

**Why.** The issue's newest example, the spool, came with "a published answer to compare against"
(983.6 cm3, the same as by hand), and Done means 1 asks for "a test that builds each one and checks
its volume" — until now the README stated the answer and no test checked it. The scripts are
generated from the cited dimensions (NAVTRA 10578-C figure 14-2; NAVSHIPS 250-0334 tables 3 and 4),
and the reviewers of the first PR compared the regeneration byte for byte by hand; the test now
does that in every CI. Verified with the SolidCraft 0.68.0 headless CLI, the version the issue
names: the casting builds to 983.623 cm3, and all three scripts build. Seeded faults — a stored
script with one byte changed, a command outside the known set, and a wrong published answer — each
fail their test. The answer is kept out of `expected.json` because that file drives the eight
parts' script-name matching and findings checks, and the spool is a worked example, not a checked
part: the material table has no cast iron.

**Dropped.** A row for the spool in `data/mold/examples/expected.json`: the file is the eight parts'
own set (the first PR's decision, no shared lists), and a sand-casting check needs a cast iron the
material table does not have. Wiring the reader lane (`MOLD_DOCKER_TESTS=1`) into the CI's
`machinability-step` job: the job has the reader image, but this run had no docker and no host
reader, so the lane could not be verified before merging, and main stays green; the lane runs where
a reader is available, as the first PR's decision recorded. Building the parts with the SolidCraft
0.58.0 of the `mold_make` job instead of keeping the build lane gated: the parts were built with
0.68.0, the issue's own version, and a new version's digest must be checked by the owner.

**Cost to change.** When the material table gains cast iron, the spool can become a checked part:
its row moves into `expected.json` and the sand-casting check runs on it. When a host with a reader
is available, the reader lane is one step in the `machinability-step` job. The volume tolerance is
the eight parts' 0.05 cm3, for the published answer's rounding.
