# camcraft-audit

An MCP server (stdio, JSON-RPC 2.0, protocol 2025-06-18, no SDK) that audits posted NC programs and saved CamCraft projects. It reports findings in the shared form of CamCraftLabs#34. Issue: CamCraftLabs#19.

```sh
cargo build --release -p camcraft-audit
target/release/camcraft-audit mcp [--root <dir>] [--rules-dir <dir>]
```

`--root` limits the files that the tools read to one directory (use it). `--rules-dir` adds nc-lint rule files (`*.toml`) to the three that are built in (`fanuc-0if-mc`, `grbl`, `haas-ngc-mill`).

## Tools

| Tool | Input | Output |
|---|---|---|
| `audit_nc` | `control` (one of the built-in or added controls), and exactly one of `program` (the text) or `path` (a `.nc`, `.gcode`, `.ngc`, `.tap` or `.txt` file) | nc-lint findings: line, why, manual and page, suggestions |
| `audit_project` | `path` of a saved `.camproj` | project findings (first set below) |
| `audit_toolpath` | not built: waits for the cl-check pilot (CamCraftLabs#21) | |

The answer has a markdown text in `content` (at most 200 findings, most serious first) and the full report in `structuredContent` (`schema_version` 1, the JSON form of `findings::Report`). A failed audit (unknown control, unreadable file) is a result with `isError: true`; only a bad argument shape is a JSON-RPC error.

`audit_project` rules (first set; every limit is the project's own data, which the finding cites):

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

A script drives `camcraft-cli mcp` on the build of the pull request (open the catalog project, `generate`, `post`, `save_project`), then calls `camcraft-audit` with the saved path and the posted program. Not built yet: see "Remains" in `docs/decisions/19-camcraft-audit.md`.

## Tests

`cargo test -p camcraft-audit`: a fake CamCraft session over the real binary (handshake as CamCraft does it, name and schema checks like CamCraft's), seeded faults for each rule, and a clean-catalog check: `CAMCRAFT_CATALOG=<dir with .camproj files> cargo test -p camcraft-audit --test project catalog`. On 2026-12-06 all 19 catalog projects of CamCraft main gave no finding.
