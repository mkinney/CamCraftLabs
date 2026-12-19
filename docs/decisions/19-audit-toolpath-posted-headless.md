---
issue: 19
summary: "camcraft-audit last slice: `audit_toolpath` over cl-check (local docker host only, the operator's harness, review fix), the posted-output checks and their guards (multi-`wcs` project, program the reader does not model exactly), the stock, cached-move and name rules, the dropped rules with the catalog evidence, the work-offset frame, the headless run driver and the recorded run"
---

## Remains for CamCraftLabs#19 (status after the follow-up slices)

The follow-up slices are merged (PRs 73 and 82) and this issue's last PR adds
the rest: `audit_toolpath`, the posted-output checks, the stock/cached-move
and name rules, the headless run, and the seeded faults. What is left is
below, each with the reason it waits.

- A recorded run **inside a real CamCraft window** with the server added from
  the guide. CamCraft main (15cbe5f) carries the external-MCP client and the
  `externalMcpServers` preference, but nothing in the app starts an external
  server or merges its tools: `tools_with_external` in
  `crates/app/src/mcp/provider.rs` is called only from that file's test
  module, and `ExternalClient::connect` has no production caller. The run
  inside CamCraft waits for that wiring on the CamCraft side; the headless
  run against a build (the issue's second use) is done and recorded.
- The pull-request **watcher** (the script is the base; the watcher that
  runs it on every PR of CamCraft is a separate piece of work).
- The rule areas that need data the project file does not carry: settings
  (units, tolerances, post-vs-machine), machine travel and tool-number
  range (no machine in the project), stick-out and holder clearance (no
  stick-out field in the catalog tool data), the setup sheet and the
  run-time estimate (no such entity). The decisions below record each one.


## CamCraftLabs#19 - audit_toolpath: cl-check behind a cases file

**Decided.** `audit_toolpath` takes `cases` (a TOML case file in cl-check's own format, `pilot/clcheck/cases.toml` and `seeded.toml`) and `camcraft` (a CamCraft checkout the case paths point into), plus `case` (a name filter) and `sim` (default off). It runs on the local docker host only: a review fix removed `host` from the tool, the section below records why. It runs `cl_check::run::case` per case and maps the reports with `cl_check::report::shared`, so its findings carry the same rule ids, positions and citations as the cl-check CLI. The `cl-check` crate joins the server's dependencies: it is a workspace crate (no new third-party dependency for the maintainer to decide at fold-in).

**Why.** The issue lists `audit_toolpath` as "gouge and leftover stock (cl-check), when that pilot is proved". The pilot is proved (CamCraftLabs#21; `pilot/clcheck/results/`), and the cases file is the pilot's own input format: stock box, operations, tools, stock-to-leave and floor Z per case. A new wrapper format would duplicate that data and drift from the proved pipeline. The oracles run in containers (`pilot/clcheck/containers.sh`), so the tool needs the pilot containers on its host; without them the run is an error, not a silent pass.

**Dropped.** Running the containers automatically (the server would need docker privileges and a network it does not document today). A `sim` default of on (the CAMotics simulation takes minutes per case; the drop-cutter path check takes seconds). Re-implementing the drop-cutter here (cl-check exists and is tested).

**Cost to change.** The wrapper is one module (`audit_toolpath.rs`); the case format is cl-check's, so a format change is a cl-check change.

## CamCraftLabs#19 - posted-output checks: three rules on the program the project posted

**Decided.** `audit_project` takes an optional `nc` (the program the project posted) and runs three checks against it (`src/posted.rs`, program read by `src/nc.rs`): `PRJ-NC-01` (an operation with no `(OPERATION: ...)` section in the program - its cut is missing from the part), `PRJ-NC-02` (the program's time in the air above three times its time cutting) and `PRJ-NC-03` (a retract hop that stops below the operation's clearance height). The rapid of a program that states none is estimated at a nominal 5000 mm/min, and the air-to-cut ratio 3.0 is our own efficiency criterion; both are stated in the finding. Slack 0.002 covers the program's own rounding (its values carry 3 decimals). The checks run only for plain 3-axis milling programs: a rotary word (A/B/C), `G20`, an unread stock, or any operation kind outside the 16 milling kinds turns `PRJ-NC-02`/`-03` off for the whole program (`PRJ-NC-01` always runs).

**Why.** These are the issue's "time in the air against time cutting, retract hops to the clearance height" checks, and the catalog measures them: across the 23 catalog programs with a posted program, the air-to-cut ratio of the 3-axis milling programs is 0.24 or less, so 3.0 fires only on a program that is mostly travel; a retract rule is sound only for operations without a `retract_z` of their own (contour-tabs and others retract to Z8 by design), and the program's Z is the part's Z minus the work offset (measured on `first-router-part`: program Z max 15, part 27, its single `wcs` at Z 12). The guards come from the same run: turning, EDM and multi-axis programs mean other things by heights and feeds, and a program that does not state the machine's rapid cannot be timed exactly.

**Dropped.** An exact machine rapid (the program does not state one; the finding says the rapid is estimated). A per-operation air check on the posted program (the cached-move check `PRJ-OPS-04` covers "an operation that cuts air" from the project side, without the program). Cutting time weighted by material (the project's feed rating is CamCraft's own data, not a public source).

**Cost to change.** The reader is a subset of RS-274 (`src/nc.rs`); a dialect that needs more words extends it. The thresholds are constants in `posted.rs`.

## CamCraftLabs#19 - project rules from the stock, the cached moves and the names

**Decided.** Five more rules, each with a seeded fault (`tests/project.rs`): `PRJ-TOOL-05` (a 2D operation whose resolved `top_z` - `bottom_z` is deeper than the tool's flute length - the shank would run into the work), `PRJ-OPS-04` (an operation whose cached moves never bring the tool to or below the top of the stock at a cutting rate - it cuts air), `PRJ-OPS-05` (an operation whose resolved clearance height is below the top of the stock - its rapid travel runs through unmachined material), `PRJ-SET-04` (a setup names a work offset the project does not define - only when the project defines work offsets at all) and `PRJ-DOC-01` (operation names duplicated or empty). Heights resolve through the project's own references (`fixed`, `top_of_stock`, `bottom_of_stock`, `top_of_model`, `bottom_of_model`; `src/heights.rs`); the cached-move check counts any non-rapid kind (`feed` and `plunge`: a drill's entry moves carry `plunge`).

**Why.** The owner's scope asks for these areas on the project's own data. The catalog run (26 projects, 23 with a posted program) is clean under all five, and each has a seeded fault: the clean run is the evidence that the guards hold (a `clearance_z` below the operation's own `top_z` is legitimate - guide-workholding runs at 36 with a top of 44.45 - so `PRJ-OPS-05` compares against the stock, not the operation's top). `PRJ-SET-04` fires only when the project carries `wcs` entities because the turning, EDM and wrapped projects name `G54` with none defined and the control's own offset then applies. `PRJ-TOOL-05` covers the nine 2D kinds whose `top_z`/`bottom_z` bound the cut; the 3D kinds follow a surface, and a form tool's flute length is not its reach there.

**Dropped.** The same reach rule for the 3D kinds (above). An air-cut check on turning, EDM and probe operations (their moves mean other things; the catalog confirms the guard). A rule that a fixture is inside a toolpath (the unreferenced models include the part models - a sinker or probe-face project would fire falsely).

**Cost to change.** Each rule is one function and one seeded test.

## CamCraftLabs#19 - rules dropped for want of data, each with what the catalog showed

**Decided.** These areas of the owner's scope wait; none ships a rule that a review would not confirm:

- *Settings (units, tolerances, post against machine).* The project file carries no units and no machine; CamCraft's `SetupDef` says an absent `post` or `machine` follows the document, so an empty one is no fault. A recorded "no data" decision, as the third-set decision file already recorded.
- *Machine travel and tool-number range.* No machine entity in the project; the travel and the number range are machine data.
- *Stick-out against the deepest cut, holder clearance.* No stick-out field in the catalog tool data; the nearest sound check is `PRJ-TOOL-05` (depth against the flute length).
- *Unreached areas and double cuts.* Unreached areas need the geometry per pass; `edge-work`'s Engrave and Trace intentionally share a path, so a double-cut rule fires falsely on the catalog.
- *Entry and ramp for each plunge.* contour-tabs and others use `entry: "plunge"` legitimately; the rule needs the material and the tool to say whether a plunge is safe.
- *Rapids near the stock, on the posted program.* The material state under a rapid is unknown from the program (the first-part program descends to Z17 inside the stock's XY after a pocket opened it); the sound form of this check is cl-check's `RapidGouge` in `audit_toolpath`.
- *Drill feed against the tool feed.* hole-work posts at 120 mm/min above a tool feed of 115 legitimately: CamCraft rates drills by the material's cutting row, which the `.camproj` does not carry (`crates/app/src/operation/feed_rating.rs`).
- *Setup sheet, run-time estimate.* No such entity in the project file.
- *Program number and name.* `audit_nc` checks the program number against the control (O1..O9999 on Fanuc); a project-side rule would duplicate it without the control's context.

**Why.** The issue allows a recorded "no data" decision instead of a rule; a rule invented without its data fires falsely, and the catalog run above shows where each would.

**Cost to change.** Each rule joins when its data exists in the project file or a cited table enters the repository.

## CamCraftLabs#19 - the work-offset frame, and the three shapes of an operation's source

**Decided.** Two readings of the project file, both measured on the catalog: the posted program's Z is the part's Z minus the work offset (`part = NC + wcs.translation`; `Frames::to_part_z`), and an operation's cached moves are already in the part frame (they match the resolved `clearance_z`). A program's offset is applied only when the project carries exactly one `wcs` entity; with none or several, the posted Z checks run without an offset (and the catalog's multi-`wcs` guide project is left alone). The operation's source entity (`src`) is read in the three shapes the catalog writes: a bare name, `src.entity` as a name or as `{name: ...}`, and `src.selection.items[].entity` (`src_name`).

**Why.** The frame reading is what makes the retract check sound (measured on `first-router-part`: program Z max 15, part 27, `wcs` Z 12). The `src` fix matters because the old reader read only `src.entity.name`: with the `selection` shape (adaptive-pocket) and the bare-name shape (first-part's stock source) it found no source, so the part-outside and order checks silently skipped those operations. With the fix the catalog stays clean and the orders read correctly (rough-finish: pocket3d order 0 before finish3d 1 and 2).

**Dropped.** Applying an offset in a multi-`wcs` project: an operation does not record its setup, so which offset applies is not known from the file.

**Cost to change.** `Frames` and `src_name` are single functions; a new `src` shape adds one branch.

## CamCraftLabs#19 - the headless run: a driver script, and the run recorded

**Decided.** `pilot/camcraft-audit/run_pr_build.py` (standard library only) drives `camcraft-cli mcp` over every `.camproj` under a directory: open read-only, generate, post, save a copy; then drives `camcraft-audit mcp` over the saved project and the posted program (`audit_nc`, and `audit_project` with `nc` when the post succeeded). A refused post is CamCraft's verdict on the project, recorded as such; the project is still audited, without the program. The results land in `pilot/camcraft-audit/results/` (`pr-build.json` with every finding the server returned, `pr-build.txt` the summary); the generated programs and saved copies stay in a scratch directory and are not results. Point `--camcraft` at a pull-request build to run the same script against it; `--note` records which build ran. Unit tests drive the real script against stub binaries (`pilot/camcraft-audit/tests/`); CI runs them.

**Why.** The issue's second use: "a script drives CamCraft without its window on the build of a pull request, opens the catalog projects, generates and posts, then calls the audit tools." The recorded run (`results/pr-build.txt`, CamCraft main 15cbe5f, the catalog of the same checkout) shows the shape of it: 26 projects, `audit_project` clean on all 26, `audit_nc` clean on 20 and flagging `FANUC-0IF-MC-01` (an X or Y without a decimal point, the behaviour the rule cites: `D74F-0210-PB11-02.1-2018` page 98, `rules/fanuc-0if-mc.toml`) on the three posts that write whole coordinates (`first-4axis-part` 4, `first-router-part` 171, `wrapped` 1387). Those findings cite the manual; whether CamCraft's posts should write `X53.` instead of `X53` is a question for the CamCraft team, and the audit's job is to say it.

**Dropped.** Committing the generated programs and saved copies (they are megabytes per project and not results). A watcher in this script (the script is the base; the watcher is separate work). An absolute `file` path in the results (a finding's `file` is recorded relative to the work directory, so a run from any directory records no absolute scratch path; a review fix).

**Cost to change.** The script is standalone; the audit side needs no change to serve a different build.

## CamCraftLabs#19 - audit_toolpath: the local docker host only, no `host` from the call (review fix)

**Decided.** The review of this PR found that `host`, taken from the tool arguments, reached `ssh -o BatchMode=yes <host> docker exec ...`: a `host` starting with `-` is an ssh option, so a prompt-injected call could run a command on the user's machine (`-oProxyCommand=...`), and any real ssh host could be contacted. The tool now takes no `host`: it always runs on the local docker host, and a `host` argument is refused as a bad call before anything runs. The tool's annotations say so: `readOnlyHint: false`, `openWorldHint: true` (it starts `docker exec`). The cl-check CLI keeps `--host` for the operator, hardened: `--` before the host in `Exec::new`, and the container names from the cases file must be plain docker names (`[A-Za-z0-9_.-]+`), because on an ssh host they go through a remote shell. A session test sends `-oProxyCommand=...` as `host` and checks the refusal and that no process started.

**Why.** The caller of an MCP tool is a model, and the cases file is data the model may have written; a value from the call must never reach a command line. The operator's own CLI keeps the flexibility without exposing it to the model.

**Dropped.** Keeping `host` behind a list the operator gives at server start (the server has no config channel for it today, and local-only answers the need). Rejecting only hosts that start with `-` (an allow-list is the sound form, and local-only removes the question).

**Cost to change.** Low: the tool's `args` refuses `host`; a future remote run needs an operator-set allow-list and quoting of every word that reaches the remote shell.

## CamCraftLabs#19 - review round: the operator's harness, the posted-frame and reader guards, the recorded paths (review fix)

**Decided.** The second review of this PR found four things, and the fixes are:

- `audit_toolpath` no longer takes the harness from the case file: the run uses the operator's harness, the pilot containers of `pilot/clcheck/containers.sh` by default or the server's `--harness <file>` (a TOML file with one `[harness]` table, read by `cl_check::case::Harness::parse`). A case file whose `[harness]` differs is refused before anything runs: the case file is data a model may have written, and its `ocl_container`/`cam_container` select what `docker exec` runs, and `camcraft_dir`/`work_dir`/`py_dir` the paths inside it (`mkdir`, `tee`, the oracle scripts). A session test writes a case file that names another container and checks the refusal.
- The posted time and retract checks (`PRJ-NC-02`/`-03`) turn off for a project with more than one `wcs` entity (`Frames::multi_wcs`): an operation does not record its setup, so which offset the program ran at is not known, and judging its Z against the stock top at the wrong offset is a false finding (the decision file above measured a 12 mm offset on `first-router-part`).
- They also turn off for a program the NC reader does not model exactly (`Program::exact`): a canned cycle (`G73`, `G74`, `G76`, `G81`-`G89` - the cycle blocks keep the earlier modal motion), a plane other than G17 (`G18`/`G19`), a G word the reader does not know, or a G word with a decimal (`G91.1`, `G43.1` - read as `G91` before, which moved every later position). The known set is the motions, the G17 plane, the units, the home moves, the distance and feed modes, and the words the catalog posts write around them (`G40`, `G43`, `G49`, `G54`-`G59`, `G80`) that do not move the tool or change how its coordinates read; the reader now keeps the decimal and is case-insensitive, and `;` runs to end of line as a comment. One seeded test per guard.
- The recorded run keeps no private path: a posted finding's `source` (the program's path plus a label) is recorded relative to the work directory like its `file`, and the recorded `camcraft_cli` is relative to the current directory when it is under it, the file's own name otherwise.

**Why.** The harness and the frame and reader guards are the same trust boundary as the `host` fix above: a value from a case file or a program the model did not write must not decide what runs, and a check that judges a position it cannot know must stay off rather than report a false finding. The reader's known set is the catalog posts' own words (CamCraft main's posts write `G17 G21 G28 G40 G43 G49 G54 G80 G90 G91 G94`, and the drilling programs add `G73`/`G81`/`G99`, which the guard turns off).

**Dropped.** Modelling the canned cycles and the decimal G words in the reader (the checks are efficiency checks; turning them off is sound, modelling is a larger reader with its own fault surface). Taking the harness from the case file when the server has none (the default is the pilot's own harness, so the operator's is always known). Relativising the `source` of every finding (only the posted source carries the work path; the others cite the project's own data or the manual).

**Cost to change.** Low: the harness is one comparison in `audit_toolpath::run`; the guards are one term each in `posted::check`; the reader keeps G values scaled by 10.

## CamCraftLabs#19 - third review round: R arcs, the multi-`wcs` test, the driver's open check (review fix)

**Decided.**

- An R-form arc (G2/G3 with `R` and no `I`/`J`) gets its centre from R (RS-274: `R > 0` the arc of 180 degrees or less, `R < 0` the longer one). Before, its centre was the start point, so the arc had zero length, counted as no cut time, and a program of R arcs could report a false `PRJ-NC-02`. An R that fits no arc (shorter than half the chord beyond 0.001 mm, or start equal to end) makes the program not exact, so the posted checks stay off. A reader test checks the centres of a short and a long arc in each direction; a posted test times one program in its `I`/`J` and its `R` form and expects no finding from either.
- `a_two_setup_project_is_left_alone` writes the stock rotation as a 4-value quaternion, so the stock is read and the `multi_wcs` term is the only guard that can stop the checks; the test asserts both. With the term removed, it fails.
- `run_pr_build.py` reads the answer of `open_project`. A refused open is recorded (`open: {ok: false, message}`), the project is skipped (no generate, post, save or audit), and it counts as a failed project. Before, the later calls ran on the project still open from the loop before, and its results were recorded under the failed project's name. A stub case checks this.
- `posted.rs`'s tests moved to `posted_tests.rs` (the `cl-check` pattern), so the file is under the 400-line limit.

**Why.** Each one was a false result: a false finding (R arcs), a test that passed without the guard it pinned, and a false clean in the recorded run.

**Dropped.** Making every R-arc program not exact (the reviewer's other option): R arcs are common in posts, and computing the centre keeps the checks on for them at the cost of one small function.

**Cost to change.** Low: `nc::r_center` is one function; the driver check is one call.

## CamCraftLabs#19 - fourth review round: G91 axes, the audit_toolpath runs, the R tolerance, G93 (review fix)

**Decided.**

- In `G91` an axis the block does not name is an increment of 0. Before, the reader filled it with the last position and then added the last position again, so `G90 / G00 X10. Y10. Z25. / G91 / G01 Z-5.` ended at `[20, 20, 20]`, and a `G91` program could report a false `PRJ-NC-02` (the cut lifted far above the stock). A reader test checks the `[10, 10, 20]` end; a posted test reads one air/cut program in its `G90` and its `G91` form and expects no finding from either.
- `audit_toolpath` has a session test that gives a finding and a clean result: a stub `docker` first on the server's `PATH` answers each drop-cutter query with Z 0 (a flat part top). The clean program cuts 0.5 mm above it and gives no finding; the same program 1 mm into it gives `CLCHECK-GOUGE`. With the tool's findings dropped, the test fails. This tests the tool's own path (arguments, root checks, the cl-check run, the mapping to the shared form); the oracle itself is cl-check's and is not under test here.
- The R-arc tolerance is a length, as the round above records: an R is refused when `|R|` is more than 0.001 mm short of half the chord. Before, the test was on `R^2 - chord^2/4` (mm squared), so `G02 X10.001 Y0. R5.` from the origin (a half circle with a 3-decimal end) was refused. A reader test checks that end and a 0.01 mm one.
- `G93` (inverse-time feed) is out of the known set: F there is not mm/min, so the posted times would be wrong, and the program is now not exact. A reader test checks it.

**Why.** Each one was a false result or a gap between the code and this record: a false finding (`G91`), an item the PR body called complete with no run that showed a finding (`audit_toolpath`), a refusal the record did not describe (the R tolerance), and a feed mode the reader times wrongly (`G93`).

**Dropped.** A recorded run of `audit_toolpath` over `pilot/clcheck/seeded.toml` and a clean catalog case with the real pilot containers: this round had no docker daemon and no CamCraft catalog checkout to run them against. It stays in the PR body under what remains. Modelling `G93` time (no catalog post writes it; turning the checks off is sound).

**Cost to change.** Low: the `G91` fix and the R tolerance are a few lines in `nc::read` and `nc::r_center`; the stub is a two-line shell script written by the test.
