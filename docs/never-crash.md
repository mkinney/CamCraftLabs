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
```

The harness is its own Cargo workspace, so the main workspace and its CI never need the CamCraft clone. It builds `camcraft-geometry`, `-cl`, `-pathkernel`, `-motion`, `-post` and `-gcode` only (no ECS, no UI). CamCraft's own assets are read at run time: `assets/posts/fanuc.cps` and `assets/machines/3axis-vmc.mch`.

## Targets and properties

One target is a function `fn(&[u8]) -> Result<(), String>`. The same function runs under `proptest`, `cargo-fuzz` and the corpus replay. The bytes become awkward numbers (NaN, infinity, zero, negative, huge, subnormal, raw bits) and shapes (loops of 0 to 12 points on a 0.25 mm grid, so that they touch, cross and collapse).

| Target | Runs | Properties (all: no panic, no result after the time limit is a failure) |
|---|---|---|
| `stl_read` | `mesh_read::stl::parse` (binary and ASCII) | an error has text; a returned mesh has finite vertices |
| `obj_read` | `mesh_read::obj::parse` | the same |
| `step_read` | `step::parse_open` (kernel) | the same |
| `region_ops` | `Loop::new`, `Region::new`, `from_slices`, `union_all`, union, intersect, difference, `offset`, `offset_sharp`, `triangles`, `contains` | an error has text; points and areas finite; union is not smaller than a part; intersection not larger; a grow does not shrink, a shrink does not grow (the area laws allow CamCraft's micron lattice: the relative share of the areas plus one lattice step times the boundary length) |
| `kernel_region` | path kernel: `Chain`, `Selection`, `ToolShape`, `WorkPlane`, `Bounds`, `region` | a refusal has text |
| `pocket_gen` | `machining2d::pocket` (zigzag, waterline, adaptive, rings, auto) | error has text; every move finite; every move inside the region box widened by the tool, and inside the Z range |
| `contour_valid` | `machining2d::contour` with valid parameters (a rectangle or two, top at or above bottom, clearance above top, retract between, positive feeds) | the same, with the box widened by tool, leads and stock to leave; most inputs reach a path (pinned by `contour_valid_reaches_paths`) |
| `contour_gen` | `machining2d::contour` on raw bytes (sides, leads, tabs) | the same oracle as `contour_valid`; the raw bytes almost always end in a refusal (about 2 of 20 000 reached a path), so this property mainly checks that a refusal has text and that nothing panics; the fuzzer is the lane that gets through |
| `params_validate` | `PocketParams::validate` | a set with a non-finite number is refused |
| `post_stream` | `post(fanuc.cps, 3axis-vmc.mch, stream)` on any text | an error has text; a posted program parses back with `camcraft-gcode` and stays inside its numeric range |
| `pocket_to_nc` | region, then pocket, then CL text, then post, then G-code parse | the whole chain, with the stock-limit property on the path |

Jobs that are legitimately huge (more than 500 passes across at the step that spaces the passes - the optimal-load step under Adaptive and Offset rings, the stepover otherwise - or more than 500 levels) are skipped by the generator targets: a long job is not a hang. The time limit is 10 s in the short lane (`NEVER_CRASH_LIMIT_MS`).

Not covered yet: a STEP file that is a valid solid (the seeds are headers and fragments, so the kernel's deep paths need a real seed in `corpus/step_read/`), 3D generators, the MCP server (its crate needs the ECS), and the stock simulation.

## Corpus and triage

- `corpus/<target>/`: inputs that must pass. Each is a regression test (`tests/corpus.rs`), and the seed of the fuzz run for that target. A crash that CamCraft fixes moves here.
- `known/<target>/`: inputs that fail today. The test requires that each still fails (2 s limit), so a fix upstream turns that test red and says to move the file to `corpus/`.

### Triage (against CamCraft main `0f58769`, 2026-12-06)

About 20 000 cases for each property in a release build (50 000 for `kernel_region`, 5 000 for `pocket_to_nc`, 10 000 for `post_stream_text`). `contour_gen` reached a path in only about 2 of 20 000 cases, so it checks refusals; `contour_valid` checks the paths (20 000 cases). The short lane runs 48 cases in a debug build, and the short lane (48 cases) in a debug build. The fuzz run was not made locally (no `cargo-fuzz` installed); it first runs in CI. Nothing is filed on CamCraft; the owner decides.

| Target | Result | Minimal input |
|---|---|---|
| all others | no panic, no hang, no failed property | - |
| `pocket_gen` | **Slow, not a hang**: one input took 6.5 s in a release build (120 s limit: it finished) for a region at most 500 tool widths across and under 500 levels. The cause is not analysed. **No longer slow** at CamCraft `55a72c5` (2026-12-12), so it is now a regression test: `corpus/pocket_gen/slow-6s` (41 bytes, hex `ef6a29e36178d4b60d46432d27563eb7a32f36fc17f9d2a137f8ad4303e55d645fc3a9b2832b11a893`) | `corpus/pocket_gen/slow-6s` |
| `contour_gen` | **Silent wrong path (found by the fuzz run in CI)**: a contour with tabs whose height is more than the cut depth (here: top 0, bottom 0, 2 tabs, tab height 14.7, clearance 10, tool 0.1) is accepted, and the path rises to z = 14.7, above the clearance plane. Parameter validation does not refuse a tab higher than the cut. The ordinary `contour_gen` target allows this class so that the search goes on; the target `contour_gen_strict` does not. **No longer fails** at CamCraft `55a72c5` (2026-12-12), so it is now a regression test: `corpus/contour_gen_strict/tab-above-clearance` (51 bytes, hex `010400280000010100923392929292920092929201140000000000000001010000000100923392929292920092929292923f92`) | `corpus/contour_gen_strict/tab-above-clearance` |
| `contour_gen` | **Out of memory (found by the fuzz run in CI, reproduced as a time-out)**: `stock_to_leave` = 1 000 000 000 mm on a 0.25 mm square region (tool 0.1, tolerance 0.001, side auto) is accepted; the run uses more than 2 GB (libFuzzer limit) and does not return in 2 s. Parameter validation has no bound on the stock to leave. The input (44 bytes, hex `ff040e00040167000000282e000000010100010c2c0003000000000000dd5d5d5d23804f282e00002801`) is in `findings/contour_gen/oom-stock-to-leave-1e9`; it is **not** run by the tests, because it allocates until it is killed. The targets skip a stock to leave of more than 100 m | `findings/contour_gen/oom-stock-to-leave-1e9` |

No panic was found in this run. Two failures of the first runs were mistakes in the harness, not in CamCraft, and are fixed in it: the read-back parse needs the reference positions for `G28` (CamCraft's parser refuses `G28` without them, by design), and the first move of a path starts at the machine origin, not in the region.

### The nightly of 2026-12-13 (CamCraftLabs#536)

Two failures, both faults in the harness, not in CamCraft, both fixed (decision [536-never-crash-checks.md](decisions/536-never-crash-checks.md)). The `region_ops` area check allowed only a share of the area and nothing for the boundary length: a 149.625 mm^2 sliver triangle with a 2e9 mm boundary lost 45 mm^2 in a union when CamCraft's 1 um lattice snapped the boolean - inside the lattice's own bound (about 1 um times the boundary length), far outside the share. The check now allows one lattice step times the boundary length on top of the share, and the nightly's minimal input is `corpus/region_ops/sliver-union-1e9`. The `pocket_gen` too-big filter counted passes with the stated `stepover`, which Adaptive and Offset rings ignore: an Adaptive job with a 0.04 mm optimal-load step across 27.75 mm (about 700 passes, legitimately beyond the time-limit property) ran instead of being skipped and outran the 30 s limit on the slower runner. The filter now counts the step CamCraft tiles with (`PocketStrategy::steps_by_load` and `load::load_step`, mirroring `PocketParams::tiling_step`), and the input is `corpus/pocket_gen/adaptive-700-passes`. Re-run against CamCraft main `07ca17272` (2026-12-13): 20 000 cases for every property, three runs; 50 000 cases for `region_ops` and `pocket_gen`; all pass.
