## CamCraftLabs#19 - containers.sh on the local docker host

**Decided.** `pilot/clcheck/containers.sh` takes `-` as its host and runs the docker commands on the local docker, the convention `pilot/rs274-readback.sh` already states; its `up` now also refuses a `<camcraft-commit>` that is not a hex commit id, because the commit goes into a shell command on the docker host. The ssh path is unchanged.

**Why.** `audit_toolpath` runs on the local docker host only (the server refuses a `host` from the call), so the harness that brings up its containers has to be usable on that host. The last session recorded the container run as blocked because no docker host was reachable; this machine's docker is up now (Docker 29.10.1), and the recorded run below is the first over the real pilot containers.

**Dropped.** Starting the containers from the server (the tool's own decision keeps the server free of docker privileges); a second script for the local mode (one script, one runner switch).

**Cost to change.** Low: one `if` around the command runner and one `case` guard; the ssh callers are untouched.

## CamCraftLabs#19 - run_toolpath.py, the driver of the recorded run

**Decided.** `pilot/camcraft-audit/run_toolpath.py` (standard library only) drives the `camcraft-audit` MCP server with one `audit_toolpath` call over a case file and the CamCraft checkout its paths point into, and writes `<out>/<name>.json` (the run record) and `<out>/<name>.txt` (the summary). It reuses `run_pr_build.py`'s session client and recording helpers; the server's `--root` is the common directory of the case file and the checkout unless `--root` says otherwise, and every recorded path is root- or cwd-relative, so a record carries no absolute private path. Its unit tests run over the stub server (`tests/test_run_toolpath.py`; the stub answers `audit_toolpath`) in the existing `camcraft-audit-pilot` CI job.

**Why.** A recorded run is a repeatability artifact, and this repository's pattern for one is a driver, stub tests and the results it writes (`run_pr_build.py` and `pilot/camcraft-audit/results/`). The tool's answer caps at 200 findings; the driver records the count and the first findings exactly as the server reports them.

**Dropped.** One server call per case to dodge the 200 cap (the per-case counts are verified and recorded in the section below, and the cap is the tool's documented answer shape); a shared module for the two drivers' session client (each script stays standalone-runnable, and the duplication is one small class).

**Cost to change.** Low: one module; the record format follows `pr-build.json`.

## CamCraftLabs#19 - the recorded audit_toolpath run

**Decided.** The run is recorded in `pilot/camcraft-audit/results/`: `toolpath-catalog.{json,txt}` over the pilot's three clean cases and `toolpath-seeded.{json,txt}` over the nine seeded cases, at CamCraft main `a6270d8ad` (2026-12-08), over the pilot containers on the local docker host (`pilot/clcheck/containers.sh up - a6270d8ad`; opencamlib 2023.1.11, whose version string reads 2023.01.11, and trimesh 5.2.2), drop-cutter path check with `sim` off. The host-side checkout is the catalog exported with `git archive` from the same commit; the seeded programs are regenerated with `pilot/clcheck/seed-faults.py`, whose line checks pass at this commit.

The clean run gives 70 findings, all in `multiaxis/indexed`, and they are exactly the reviewed exceptions pinned in `pilot/clcheck/indexed-known-findings.json` (CamCraftLabs#22): the 30 NC gouge lines and the 4 NC rapid lines (49, 77, 3192, 3635) match the baseline entry for entry, and the 32 CL gouges and 4 CL rapids match by count - the shared form carries no CL move line number, so those findings have no line. `3d/rough-finish` and `3d/rest` give none.

The seeded run gives 1611 findings; every seeded fault fires at the count the pilot's own runs recorded, and the control stays clean:

| case | findings | what |
|---|---|---|
| seed/rf-dip | 2 | gouge on the dome flank (NC) |
| seed/rf-arc-direction | 1 | the short ccw arc posted as G02, through the dome (NC) |
| seed/rf-pocket-low | 239 | stock to leave under the low Z12 level (NC) |
| seed/rf-tool-model | 1219 | the data fault: the two ball finishing tools declared flat (NC) |
| seed/rest-wall | 3 | gouge at the rib wall (NC) |
| seed/rest-missing | 0 | the control: a control fault that no check should report |
| seed/rest-floor-missing | 1 | the dropped level leaves stock; a rapid through the part (NC) |
| seed/indexed-wrong-angle | 76 | 40 NC including the one CLCHECK-AXIS-MISMATCH, plus the unchanged 36 CL |
| seed/indexed-rotated-gouge | 70 | 34 NC, plus the unchanged 36 CL |

The counts are per case, each confirmed by one run per case over the same containers (the seed record itself carries the first 200 findings, the tool's cap; the table is the verification). The NC counts match `pilot/clcheck/results/path-seeded.txt`; the indexed counts match `indexed-catalog.txt` (40 NC with the one axis mismatch, and 34 NC, there; the 36 CL of the clean run here).

**Why.** CamCraftLabs#93's fourth item asks for `audit_toolpath` over cl-check "with a seeded fault and a clean catalog case"; the containers are up, and this is the last recorded run this repository can make. The commit is sound: the catalog's NC files and models are unchanged from `bd4890b60`/`bd6c63e` (only the `.camproj` `stamp` fields, one README and one `build.camscript` differ), so `seed-faults.py`'s line checks hold and the pinned indexed baseline still applies - the run proves it by matching the baseline entry for entry.

The other recorded run - inside a real CamCraft - stays blocked and is not part of this PR: re-checked on CamCraft main `a6270d8ad` (2026-12-08), `tools_with_external` has no production caller (`tools_in` passes an empty list; `ExternalClient` is referenced only by its own module and its tests) and CamCraft #3812 is open. It needs the owner's machine and CamCraft's wiring; the item is left open in CamCraftLabs#19.

**Dropped.** `sim` (the CAMotics simulation takes minutes per case and is the separate lane the cl-check pilot records; the tool keeps it off by default). A CI container lane for `audit_toolpath` (the tool's own path is covered in CI by its session test and by the driver tests, and the indexed lane already runs the same oracle in CI; a toolpath lane can follow if the maintainer wants it). The whole catalog (the pilot's case file is the three-case set; the full catalog went clean through `audit_project` in the headless run).

**Cost to change.** Low: re-run the two driver commands in the guide against a newer CamCraft commit; the indexed baseline re-pins with the cl-check lane's triage when the catalog moves.
