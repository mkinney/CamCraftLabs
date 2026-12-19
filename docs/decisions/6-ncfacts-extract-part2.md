---
issue: 6
summary: "ncfacts-extract part 2: `verify` writes ncfacts v0 (extract's output stays a local draft), a recorded run on the public GRBL v1.1 wiki with a local and an API backend, the run merged with the committed grbl data as a CI fixture, and the live CLI output loaded by the Rust loader in CI"
---

## CamCraftLabs#6 - ncfacts-extract part 2: ncfacts v0 output and a recorded run on a public manual

`tools/ncfacts-extract` now ends in `ncfacts` v0: the file `verify` writes is the schema of CamCraftLabs#2, it
loads in `crates/ncfacts`, and `ncfacts merge` takes it next to the committed `data/ncfacts`. The audit of
2026-12-07 (issue #6) listed what part 1 left; this file records the choices that closed it.

### verify writes ncfacts v0; extract's output stays a local draft

**Decided.** The adapter (`ncfacts_extract/adapter.py`) owns two records. The shareable one is ncfacts v0:
one line per fact with exactly the fields of `schema/ncfacts-v0.schema.json`, `verified: "yes"` only (a fact
verify marked `fixed` passed the checker too, so it folds into `yes`), sorted and deduplicated by the
docs/ncfacts.md order, written with a trailing newline and no blank lines - the form `crates/ncfacts` loads.
The local one is a draft (`ncfacts-extract-draft-1`, replacing the part 1 interim tag): it keeps the
unverified facts, the verifier and the verify extras, and it never leaves the computer. `extract` writes the
draft (`*.facts.jsonl`); `verify` reads either record and writes v0, default name `<control>.jsonl` - the name
the loader and the merge want; `audit` checks either record and `--pass-out` writes v0.

**Why.** The audit of #6 found the output was not loadable: the interim record carried `format`, nested
`source` and `provenance` objects that `crates/ncfacts` rejects, and no test connected the two. v0 has one
trust level and no verifier field, so an unverified fact cannot be written as v0 honestly; the draft keeps the
pipeline's two-step shape (extract, then a second model checks) without inventing a v0 field for it.

**Dropped.** Writing v0 straight from `extract` (it would have to claim `verified: "yes"` before any check).
A `verifier` or `method` field in v0 (the schema is CamCraftLabs#2's; the trust levels and citation fields
are #91's v1). Keeping the interim tag on the final file (two shareable formats would merge badly).

**Cost to change.** Low: one module plus its tests. When v1 widens `verified`, `to_record` maps again and the
draft keeps whatever the extra levels need. The same-model mark (`verified_by_same_model`) lives in the draft
only; v0 does not carry it, so a same-model verified file should not be presented as independently checked
(the draft and the review of a fact PR show both names).

### The recorded run: the public GRBL v1.1 wiki, a local backend and an API backend

**Decided.** The manual is two pages of the public GRBL v1.1 wiki (github.com/gnea/grbl),
`Grbl-v1.1-Commands.md` and `Grbl-v1.1-Configuration.md`, rendered to a 15-page PDF by `demo/wiki_pdf.py`
(809 wrapped text lines; the run prints the PDF page -> wiki page and line mapping, e.g. PDF page 1 =
Commands lines 1-56). Run A: `extract` with the local backend (model `qwen4`, an OpenAI-compatible vLLM
server on the operator's own machine), `verify` with the API backend (model `openai/gpt-4.1-mini` on
OpenRouter, the operator's own key), then `audit --strict`. Run B reverses the two: `extract` with the API
backend, `verify` with the local one, so each run verifies with a different model from the one that
extracted, as step 3 of #6 asks. Results, 2026-12-07:

| run | extract | verify | audit --strict |
|---|---|---|---|
| A | `qwen4@local`: 383 facts from 15 pages, 0 rejected | `openai/gpt-4.1-mini@api`: 361 yes, 21 fixed, 1 drop, 37 too close (reworded or dropped), 25 not passed -> 358 out | 7 wording findings (8+ words copied from a page), 351 passed; `--pass-out` kept the 351 |
| B | `openai/gpt-4.1-mini@api`: 241 facts from 15 pages, 1 rejected (object longer than 12 words) | `qwen4@local`: 231 yes, 10 fixed, 6 not passed, 2 too close (reworded or dropped) -> 235 out | 2 wording findings, 233 passed; `--pass-out` kept the 233 |

The wording findings (7 in run A, 2 in run B) are the audit doing its job: the verify pass's own
`too_close` check missed them, and `--pass-out` is the sanctioned way to keep only the facts that passed
every check. The 351 clean facts are
committed as `tools/ncfacts-extract/tests/golden/grbl.jsonl` (below). The commands, in order, from the tool
folder with the two backends' environment variables set (README "Model backends"):

Run B's `verify` needs `--out grbl-api.jsonl`: without it the default name is the control's
`grbl.jsonl`, the same file run A wrote, and the second run would overwrite the first.

```sh
git clone --depth 1 https://github.com/gnea/grbl.wiki.git        # the public wiki, on your computer
python3 demo/wiki_pdf.py grbl.wiki --pages Grbl-v1.1-Commands.md Grbl-v1.1-Configuration.md --out grbl-wiki.pdf
python3 -m ncfacts_extract intake grbl-wiki.pdf --control grbl \
    --doc "Grbl v1.1 wiki (github.com/gnea/grbl)" --edition v1.1 --ocr never --work work
python3 -m ncfacts_extract extract work --backend local --out grbl.facts.jsonl        # run A: local model
python3 -m ncfacts_extract verify grbl.facts.jsonl --work work --backend api          # -> grbl.jsonl (v0)
python3 -m ncfacts_extract audit grbl.jsonl --work work --strict --pass-out grbl-clean.jsonl
python3 -m ncfacts_extract extract work --backend api --out grbl-api.facts.jsonl      # run B: API model
python3 -m ncfacts_extract verify grbl-api.facts.jsonl --work work --backend local --out grbl-api.jsonl   # (v0)
python3 -m ncfacts_extract audit grbl-api.jsonl --work work --strict --pass-out grbl-api-clean.jsonl
```

**Why.** The wiki is the source of the committed `data/ncfacts/grbl.jsonl`, so a fresh run on it overlaps the
committed facts by key and the merge shows real matched keys and disagreements instead of a synthetic pair.
Two pages of wiki are a small manual: 15 PDF pages, one model call each, minutes and cents on both backends.
The local backend proves the free/private path end to end; the API backend proves the hosted path with a
real key, a real https endpoint and a model family different from the local one.

**Dropped.** The LinuxCNC 2.9 documentation: it is published as HTML only, and the committed linuxcnc facts
cite a PDF edition whose page numbers cannot be reproduced from it, so citations would not line up. The whole
wiki (15 pages are enough to exercise every step, and the issue asks for a small manual). A CI run against
the real wiki with real models: CI has no keys or models, so the CI end-to-end runs the same commands against
the fake server and the synthetic manual (below); the recorded run above is the real one.

**Cost to change.** Low. Another wiki or manual only needs its pages rendered to PDF (or its own PDF); the
commands do not change. New models appear in the table and in each fact's `extractor` (`model@backend`).

### The merge with the committed grbl data is a CI fixture

**Decided.** `tools/ncfacts-extract/tests/golden/` holds two ncfacts v0 files the pipeline wrote:
`demo-1.jsonl`, four fixed demo facts that `tests/test_adapter.py` regenerates byte-identically, and
`grbl.jsonl`, the 351 audited facts of run A. `crates/ncfacts/tests/extract_bridge.rs` loads both with the
Rust loader and merges the grbl one with the committed `data/ncfacts/grbl.jsonl`, asserting the union size,
that the run shares keys with the committed data, and that at least one disagreement survives. The recorded
merge, 2026-12-07: A (committed) 235 claims, B (run A) 351 claims, merged 586; 0 claims identical in both,
4 keys with the same objects; 303 claims on keys only the run holds, 6 claims adding a source or page to a
known key; 191 claims only in the committed data; 32 disagreements, all kept for a person to decide - for
example `$11` / `note`: the committed data says "higher values corner faster; lower values slow cornering",
the run says "larger values corner faster, risk lost steps", and the modal-group names differ only in case
("Motion Mode" vs "motion mode"). CI: the `ncfacts-extract` job runs the unit tests, then
`tests/e2e_to_loader.py` - a live CLI run (extract, verify, audit --strict) against a fake OpenAI-compatible
server on the synthetic manual - writes `demo-1.jsonl`, and the Rust loader test loads that file too
(`NCFRACTS_EXTRACT_E2E_FILE`).

**Why.** The audit of #6 asked for a test that connects the pipeline and the loader, and a merge demo next to
the committed data. The golden files make both reproducible in CI without keys, models or a manual: the
adapter's bytes are the fixture's bytes, and the merge numbers are pinned by the committed inputs.

**Dropped.** Running Python from the Rust test (the Rust job would need poppler and the tool on its path);
committing the run's draft or the seven wording-flagged facts (a draft is not ncfacts, and a flagged fact is
not shareable until reworded); pinning the merge counts in the test beyond the union identity (the fixture
and the committed data can both grow; the identity `merged = A + B - matched_claims` holds either way, and
the disagreement assertion is what the audit asked to see).

**Cost to change.** Low. A new run replaces `grbl.jsonl` (regenerate with the commands above, re-copy the
pass-out file); the test checks the properties, not the counts. `demo-1.jsonl` regenerates with
`python3 tests/test_adapter.py --write-golden`.
