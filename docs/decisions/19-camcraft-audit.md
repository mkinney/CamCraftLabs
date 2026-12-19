---
issue: 19
summary: "camcraft-audit MCP server: CamCraft passes arguments only (spike), hand-written stdio MCP, `audit_nc` on nc-lint, five `audit_project` rules from the project's own data, file access limits"
---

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

## Remains for CamCraftLabs#19 (so the PR says `Refs`, not `Fixes`)

- `audit_toolpath` (waits for the cl-check pilot, CamCraftLabs#21).
- `audit_project` areas not started: settings, setup (stock, WCS, travel), most of operations (order, air cutting, retract heights), feeds and speeds with handbook citations, documentation. The "Done means (added)" run (a seeded faulty project for every area) is not met.
- The real run against a pull-request build of `camcraft-cli mcp` (open, generate, post, save, audit), and the pull-request watcher.
- A real CamCraft with the server added (the guide is written from CamCraft's source; the key name in `prefs.json` must be checked in a build).
- A bounded line reader in `rpc.rs`.

## PRJ-TOOL-04 scope (review fix)

The rule compares whole snake_case tool kinds against a list of non-fluted kinds (lathe, EDM, cutting-head, probe). `thread_mill`, `thread_mill_single` and `form_mill` are fluted cutters and are covered; the test pins them. `bore` and `taper` count as cutters. The clean-catalog check (`CAMCRAFT_CATALOG`) was run on the merged head against the CamCraft catalog: no findings.
