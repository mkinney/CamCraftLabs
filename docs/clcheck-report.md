# cl-check feasibility pilot: report

Pilot of an independent check that a posted 3-axis toolpath does not gouge the part and leaves the stock that the case expects. Two oracles, both run as external programs in throwaway containers: OpenCAMLib drop-cutter (LGPL) for the tool path, and a CAMotics cut-stock simulation (GPL) compared with the part through trimesh signed distance. The Rust side (`crates/cl-check`) reads the program, samples it, and applies tolerances that are data.

## Short answer

- **Real CamCraft bugs found: none.** Both 3D catalog cases pass all three checks (posted NC, CL moves, simulated stock) with 0 findings, and 0 false alarms in the final configuration.
- **The drop-cutter path check is the one to gate on.** It takes 1.3 to 3.6 s per case, it is exact on the real tool path (true arcs, the operation's own cutter, feed moves and rapids), and it caught all 5 seeded program faults at their NC line, among them a stock-to-leave fault that the simulation cannot see. It does not see missing material itself: it caught the missing-floor fault only through the rapid collision that the fault caused. Its false alarms in this pilot all came from causes that the tolerances and data now cover (chordal deviation within the operation's tolerance; stock to leave measured vertically) or from wrong case data (a wrong tool model).
- **The simulation is a second, non-blocking lane.** It caught 4 of the 5 program faults: every gouge (with the true sideways depth, which the path check overstates) and the missing material (1.8 mm of floor). It cannot see a stock-to-leave fault that a later pass hides. It costs 6 to 16 minutes per case at a 0.1 mm voxel under emulation, it needs two harness rewrites of the NC to avoid false gouges, and CAMotics 1.2.0 (2019) installs only from an amd64 `.deb` on Ubuntu 18.04.
- **Two stale catalog READMEs** (not bugs in the posted programs) are listed below. Not filed.

## Setup

