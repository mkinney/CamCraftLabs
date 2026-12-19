---
issue: 6
summary: "ncfacts-extract part 1: one adapter owns the fact format, stdlib Python + external tools, second-model verify, conservative audit"
---

## CamCraftLabs#6 - ncfacts-extract part 1: pipeline port and CLI

`tools/ncfacts-extract/` turns a control manual a person owns into facts on their own computer: `ncfacts-extract intake`, `extract`, `verify`, `audit`. See [`tools/ncfacts-extract/README.md`](../../tools/ncfacts-extract/README.md).

### One adapter module owns the fact file format

**Decided.** Only `tools/ncfacts-extract/ncfacts_extract/adapter.py` reads and writes fact files. It writes an interim record tagged `"format": "ncfacts-extract-interim-0"`; everything else works on an in-memory `Fact`. This PR does not define the ncfacts schema.

**Why.** The schema of CamCraftLabs#2 is being written in a parallel PR. With one adapter, the switch to that schema is a change to one module and its round-trip test, not to the pipeline.

**Dropped.** Guessing the CamCraftLabs#2 schema now (two PRs would define it). Writing the old pipeline's fact lines directly (they carry fields the new schema may rename).

**Cost to change.** Low: `adapter.py` (about 70 lines) and `test_adapter_roundtrip`. The audit reads files through the adapter too, so it follows.

### Python, standard library, tools as external programs

**Decided.** ncfacts-extract is Python 3.10+ with no runtime dependencies. `pdftotext`/`pdfinfo` are required; `ocrmypdf`, `tesseract`/`pdftoppm` and `qpdf` are optional and called as separate processes. Model backends are any OpenAI-compatible `/chat/completions` server reached with `urllib`; base URL, model and key come only from `NCFACTS_EXTRACT_<NAME>_*` environment variables.

**Why.** The pipeline being ported is Python and works this way. A contributor only needs Python and poppler. One request shape covers hosted APIs with the user's key and local servers (free and private). Provenance records `model@backend-name` only, so no URL (which may name a private host) or key reaches a fact file.

**Dropped.** A Rust port now (ncfacts-extract is a contributor tool, not part of CamCraft's build; it can be ported if CamCraft wants it). Vendor SDKs (one dependency per vendor, and local servers need none). PDF or OCR libraries linked in (heavier installs; external programs match the AGENTS.md rule for GPL tools).

**Cost to change.** Medium for a Rust port (about 900 lines). Low for a new backend kind: one class with `ident` and `complete()`.

### Verify needs a different model; audit is conservative

**Decided.** `ncfacts-extract verify` refuses the extractor's model unless `--allow-same-model`, and then marks each fact. A fact leaves verify only as `yes` or `fixed`; a "too close" verdict without a reworded note drops it; a page fix may move only to a neighbouring page. `ncfacts-extract audit` fails (exit 1) on any finding: a run of 8 or more words shared with the cited page or its neighbours, a clean-room pattern (probing macro packages or calls to O9000-range macros, other vendors' CAM products or post files), or private data (e-mail, home paths, private addresses and hosts, key shapes, any configured `NCFACTS_EXTRACT_*_API_KEY`). The wording check needs the local intake folder; `--strict` fails without it.

**Why.** A model checking its own output repeats its own mistakes. False positives in the audit cost a reworded note; a false negative publishes manual text or clean-room material. The audit never prints a copied run in full, so its report is safe to paste into a PR.

