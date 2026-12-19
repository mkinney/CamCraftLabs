---
issue: 58
summary: "graphify import: the format pin from a real graphify v0.9.129 run: the reader requires `graph.schema_version: 1`; the early `format_version` idea is dropped; no graph or node list is published"
---

## CamCraftLabs#58 - graphify import: the format pin from a real graphify run

Refs CamCraftLabs#58 and its follow-up CamCraftLabs#100 (item 2).

**Decided.** `graphify-import` reads the node-link `graph.json` written by graphify v0.9.129. The format marker is `graph.schema_version`, and the reader requires it to be `1`. A graph with no `graph` object, no `graph.schema_version`, or another value is refused with a clear error. The early `format_version` marker is dropped: the real release does not write it.

**Why.** The first reader treated a version marker as optional and looked for `format_version`, because no real graph had been run. One code-only `graphify update` run on a small invented Rust repository in a temporary directory wrote `graph.schema_version: 1` and `graph.graphify_version: "0.9.129"`. Requiring the marker the tool actually writes turns the format check into a strict check and refuses a graph from another schema. No graph or node list is published; the test fixture keeps the real marker shape and invented nodes.

**Dropped.** Requiring `graphify_version` to equal `0.9.129`: the schema marker is the format contract, and a tool release can change while schema 1 stays. Keeping `format_version` as an alternative: it is not the marker the pinned release writes, and two markers would let a graph pass without the real one. Committing the generated graph or its node list: the graph is local input and can contain private repository data.

**Cost to change.** A later graphify schema change needs a new supported value or reader branch, a pinned fixture and this decision updated. The release name stays in the decision and user documentation, not in a strict version equality check.