| Item | Value |
|---|---|
| CamCraft input | fresh sparse clone of `NeoTech/Camcraft` at `bd4890b60` (`examples/catalog`), read only, the same commit locally and in the containers |
| Cases | every 3D catalog case with a part mesh: `3d/rough-finish` (3D Pocket, 3D Finish Parallel and Waterline; flat 6 and ball 6) and `3d/rest` (two 3D Pockets; flat 12 and flat 6). The 2D, multi-axis, turning and EDM cases are out of scope. |
| Case data | [`pilot/clcheck/cases.toml`](../pilot/clcheck/cases.toml): stock box, operations, tool shape and size, stock to leave, operation tolerance and floor Z per case, read off each case's `build.camscript`, README and `.camproj`. Tolerances are a table in the same file. |
| Path oracle | OpenCAMLib 2023.1.11 (pip wheel; trimesh 5.2, numpy 2.4 beside it) `BatchDropCutter` with `CylCutter` / `BallCutter` / `BullCutter`, over the case's own mesh, in a `python:3.11-slim` container (native arm64; OpenCAMLib has no aarch64 wheel for Python 3.12 or later). [`pilot/clcheck/py/ocl_drop.py`](../pilot/clcheck/py/ocl_drop.py) |
| Stock oracle | CAMotics 1.2.0 `camsim` (the upstream amd64 `.deb`, SHA-256 pinned; Debian 11 to 13, Debian sid and Ubuntu 24.04 do not ship CAMotics) in an `ubuntu:18.04` linux/amd64 container under qemu, then trimesh 5.2 signed distance and an OpenCAMLib reachable envelope in the Python container. [`pilot/clcheck/py/stock_cmp.py`](../pilot/clcheck/py/stock_cmp.py) |
| Hosts | idle arm64 colima VMs (4 cores) reached by ssh. Nothing was installed on any host. The containers, the shared volume and the pulled images were removed after the runs. [`pilot/clcheck/containers.sh`](../pilot/clcheck/containers.sh) records the setup. |
| Tool | `crates/cl-check`: library and CLI `cl-check run`. New dependencies: `serde`, `toml` (the case data, as in nc-lint) and `serde_json` (reads CamCraft's CL moves from the `.camproj`, writes the JSON report and the CAMotics project). |

## How the checks work

1. **Read the path.** The posted program is read by a small RS-274 reader (G0 to G3 in G17, G20/G21, G90/G91, I/J incremental centres, R arcs, `(OPERATION: ...)` comments for the operation). G28/G30/G53 make the axes unknown until a later block states them. Canned cycles and other planes are refused with an error, not skipped. The CL moves come from the operation caches in the `.camproj`, which is what CamCraft had before the post.
2. **Sample.** Every feed move, and every rapid that starts from a known position, is sampled at 0.25 mm or less along the path (a rapid as the straight line between its ends; a control set for dog-leg rapids moves otherwise). Arcs are sampled on the true circle (helical Z linear in the angle). If arcs were checked as straight chords instead, the error would reach 1.2 mm in `rough-finish` and 2.5 mm in `rest` (the largest arc sagittas), so arc sampling is required. The start/end radius mismatch of the posted arcs (3-decimal rounding) is at most 0.0014 mm.
3. **Drop-cutter (path check).** For each sample, OpenCAMLib gives the lowest tip Z at which the operation's tool touches the part. A feed tip below it by more than the larger of 0.01 mm and the operation's own tolerance is a **gouge**; a rapid below it by more than 0.01 mm is a **rapid gouge** (a collision at rapid feed). The stock to leave is measured the same way: the tool grown by k/10 of the stock to leave (a bull cutter with the corner grown by the same amount), for k = 0..10. The largest grow that the tip stays on is the stock kept, and kept less than the stock to leave by more than 0.05 mm is a **stock-to-leave** finding.
4. **Simulation (stock check).** The program goes to CAMotics with the case's stock box and tools, at a 0.1 mm voxel. Each vertex of the cut-stock mesh gets its signed distance to the part. Inside by more than 0.15 mm is a **simulated gouge**. Outside by more than the case's stock to leave plus 0.3 mm is **leftover**, but only where the vertex is above the reachable envelope, which is the part opened by each operation's tool after the operation's stock to leave (drop-cutter on a 0.2 mm grid, then the tool profile, then a 0.3 mm dilation for steep walls). Material below the envelope is counted as **unreachable**, which is expected and not a finding. Findings closer than 1 mm form one region.

## Results per case (real catalog programs)

Raw output: [`pilot/clcheck/results/path-catalog.txt`](../pilot/clcheck/results/path-catalog.txt) (path checks, with rapids) and [`pilot/clcheck/results/catalog.txt`](../pilot/clcheck/results/catalog.txt) (the full run with the simulation, made before the rapid check was added; its feed-move numbers are the same), each with a `.json`.

| Case | Check | Samples / vertices | Closest approach | Findings | Time |
|---|---|---|---|---|---|
| 3d/rough-finish | NC drop-cutter | 40,426 feed samples (3,061 feed moves) + 21,008 rapid samples | feed: 0.0164 mm below; 57 samples below by more than 0.01, all within the op's 0.1 tolerance. Rapids: +0.248 mm | 0 | 3.6 s |
| 3d/rough-finish | CL drop-cutter | 40,431 feed + 20,855 rapid samples | feed: 0.0173 mm below; 51 within the op tolerance. Rapids: +0.248 mm | 0 | 3.5 s |
| 3d/rough-finish | simulation | 348,108 vertices | 0.015 mm inside; 0.400 mm outside at most; 1,158 unreachable vertices | 0 | 504 s sim + 9 s compare |
| 3d/rest | NC drop-cutter | 35,486 feed samples (2,123 feed moves) + 33,916 rapid samples | feed: +0.200 mm (exactly the stock to leave). Rapids: +0.449 mm | 0 | 1.3 s |
| 3d/rest | CL drop-cutter | 35,474 feed + 33,807 rapid samples | feed: +0.200 mm. Rapids: +0.449 mm | 0 | 1.3 s |
| 3d/rest | simulation | 920,071 vertices | 0.000 mm inside; 0.283 mm outside at most | 0 | 968 s sim + 9 s compare |

The NC and CL results agree to within 0.001 mm on both cases, so the post did not move the path.

## Seeded faults (sensitivity)

Every check passed on the real programs, so the clean result needs a check that the checks can see anything. [`pilot/clcheck/seed-faults.py`](../pilot/clcheck/seed-faults.py) writes copies of the real programs, each with one fault and the same line count; [`pilot/clcheck/seeded.toml`](../pilot/clcheck/seeded.toml) runs them. Raw output: [`pilot/clcheck/results/path-seeded.txt`](../pilot/clcheck/results/path-seeded.txt) (path checks, with rapids) and [`pilot/clcheck/results/seeded.txt`](../pilot/clcheck/results/seeded.txt) (with the simulation).

| Fault | Path check (NC) | Simulation |
|---|---|---|
| `rf-dip`: one finish block 0.3 mm low on the dome | **yes**: gouge, lines 2294-2295, 0.302 mm | **yes**: 0.217 mm (the voxels blur a short dip) |
| `rf-arc-direction`: one short arc posted G02 instead of G03 | **yes**: gouge, line 2292, 4.29 mm | **yes**: 4.25 mm |
| `rf-pocket-low`: the Z12 roughing level 0.6 mm low (keeps 0.25 of its 0.5 mm stock to leave; no gouge) | **yes**: stock to leave on 239 lines | no: the finish passes remove that stock later |
| `rest-wall`: one rest pass 0.5 mm towards a rib (0.29 mm into it) | **yes**: gouge, lines 2012-2014 (reported as 6 mm: the vertical depth of a flat tool over a rib) | **yes**: 0.290 mm, the true sideways depth |
| `rest-floor-missing`: the rest tool's whole last level (Z4.2, the channel floor) dropped, so 1.8 mm more stays on the floor | **yes, indirectly**: no feed finding (the missing material is invisible to it), but a rapid gouge at line 2283, 5.24 mm: with the level gone, the rapid retract starts at Z8 and climbs diagonally through a rib corner | **yes**: leftover, 1.8 mm over 2 regions (19,739 vertices), and the rapid's 0.398 mm gouge in the rib |
| `rf-tool-model`: case data declares the ball nose a flat end mill (a data fault) | 1,219 findings (1,202 feed, 17 rapid) | 1 region, 1.25 mm |
| `rest-missing` (control): five Z8 blocks dropped; the lower levels cut the same channel, so the final stock does not change | 0 (correct) | 0 (correct) |
| control: ten blocks of the Z4.2 zigzag dropped (an earlier version of `rest-floor-missing`); a later pass of the same level clears the floor anyway, and the cut stock has the same 920,071 vertices as the real program | 0 (correct) | 0 (correct) |
| **Caught (of the 5 program faults)** | **5 / 5** (one through its rapid) | **4 / 5** |

Fault design notes. A first `rf-arc-centre` fault (the centre moved 0.5 mm, same end points) changed only the arc's sagitta, by under 0.01 mm, so it was not a fault and was replaced. A first `rf-pocket-low` with a 0.3 mm drop left 0.44 mm of the 0.5 mm stock to leave, because the level steps already kept 0.67 mm, so it was made 0.6 mm. A first `rest-floor-missing` that dropped ten blocks of the floor zigzag turned out to change nothing (row "control" above), so the fault drops the whole level. The script keeps a comment on each of these.

## Real findings and false alarms

| Class | Where it came from | Count | Handled by |
|---|---|---|---|
| Real issue in CamCraft output | none | 0 | - |
| Rapids missed by a feed-only path check | the first path check sampled feed moves only; the simulation found a rapid through a rib in `rest-floor-missing` that the path check passed | 1 (seeded) | rapids are sampled too, with no operation tolerance |
| Chordal deviation within the operation's tolerance | ball finishing on the convex dome: straight segments between CL points cut under the surface by up to 0.017 mm | 57 NC + 51 CL samples | the operation's `tolerance` (0.1 mm in `build.camscript`) is case data; these are counted, not reported |
| Stock-to-leave measured vertically | the first version compared the tip with the grown tool's drop Z, which turned a 0.01 mm sideways intrusion next to a rib into a 2 mm "depth" | 1,009 NC + 1,009 CL findings in the first run | the grow levels (step 3 above): the depth is now the missing stock |
| CAMotics G28 | `G91 G28 Z0` before each tool change lifts Z to machine home on the target controls; CAMotics takes home as the work origin and plunges the tool to Z0 | a 12 mm slot through the `rest` plate | the harness turns G28/G30 blocks into comments (line numbers kept) |
| CAMotics start position | CAMotics starts the tool at the work origin, so the program's first rapid sweeps the first tool up through the part | a 12 mm hole at X0 Y0 | the harness turns the `%` line into a tool change to a 0.01 mm needle and a rapid to Z100 |
| Scallops (leftover) | ball finishing with a 2 mm stepover leaves cusps (0.17 mm in theory) | 11,611 vertices above the envelope at a 0.1 mm leftover tolerance, 0 at 0.2 mm | leftover tolerance 0.3 mm (one voxel plus the cusp) |
| Tool-shape leftover | the dome-to-plate corner, which a 3 mm ball cannot reach | 1,158 vertices | the reachable envelope: counted as unreachable, not reported |
| Voxel error | CAMotics surfaces are voxel based: `rest` shows up to 0.283 mm outside for a 0.2 mm stock to leave; a 0.3 mm dip shows as 0.217 mm | - | simulated gouge tolerance 0.15 mm and leftover tolerance 0.3 mm at a 0.1 mm voxel |
| Wrong tool model | case data that does not match the program's tool | 1,202 (seeded) | none in code: the tool data must be right. A lane should read the tools from the `.camproj`, not from hand-written data. |

### Open items (not filed)

Neither is a bug in the posted programs; both are catalog README text that the programs have outgrown.

- `examples/catalog/3d/rough-finish/README.md` lists [#3669](https://github.com/NeoTech/Camcraft/issues/3669) and [#3670](https://github.com/NeoTech/Camcraft/issues/3670) as open bugs that the pinned program shows, and says the pocket's last level is at Z8 with no stock on the plate. Both issues are closed (#3669 on 2026-11-25), and the pinned program's lowest pocket feed is at Z8.5: the 0.5 mm stock to leave is now kept on the floor too. The drop-cutter check confirms it (0 stock-to-leave findings, and the `rf-pocket-low` fault shows that it would see a missing allowance).
- `examples/catalog/3d/rest/README.md` says the Z4.2 level of `3D Pocket D6 rest` starts at NC line 2580, but `rest.nc` has 2,392 lines; that level starts at line 2263.

## Run time

| Step | Time |
|---|---|
| Path check (reader, sampler, OpenCAMLib over ssh, 11 grow levels for the operations with a stock to leave, rapids) | 1.3 to 3.6 s per case and source |
| CAMotics, 0.1 mm voxel, amd64 under qemu on a 4-core arm64 VM | 365 to 626 s for `rough-finish` and its faults, 880 to 968 s for `rest` and its faults |
| CAMotics, 0.25 mm voxel (`rest`, while probing) | 40 s |
| Stock compare (signed distance of 0.35 to 0.92 million vertices, envelope) | 9 to 10 s |
| Cold container setup (pip wheels, CamCraft clone, CAMotics `.deb` and its Qt dependencies) | a few minutes per host, not timed |

Most of the simulation time is emulation. On a native amd64 runner it should be several times shorter, but that was not measured.

## Recommendation

1. **Gate lane first: the drop-cutter path check, on the CL moves and on the posted NC.** It is fast, its false alarms in this pilot all had a cause that the data now covers, and it catches gouges, rapid collisions, stock-to-leave faults and wrong arc directions at their NC line. For CamCraft: move the reader, sampler, findings and report (about 1,700 lines with their unit tests, deps `serde`, `toml`, `serde_json`) into a test-only crate, and keep OpenCAMLib as the independent oracle: an LGPL program called from a test harness, in a pinned container image with Python 3.11. CamCraft's own drop-cutter must not be the oracle, or the check is no longer independent. Take the tools, stock to leave, floor and tolerance from the `.camproj` instead of hand-written data (the `rf-tool-model` fault shows what a data slip does). Fail on gouge and on stock-to-leave findings.
2. **Simulation second, as a scheduled or label-triggered lane, not blocking.** It is the only check that sees missing material and the true sideways gouge depth, but it is slow, it needs the two harness rewrites, and CAMotics 1.2.0 is a 2019 amd64-only build. Run it at 0.1 mm on an amd64 runner. Keep the leftover tolerance at one voxel plus the expected scallop, and report unreachable material only as a count.
3. **Before either lane goes wider:** bull-nose tools (OpenCAMLib has them; CAMotics 1.2 does not, so the simulation must refuse them), canned cycles and G18/G19 arcs in the reader, and the 2D catalog cases (3-axis, with meshes) as more corpus.
4. Sub-issues to file once this is accepted: (a) path-check lane on the catalog CL and NC, tools read from the `.camproj`; (b) a pinned oracle image (OpenCAMLib, trimesh, CAMotics); (c) simulation lane, non-blocking; (d) the two stale READMEs above.

## Decisions

`docs/decisions/` is not on `main` yet (PR #3 is open), so this pilot's decisions are recorded here; they move to `docs/decisions/<PR>-cl-check.md` when #3 lands.

- **Decided:** OpenCAMLib drop-cutter as the path oracle, over the case's own mesh. **Why:** exact for flat, ball and bull cutters, fast (40,000 samples with their grow levels in under 5 s over ssh), independent of CamCraft. **Dropped:** our own drop-cutter in Rust (not independent of the code under test, and more code to fold in). **Cost to change:** the oracle is one script behind a line protocol (`cutter x y` in, `z` out).
- **Decided:** stock to leave measured with grown tools in 10 levels. **Why:** the vertical measure overstated small sideways intrusions by up to 200 times (2 mm for 0.01 mm). **Dropped:** a bisection on the grow (more round trips). **Cost to change:** `stock_to_leave_levels` in the data.
- **Decided:** gouges within the operation's own tolerance are counted, not reported. **Why:** a finish path made of chords on a convex surface cuts under it by up to its tolerance by design (0.017 mm of 0.1 here). **Dropped:** a single global tolerance (57 false alarms at 0.01 mm, or a blind spot at 0.1 mm for every operation). **Cost to change:** the `tolerance` field per operation.
- **Decided:** two NC rewrites for CAMotics (G28/G30 to comments; `%` to a needle start move), keeping the line numbers. **Why:** without them CAMotics plunges the first tool to the work origin twice, as false gouges. **Dropped:** setting CAMotics' home parameters (not documented for 1.2). **Cost to change:** `camotics::sanitize`.
- **Decided:** rapids are checked by the path check too, with no tolerance beyond 0.01 mm. **Why:** a seeded fault made a rapid climb through a rib; only the simulation saw it at first. **Dropped:** leaving rapids to the simulation (slow, non-blocking). **Cost to change:** one branch in `findings::path`.
- **Decided:** leftover only above the reachable envelope. **Why:** a tool shape leaves material in concave corners by design (1,158 vertices in `rough-finish`). **Dropped:** a plain distance threshold (reports every concave corner). **Cost to change:** the envelope is one function in `stock_cmp.py`.
- **Decided:** the crate sits in a new workspace on a branch from `main`, not on top of the nc-lint pilot branch. **Why:** the two pilots stay independent PRs. **Cost to change:** the second of the two PRs to merge adds its member to the other's `Cargo.toml` (a one-line conflict).

## Limits of this pilot

- Two cases, four tools (flat 6, flat 12, ball 6), one post (Fanuc). No bull-nose tool was exercised.
- The case data was written by hand from the case files; a lane must read it from the `.camproj`.
- The drop-cutter check sees the cutter against the part only. It does not check the holder or shank, or cuts into fixtures. Rapids are checked as straight lines.
- A gouge into a vertical wall is reported with its vertical depth (6 mm in `rest-wall` for a 0.29 mm sideways gouge). The finding and its line are right; the size is not the sideways one. The simulation gives the sideways size.
- The simulation compares vertices only. A gouge or leftover smaller than one voxel is not seen.
- Timing is under emulation on small VMs; native timing was not measured.

## Reproduce

```sh
# containers on a docker host reached by ssh (removed again with `down`)
pilot/clcheck/containers.sh up <ssh-host> bd4890b60
# a local CamCraft checkout of the same commit (examples/catalog is enough)
cargo run --release -- run --cases pilot/clcheck/cases.toml \
    --camcraft <camcraft-checkout> --host <ssh-host> --json results.json
# seeded faults
python3 -I pilot/clcheck/seed-faults.py <camcraft-checkout> <outdir>
cargo run --release -- run --cases pilot/clcheck/seeded.toml \
    --camcraft <outdir> --host <ssh-host> --no-cl
pilot/clcheck/containers.sh down <ssh-host>
```

`cl-check` exits 0 when no case has a finding or an error, 1 otherwise, and 2 for a usage or data error.
