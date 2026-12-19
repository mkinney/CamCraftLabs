---
issue: 134
summary: "formula extraction (CamCraftLabs#185): `tools/formulas-extract` beside ncfacts-extract, reusing its intake, pdftext, backend and audit modules; `extract` writes a local draft with the fields of `formulas.jsonl`, `source.pdf_page`, the relation in our own ASCII notation and a `draft` block, and refuses records that copy 8+ words of the page; checked records that `crates/formulas` does not implement go to `data/formulas/candidates.jsonl` with its own data test; a recorded run (CamCraftLabs#187) is made with `record` and kept as `tests/golden/runs/<name>.candidates.jsonl` and `<name>.run.json` (models, commands, counts; no URL, key, page text or path), re-checked in CI"
---

## CamCraftLabs#134 - formula extraction: design and draft step (CamCraftLabs#185)

**Decided.** Formula extraction is "model-assisted, then verified" (CamCraftLabs#94), and it is a command set of its own, `tools/formulas-extract`, beside `tools/ncfacts-extract`. It does not copy that tool: it imports its `intake` (page text and OCR into a local work folder), `pdftext` (the poppler, ocrmypdf and tesseract wrappers), `backend` (any OpenAI-compatible `/chat/completions` server, settings from `NCFACTS_EXTRACT_<NAME>_*` variables) and, for the page-text guard, `audit` (the 8-word-run test). Its first two commands:

- `formulas-extract intake <pdf> --name <doc>`: ncfacts-extract's intake; the document name takes the place of the control id.
- `formulas-extract extract <pdf or work folder> --backend <name> --pages <ranges> (--ref <refs id> | --citation <text> [--isbn <isbn>])`: one backend call per chosen page; writes a **local draft** (`<name>.formulas.draft.jsonl`, in `.gitignore`).

A draft record has the fields of `data/formulas/formulas.jsonl` (`id`, `name`, `relation`, optional `inverse`, `variables` with `sym`, `meaning` and `unit`, `valid`, `properties`, `source`, `camcraft`), a `source.pdf_page` (the PDF page the model read) and a `draft` block (`extractor` as model@backend, `date`, `verified: "no"`). The `source` block is shaped as in `formulas.jsonl`: `--ref` gives `{ref, pdf_page, open_access: true}`; `--citation` gives `{ref: null, citation, isbn, pdf_page, open_access: false, note: "not open access; citation only"}`. `camcraft` starts empty.

**Our own notation.** A relation is ASCII: numbers, the declared variable symbols, `+ - * / ^`, parentheses, the functions `sqrt sin cos tan asin acos atan atan2 exp ln log log10 abs min max`, `pi`; each `;`-separated part has exactly one `=`. This is the notation of the five hand-written records in `formulas.jsonl`; a test checks that all five pass it. A record whose relation uses LaTeX, a Unicode symbol or an undeclared name is refused, and so is a variable that the relation never uses.

**The draft never holds page text.** Only the known fields of the model's answer are kept (a `quote` or any other field is dropped); a record in which any kept field (id, name, relation, inverse, `valid`, a property, a symbol, meaning or unit; words split at `-` and `_`) shares a run of 8 or more words with the page (layout or reading-order text) is refused; so is one with a clean-room or private-data finding of ncfacts-extract's audit, or a unit longer than 3 words. Rejection reasons are counted, never quoted. The work folder (page text) stays local, as in ncfacts-extract.

**Where an unimplemented record goes.** `crates/formulas/tests/data.rs` requires that the ids in `data/formulas/formulas.jsonl` equal `formulas::IMPLEMENTED`, so a checked record that the crate does not implement goes to **`data/formulas/candidates.jsonl`**, with its own data test, `crates/formulas/tests/candidates.rs`. A candidate has the fields above and a `source.pdf_page`, follows the source rule of `formulas.jsonl` (open access: a `ref` that is in `data/refs/refs.jsonl`; closed: `ref` null, a citation and the not-open-access note), has an id that is neither in `IMPLEMENTED` nor in `formulas.jsonl`, and has **no** `draft` block: a person removes it after checking the record against its page. When `crates/formulas` implements a candidate, the same PR moves the record from `candidates.jsonl` to `formulas.jsonl` (the candidates test fails while the id is in both places or in `IMPLEMENTED`). The file starts empty.

**Why.** Reusing the modules keeps one intake, one OCR path, one backend client with its key rules (no redirects, a key over plain http only to loopback) and one wording test for both tools. Keeping formulas a separate command set keeps the ncfacts schema and its adapter untouched. A separate candidates file keeps `IMPLEMENTED` and `formulas.jsonl` equal, so every published record stays an oracle with code behind it, while a checked record still has a reviewed home.

**Dropped.** A `formulas` subcommand inside ncfacts-extract (mixes two record formats in one adapter); a `status` field in `formulas.jsonl` (would break the equality test that the formula checks, the web page and the Discord bot rely on); writing drafts straight to `candidates.jsonl` (an unchecked model record would be one commit away from the repository); a printed-page field filled by the model (the printed page is read by the person who checks the record, as in CamCraftLabs#190).

**Cost to change.** The draft is local, so its shape can change freely. `candidates.jsonl` is checked by one test file; a later `verify` step (a second backend, as in ncfacts-extract) or a promote command can be added beside `extract` without changing the record shape.

## CamCraftLabs#187 - the recorded run: how it is made and where it goes

**Decided.** A recorded run is made with `formulas-extract record`, which runs intake, extract, verify and `audit --strict` with two backends that must be different models, and writes two files to `tools/formulas-extract/tests/golden/runs/`: `<name>.candidates.jsonl` (the records that passed every check, audited again on their own with the page text) and `<name>.run.json` (the date, the tool version, the document name, title and page count, the chosen pages, `extractor` and `verifier` as `model@backend`, the four equivalent commands with `<pdf>` and `<work>` in place of paths, and the counts of extract, verify and audit). The draft, the checked file and the page text stay in the local work folder. CI re-checks each committed run without the document: `tests/test_record.py` (`TestCommittedRuns`: no private path, URL or key in the run record; two different models; counts that agree; the audit ran with the page text; the candidates pass the audit's format, source, private and verify checks) and `cargo test -p formulas --test candidates` (`recorded_runs_are_candidate_records`). A recorded run's record may have an id that is already in `formulas.jsonl` or `IMPLEMENTED`: it is evidence of the run, not a candidate, and it moves to `candidates.jsonl` only by hand, under the rules above.

The first run was made on 2026-12-10 on the paper of `qu2001stlbased` (open access, in `data/refs/refs.jsonl`), PDF page 4, the page `scallop-ball-flat` cites: the two subsections below record it and the test guard it landed with.

**Why.** Issue step 4 asks for the commands, the model names and the counts beside a golden file. Written by the tool, they cannot drift from what ran, and they hold nothing private by construction (the same `model@backend` rule as ncfacts-extract's provenance). Re-checking in CI keeps a committed run honest after later changes to the audit or the candidates test.

**Dropped.** Committing the draft or the checked file (they hold every rejected record and are local by the rules above); a run record with the base URL (it can name a private host); a run with one model on both sides (verify refuses it unless forced; `record` has no flag to force it).

**Cost to change.** Low: the run record is read only by `check_run` and its test; new fields can be added freely.

### The first recorded run: `qu2001stlbased`, PDF page 4 (2026-12-10)

**Decided.** The first recorded run was made on 2026-12-10 with `record`, on the open-access paper of `qu2001stlbased` ("STL-based Finish Machining of Rapid Manufacturing Parts and Tools", Qu and Stucker, 2001, doi 10.26153/tsw/3322, 9 PDF pages), PDF page 4: the page states the stepover/cusp-height relation (its equations 4 to 6). The extractor was `openai/gpt-4.1-mini` on the `api` backend (OpenRouter, the operator's own key), the verifier `qwen4` on the `local` backend (an OpenAI-compatible vLLM server on the operator's own machine): two different models, as above, with the backends' environment variables as the ncfacts-extract README "Model backends" describes (the run record holds no URL and no key). One record passed every check, `stepover-distance-cusp-height`: equation (4) of the paper, the general form with the inclining angle, whose zero-angle case is the published `scallop-ball-flat` on a flat floor. For this run the worker checked the record against the page (step 1 of CamCraftLabs#187): the relation and the inverse match equation (4) and its algebra. The record stays evidence in `tests/golden/runs/`; it moves to `data/formulas/candidates.jsonl` only by hand, under the rules above. The paper's dot-product forms (equations 5 and 6) were refused by the notation guard: our notation has no dot product. The command that ran, and the counts of each step:

```sh
python -m formulas_extract record <pdf> --name qu2001stlbased --ocr never --pages 4 --ref qu2001stlbased \
    --doc "STL-based Finish Machining of Rapid Manufacturing Parts and Tools" \
    --extract-backend api --verify-backend local --out-dir tests/golden/runs
```

| step | model | counts |
|---|---|---|
| extract | `openai/gpt-4.1-mini@api` | 1 page, 1 formula, 2 rejected (the dot product's `•` is not in our notation) |
| verify | `qwen4@local` | 1 in, 1 yes, 1 out |
| audit --strict | (none: the audit is our own code) | 1 record, 0 findings, wording checked against the page text |

The run record `qu2001stlbased.run.json` holds the same command with `<pdf>` and `<work>` in place of the local paths, the four equivalent CLI commands, and the full counts.

**Why.** The direction of the two backends is the one finding of the run. The first attempt of 2026-12-10 extracted with `qwen4@local` and verified with `openai/gpt-4.1-mini@api`: both draft records were right, but the verifier answered "fixed" to both and its fixes broke the notation re-check (a relation symbol left undeclared), so both were refused, the guard doing its job on a real page. The run was then made in the other direction, as the recorded run of CamCraftLabs#6 ran both ways: `qwen4@local` answered "yes" to the `gpt-4.1-mini` records unchanged. No tool change was needed: `record` accepts any two different models, and a refused run leaves a pair `check_run` rejects, so it cannot be committed by mistake.

**Dropped.** Promoting the record to `data/formulas/candidates.jsonl` in this PR (a recorded run is evidence; promotion is by hand after the page check). Committing the failed first attempt as a run of its own (its pair holds zero records, `check_run` refuses those, and the successful rerun under the same name replaced the files).

**Cost to change.** Low: another document or page only needs its own `record` command and a table here; the run record and the two CI checks read any number of runs.

### The committed-run checks fail on a missing or empty runs folder

**Decided.** `TestCommittedRuns` (Python) and `recorded_runs_are_candidate_records` (Rust) now fail when `tools/formulas-extract/tests/golden/runs/` is missing or holds no run: the Python test asserts at least one `*.run.json` is found, the Rust test panics when the folder cannot be read and asserts at least one `*.candidates.jsonl` was checked. The review of PR #217 left this open "once the first real run lands"; this PR is that landing.

**Why.** Before the first run the two checks passed while doing nothing. A folder that could vanish silently would let CI keep reporting a clean run check while checking no run at all.

**Dropped.** A fake-backend fixture run in the folder (a real run is the better evidence, and the folder is no longer empty).

**Cost to change.** Low: two test bodies.
