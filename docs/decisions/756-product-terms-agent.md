---
issue: 756
summary: "Agent translations of the product terms go in <lang>-products-agent.tsv with their own confidence values and always rank last"
---

<!-- provenance: decision record for the agent translations of the product terms (CamCraftLabs#756); our own text. -->
## CamCraftLabs#756 - Product terms in the glossary, step 2: the agent pass

**Decided.** An AI translation of a glossary term goes in a file of its own,
`data/glossary/<lang>-products-agent.tsv`, with the columns of `<lang>.tsv`. `source` is the model and
the date. `confidence` is `agent` or `agent-doubt`, never `high`, `medium` or `low`. `termbase.py` gives
these rows the origin `agent` and sorts them after every other row. `camcraft_terms.resolve`, which
proposes strings to CamCraft, does not read them. The first files are de es fr it ja nl pt zh-CN.

**Why.** #756 orders the passes: books and vendor manuals, then Wikidata, then agent translation, and the
owner lets our own plugins ship translations without a native review (#742, 2026-12-19). The plugin
catalogs (#711) need these words now. The rest of the glossary promises a source for every word, so an
agent word must not look like a sourced one, and a sourced row that comes later must win without an edit.

**Dropped.**
- *Agent rows in `<lang>.tsv` with `low`*: `low` is a statement about a source that exists.
- *Waiting for the book pass*: it needs the library, and the files do not get in its way.
- *Leaving doubtful words out*: the plugins would then each invent one. `agent-doubt` keeps one word for
  all of them and marks it for the first check.

**Open.** No sourced pass for these terms yet. The molding sense of older terms (`undercut`, `parting`,
`core`, `draft`) is not checked here. cs da fi hu ko no pl ro ru sv tr uk came
second and hi ar bg third, so each of the 23 target languages has an agent file.
