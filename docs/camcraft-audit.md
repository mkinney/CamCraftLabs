# camcraft-audit

An MCP server (stdio, JSON-RPC 2.0, protocol 2025-06-18, no SDK) that audits posted NC programs and saved CamCraft projects. It reports findings in the shared form of CamCraftLabs#34. Issue: CamCraftLabs#19.

```sh
cargo build --release -p camcraft-audit
target/release/camcraft-audit mcp [--root <dir>] [--rules-dir <dir>] [--harness <file>]
```

`--root` limits the files that the tools read to one directory (use it). `--rules-dir` adds nc-lint rule files (`*.toml`) to the three that are built in (`fanuc-0if-mc`, `grbl`, `haas-ngc-mill`). `--harness` is the `audit_toolpath` harness: a TOML file with one `[harness]` table (the pilot containers of `pilot/clcheck/containers.sh` by default); a case file whose `[harness]` is not the operator's is refused.

## Tools

| Tool | Input | Output |
|---|---|---|
| `audit_nc` | `control` (one of the built-in or added controls), and exactly one of `program` (the text) or `path` (a `.nc`, `.gcode`, `.ngc`, `.tap` or `.txt` file) | nc-lint findings: line, why, manual and page, suggestions |
| `audit_project` | `path` of a saved `.camproj`, and optionally `nc` (the program the project posted: a `.nc`, `.gcode`, `.ngc`, `.tap` or `.txt` file) and `sheet` (the setup sheet exported from it: a `.txt` file) | project findings, plus the posted-output findings when `nc` is given and the setup-sheet findings when `sheet` is given (rules below) |
| `audit_toolpath` | `cases` (a TOML case file in cl-check's format, `pilot/clcheck/cases.toml`), `camcraft` (a CamCraft checkout the case paths point into), and optionally `case` (a name filter), `sim` (default off) | gouge and leftover-stock findings in the same form (cl-check, CamCraftLabs#21); the oracles run in containers on the local docker host (`pilot/clcheck/containers.sh`), so without them the call is an error. A `host` argument is refused: the tool never takes a host from the call. The case file's `[harness]` must be the operator's (the pilot containers by default; the server's `--harness` file replaces them): a case file that names other containers or paths is refused |

The answer has a markdown text in `content` (at most 200 findings, most serious first) and the full report in `structuredContent` (`schema_version` 1, the JSON form of `findings::Report`). A failed audit (unknown control, unreadable file) is a result with `isError: true`; only a bad argument shape is a JSON-RPC error.