**Dropped.** Fuzzy (edit-distance) wording match (more false positives, harder to explain; 8 exact words is the rule in CamCraftLabs#6). Flagging every `O9xxx` or `G65` (they are legitimate control facts; only `G65 P9xxx` calls are flagged).

**Cost to change.** Low. Patterns are two lists in `audit.py`; the run length is one constant. Known gap, left as is: the same-model check compares model names only (the part of `model@backend` before the `@`), so the same weights served under two names pass as two models. ncfacts-extract cannot see weights; the reviewer of a fact PR sees both names in provenance.

### The wording check folds PDF text and reads columns in order

**Decided.** Before comparing, the audit applies Unicode NFKC (this splits ligatures such as `ﬁ`), maps curly and modifier apostrophes to `'` and the Unicode hyphens U+2010/U+2011 to `-`, removes soft hyphens and zero-width characters (a soft hyphen at a line end joins the word), joins words hyphenated at a line break, and case-folds. Words are runs of letters and digits in any script (`[^\W_]+`). Intake writes each page twice: `pages/` with `pdftotext -layout` (what the models read; tables keep their shape) and `raw/` without `-layout` (reading order: columns one after another). The audit takes 8-word runs from both. Subject and qualifier are capped at 8 words each, so long copied text is rejected at extract time.

**Why.** The review of CamCraftLabs#11 showed four misses with exactly 8 copied words: a page ligature, a curly apostrophe, a soft hyphen, and a sentence that `-layout` cuts up because a second column fills the same lines. Each now has a test; the column case also with a real two-column PDF through intake.

**Dropped.** Auditing the layout text only and recording columns as a gap (the second text costs one more `pdftotext` run per manual). Feeding the models the reading-order text (tables lose their rows, and table facts matter most). Splitting layout lines at wide gaps (a guess at columns; `pdftotext` already does it better).

**Cost to change.** Low: `normalize()` and `PageRuns` in `audit.py`, `_texts()` in `intake.py`. Known gap: reading order is `pdftotext`'s guess, so text boxes, sidebars and figure labels can still land between the words of a sentence. Intake folders made before this change have no `raw/`; the audit then uses the layout text only (run `ncfacts-extract intake` again).

### The API key goes only to the configured host

**Decided.** The backend uses an opener whose redirect handler refuses every 3xx, so a redirect is a `BackendError` ("redirect refused") and is not retried. A key is sent over plain `http://` only to a loopback host; any other host needs `https://`. The base URL must be `http://` or `https://`. Cut-off responses (`http.client` errors) become a `BackendError` too. `extract` exits 2 and writes nothing when every page failed; `verify` does the same when no fact could be checked.

**Why.** `urllib` follows redirects and copies the `Authorization` header to the new host. In the review, a wrong or hostile base URL, a proxy or a captive portal could get the key and also supply the model's answer. A key in clear text on a network is readable by anyone on the path. An empty output file with exit 0 looks like success in a script.

**Dropped.** Following redirects to the same host only (more code for a case a user fixes by setting the final URL). An opt-out flag for keys over plain `http` to a LAN server (none needed yet; a LAN server can use TLS or no key).

**Cost to change.** Low: `_NoRedirect` and the check in `OpenAICompatible.__init__`.

### What the port left out

**Decided.** Ported: page text and OCR intake with the page-count check, OCR of large scans in parts, per-page extraction, second-pass verdicts and their application. Left out: the private pipeline's local paths, tool locations and library features, and all prompts (rewritten). No manual, page text or library data is committed; `tools/ncfacts-extract/.gitignore` excludes the work folder, PDFs and fact outputs.

**Why.** AGENTS.md: no private paths, hosts or data, and no text that is not ours.

**Dropped.** Porting the search and catalog (not needed to make facts).

**Cost to change.** None.

### Rename: kgf is now ncfacts-extract (Refs CamCraftLabs#32)

**Decided.** The tool `kgf` is `ncfacts-extract`: folder `tools/ncfacts-extract/`, package `ncfacts_extract`, command `ncfacts-extract`, environment variables `NCFACTS_EXTRACT_<NAME>_*`, default work folder `ncfacts-extract-work/`, CI job `ncfacts-extract`, record format `ncfacts-extract-interim-0`, and this file (was `6-kgf-part1.md`). "kg-facts" is `ncfacts` (cited facts about NC controls; data in `data/ncfacts/`). `kb` is used only for the general idea of a document library, from which facts are extracted. The extract prompt now says "table of cited facts".

**Why.** The data is a table of cited facts, not a knowledge graph, and kb is a different thing (CamCraftLabs#32).

**Dropped.** Aliases for the old names: nothing was published under them.

**Cost to change.** Low: names only.
