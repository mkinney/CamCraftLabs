---
issue: 21
summary: "cl-check pilot: OpenCAMLib drop-cutter path check (feed and rapids, stock to leave by grown-tool levels) as the gate; CAMotics stock check non-blocking"
---

## CamCraftLabs#21 - cl-check pilot: drop-cutter and simulated-stock check of posted 3-axis paths

Details and results: [`docs/clcheck-report.md`](../clcheck-report.md).

### OpenCAMLib drop-cutter is the path oracle

**Decided.** The tool path (posted NC and CamCraft's CL moves) is checked against OpenCAMLib's `BatchDropCutter` over the case's own mesh, with the operation's cutter (`CylCutter`, `BallCutter`, `BullCutter`). OpenCAMLib runs as an external program in a `python:3.11-slim` container, behind a line protocol (`cutter x y` in, `z` out).

**Why.** It is exact for the three 3-axis cutter classes, fast (40,000 samples with their grow levels in under 5 s over ssh), and independent of CamCraft's own drop-cutter. It is LGPL, so it runs only in its own container (AGENTS.md).

**Dropped.** A drop-cutter of our own in Rust: not independent of the code under test, and more code to fold in. Python 3.12 or later: OpenCAMLib 2023.1.11 has no aarch64 wheel for them.

**Cost to change.** Low. The oracle is one script (`pilot/clcheck/py/ocl_drop.py`); another oracle only needs the same line protocol.

### Stock to leave is measured with grown tools, in levels

**Decided.** For an operation with a stock to leave, each sample is also dropped with the tool grown by k/10 of the stock to leave (k = 0..10; a bull cutter whose corner grows by the same amount). The stock kept is the largest grow that the tip stays on. A shortfall of more than 0.05 mm is a finding.

**Why.** The first version compared the tip with the drop Z of the tool grown by the whole stock to leave. Next to a vertical wall that turns a 0.01 mm sideways intrusion into a 2 mm vertical "depth" (1,009 false findings per source on `3d/rest`). The levels give the missing stock in mm, to one level step.

**Dropped.** A bisection on the grow per sample: more round trips to the container. The vertical measure: see above.

**Cost to change.** Low. `stock_to_leave_levels` in the case data.

### Dips within the operation's own tolerance are counted, not reported

**Decided.** A feed tip below the drop-cutter Z by no more than the operation's `tolerance` (case data, from its `build.camscript`) is counted in the statistics, not reported. A rapid has no such tolerance: any dip beyond 0.01 mm is a rapid gouge.

**Why.** A finishing path made of chords on a convex surface cuts under it by up to its tolerance by design: 0.017 mm of 0.1 mm on the `rough-finish` dome (57 NC and 51 CL samples). One global tolerance gives either 57 false alarms (0.01 mm) or a blind spot for every operation (0.1 mm).

**Dropped.** One global gouge tolerance. Checking rapids only in the simulation: a seeded fault made a rapid climb through a rib, and the feed-only path check passed it.

**Cost to change.** Low. One field per operation and one branch in `findings::path`.

### Two line-preserving NC rewrites for CAMotics

**Decided.** Before simulation, G28/G30 blocks become comments, and the first line (`%`) becomes a tool change to a 0.01 mm needle plus a rapid to Z100. Every other line is unchanged, so NC line numbers stay valid. A program whose first line is not `%` is refused.

**Why.** CAMotics 1.2 takes machine home as the work origin, and starts the tool there. Without the rewrites, the first tool plunges to Z0 at the start and at each tool change: a 12 mm hole and a 12 mm slot through the `rest` plate, both false gouges.

**Dropped.** Setting CAMotics' home position by parameters: not documented for 1.2.

**Cost to change.** Low. `camotics::sanitize`.

### Leftover only above the reachable envelope

**Decided.** Cut stock outside the part by more than the case's stock to leave plus 0.3 mm is leftover only where it is above the reachable envelope: the part opened by each operation's tool after its stock to leave (drop-cutter on a 0.2 mm grid plus the tool profile, 0.3 mm dilation). Material below the envelope is counted as unreachable.

**Why.** A tool shape leaves material in concave corners by design (1,158 vertices where the `rough-finish` dome meets the plate). The 0.3 mm tolerance covers one voxel plus the ball scallop (11,611 vertices at 0.1 mm, 0 from 0.2 mm).

**Dropped.** A plain distance threshold: it reports every concave corner. A height-field comparison: it misreads the stock to leave on vertical walls.

**Cost to change.** Medium. The envelope is one function in `stock_cmp.py`; a different leftover rule changes it and `findings::stock`.

### The simulation is a second, non-blocking lane

**Decided.** The recommended gate is the drop-cutter path check. The CAMotics check is recommended as a scheduled or label-triggered lane that does not block.

**Why.** The path check caught 5 of 5 seeded program faults in 1.3 to 3.6 s per case. The simulation caught 4 of 5 and is the only check that sees missing material and the true sideways depth of a gouge, but it takes 6 to 16 minutes per case at a 0.1 mm voxel under emulation, and CAMotics 1.2.0 (2019) installs only from an amd64 `.deb` on Ubuntu 18.04.

**Dropped.** The simulation as a gate: too slow and too fragile to install for every PR.

**Cost to change.** Low. A decision for the lane issue, not code.

### Case data by hand for the pilot

**Decided.** The stock box, tools, stock to leave, floor and tolerance of each case are hand-written TOML (`pilot/clcheck/cases.toml`).

**Why.** Enough for two cases, and it keeps the crate free of CamCraft's project format beyond the CL moves.

**Dropped.** Reading them from the `.camproj` now: the right choice for a lane (the `rf-tool-model` seeded fault shows what a data slip does: 1,219 false findings), but more format coupling than a pilot needs.

**Cost to change.** Medium. A `.camproj` reader for tools and operation parameters, next to `cl.rs`.
