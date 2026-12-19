---
issue: 58
summary: "graphify import: node-link reader with a structural format check, name-based ncfacts-to-code linker, table pinned"
---

## CamCraftLabs#58 - graphify import: node-link reader and name-based ncfacts linker

Refs CamCraftLabs#58. Steps 1 and 2 of the issue.

**Decided.** A new crate `graphify-import` reads `<graphify-out>/graph.json` as node-link JSON (`nodes`, and `links` or `edges`) and keeps id, label, file type, source file, line, community for nodes and relation, confidence for edges. The format check is structural (object, arrays, unique ids, edges between known nodes) plus an optional `format_version` marker that must be `1` when present. A bad graph is a returned `Error` with a message. The linker joins facts whose subject starts with a G or M code to nodes whose label or source file name holds the same normalised code token, and prints one table (fact id, node id, file, line, method). The table for a test graph is pinned in `tests/fixtures/linker.tsv`. `graphify-out/` is in `.gitignore`. The only new dependency is `serde_json`, which `ncfacts` already uses; `ncfacts` is a path dependency.

**Why.** Match by name is the simplest rule that gives a seeded test (a fact with a known emitter) and a table a person can check. Tolerant reading (unknown fields ignored, `links` or `edges`) keeps the reader working when graphify adds fields.

**What this does not prove.** The graphify version and format are not pinned to a release: no graphify tool or graph was available offline in this work, and no CamCraft graph was read (it is private input). The reader follows the public node-link shape (networkx style) with the field names above. The first run on a real graph may show a field that differs; that is a small change to `graph.rs`, and the `format_version` marker is where a stricter check goes once the real marker is known. The issue's "decision file names the graphify version and format it reads" is therefore only half met: the format is named, the version is not. This is why the PR says `Refs`, not `Fixes`.

**Dropped.** Edge analysis to tell "emits" from "checks" (left for the query step, step 3). A regex crate (a hand-written token scan is 40 lines). Matching macro variables and alarms (`#5221`, `ALARM:2`): they are not G or M codes, and names of them in code are too varied for a first rule. A control-specific match: the graph holds no control, so it would be a guess.

**Cost to change.** A new graph form means a new reader behind the same `Graph` type. A new match method adds a `Method` variant and a column value; the pinned table changes with it.
