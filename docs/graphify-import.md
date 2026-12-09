# graphify-import

CamCraftLabs#58: a reader for a local graphify graph, a linker from ncfacts to code whose rows read a role from the edges of the graph (`checks` or `unknown`), the query commands `emits` and `touches`, and links from the documents of a local kb to code. Crate: [`crates/graphify-import`](../crates/graphify-import).

## Input

`<graphify-out>/graph.json`, a graph in node-link JSON form:

- `nodes`: array of objects. Required: `id` (unique). Read when present: `label`, `file_type`, `source_file`, `source_location` (`L42` or `42`), `community`.
- `links` (or `edges`): array of objects. Required: `source` and `target`, each the id of a node. Read when present: `relation`, `confidence`.
- `graph`: object. Required: `schema_version`, which must be `1`. This is the marker graphify v0.9.129 writes; `graphify_version` is also written by the tool, but the reader does not require it.

Other fields are ignored. The reader refuses, with a message and exit code 2 (never a panic): a missing file, text that is not JSON, a top level that is not an object, a missing `nodes` or `links`/`edges` array, a node without an id, a duplicate id, an edge to an unknown node, a missing `graph` object, a missing `graph.schema_version`, or an unknown `graph.schema_version`. See the decision file for what this check can and cannot prove.

The format pin comes from one code-only `graphify update` run on a small invented Rust repository in a temporary directory. The run wrote `graph.schema_version: 1` and `graph.graphify_version: "0.9.129"`. No graph or node list is committed.

## Commands

```sh
graphify-import check <graphify-out>
graphify-import link --graph <graphify-out> --facts data/ncfacts [--control <id>]
graphify-import emits <fact-id|G-or-M-code> --graph <graphify-out> --facts data/ncfacts [--control <id>]
graphify-import touches <node-id|label> --graph <graphify-out> --facts data/ncfacts [--control <id>]
graphify-import kb --graph <graphify-out> --kb <kb-dir>
```

`link`, `emits` and `touches` print a tab-separated table with a header: `fact_id`, `node_id`, `file`, `line`, `method`, `role`. `kb` prints its own table: `doc`, `code`, `node_id`, `file`, `line`, `method`.

- `emits`: which code nodes name this ncfact. The selector is a full fact id (`control:subject:qualifier:predicate`) or a bare G or M code (`G83`, `g01`, `G03`), which selects every fact of that code (also a fact such as `G02/G03`). A selector that matches no fact, or a fact whose subject has no G or M code, is an error (exit 2). A fact with no matching node gives the header only.
- `touches`: which facts this node names. The selector is the node id or the node label (a trailing `()` is ignored). An unknown node is an error (exit 2). A node that names no code gives the header only.
- "Names" is the linker's name match. Each row also carries the role read from the edges (see "Checks versus unknown"): a node that points at a same-code peer reads as `checks`, and every other matched node reads as `unknown`.

## Checks versus unknown (the role)

Every row reads a role from the edges of the graph:

- `checks`: the node has an edge (any relation) to another node matched to one of the fact's codes. A checker inspects the emitter it points at. For a fact with several codes (`G02/G03`), the edge may point at a node of another code of the same fact: the fact's codes are one unit.
- `unknown`: every other matched node. The graph has no `emits` or `checks` edge relation, and no edge signal is not evidence that a node emits: in real code a lint rule for a code rarely has an edge to that code's post emitter, because the two live in different crates and the rule reads the code from the program text. A node that calls a same-code helper of its own crate reads as `checks` even when it emits; the test graph pins this case (`n_emit_drill` calls `n_format_peck`).

The role is a heuristic on this one structural signal; the pinned table `tests/fixtures/linker.tsv` shows both values on the test graph.

## kb links

`kb --graph <graphify-out> --kb <kb-dir>` reads the documents of a local kb folder (`*.md`, `*.txt`, `*.markdown`, extensions compared without case, recursively, in sorted order; symlinks are skipped, so a symlink to a folder cannot repeat the walk) and links each G or M code in a document to the code nodes that name the same code, with the same matcher as the fact linker (a token of the node label or of the node's source file name). The documents stay on the user's machine: a row holds the document path relative to the kb folder, joined with `/`, never an absolute or home path, and no document text beyond the codes. The matcher reads every G or M word of the document text, so a metric thread size in prose (`M6`, `M8`, `M10`) reads as an M code: judge such a row as you would any name match. A missing kb folder, or a document that cannot be read, is an error with a message (exit 2).

## How the linker matches

- Facts: those whose subject starts with a G or M code (`G83`, `G83 Q`, `M30`, `G10 L2`). The first word must be exactly one code, or codes joined by `/`: `G02/G03` and `G02/G03 I J` link to both `G2` and `G3`. A first word that is not a plain code list (`G00-override`, `G00FEED`, `G02/foo`) and other subjects (`#5221`, `ALARM:2`) are skipped.
- A fact id is `control:subject:qualifier:predicate`. Several claims with the same key give one row.
- Codes are normalised (`G01`, `g1` and `G1` are the same; `G83.1` is not `G83`).
- `label`: the code is a token of the node label (`emit_g83_cycle`, `G83 cycle`).
- `file`: the code is a token of the node's source file name (`m30.rs`).
- A code starts after a non-alphanumeric character (underscore counts) and does not run into a lower-case letter, so `log1_helper` and `plan_g830x` do not match.

## Limits

- The match is by name; the role is read from the edges (above). Both are heuristics: a row says a node names the code and how it was read, and a person still reads the node. A role of `unknown` means the graph gave no edge signal, not that the node emits.
- The match is the same for every control: a Haas fact and a Fanuc fact with the same code link to the same nodes. Use `--control` to cut the table.
- The kb links read plain-text documents only; reading a manual PDF is `ncfacts-extract`'s job (CamCraftLabs#20 and its follow-up).

## Privacy

A graph is local input. Labs publishes no graph, node list or excerpt of a private repository. `graphify-out/` is in `.gitignore`. The tests use `crates/graphify-import/tests/fixtures/graph.json`, which was written for the tests with invented names.
