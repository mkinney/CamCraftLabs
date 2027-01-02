# Never-crash harness

CamCraft's rule: degenerate or random input gives a clean error or a valid result, never a panic, a hang or a silent wrong path (CamCraftLabs#25). The harness in [`harness/never-crash`](../harness/never-crash) checks that mechanically with `proptest` and `cargo-fuzz`, through CamCraft's public crates. CamCraft is only read.

## Run it

```sh
sh harness/never-crash/run.sh clone          # read-only, shallow clone of NeoTech/Camcraft main into scratch/camcraft (gitignored)
sh harness/never-crash/run.sh short          # pre-merge lane: corpus replay + 48 cases per property; the tests take seconds, the first build about a minute
sh harness/never-crash/run.sh long 20000     # nightly property run
sh harness/never-crash/run.sh fuzz 300       # nightly fuzz run (nightly Rust, cargo install cargo-fuzz)
sh harness/never-crash/run.sh one pocket_gen 5000   # one property
sh harness/never-crash/run.sh keep <target> <hex> [name]   # store an input in corpus/<target>/
cargo run --release --bin replay -- --min <target> <file> [limit-ms]   # replay one input, shrink it by removing bytes
cargo run --release --bin replay -- --describe pocket_gen <file>   # what a pocket or contour input decodes to; a pocket is also run, with no filter and no limit
```

The harness is its own Cargo workspace, so the main workspace and its CI never need the CamCraft clone. It builds `camcraft-geometry`, `-cl`, `-pathkernel`, `-motion`, `-post` and `-gcode` only (no ECS, no UI). CamCraft's own assets are read at run time: `assets/posts/fanuc.cps` and `assets/machines/3axis-vmc.mch`.

## Targets and properties

One target is a function `fn(&[u8]) -> Result<(), String>`. The same function runs under `proptest`, `cargo-fuzz` and the corpus replay. The bytes become awkward numbers (NaN, infinity, zero, negative, huge, subnormal, raw bits) and shapes (loops of 0 to 12 points on a 0.25 mm grid, so that they touch, cross and collapse).

| Target | Runs | Properties (all: no panic, no result after the time limit is a failure) |
|---|---|---|
| `stl_read` | `mesh_read::stl::parse` (binary and ASCII) | an error has text; a returned mesh has finite vertices |
| `obj_read` | `mesh_read::obj::parse` | the same |
| `step_read` | `step::parse_open` (kernel) | the same |
| `region_ops` | `Loop::new`, `Region::new`, `from_slices`, `union_all`, union, intersect, difference, `offset`, `offset_sharp`, `triangles`, `contains` | an error has text; points and areas finite; union is not smaller than a part; intersection not larger; a grow does not shrink, a shrink does not grow |
| `kernel_region` | path kernel: `Chain`, `Selection`, `ToolShape`, `WorkPlane`, `Bounds`, `region` | a refusal has text. `region` always refuses here since 2026-12-30: CamCraft closed it to other programs (triage of 2026-12-31) |
| `pocket_gen` | `machining2d::pocket` (zigzag, waterline, adaptive, rings, auto) | error has text; every move finite; every move inside the region box widened by the tool, and inside the Z range |
| `contour_valid` | `machining2d::contour` with valid parameters (a rectangle or two, top at or above bottom, clearance above top, retract between, positive feeds) | the same, with the box widened by tool, leads and stock to leave; most inputs reach a path (pinned by `contour_valid_reaches_paths`) |
| `contour_gen` | `machining2d::contour` on raw bytes (sides, leads, tabs) | the same oracle as `contour_valid`; the raw bytes almost always end in a refusal (about 2 of 20 000 reached a path), so this property mainly checks that a refusal has text and that nothing panics; the fuzzer is the lane that gets through |
| `params_validate` | `PocketParams::validate` | a set with a non-finite number is refused |
| `post_stream` | `post(fanuc.cps, 3axis-vmc.mch, stream)` on any text | an error has text; a posted program parses back with `camcraft-gcode` and stays inside its numeric range |
| `pocket_to_nc` | region, then pocket, then CL text, then post, then G-code parse | the whole chain, with the stock-limit property on the path |

Jobs that are legitimately huge (a region more than 500 tool widths or pass steps across, or more than 500 levels, or more than 20 000 passes across all levels) are skipped by the generator targets: a long job is not a hang. The pass step is the stepover, or for Adaptive and Offset rings the optimal load times the tool diameter. An Adaptive job of more than 100 passes across is skipped too, because CamCraft plans it for up to minutes (triage of 2026-12-24). So is a contour with a cutter of more than 100 m that CamCraft does not refuse (triage of 2027-01-01). A step below CamCraft's 1 µm posting lattice is not skipped, because CamCraft has to refuse it. The time limit is 10 s in the short lane (`NEVER_CRASH_LIMIT_MS`), 30 s in the long lane and in the fuzz run, 300 s for the `pocket_gen` fuzz target and 120 s for the `region_ops` fuzz target. A failing input is shrunk for at most 5 minutes (`PROPTEST_MAX_SHRINK_TIME`, in ms), so a slow one is reported the same night; make it smaller afterwards with `replay --min`.