`audit_project` rules (every limit is the project's own data or the program it posted, which the finding cites):

| Rule | Severity | What |
|---|---|---|
| `PRJ-TOOL-01` | will fail | an operation names a tool that the project does not define |
| `PRJ-TOOL-02` | will fail | two tools share a tool number |
| `PRJ-TOOL-03` | note | a tool is defined and no operation uses it |
| `PRJ-TOOL-04` | will fail | a milling or drilling tool has no diameter or no flute length |
| `PRJ-OPS-01` | will fail | an operation's stepdown is deeper than the tool's flute length |
| `PRJ-OPS-02` | costly | a finishing operation runs before the roughing operation of its pair on the same source (`profile_rough`/`profile_finish`, `groove_rough`/`groove_finish`, `pocket3d`/`finish3d`); with several setups the pair is compared only inside one setup (the operation's own `setup`), and an operation that names no setup is left out |
| `PRJ-SET-01` | will fail | the project has operations and no stock |
| `PRJ-SET-02` | will fail | the part is inside none of the stocks (only box stocks with no rotation are compared; silent if any stock is of another shape) |
| `PRJ-SET-03` | will fail | a setup names a stock that the project does not have |
| `PRJ-FS-01` | will fail | a spinning tool has no usable `rpm` or `feed` (missing, zero or negative); cites the `spindle-speed-feed` formula record |
| `PRJ-FS-02` | costly | an end mill, ball nose, bull nose, taper or thread mill has no flute count, so a feed per tooth cannot be found |
| `PRJ-FS-03` | will fail | an operation's `feed` or `plunge_feed` is zero, negative or not a number |
| `PRJ-FS-04` | will fail | a spinning tool's `rpm` is outside the machine's `spindle_min` to `spindle_max`; only checked when the project mounts a machine that states a range |
| `PRJ-FS-05` | will fail | an operation's `feed` is above the machine's fastest linear-axis feed, or its `plunge_feed` above the Z axis' feed; only checked when the project mounts a machine whose axes state feeds |
| `PRJ-OPS-03` | costly | an operation of a kind with a `stepover` (pocket, adaptive, face, slot, circular, 3D finish and the multi-axis finishes) steps over more than the tool's diameter |
| `PRJ-TOOL-05` | will fail | a 2D operation reaches deeper (resolved `top_z` - `bottom_z`) than the tool's flute length: the shank or holder would run into the work |
| `PRJ-TOOL-06` | will fail | a tool's number is outside the machine's tool-table range (1 to `max_tool_number`); only checked when the project mounts a machine that states `max_tool_number` - the changer capacity (`tool_count`) is not the number range, and the audit does not read it |
| `PRJ-SET-05` | will fail, or a note | two setups of one combined program post at the same work offset word while the part sits differently in them (their own placement, a `part_alignment` one states and the other does not, or the work-offset entity they name); will fail when the post runs straight on between setups (`between_setups: "continue"`), a note when it stops there (CamCraft's default `pause`, M0, or `optional-stop`, M1: the operator sets the offset again at the stop); off when the post writes one file per setup or per operation |
| `PRJ-SET-06` | will fail | the project's unit (`units`: absent is mm, `in` is inch) and the unit the posted program states (`G20`/`G21`) disagree |
| `PRJ-OPS-04` | costly | an operation's cached moves never bring the tool to or below the top of the stock at a cutting rate: it cuts air |
| `PRJ-OPS-05` | costly | an operation's resolved clearance height is below the top of the stock: its rapid travel runs through unmachined material |
| `PRJ-SET-04` | will fail | a setup names a work offset the project does not define (only checked when the project defines work offsets at all) |
| `PRJ-DOC-01` | costly | operation names duplicated or empty |
| `PRJ-DOC-02` | costly | the project's program number (`program.number`) and the program's O word disagree; a project that states no number states nothing to compare (the post then writes O0001) |
| `PRJ-DOC-03` | costly | an operation's posted section carries only its name, with no comment after it; each section belongs to the longest project operation name it matches |
| `PRJ-NC-01` | will fail | an operation has no `(OPERATION: ...)` section in the posted program (given as `nc`): its cut is missing from the part |
| `PRJ-NC-02` | costly | the posted program spends far more time in the air (rapids and feed moves above the stock top) than cutting; the rapid is estimated at a nominal 5000 mm/min when the program states none |
| `PRJ-NC-03` | costly | a retract hop of the posted program stops below the operation's clearance height |
| `PRJ-TOOL-07` | will fail | a drilled, tapped or bored hole is deeper than its tool sticks out of the holder (the library holder's `projection`, or the flutes plus the shank below a holder wider than the tool): the holder strikes the part; a drawn tool body or an assembly is not read |
| `PRJ-OPS-06` | will fail | a straight plunge into solid stock with a tool whose `center_cutting` is false; a ramp, a helix, a hole opened before and an entry beside the stock are clean |
| `PRJ-OPS-07` | note | two operations of one setup with the same tool, source, parameters and area: the same cut twice (a spring pass can be on purpose) |
| `PRJ-OPS-08` | will fail, or a note | on one hole, a tap before the drill (will fail), or a spot after the drill (a note) |
| `PRJ-SET-07` | will fail | an operation's cached toolpath runs the tool through a fixture of its setup (a model with a `fixture` mark): the tool's axis, and for a flat end mill its radius over the flutes |
| `PRJ-SET-08` | will fail | the toolpaths of one setup go farther along X, Y or Z than the whole stroke of that machine axis, so no place on the table makes them fit; only checked when the project mounts a machine that states `travel` |
| `PRJ-SET-09` | note | the project posts with another named post than the one its machine file names |
| `PRJ-DOC-04` | costly | the setup sheet (given as `sheet`) does not match the project: an operation, its tool, a tool's diameter or flute length, the stock box or the zero |
| `PRJ-DOC-05` | costly | the run time that the setup sheet states is not the time of the project's own cached toolpaths, by the sheet's own rule (length over feed, rapids at 100 mm/s, dwells, 20 s for each tool load) |
| `PRJ-NC-04` | will fail | a rapid of the posted program runs the tool tip through stock that no earlier cut of the program can have opened |

`PRJ-NC-02`, `-03` and `-04` run only for plain 3-axis milling programs: a rotary word, `G20`, an unread stock, an operation kind outside the milling set, a program the NC reader does not model exactly (a canned cycle, `G18`/`G19`, an unknown or decimal G word such as `G91.1`, a `G91` block that establishes the program's first position), or a project with more than one `wcs` entity (its posted frame is not known) turns them off (the decision file has the measurements).

`PRJ-NC-04` also needs one unrotated box stock, at most one setup without a `part_alignment`, a work offset that is not turned or flipped, a machine with no inverted axis (`direction: -1`: CamCraft posts its program mirrored), and a diameter for every tool; a cut from a place that the program does not state ends the check. It is one-sided: a place counts as opened when a tool passed within its radius at that height or lower, so it reports only certain strikes of the tip and can miss one, for example of the holder. `PRJ-NC-03` is off for an operation that states its own `retract_z`, and for a 3D finish (`finish3d`), whose links stop just above the stock that CamCraft has certified under them; `PRJ-NC-04` still judges those rapids.

The rules that read the cached toolpaths (`PRJ-TOOL-07`, `PRJ-OPS-06`, `PRJ-OPS-08`, `PRJ-SET-07`, `PRJ-SET-08`, `PRJ-DOC-05`) need them as plain text in the project file: an operation that is not generated, or whose moves are packed (`cache_gz`), is not judged. A suppressed operation is not posted, so `PRJ-NC-01` to `-04`, `PRJ-TOOL-07`, `PRJ-OPS-06` to `-08`, `PRJ-SET-07` and `PRJ-SET-08` leave it out.

The setup sheet is the text (`.txt`) that CamCraft's setup-sheet export writes; a PDF is not read, and a text that is not a setup sheet is an error. The sheet prints no stick-out, so that is checked in the project (`PRJ-TOOL-07`).

Not checked, because neither the project nor a table in this repository states the limit: the tolerance against the finish wanted, surface speed and chip load against a range, and the place of the part on the machine's table. Stock left uncut is found by `audit_toolpath`. The decision file [93-remaining-audit-rules.md](decisions/93-remaining-audit-rules.md) has the reasons.

A request line is read with a bound of 16 MiB; a longer one gets `-32600` and its rest is dropped unread into memory.

## Add it to CamCraft (NeoTech/Camcraft#3812)

CamCraft starts an external MCP server from an entry in `prefs.json` (the machine's preferences, never the project). Add to `externalMcpServers` (the key name is in CamCraft's `prefs_mcp.rs`; check it against your build):

```json
{
  "id": "audit",
  "command": "/path/to/camcraft-audit",
  "args": ["mcp", "--root", "/path/to/your/projects"],
  "trustedHash": "<SHA-256 of the camcraft-audit binary, lower-case hex>",
  "enabled": true
}
```

The tools then appear as `audit__audit_nc` and `audit__audit_project`. The entry's fields as the client code (`crates/app/src/mcp/external_client.rs` and `external_trust.rs`) states them on main `b779bd79`, 2026-12-09 - CamCraft's own guide (`site/content/guide/automate/ai.md`) is behind its code here: it says CamCraft stores the trust fields and does not act on them, but the client does act on them:

- `command` is started directly with no shell. It must be a full path, or a bare program name found on `PATH`; a relative path with a folder in it is refused.
- `trustedHash` is required: the client hashes the program that `command` names and refuses the server when the entry has no `trustedHash` (its program was never trusted) or when the SHA-256 differs. Each rebuild of `camcraft-audit` changes the hash, so take it again after each build (for example `shasum -a 256 <binary>` or `sha256sum <binary>`). `python3 pilot/camcraft-audit/prefs_entry.py --audit <binary> --root <projects dir>` prints the whole entry with the hash and absolute paths (standard library only; the output carries local paths, so keep it out of commits); add `--check <prefs.json>` after a rebuild to see whether the entry still matches the binary.
- `id` is a letter, then letters, digits or `-`, at most 32 characters (`check_server_id` in `crates/app/src/mcp/external_tools.rs`, main `328d3c3d`); the helper refuses any other id.
- `allowCloudData` (default off): while it is off, the client refuses the server on a turn whose model is a cloud model. It also refuses every external server on a read-only or offline-only chat.
- `allowReadOnlyAuto`: when it is on, a tool that the server marks read-only runs without asking; otherwise each call asks the person first.
- An entry that seems to carry a secret is refused - it is left out of the list CamCraft uses, with a note when the preferences load; `passEnv` holds variable names only, never values.

The child gets a cleared environment - only PATH, HOME, USER, LANG, the temporary folder and the display, with their Windows equivalents, plus the `passEnv` names - and this server needs no environment variables, so it survives it. Leave `allowCloudData` off: findings echo lines of your program. The client refuses a call on a cloud reach while it is off, and gates each call on the entry's trust and, for a tool that asks first, on the person's yes (CamCraft #6155, merged 2026-12-09); but nothing in the app calls the client yet, so none of this is a protection end to end yet. Pass absolute paths in `path`: a relative path resolves against the server's working directory, which CamCraft does not document.

What CamCraft passes (found in CamCraft `crates/app/src/mcp/external_client.rs` on main `b779bd79`, 2026-12-09): `initialize` with empty `capabilities` (no roots, no sampling), then `tools/call` with `{name, arguments}` and nothing else (`arguments` must be an object). **No project, no path, no open document.** So an agent must supply the input: it saves the project (`save_project`, which gives the path) or posts (`post`, which returns the written files), then passes the path. The handshake has 10 seconds, each call 60 seconds; a line may be 16 MiB.

## Without the window (before a merge)

`pilot/camcraft-audit/run_pr_build.py` (standard library only) drives `camcraft-cli mcp` on the build of a pull request - open the project read-only, `generate`, `post`, `save_project` - and then drives this server over the saved project and the posted program:

```sh
python3 pilot/camcraft-audit/run_pr_build.py \
  --projects <dir with .camproj files> --out <results dir> \
  --camcraft <path to the build's camcraft-cli> --note "<which build>"
```

A refused post is CamCraft's verdict on the project: it is recorded, and the project is still audited without the program. The results are `pr-build.json` (every finding the server returned) and `pr-build.txt` (the summary); the generated programs and saved copies stay in a scratch directory. The recorded run against CamCraft main 15cbe5f and its catalog is in `pilot/camcraft-audit/results/`: `audit_project` clean on all 26 projects; `audit_nc` clean on 20 and flagging `FANUC-0IF-MC-01` (a whole X or Y without a decimal point) on the three posts that write whole coordinates - the findings cite the Fanuc manual; whether the posts should write `X53.` is a question for the CamCraft team.

**Inside a real CamCraft** the server is not yet usable, re-checked 2026-12-09 on CamCraft main `b779bd79`, again later that day on main `743399340`, once more on main `328d3c3d` (2026-12-09 20:45 UTC), on main `7c5feac` (2026-12-10), on main `1778996` (2026-12-10 19:18 UTC), on main `f5485c718` (2026-12-11 06:50 UTC), on main `6b00ddbd9` (2026-12-11 14:11 UTC), on main `5cd62535a` (2026-12-11 21:15 UTC), on main `55a72c550` (2026-12-12 03:28 UTC), on main `eb7017803` (2026-12-12 05:03 UTC), on main `f35e20faf` (2026-12-12 10:01 UTC), on main `7d51faf81` (2026-12-12 11:08 UTC), on main `db72be2b1` (2026-12-12 18:30 UTC), on main `0779c9c5a` (2026-12-12 19:11 UTC), on main `015379c64` (2026-12-13 00:21 UTC), on main `04b481e25` (2026-12-13 02:16 UTC), on main `7f4bd65a1` (2026-12-13 11:46 UTC) and last on main `2c3142fd4` (2026-12-13 12:35 UTC) with `wiring_check.py` below (`tools_in` still passes `&[]` to `tools_with_external`, and `ExternalClient::connect` still has no caller outside the client's own module and tests; CamCraft #3812 and #3813 still open, #3813 with no PR and no branch): CamCraft PR #5164 merged the external-MCP stdio client (`crates/app/src/mcp/external_client.rs`) and the `externalMcpServers` preference (`crates/app/src/prefs_mcp.rs`), and PR #6155 (CamCraft #5179) merged the client's trust, chat-reach and text caps - but nothing in the app starts an external server or merges its tools: `tools_in` in `crates/app/src/mcp/provider.rs` still passes the empty list to `tools_with_external`, `ExternalClient` has no caller outside its own module and tests, and nothing reads the preference to start a server. CamCraft's own guide says the chat panel does not use external servers yet. The wiring is scoped in open CamCraft #3813 (AI Chat: wire external MCP servers with per-call approval, cloud privacy gate and scoped undo); CamCraft #3812 stays open until it ships. Between `7d51faf81` and `0779c9c5a` (227 commits) the files that changed under `crates/app/src/mcp/` are `edit.rs`, `features.rs`, `job/finding.rs`, `pick.rs` and `tools.rs`, none on the client's path, no file under `crates/ui/src/egui_app/ai_chat/` changed, and of the seven files on the client's path only `prefs.rs` changed: at `b2bb68a6b` (CamCraft #6721) it gains the opt-in `regenerate_linked` key while the external-MCP fields and `prefs_mcp.rs` stay untouched; the other six (`provider.rs`, `external_client.rs`, `external_tools.rs`, `external_trust.rs`, `prefs_mcp.rs` and `ai_chat/transport.rs`) are byte for byte the ones of the recorded client run's `1778996` - the only file under `ai_chat/` that differs from the record is `turn.rs`, which the client example does not use - so the recorded client run below stays valid. Between `0779c9c5a` and `015379c64` (81 commits) none of the seven files on the client's path changed; the files that changed under `crates/app/src/mcp/` are `edit.rs`, `hole_groups.rs`, `live.rs`, `machine_names.rs`, `machine_tools.rs`, `mod.rs`, `setup_sheet_pdf_tools.rs`, `setup_tools.rs` and `tools.rs`, none on the client's path, and no file under `crates/ui/src/egui_app/ai_chat/` changed. Between `015379c64` and `04b481e25` (7 commits, 7 files, all of CamCraft PR #6764's adaptive Outside containment fix) none of the seven files on the client's path changed, no file under `crates/app/src/mcp/` changed and no file under `crates/ui/src/egui_app/ai_chat/` changed - the blob hashes of `provider.rs`, `external_client.rs`, `external_tools.rs`, `external_trust.rs`, `prefs_mcp.rs` and `ai_chat/transport.rs` at `04b481e25` are the ones of the recorded client run's `1778996` - so the recorded client run below stays valid. Between `04b481e25` and `2c3142fd4` (141 commits, 207 files, per the compare API) none of the seven files on the client's path changed: between `04b481e25` and `7f4bd65a1` (137 commits, 203 files) the only files that changed under `crates/app/src/mcp/` are `edit.rs` and `post_tools.rs`, neither on the client's path, no file under `crates/ui/src/egui_app/ai_chat/` changed and `prefs.rs` is byte for byte the `04b481e25` one whose only difference from the record remains the already-recorded `b2bb68a6b` (CamCraft #6721) change; between `7f4bd65a1` and `2c3142fd4` (4 commits, 4 files, all of CamCraft PR #6800's follow-up pins: `assets/posts/haas.cps`, `crates/app/tests/coolant_followups.rs`, `crates/motion/tests/holes/circular_way_out.rs` and `docs/decisions/5367-haas-m88-before-spindle.md`) none of them is on the client's path, and the blob hashes of `provider.rs`, `external_client.rs`, `external_tools.rs`, `external_trust.rs`, `prefs_mcp.rs` and `ai_chat/transport.rs` at `2c3142fd4` are the ones of the recorded client run's `1778996` (verified in a throwaway shallow clone of main) - so the recorded client run below stays valid. To see whether a CamCraft commit has the wiring, run `python3 pilot/camcraft-audit/wiring_check.py --camcraft <CamCraft checkout> --commit <rev>` (standard library only; it only reads the checkout with `git show` and `git grep`). It exits 0 when `tools_in` passes external tools and something outside the client's module and tests calls `ExternalClient::connect`, 1 when either is missing (on `7c5feac`, on `1778996`, on `f5485c718`, on `6b00ddbd9`, on `5cd62535a`, on `55a72c550`, on `eb7017803`, on `f35e20faf`, on `7d51faf81`, on `db72be2b1`, on `0779c9c5a`, on `015379c64`, on `04b481e25`, on `7f4bd65a1` and on `2c3142fd4` both are missing), and 2 when it cannot read the commit or `tools_in` is gone. The recorded run inside CamCraft waits only for that wiring on the CamCraft side: the owner recorded on CamCraftLabs#162 (2026-12-10) that a worker does the run - no owner action - and the worker's attempt that day found no step to take in the real app before the wiring, because the app has no code that starts an external server. The headless run above is the issue's second use and is done. When #3813 lands on main, the run is: build this server, take the SHA-256 of the built binary, add the entry above with that hash as `trustedHash`, a full path as `command` and `"enabled": true` to the machine's `prefs.json` (`prefs_entry.py` prints exactly that entry), open a catalog project, ask for an audit, and record the findings with their citations here.

**CamCraft's own client, without the app.** What exists of the in-CamCraft path is run and recorded: `pilot/camcraft-audit/run_camcraft_client.py` (standard library only) exports one CamCraft commit with `git archive` (the checkout is only read), adds `pilot/camcraft-audit/camcraft_client/camcraft_audit_client.rs` as an example of CamCraft's `camcraft-app` crate, writes a `prefs.json` with the entry `prefs_entry.py` prints, and runs the example. The example reads the preferences with CamCraft's own `ViewPrefs::from_json`, starts the server with CamCraft's `ExternalClient::connect` (trusted hash, id and secret checks, the cleared child environment), lists the tools, builds the tool rows of all four providers with `tools_with_external`, and calls `audit_project` and `audit_nc` on catalog projects of the same commit, first without the person's yes (the client must refuse) and then with it.

```sh
python3 pilot/camcraft-audit/run_camcraft_client.py \
  --camcraft <CamCraft checkout> --commit <rev> \
  --audit target/release/camcraft-audit --out pilot/camcraft-audit/results \
  --target-dir <a cargo target dir to reuse> --note "<which commit and build>"
```

The record is `pilot/camcraft-audit/results/camcraft-client.{json,txt}`, made on CamCraft main `1778996` (2026-12-10 19:18 UTC; the runs on main `328d3c3d`, 2026-12-09, and on main `7c5feac`, 2026-12-10, gave the same tools and findings). `tests/test_recorded_client_run.py` checks that this paragraph names the record's commit, that the record passed every gate of the driver, that each finding cites a document and a page, and that the summary is the record's own. On that commit, CamCraft's code accepts the entry with no note. It refuses a cloud-model turn because `allowCloudData` is off. It lists `audit__audit_nc`, `audit__audit_project` and `audit__audit_toolpath`, and each asks first. All three tools reach the Anthropic, OpenAI chat, OpenAI responses and Gemini requests. Each call without the person's yes is refused. With the yes, `audit_project` is clean on `catalog/2d/first-part` and `catalog/multiaxis/wrapped`, `audit_nc` is clean on `first-part.nc`, and it gives 1387 `FANUC-0IF-MC-01` findings on `wrapped.nc`, each citing `D74F-0210-PB11-02.1-2018` p. 98 (the same count as the headless run above). This record is the client half of the in-CamCraft run. The chat panel and a person asking in the real app still wait for CamCraft #3813.

## The toolpath run

`pilot/camcraft-audit/run_toolpath.py` drives `audit_toolpath` over a case file and the CamCraft checkout its paths point into, on the local docker host. Bring the containers up with `pilot/clcheck/containers.sh up - <camcraft-commit>` (`-` is the local docker, as in `rs274-readback.sh`), stage the case file and the checkout under one directory (the server reads only inside its `--root`; a root that is the filesystem root or the home folder is refused, computed or given, because it would hand the server the whole filesystem and put private folder names in the record), and drive the server:

```sh
python3 pilot/camcraft-audit/run_toolpath.py \
  --cases <staged case file> --camcraft <staged checkout> \
  --out pilot/camcraft-audit/results --name toolpath-catalog \
  --note "<which CamCraft commit and docker host ran>"
```

For the seeded case file, regenerate the seeded programs first (`python3 -I pilot/clcheck/seed-faults.py <checkout> <dir>`) and stage them with the catalog's `examples/` the case meshes point into. The tool's answer caps at 200 findings; the record carries the count and the first findings.

The recorded runs are in `pilot/camcraft-audit/results/` at CamCraft main `a6270d8ad`: `toolpath-catalog` (the pilot's three clean cases; the indexed case's 70 findings are exactly the reviewed exceptions of CamCraftLabs#22) and `toolpath-seeded` (the eight seeded faults and the `rest-missing` control, 1611 findings). Each seeded case also has its own record, `toolpath-seeded-<case>.{json,txt}` — one `--case seed/<case>` run per case over the same containers and commit — so the per-case counts rest on the records themselves; they are tabulated in [docs/decisions/19-recorded-toolpath-run.md](decisions/19-recorded-toolpath-run.md).

## Tests

`cargo test -p camcraft-audit`: a fake CamCraft session over the real binary (handshake as CamCraft does it, name and schema checks like CamCraft's), seeded faults for each rule, and a clean-catalog check. `tests/every_rule.rs` is the owner's done-means for the full project review in one place: one clean project, and from it one seeded faulty project per rule in the table above, each reported alone and with every field of the shared form (`Finding::validate`: what, where, why with its source, severity, suggestions with trade-offs, rule id); the seeded set must equal this table, and every area of the owner's table (settings, setup, tools, operations, feeds and speeds, documentation) and the posted-output checks has a seeded fault. The `audit_toolpath` stub run checks the same form on its findings. The catalog check: `CAMCRAFT_CATALOG=<dir with .camproj files> cargo test -p camcraft-audit --test project catalog`. The catalog check audits each project with its posted program when one is beside it, and skips a project whose post was refused (`refusal.txt`). On 2026-12-07 all 26 catalog projects of CamCraft main 15cbe5f gave no finding; on 2026-12-08 all 19 catalog projects of CamCraft main bd6c63e (18 with a posted program) gave no finding under the 28 rules; on 2026-12-09 the check was re-run over the same 15cbe5f checkout, all 26 projects under `examples/` (the catalog's 19, 18 with a posted program) again with no finding; on 2026-12-12, under the 38 rules of the table above, 25 projects under `examples/` of CamCraft main `f35e20faf` (the 26th has a refused post and is skipped) and the 2 tester kits, each with the setup sheet that CamCraft's own code of that commit rendered from it, gave no finding. A `<name>.sheet.txt` beside a project is audited with it. The driver scripts have their own unit tests over stub binaries: `python3 -m unittest discover -s tests -t .` in `pilot/camcraft-audit` (CI runs them).
