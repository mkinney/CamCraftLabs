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
| `audit_project` | `path` of a saved `.camproj`, and optionally `nc` (the program the project posted: a `.nc`, `.gcode`, `.ngc`, `.tap` or `.txt` file) | project findings, plus the posted-output findings when `nc` is given (rules below) |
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
| `PRJ-OPS-02` | costly | a finishing operation runs before the roughing operation of its pair on the same source (`profile_rough`/`profile_finish`, `groove_rough`/`groove_finish`, `pocket3d`/`finish3d`); only checked when the project has at most one setup, since an operation does not record its setup |
| `PRJ-SET-01` | will fail | the project has operations and no stock |
| `PRJ-SET-02` | will fail | the part is inside none of the stocks (only box stocks with no rotation are compared; silent if any stock is of another shape) |
| `PRJ-SET-03` | will fail | a setup names a stock that the project does not have |
| `PRJ-FS-01` | will fail | a spinning tool has no usable `rpm` or `feed` (missing, zero or negative); cites the `spindle-speed-feed` formula record |
| `PRJ-FS-02` | costly | an end mill, ball nose, bull nose, taper or thread mill has no flute count, so a feed per tooth cannot be found |
| `PRJ-FS-03` | will fail | an operation's `feed` or `plunge_feed` is zero, negative or not a number |
| `PRJ-OPS-03` | costly | an operation of a kind with a `stepover` (pocket, adaptive, face, slot, circular, 3D finish and the multi-axis finishes) steps over more than the tool's diameter |
| `PRJ-TOOL-05` | will fail | a 2D operation reaches deeper (resolved `top_z` - `bottom_z`) than the tool's flute length: the shank or holder would run into the work |
| `PRJ-OPS-04` | costly | an operation's cached moves never bring the tool to or below the top of the stock at a cutting rate: it cuts air |
| `PRJ-OPS-05` | costly | an operation's resolved clearance height is below the top of the stock: its rapid travel runs through unmachined material |
| `PRJ-SET-04` | will fail | a setup names a work offset the project does not define (only checked when the project defines work offsets at all) |
| `PRJ-DOC-01` | costly | operation names duplicated or empty |
| `PRJ-NC-01` | will fail | an operation has no `(OPERATION: ...)` section in the posted program (given as `nc`): its cut is missing from the part |
| `PRJ-NC-02` | costly | the posted program spends far more time in the air (rapids and feed moves above the stock top) than cutting; the rapid is estimated at a nominal 5000 mm/min when the program states none |
| `PRJ-NC-03` | costly | a retract hop of the posted program stops below the operation's clearance height |

`PRJ-NC-02` and `-03` run only for plain 3-axis milling programs: a rotary word, `G20`, an unread stock, an operation kind outside the milling set, a program the NC reader does not model exactly (a canned cycle, `G18`/`G19`, an unknown or decimal G word such as `G91.1`), or a project with more than one `wcs` entity (its posted frame is not known) turns them off (the decision file has the measurements).

A request line is read with a bound of 16 MiB; a longer one gets `-32600` and its rest is dropped unread into memory.

## Add it to CamCraft (NeoTech/Camcraft#3812)

CamCraft starts an external MCP server from an entry in `prefs.json` (the machine's preferences, never the project). Add to `externalMcpServers` (the key name is in CamCraft's `prefs_mcp.rs`; check it against your build):

```json
{
  "id": "audit",
  "command": "/path/to/camcraft-audit",
  "args": ["mcp", "--root", "/path/to/your/projects"],
  "enabled": true
}
```

The tools then appear as `audit__audit_nc` and `audit__audit_project`. Leave `allowCloudData` off: findings echo lines of your program. (CamCraft stores this field but does not enforce it yet, so it is not a protection by itself.) Pass absolute paths in `path`: a relative path resolves against the server's working directory, which CamCraft does not document. The server needs no environment variables.

What CamCraft passes (found in CamCraft `crates/app/src/mcp/external_client.rs` on main, 2026-12-06): `initialize` with empty `capabilities` (no roots, no sampling), then `tools/call` with `{name, arguments}` and nothing else. **No project, no path, no open document.** So an agent must supply the input: it saves the project (`save_project`, which gives the path) or posts (`post`, which returns the written files), then passes the path. Each call has 60 seconds; a line may be 16 MiB.

## Without the window (before a merge)

`pilot/camcraft-audit/run_pr_build.py` (standard library only) drives `camcraft-cli mcp` on the build of a pull request - open the project read-only, `generate`, `post`, `save_project` - and then drives this server over the saved project and the posted program:

```sh
python3 pilot/camcraft-audit/run_pr_build.py \
  --projects <dir with .camproj files> --out <results dir> \
  --camcraft <path to the build's camcraft-cli> --note "<which build>"
```

A refused post is CamCraft's verdict on the project: it is recorded, and the project is still audited without the program. The results are `pr-build.json` (every finding the server returned) and `pr-build.txt` (the summary); the generated programs and saved copies stay in a scratch directory. The recorded run against CamCraft main 15cbe5f and its catalog is in `pilot/camcraft-audit/results/`: `audit_project` clean on all 26 projects; `audit_nc` clean on 20 and flagging `FANUC-0IF-MC-01` (a whole X or Y without a decimal point) on the three posts that write whole coordinates - the findings cite the Fanuc manual; whether the posts should write `X53.` is a question for the CamCraft team.

**Inside a real CamCraft** the server is not yet usable: CamCraft main (15cbe5f) carries the external-MCP client (`crates/app/src/mcp/external_client.rs`) and the `externalMcpServers` preference (`crates/app/src/prefs_mcp.rs`), but nothing in the app starts an external server or merges its tools (`tools_with_external` in `crates/app/src/mcp/provider.rs` is called only from that file's tests). The recorded run inside CamCraft waits for that wiring on the CamCraft side; the headless run above is the issue's second use and is done.

## Tests

`cargo test -p camcraft-audit`: a fake CamCraft session over the real binary (handshake as CamCraft does it, name and schema checks like CamCraft's), seeded faults for each rule, and a clean-catalog check: `CAMCRAFT_CATALOG=<dir with .camproj files> cargo test -p camcraft-audit --test project catalog`. The catalog check audits each project with its posted program when one is beside it, and skips a project whose post was refused (`refusal.txt`). On 2026-12-07 all 26 catalog projects of CamCraft main 15cbe5f gave no finding. The driver script has its own unit tests over stub binaries: `python3 -m unittest discover -s tests -t .` in `pilot/camcraft-audit` (CI runs them).
