## CamCraftLabs#58 - graphify import: the emits/checks role from edges, and kb links

Refs CamCraftLabs#58 (step 3) and its follow-up CamCraftLabs#100 (items 3 and 4).

**Decided.** Every linker row reads a `role` from the edges of the graph: a node matched to a code is `checks` when it has an edge (any relation) to another node matched to the same code, and `emits` otherwise; the table gains a `role` column. A new `kb` command links the documents of a local kb folder (`*.md`, `*.txt`, `*.markdown`, read recursively in sorted order) to code nodes with the same code-token matcher as the linker, and prints `doc`, `code`, `node_id`, `file`, `line`, `method`; the document is shown as a path relative to the kb folder.

**Why.** The issue asks the linker to tell "emits" from "checks" with the edges of the graph. graphify has no `emits` or `checks` edge relation, so the one structural signal an edge gives is a node pointing at another node of the same code: a checker inspects the emitter it references (the test graph's `check_g83_q_word` references `emit_g83_cycle`). The rest of the matched nodes default to `emits`; the heuristic is written down so a reader can judge a row. For kb links, "the same matcher" is the code-token match of the linker applied to the whole document text, so a manual that names G83 links to the code nodes that name G83. The kb stays on the user's machine: only relative document paths and codes are printed, never document text or an absolute path.

**Dropped.** Classifying by the node's own name tokens (`emit_`, `check_`): the issue asks for edges, and the name match is the matcher's job, not the role's. A degree rule (a node that is called is an emitter): it misreads the test graph, where the drill emitter calls the linear-move node and the rule would call that node a checker. Reading PDFs in this crate: the refs PDF reader is metadata only, and manual text is ncfacts-extract's job. Linking kb documents through facts: a fact already links to code, and the document adds no match the matcher does not do. Committing any kb content: privacy.

**What this does not prove.** The graphify version and format marker are still not pinned to a release: item 2 of CamCraftLabs#100 needs one run on a real local graph, and no graphify tool or graph is available in this work. The role is a heuristic on one structural signal; a real graph may need a second signal.

**Cost to change.** A new role signal adds a branch in `link_facts` and a value in the pinned table. A new kb document type adds a reader beside `doc_files`; the table and the matcher stay.