Not covered: the region stage of the path kernel, which CamCraft closed to other programs. Not covered yet: a STEP file that is a valid solid (the seeds are headers and fragments, so the kernel's deep paths need a real seed in `corpus/step_read/`), 3D generators, the MCP server (its crate needs the ECS), and the stock simulation.

## Corpus and triage

- `corpus/<target>/`: inputs that must pass. Each is a regression test (`tests/corpus.rs`), and the seed of the fuzz run for that target. A crash that CamCraft fixes moves here.
- `known/<target>/`: inputs that fail today. The test requires that each still fails (2 s limit), so a fix upstream turns that test red and says to move the file to `corpus/`. When the search skips a class of input, the file is under the twin target `<target>_strict`, which skips nothing.

### Triage (against CamCraft main `0f58769`, 2026-12-06)

About 20 000 cases for each property in a release build (50 000 for `kernel_region`, 5 000 for `pocket_to_nc`, 10 000 for `post_stream_text`). `contour_gen` reached a path in only about 2 of 20 000 cases, so it checks refusals; `contour_valid` checks the paths (20 000 cases). The short lane runs 48 cases in a debug build, and the short lane (48 cases) in a debug build. The fuzz run was not made locally (no `cargo-fuzz` installed); it first runs in CI. Nothing is filed on CamCraft; the owner decides.

| Target | Result | Minimal input |
|---|---|---|
| all others | no panic, no hang, no failed property | - |
| `pocket_gen` | **Slow, not a hang**: one input took 6.5 s in a release build (120 s limit: it finished) for a region at most 500 tool widths across and under 500 levels. The cause is not analysed. **No longer slow** at CamCraft `55a72c5` (2026-12-12), so it is now a regression test: `corpus/pocket_gen/slow-6s` (41 bytes, hex `ef6a29e36178d4b60d46432d27563eb7a32f36fc17f9d2a137f8ad4303e55d645fc3a9b2832b11a893`) | `corpus/pocket_gen/slow-6s` |
| `contour_gen` | **Silent wrong path (found by the fuzz run in CI)**: a contour with tabs whose height is more than the cut depth (here: top 0, bottom 0, 2 tabs, tab height 14.7, clearance 10, tool 0.1) is accepted, and the path rises to z = 14.7, above the clearance plane. Parameter validation does not refuse a tab higher than the cut. The ordinary `contour_gen` target allows this class so that the search goes on; the target `contour_gen_strict` does not. **No longer fails** at CamCraft `55a72c5` (2026-12-12), so it is now a regression test: `corpus/contour_gen_strict/tab-above-clearance` (51 bytes, hex `010400280000010100923392929292920092929201140000000000000001010000000100923392929292920092929292923f92`) | `corpus/contour_gen_strict/tab-above-clearance` |
| `contour_gen` | **Out of memory (found by the fuzz run in CI, reproduced as a time-out)**: `stock_to_leave` = 1 000 000 000 mm on a 0.25 mm square region (tool 0.1, tolerance 0.001, side auto) is accepted; the run uses more than 2 GB (libFuzzer limit) and does not return in 2 s. Parameter validation has no bound on the stock to leave. The input (44 bytes, hex `ff040e00040167000000282e000000010100010c2c0003000000000000dd5d5d5d23804f282e00002801`) is in `findings/contour_gen/oom-stock-to-leave-1e9`; it is **not** run by the tests, because it allocates until it is killed. The targets skip a stock to leave of more than 100 m | `findings/contour_gen/oom-stock-to-leave-1e9` |

No panic was found in this run. Two failures of the first runs were mistakes in the harness, not in CamCraft, and are fixed in it: the read-back parse needs the reference positions for `G28` (CamCraft's parser refuses `G28` without them, by design), and the first move of a path starts at the machine origin, not in the region.

### Triage (against CamCraft main `0be15383`, 2026-12-13)

The nightly run of 2026-12-13 failed twice (CamCraftLabs#536). Both were mistakes in the harness, not in CamCraft, and are fixed in it.

| Target | Result | Input |
|---|---|---|
| `region_ops` | A union was 45 mm² smaller than one of its parts. That part is a triangle 1 000 000 000 mm long and 15.75 mm high. CamCraft snaps a boolean to a lattice of 1e-6 mm (`geo2d::SCALE`), so the area can move by about that step times the boundary length. The area checks now allow that much more | `corpus/region_ops/needle-1000km` |
| `pocket_gen` | No result after 30 s. The job was Adaptive with a 0.04 mm step over 28 mm (about 700 passes; 12 s on a desktop machine), and the too-big filter read the stepover, which Adaptive ignores | `corpus/pocket_gen/load-step-700-passes` |
| `pocket_gen` | The fuzz step stopped at 30 s on a Zigzag job with a 0.1 mm tool: about 300 rows times 320 levels. Each count was under 500, so the too-big filter let it through. The filter now also bounds their product (20 000) | `corpus/pocket_gen/zigzag-320-levels` |
| `pocket_gen` | **Slow, not a hang**: the fuzz step stopped after 38 s on an Adaptive job (tool 10 mm, load 0.004, a 19 mm square, one level, 481 passes). A release build finishes it in 6.3 s. More passes do not make it much slower (about 3.5 s at 100 passes, 4.1 s at 481 and at 700, on a square of that size), so a lower pass bound would not help. The `pocket_gen` fuzz target now has 120 s. Hex (50 bytes): `0b83001ca17f2b51373d373dff0020002988eb9e4cffffffffffffffff3ac5fc181d4f70a408080808080a08104811394f63` | none: the debug replay of the short lane takes more than its 10 s |

The same cause, a small optimal load, can explain the slow `pocket_gen` inputs that the fuzz step of that run saved. They were not replayed.

### Triage (against CamCraft main `4809c542`, 2026-12-24)

The nightly run of 2026-12-24 failed on `pocket_gen` (CamCraftLabs#1180, CamCraft `7610d306`). The job is **slow, not a hang**, and the slow part is in CamCraft: its Adaptive planner.

| Input | Fuzz run | Release build | What CamCraft does |
|---|---|---|---|
| `corpus/pocket_gen/adaptive-318-passes`: tool 0.1 mm, load 0.464, a four-point region of 14.75 x 13.75 mm, one level | stopped after 163 s | 75 to 89 s | plans the Adaptive path, finds that it crosses itself, drops it, and cuts Offset rings |
| 61 bytes, hex `0104003a9e00019e00000089898989898989898989898989898989898989898989898989898900000200000131102800280100000000000000000027fd`: tool 13.8 mm, load 0.068, a triangle 44 mm wide, one level | 95 s (a slow unit, no failure) | 16 to 26 s | plans 616 revolutions, passes its own planning budget, drops the plan, and cuts Offset rings |

The first job with Offset rings asked for directly takes under 2 ms, so nearly all of the time goes into a plan that is thrown away. CamCraft's planning budget counts path length and outline vertices, not time, and the crossing check comes only after the whole plan.

The time grows with the passes across the region. A scan of 36 jobs of 100 passes (tools of 0.1, 1 and 10 mm, loads of 0.03 to 0.46, three shapes, helix entry, 12 jobs at a time, release build) took 29 s at most. So the harness now skips an Adaptive job of more than 100 passes, and the fuzz limit of `pocket_gen` is 300 s.

**Also seen in that scan, for the owner:** no job with a 0.1 or 1 mm tool kept its Adaptive plan. 19 of the 24 plans crossed themselves, also in a plain square; the others left stock or were refused as too long. Offset rings were cut instead. With a 10 mm tool the plan was kept in a square at loads of 0.07 and 0.2. CamCraft says the change in the notes of the path, so it is not silent. The cause is not analysed. Nothing is filed on CamCraft; NeoTech/Camcraft#5980 is about an earlier slow input of this target, with a different cause (the ring links).

### Triage (against CamCraft main `4c1247ec`, 2026-12-30)

The nightly run of 2026-12-30 failed on `region_ops` (CamCraftLabs#1583, CamCraft `a844d774`): a panic, `attempt to add with overflow`, in `clipper2-rust` 1.2.0 (`engine_fns.rs`, `top_x`), the library that does CamCraft's booleans and offsets.

| Input | Overflow checks on (debug and fuzz builds) | Off |
|---|---|---|
| `known/region_ops_strict/far-point-1e9` (38 bytes): one loop of nine points that crosses itself, two of them 1 000 000 000 mm away | panic while the region is built | refused, "loop crosses itself" (measured with the checks of that one crate off, not in a release build) |

**The cause.** Where a level edge ends on another edge, the library asks where that other edge would be at the height of the next point of the outline. It carries the edge on past its end, as far as that height is. The answer is an integer in units of 1e-6 mm, and a flat edge times a large height does not fit into 64 bits. So the size alone does not decide it: the run across, divided by the rise, times the height of the shape has to pass about 9.2e12 mm. On the 0.25 mm grid of the harness that takes about 1.5 km each way. CamCraft's own guard (`COORD_LIMIT`, 1e12 mm for each coordinate) does not look at slopes.

**What the harness does.** `region_ops`, `kernel_region`, `pocket_gen`, `contour_gen` and `pocket_to_nc` skip shapes that can reach this (`src/far.rs`); long thin shapes such as `needle-1000km` and large squares are still run. So is a shape with a point at or past `COORD_LIMIT`: CamCraft refuses it by itself, and `kernel_region` still sees that refusal. `region_ops_strict` skips nothing and keeps the input above. A sweep of 20 000 made-up shapes with far points (`no_shape_outside_the_skipped_class_panics`) found no panic outside the skipped class, and panics inside it. 100 of them have an offset of 1e6 mm, the others at most 2 mm. In `kernel_region` the panic is rare: a random search of about 30 million shapes with far points met it a few times, each time in the skipped class. One of these inputs is a test (`a_far_chain_next_to_a_refused_one_is_skipped`).

**Not known, for the owner.** Without overflow checks the number wraps, and the library then compares a wrong place. For the input above the answer is still right; no other shape was tried, so a silent wrong region is not ruled out. By the same calculation the class does not need kilometres: an edge that rises 1e-6 mm (one unit) over 4 m, in a shape 4 m high, is in it. That is calculated, not seen to fail. The review of CamCraftLabs#1584 also saw a wrong area without a panic on 5 of about 580 000 shapes with far points outside the class (the inputs are in its comment). The harness does not skip these, so a nightly can become red on one. Nothing is filed on CamCraft.

### Triage (against CamCraft main `512e7021`, 2026-12-31)

The job `short` was red since 2026-12-31 (CamCraftLabs#1627): the fixed input `a_far_chain_next_to_a_refused_one_is_skipped` no longer panicked in `kernel_region_strict`.

**The overflow is not repaired.** CamCraft still uses `clipper2-rust` 1.2.0, and `known/region_ops_strict/far-point-1e9` still panics. A random search in the strict form (2.6 million shapes with far points for `region_ops_strict`, 60 s on 4 threads, debug build) panicked 6898 times, each time on a shape that the filter skips. So the filter and the known entry stay.

**What changed is the path kernel.** Since NeoTech/Camcraft@08c8a4ee974fc2ff0d5b4a7527e2a1e89080d0ca it gives a region or a plan in CamCraft and in the tests of its own crates only. Each other program, this harness too, gets the refusal `Error 0; no_usecase - contact maintainer`. A refusal with a text is a pass, so `kernel_region` is green and its region stage is not searched.

**What the harness does.** It does not open that gate ([decision](decisions/1627-never-crash-closed-kernel.md)). The fixed input is run on the first two steps of the region stage, made with `camcraft-geometry` itself (`kernel_outline_strict`: the enclosed region, and that region less the cutter radius), and panics there at the same line of the library. The same random search met the panic 2 times in these two steps in 2.6 million shapes, both times in the skipped class. When the kernel accepts a plain square here again, the test asks for the panic of the kernel itself again.

### Triage (against CamCraft main `c99d7745`, 2027-01-01)

The nightly run of 2027-01-01 failed on `contour_gen` (CamCraftLabs#1712). The job is **slow, not a hang**.

| Input | Fuzz run | Release build | What it is |
|---|---|---|---|
| `corpus/contour_gen/cutter-1e9` (62 bytes) | stopped after 42 s, limit 30 s | 89 s, then a path that passes | a contour round a 0.25 mm triangle with a cutter and a lead of 1e9 mm |
| `region_ops`, 63 bytes, hex `013d1721322c00000a001734231717cb2800001717dd01040128004dca000028000000ce000000ce5d0000ce040128004dca000028000000004428a33f2028` | 23 s (a slow unit, no failure), limit 30 s | 4 s | a loop of nine points that crosses itself, and a round offset of 1e9 mm |

**The cause.** The cutter centre runs round the part on arcs of half the cutter's diameter. CamCraft makes them of chords within 0.005 mm (`geo2d::ARC_TOL`), whatever the tolerance of the operation, so a wide cutter makes a ring of very many points. The same triangle, one job at a time, release build:

| Cutter | Points of the ring | No lead | Lead 1e9 mm |
|---|---|---|---|
| 10 m | 2 227 | 0.03 s | 0.07 s |
| 100 m | 7 030 | 0.2 s | 0.5 s |
| 1 km | 22 219 | 1.2 s | 2.5 s |
| 3 km | 38 481 | 2.2 s | 4.4 s |

The offset itself takes 5 ms at most of that. Which later step takes the rest is not analysed. From 2e12 mm CamCraft refuses the cutter at once.

**What the harness does.** The contour targets skip a cutter of more than 100 m that CamCraft does not refuse (`src/size.rs`), and the fuzz limit of `region_ops` is 120 s ([decision](decisions/1712-never-crash-wide-cutter.md)).

**For the owner.** CamCraft now refuses a stock to leave of more than 1000 mm, but it takes a cutter of any size below 2e12 mm. Nothing is filed on CamCraft.
