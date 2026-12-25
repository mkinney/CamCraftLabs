# cl-check lathe: 2D gouge and leftover check of turning programs

Second slice of CamCraftLabs#22. `cl-check lathe` checks a posted 2-axis turning program against the turned profile of the part, in Rust, with no container and no external oracle.

```sh
cargo run --release -p cl-check -- lathe --case pilot/clcheck/lathe/stub.toml
cargo run --release -p cl-check -- lathe --camcraft <export> \
  --case pilot/clcheck/lathe/catalog/bushing.toml [--case ...] [--format text|markdown|json]
```

Exit status is 0 with no finding, 1 with a finding, 2 on an error (a file that cannot be read, a mismatch between the program and the case), and 3 with no finding when something was not checked: the reader refused a line (the moves before it are checked), the program has no move, or an operation or a threading move was left out. The output says what.

## What it does

1. **Profile** (`lathe/profile.rs`). The part is the meridian (r, z) of a solid of revolution about Z: an inline list in the case, or a revolved OBJ mesh (the vertices on the half plane y = 0 in file order; a mesh that is not a solid of revolution is refused). The polyline is sampled every `pitch` mm.
2. **Program** (`lathe/nc.rs`). Reads G00 and G01 moves in X and Z (X is a diameter by default). An operation starts at the post's own `(OPERATION: name - KIND - wcs)` comment. Refused with their line: arcs (G02, G03), canned cycles (G70 to G76, G90), G91, U and W words (except on G28), nose compensation (G41, G42), G50 with a position. G32 threading moves are not read, and the operation is marked.
3. **Insert** (`lathe/tool.rs`). A signed distance to the cutting shape, with the posted point as origin: `round` (a disc, the nose radius), `form` (a disc cut to a width) and `blade` (a rectangle for a grooving or parting blade, open to larger radius). The posted point is the imaginary tip, so a round or form shape has the offset of its centre from the posted point as `centre`, in units of the nose radius (for example `[1, 1]`: the centre is one nose radius further in r and in z).
4. **Check** (`lathe/check.rs`). The insert is moved along each move in steps of at most `step` mm, and compared with the profile samples:

   | Finding | Test | Severity |
   |---|---|---|
   | `gouge` (`CLCHECK-LATHE-GOUGE`) | a feed sample puts a profile point inside the insert by more than the larger of `gouge` and the operation's `tolerance` | will fail |
   | `rapid_gouge` (`CLCHECK-LATHE-RAPID`) | the same on a rapid move, by more than `gouge` | unsafe |
   | `leftover` (`CLCHECK-LATHE-LEFTOVER`) | a profile point inside the operation's window that no feed move of the operation comes within `leave` plus `tolerance` of | costly |

   Findings at one NC line are merged (worst depth and its position). A leftover is reported at the feed move that comes nearest to the point.
5. **Reachability.** A profile point that no gouge-free position of the insert can touch (an inside corner smaller than the nose radius, behind the part's own material) is not a leftover. It is counted and named in a note, not hidden: the report prints the number and the first point.
6. **Report** (`lathe/report.rs`). A brief text form and the shared finding form of CamCraftLabs#34.

## Case file

TOML (`pilot/clcheck/lathe/stub.toml`): `name`, `nc`, `profile` (inline) or `part_obj`, `diameter`, `[tolerance]` (`gouge`, `step`, `pitch`), `[[tool]]` (`name`, `tcode`, `shape` and its sizes) and one `[[op]]` for each operation of the program (`name` as in the comment, `tool`, `tolerance`, `leave`, a `z` and an `r` window, or `skip` with the reason). A path is relative to the case file; one that begins with `camcraft:` is read from the CamCraft export given with `--camcraft`. The T word of an operation must equal the `tcode` of its tool, or the run is refused.

## Assumptions and limits

- **The window is data.** An operation cuts a part of the profile, not all of it (the bore finish is Z42 to Z58). The window says which part; a point outside it is not judged for leftover (a gouge is judged on the whole profile). A window must stay away from a face the operation does not face and from the outer edge of a convex corner: a round nose cannot cut a convex corner up to its edge, so the leftover there is real but expected. The catalog windows record this in comments.
- **A tool offset is read off the program, not from CamCraft's tool entity.** The nose radius and the width are the project's tool values; `centre` is the direction from the posted point to the nose centre. It was found from the posted coordinates against the CL path (bore bar: centre = posted + 0.4 (-1, +1); OD insert: + 0.8 (+1, +1); form gauge: + 6 (+1, 0); blade: the tip corner at the low Z). A wrong sign is a seeded fault in the tests.
- **Lower bound of the overcut.** The depth is the depth of a profile point in the insert, which is a lower bound of the true overcut and equals it on a flat surface. The sampling (`pitch`, `step`) adds a small error that was not measured; the default is 0.05 mm for both.
- **Not done.** Thread inserts (a V shape and G32 passes: the operation is skipped with a note), arcs (G02 and G03), canned turning cycles, nose compensation on the control, holders and the chuck (the catalog notes say the holder is not modelled), and a stock model (a leftover is judged against the profile, not against the stock that earlier operations left).
- **Run time.** Samples times profile points, bounded by a budget (4e9 distance evaluations; a larger run is refused). The five catalog cases run in about 1 s in total in release.

## Results

[pilot/clcheck/results/lathe-catalog.txt](../pilot/clcheck/results/lathe-catalog.txt): the five turning catalog cases of CamCraft run with 0 findings. Seeded faults (an overcut, a short pass, a wrong blade position, a rapid into the part, a wrong tip direction in the tool data, a wrong tool call) are caught at their NC line, in CI on own data (`crates/cl-check/tests/lathe_stub.rs`) and on the catalog programs when `CAMCRAFT_CHECKOUT` is set (`tests/lathe_catalog.rs`).
