# graphify-import

CamCraftLabs#58, first two slices: a reader for a local graphify graph, a linker from ncfacts to code, and the query commands `emits` and `touches`. Crate: [`crates/graphify-import`](../crates/graphify-import).

## Input

`<graphify-out>/graph.json`, a graph in node-link JSON form:

- `nodes`: array of objects. Required: `id` (unique). Read when present: `label`, `file_type`, `source_file`, `source_location` (`L42` or `42`), `community`.
- `links` (or `edges`): array of objects. Required: `source` and `target`, each the id of a node. Read when present: `relation`, `confidence`.
- Optional `format_version` (top level or inside `graph`): must be `1`.

Other fields are ignored. The reader refuses, with a message and exit code 2 (never a panic): a missing file, text that is not JSON, a top level that is not an object, a missing `nodes` or `links`/`edges` array, a node without an id, a duplicate id, an edge to an unknown node, an unknown `format_version`. See the decision file for what this check can and cannot prove.

## Commands

```sh
graphify-import check <graphify-out>
graphify-import link --graph <graphify-out> --facts data/ncfacts [--control <id>]
graphify-import emits <fact-id|G-or-M-code> --graph <graphify-out> --facts data/ncfacts [--control <id>]
graphify-import touches <node-id|label> --graph <graphify-out> --facts data/ncfacts [--control <id>]
```

`link`, `emits` and `touches` print a tab-separated table with a header: `fact_id`, `node_id`, `file`, `line`, `method`.

- `emits`: which code nodes name this ncfact. The selector is a full fact id (`control:subject:qualifier:predicate`) or a bare G or M code (`G83`, `g01`, `G03`), which selects every fact of that code (also a fact such as `G02/G03`). A selector that matches no fact, or a fact whose subject has no G or M code, is an error (exit 2). A fact with no matching node gives the header only.
- `touches`: which facts this node names. The selector is the node id or the node label (a trailing `()` is ignored). An unknown node is an error (exit 2). A node that names no code gives the header only.
- "Names" is the linker's name match. The answer does not say that the code emits the fact or only checks it (see Limits).

## How the linker matches

- Facts: those whose subject starts with a G or M code (`G83`, `G83 Q`, `M30`, `G10 L2`). The first word must be exactly one code, or codes joined by `/`: `G02/G03` and `G02/G03 I J` link to both `G2` and `G3`. A first word that is not a plain code list (`G00-override`, `G00FEED`, `G02/foo`) and other subjects (`#5221`, `ALARM:2`) are skipped.
- A fact id is `control:subject:qualifier:predicate`. Several claims with the same key give one row.
- Codes are normalised (`G01`, `g1` and `G1` are the same; `G83.1` is not `G83`).
- `label`: the code is a token of the node label (`emit_g83_cycle`, `G83 cycle`).
- `file`: the code is a token of the node's source file name (`m30.rs`).
- A code starts after a non-alphanumeric character (underscore counts) and does not run into a lower-case letter, so `log1_helper` and `plan_g830x` do not match.

## Limits

- The match is by name only. It says a node names the code, not whether the node emits it or checks it; a person reads the node. Edge-based refinement (emits versus checks) is still left.
- The match is the same for every control: a Haas fact and a Fanuc fact with the same code link to the same nodes. Use `--control` to cut the table.
- No kb links yet (CamCraftLabs#20 data must exist locally first).

## Privacy

A graph is local input. Labs publishes no graph, node list or excerpt of a private repository. `graphify-out/` is in `.gitignore`. The tests use `crates/graphify-import/tests/fixtures/graph.json`, which was written for the tests with invented names.
