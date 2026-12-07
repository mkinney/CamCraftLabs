# graphify-import

CamCraftLabs#58, first slice: a reader for a local graphify graph, and a linker from ncfacts to code. Crate: [`crates/graphify-import`](../crates/graphify-import).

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
```

`link` prints a tab-separated table with a header: `fact_id`, `node_id`, `file`, `line`, `method`.

## How the linker matches

- Facts: those whose subject starts with a G or M code (`G83`, `G83 Q`, `M30`, `G10 L2`). Other subjects (`#5221`, `ALARM:2`) are skipped.
- A fact id is `control:subject:qualifier:predicate`. Several claims with the same key give one row.
- Codes are normalised (`G01`, `g1` and `G1` are the same; `G83.1` is not `G83`).
- `label`: the code is a token of the node label (`emit_g83_cycle`, `G83 cycle`).
- `file`: the code is a token of the node's source file name (`m30.rs`).
- A code starts after a non-alphanumeric character (underscore counts) and does not run into a lower-case letter, so `log1_helper` and `plan_g830x` do not match.

## Limits

- The match is by name only. It says a node names the code, not whether the node emits it or checks it; a person reads the node. Edge-based refinement is left for the query step.
- The match is the same for every control: a Haas fact and a Fanuc fact with the same code link to the same nodes. Use `--control` to cut the table.
- No kb links yet (CamCraftLabs#20 data must exist locally first).

## Privacy

A graph is local input. Labs publishes no graph, node list or excerpt of a private repository. `graphify-out/` is in `.gitignore`. The tests use `crates/graphify-import/tests/fixtures/graph.json`, which was written for the tests with invented names.
