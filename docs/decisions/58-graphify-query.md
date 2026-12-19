---
issue: 58
summary: "graphify query: `emits` (which code names this fact) and `touches` (which facts a node names) on the linker table; `G02/G03` subjects link to both codes, dash and glued subjects stay skipped"
---

## CamCraftLabs#58 - graphify import: query commands and the multi-code subject rule

Refs CamCraftLabs#58. Step 3, first part. Agent: labs-w58-alice2. It continues PR #63 (reader and linker, by labs-w58-mk).

**Decided.** Two queries on top of the linker, as library functions and as commands. `emits <selector>` answers "which code names this ncfact": the selector is a fact id or a bare G or M code, and the answer is the linker table for the selected facts. `touches <selector>` answers "which facts does this function touch": the selector is a node id or label, and the answer is the linker table cut to that node. Both print the same five-column table as `link`. An unknown selector is a returned error (exit 2). A known selector with no match is the header only. The linker now splits the first word of a subject on `/`, so `G02/G03` links to `G2` and `G3`. A first word that is not a plain code list (`G00-override`, `G00FEED`, `G02/foo`) is still skipped. The fixtures hold a `G02/G03` fact with a G03 node and a `G00-override` fact with a G00 node, and the pinned table shows the first as linked and the second as not linked.

**Why.** The review of PR #63 found that the linker skipped about 466 claims of `data/ncfacts` with a slash or a longer first word, among them the `G02/G03` arc facts, which are a core group for a post processor. The slash form is common and its meaning is clear, so it links. The dash and glued forms (`G00-override`) name something about the code, not the code, so a name match would mislead. The review also found that the plain-word check had no test; `fact_codes_follow_the_subject_rule` now pins it. The queries reuse the linker, so the table rules stay in one place and `emits` and `link` cannot disagree.

**Dropped.** Edge analysis to tell "emits" from "checks" (still left: the fixture graph is small, and graphify's real edge relations are not known yet, see CamCraftLabs#58 decision 58-graphify-import). Fuzzy or substring node selectors (a wrong guess in a table of code locations is worse than an error). A control-specific match (the graph holds no control). kb links: they need the user's local kb (CamCraftLabs#20), and no kb document format is fixed in this repository yet. Splitting `G00-override` into `G00` plus a word: the rule would need a list of known suffixes.

**Cost to change.** The edge-based refinement adds a `Method` variant or a column; the pinned table and the two commands change with it. A broader subject rule changes `fact_codes` and the pinned table.
