## CamCraftLabs#19 - Spike: what CamCraft passes to an external tool

**Decided.** The inputs of each tool are values, not context. CamCraft's external client (NeoTech/Camcraft#3812, merged in PR 5164) sends `initialize` with empty `capabilities`, then `tools/call` with the tool name and the `arguments` object that the model chose. It sends no project, no path, no roots. So `audit_nc` takes `program` (text) or `path`, and `audit_project` takes `path` of a saved `.camproj`; an agent gets the path from CamCraft's `save_project` and the path of the file that `post` writes.

**Why.** Read in CamCraft main: `external_client.rs` (handshake and `call_tool`), `external_tools.rs` (names `<id>__<tool>`, at most 64 characters; schema must be `type: object`, no top-level `anyOf`/`oneOf`/`allOf`/`not`/`enum`), `prefs_mcp.rs` (entry fields; `allowCloudData` and `allowReadOnlyAuto` are stored but not yet enforced), `external_child.rs` (the child gets a cleared environment). Our server meets these limits, and a test checks them.

**Dropped.** Passing the open project through MCP roots or a custom argument: CamCraft offers neither, and the issue says no CamCraft change.

**Cost to change.** If CamCraft later sends the open project, add an optional input; the path form stays.

## CamCraftLabs#19 - Server: one crate, hand-written MCP, no new dependency

**Decided.** Crate `camcraft-audit` (binary `camcraft-audit mcp`): newline-delimited JSON-RPC 2.0, methods `initialize`, `ping`, `tools/list`, `tools/call`, plus the initialized notification. It uses `nc-lint`, `findings` and `serde_json`, all already in the workspace. The three rule sets are compiled in (`include_str!`); `--rules-dir` adds more.

**Why.** CamCraft's own client has no SDK; a tools-only server is small. No new dependency means nothing for CamCraft's maintainer to decide at fold-in.

**Dropped.** An MCP SDK crate (a dependency for about 70 lines). Resources, prompts and logging (not needed). Reading the rules from the repository at run time (the server then fails when started elsewhere).

**Cost to change.** Low: `rpc.rs` is the whole protocol layer.

## CamCraftLabs#19 - Answer shape: markdown plus `structuredContent`

**Decided.** `content` holds markdown (from `findings::render_markdown`); `structuredContent` holds the `findings::Report` JSON. At most 200 findings are returned and the rest are counted. A failed audit is `isError: true`; a bad argument shape is JSON-RPC `-32602`.

**Why.** CamCraft requires a `content` array, and a model reads text; a script wants the JSON. The cap keeps an answer inside a model's context. These error classes follow the MCP 2025-06-18 tools page.

**Dropped.** JSON only in `content` (hard to read for a person). No cap (a faulty program could give thousands of lines).

**Cost to change.** Low.

## CamCraftLabs#19 - File access: extension list, size cap, optional root

**Decided.** A path must end in an allowed extension (`.nc`-like for `audit_nc`, `.camproj` for `audit_project`), the file must be at most 8 MiB, and with `--root` it must be inside that directory after symlinks are resolved. The guide tells the user to set `--root` and to leave `allowCloudData` off.

**Why.** The caller can be a model that a cloud service drives. Without limits it could ask for any file, and a finding echoes the block of a line. Findings of `audit_project` echo no file text.

**Dropped.** Making `--root` required (it breaks the quick local use); sandboxing in the server (the OS does that better). An unbounded line read in `rpc.rs` stays: `lines()` reads a whole line before the length check. It is a local pipe from CamCraft, which bounds its own sends; a bounded reader is on the remaining list.

**Cost to change.** Low.

## CamCraftLabs#19 - audit_project first set: five rules, project data as the source

**Decided.** `PRJ-TOOL-01` to `-04` and `PRJ-OPS-01` (see `docs/camcraft-audit.md`). Each limit is data of the project itself (the tool that the operation names), so the finding's source is "the project's own data" with the file name, as the issue allows for a user's own tool data. Suggestions have `confidence: unsure`, because the tool cannot know the job.

**Why.** These need no handbook table and no unit conversion, so no rule can invent a citation. All 19 catalog projects of CamCraft main are clean (a test runs this on a given directory), and a seeded fault shows each rule.

**Dropped.** A feed rule (operation feed above the tool's stored feed): it fired on 6 operations of 4 catalog projects, all drilling or turning, where the feed is per revolution or a different mode than the tool's value. A review would not confirm them, so it is not shipped. It needs the feed mode of each operation kind first. Everything that needs a handbook source (surface speed, chip load, stick-out, tolerances) also waits: no page may be made up.

**Cost to change.** Each new rule is one function and one seeded test.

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

## PRJ-TOOL-04 scope (review fix)

The rule compares whole snake_case tool kinds against a list of non-fluted kinds (lathe, EDM, cutting-head, probe). `thread_mill`, `thread_mill_single` and `form_mill` are fluted cutters and are covered; the test pins them. `bore` and `taper` count as cutters. The clean-catalog check (`CAMCRAFT_CATALOG`) was run on the merged head against the CamCraft catalog: no findings.

## CamCraftLabs#19 - audit_toolpath: cl-check behind a cases file

**Decided.** `audit_toolpath` takes `cases` (a TOML case file in cl-check's own format, `pilot/clcheck/cases.toml` and `seeded.toml`) and `camcraft` (a CamCraft checkout the case paths point into), plus `host` (default `local`), `case` (a name filter) and `sim` (default off). It runs `cl_check::run::case` per case and maps the reports with `cl_check::report::shared`, so its findings carry the same rule ids, positions and citations as the cl-check CLI. The `cl-check` crate joins the server's dependencies: it is a workspace crate (no new third-party dependency for the maintainer to decide at fold-in).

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

**Why.** The issue's second use: "a script drives CamCraft without its window on the build of a pull request, opens the catalog projects, generates and posts, then calls the audit tools." The recorded run (`results/pr-build.txt`, CamCraft main 15cbe5f, the catalog of the same checkout) shows the shape of it: 26 projects, `audit_project` clean on all 26, `audit_nc` clean on 20 and flagging `FANUC-0IF-MC-01` (an X or Y without a decimal point, the cited Fanuc behaviour on D74F-0210-PB11-02.1 page 98) on the three posts that write whole coordinates (`first-4axis-part` 4, `first-router-part` 171, `wrapped` 1387). Those findings cite the manual; whether CamCraft's posts should write `X53.` instead of `X53` is a question for the CamCraft team, and the audit's job is to say it.

**Dropped.** Committing the generated programs and saved copies (they are megabytes per project and not results). A watcher in this script (the script is the base; the watcher is separate work).

**Cost to change.** The script is standalone; the audit side needs no change to serve a different build.
