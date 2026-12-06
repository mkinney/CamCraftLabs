## CamCraftLabs#6 - kgf part 1: pipeline port and CLI

`tools/kgf/` turns a control manual a person owns into facts on their own computer: `kgf intake`, `extract`, `verify`, `audit`. See [`tools/kgf/README.md`](../../tools/kgf/README.md).

### One adapter module owns the fact file format

**Decided.** Only `tools/kgf/kgf/adapter.py` reads and writes fact files. It writes an interim record tagged `"format": "kgf-interim-0"`; everything else works on an in-memory `Fact`. This PR does not define the kg-facts schema.

**Why.** The schema of CamCraftLabs#2 is being written in a parallel PR. With one adapter, the switch to that schema is a change to one module and its round-trip test, not to the pipeline.

**Dropped.** Guessing the CamCraftLabs#2 schema now (two PRs would define it). Writing the old pipeline's fact lines directly (they carry fields the new schema may rename).

**Cost to change.** Low: `adapter.py` (about 70 lines) and `test_adapter_roundtrip`. The audit reads files through the adapter too, so it follows.

### Python, standard library, tools as external programs

**Decided.** kgf is Python 3.10+ with no runtime dependencies. `pdftotext`/`pdfinfo` are required; `ocrmypdf`, `tesseract`/`pdftoppm` and `qpdf` are optional and called as separate processes. Model backends are any OpenAI-compatible `/chat/completions` server reached with `urllib`; base URL, model and key come only from `KGF_<NAME>_*` environment variables.

**Why.** The pipeline being ported is Python and works this way. A contributor only needs Python and poppler. One request shape covers hosted APIs with the user's key and local servers (free and private). Provenance records `model@backend-name` only, so no URL (which may name a private host) or key reaches a fact file.

**Dropped.** A Rust port now (kgf is a contributor tool, not part of CamCraft's build; it can be ported if CamCraft wants it). Vendor SDKs (one dependency per vendor, and local servers need none). PDF or OCR libraries linked in (heavier installs; external programs match the AGENTS.md rule for GPL tools).

**Cost to change.** Medium for a Rust port (about 900 lines). Low for a new backend kind: one class with `ident` and `complete()`.

### Verify needs a different model; audit is conservative

**Decided.** `kgf verify` refuses the extractor's model unless `--allow-same-model`, and then marks each fact. A fact leaves verify only as `yes` or `fixed`; a "too close" verdict without a reworded note drops it; a page fix may move only to a neighbouring page. `kgf audit` fails (exit 1) on any finding: a run of 8 or more words shared with the cited page or its neighbours, a clean-room pattern (probing macro packages or calls to O9000-range macros, other vendors' CAM products or post files), or private data (e-mail, home paths, private addresses and hosts, key shapes, any configured `KGF_*_API_KEY`). The wording check needs the local intake folder; `--strict` fails without it.

**Why.** A model checking its own output repeats its own mistakes. False positives in the audit cost a reworded note; a false negative publishes manual text or clean-room material. The audit never prints a copied run in full, so its report is safe to paste into a PR.

**Dropped.** Fuzzy (edit-distance) wording match (more false positives, harder to explain; 8 exact words is the rule in CamCraftLabs#6). Flagging every `O9xxx` or `G65` (they are legitimate control facts; only `G65 P9xxx` calls are flagged).

**Cost to change.** Low. Patterns are two lists in `audit.py`; the run length is one constant.

### What the port left out

**Decided.** Ported: page text and OCR intake with the page-count check, OCR of large scans in parts, per-page extraction, second-pass verdicts and their application. Left out: the private pipeline's local paths, tool locations, host hand-off and merge, collection, sharing and "publishable" labels, document classification, a household scan sorter, search, browser hooks, and all prompts (rewritten). No manual, page text or kb data is committed; `tools/kgf/.gitignore` excludes the work folder, PDFs and fact outputs.

**Why.** AGENTS.md: no private paths, hosts or data, and no text that is not ours.

**Dropped.** Porting the search and catalog (not needed to make facts).

**Cost to change.** None.
