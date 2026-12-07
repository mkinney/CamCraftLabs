# ncfacts-extract: control manuals into ncfacts, on your own computer

`ncfacts-extract` reads a control manual you own (a PDF, or a scan) and writes **facts** about the control: what a
G-code, an address word, a parameter or an alarm does, each with the page it comes from. The manual and its
text stay on your computer. You keep the facts private, or you contribute them (never the manual) through a
pull request. Tracking issue: CamCraftLabs#6.

Status: part 2 (CamCraftLabs#6). The output of `verify` is `ncfacts` v0 (the schema of CamCraftLabs#2,
`schema/ncfacts-v0.schema.json`): it loads in `crates/ncfacts` and merges with `data/ncfacts`. The output of
`extract` is a local draft between the two steps; only verified facts leave the pipeline.

## Contributor rules: facts only, never pages

| May be published | Must never be published |
|---|---|
| Facts in **your own words**: subject, relation, short value, short note | The manual, any part of it, or a scan of it |
| The citation: document name or number, edition, PDF page | Page text, page images, or OCR output |
| Which model extracted and which model verified | Sentences or long phrases copied from a page (8 or more words in a row) |
| | Probing macro code (for example vendor probing packages) |
| | Behaviour of other vendors' CAM post processors, or anything taken from their posts or output |
| | Local paths, host names, addresses, e-mail addresses, API keys |

`ncfacts-extract audit` checks the last four rows. It cannot check where your manual came from: only use manuals you
are allowed to read, and only contribute facts, as in the [AGENTS.md](../../AGENTS.md) clean-room rules.

The work folder (`ncfacts-extract-work/` by default) holds page text (`pages/` with the page layout, `raw/` in reading
order for the audit). It is in `.gitignore`; never commit it.

## Install

Python 3.10 or newer, standard library only. External programs, called as separate processes:

| Program | Needed for | Required |
|---|---|---|
| `pdftotext`, `pdfinfo` (poppler-utils) | page text, page count | yes |
| `ocrmypdf` | OCR of scanned manuals | optional (preferred for scans) |
| `tesseract`, `pdftoppm` | OCR page by page when `ocrmypdf` is missing | optional |
| `qpdf` | `--split N`: OCR a large scan in parts | optional |

Run from this folder with `python -m ncfacts_extract ...`, or install the `ncfacts-extract` command with `pip install ./tools/ncfacts-extract`.

## Model backends

Any server that speaks the OpenAI-compatible `/chat/completions` API: a hosted API with your own key, or a
local server (free and private). A backend has a name you choose; ncfacts-extract reads three environment variables:

```sh
export NCFACTS_EXTRACT_LOCAL_BASE_URL=http://127.0.0.1:8080/v1   # your local server's /v1 URL
export NCFACTS_EXTRACT_LOCAL_MODEL=<model name the server knows>
export NCFACTS_EXTRACT_API_BASE_URL=<hosted API /v1 URL>
export NCFACTS_EXTRACT_API_MODEL=<model name>
export NCFACTS_EXTRACT_API_API_KEY=<your key>                   # read from the environment only, never written
```

Optional: `NCFACTS_EXTRACT_<NAME>_JSON_MODE=1` asks the server for JSON output; `NCFACTS_EXTRACT_TIMEOUT` (seconds, default 600).
Only the model name and the backend name are recorded in a fact, never the URL or the key. The key goes only
to the host in the base URL: ncfacts-extract refuses HTTP redirects (set the final URL as the base URL), and it sends a key
over plain `http://` only to a loopback address (`127.0.0.1`, `::1`, `localhost`); use `https://` otherwise.

## Use

```sh
ncfacts-extract intake manual.pdf --control demo-1-mill --doc "DEMO-1 Programming" --edition 3   # page text (+ OCR)
ncfacts-extract extract ncfacts-extract-work/demo-1-mill --backend local --pages 40-180                        # -> demo-1-mill.facts.jsonl
ncfacts-extract verify demo-1-mill.facts.jsonl --work ncfacts-extract-work/demo-1-mill --backend api           # -> demo-1-mill.jsonl (ncfacts v0)
ncfacts-extract audit demo-1-mill.jsonl --work ncfacts-extract-work/demo-1-mill --strict --pass-out clean.jsonl
```

- `extract` also takes a PDF directly (intake runs first). Each page is one model call; give `--pages` for
  the reference chapters (codes, words, cycles, compensation, parameters) and skip safety and operation chapters.
- `verify` sends each page's facts with that page and its neighbours to a **second** backend. It refuses the
  extractor's own model unless you pass `--allow-same-model` (the facts are then marked). Only facts that pass
  leave with `verified` = `yes` or `fixed`.
- `audit` prints one JSON line per finding and exits 1 when there is any. Without `--work` the wording check
  cannot run; `--strict` makes that a failure too. The wording check folds PDF text forms first (ligatures,
  curly quotes, soft and line-break hyphens, Unicode compatibility forms) and reads both the layout text and
  the reading-order text, so a sentence cut up by a second column is still found.
- `extract` exits 2 and writes nothing when every page failed; `verify` does the same when nothing passed and some facts could not be checked.

## Output: ncfacts v0 and drafts

`extract` writes a **draft** (`*.facts.jsonl`): the unverified facts, the extractor and the dates. A draft is a
local working file; it is not ncfacts and must not be committed or shared.

`verify` checks each draft fact against its page with a second backend and writes **ncfacts v0**: one JSON line
per verified fact, exactly the fields of `schema/ncfacts-v0.schema.json`, sorted and deduplicated as
`docs/ncfacts.md` asks. The default name is `<control>.jsonl`, the name `crates/ncfacts` loads and
`ncfacts merge` wants. v0 has one trust level (`verified: yes`) and records the extractor; the verifier and the
verdicts stay in the draft. Commit `<control>.jsonl` next to `data/ncfacts/` only after `audit` is clean:

```sh
cargo run -p ncfacts -- merge data/ncfacts/<control>.jsonl <control>.jsonl   # matched, added, disagreements
```

## Tests

```sh
cd tools/ncfacts-extract && python -m unittest discover -s tests -t .
```

The tests write a two-page synthetic manual (an invented control) and use fake backends, including a fake
OpenAI-compatible HTTP server. No real manual is used or needed. `tests/golden/` holds ncfacts v0 files the
adapter wrote: `demo-1.jsonl` is regenerated byte-identically by `tests/test_adapter.py`, and `grbl.jsonl` is
the verified, audited output of the recorded run below; `crates/ncfacts/tests/extract_bridge.rs` loads both
with the Rust loader and merges the grbl one with the committed data. CI also runs `tests/e2e_to_loader.py`
(a live CLI run against a fake server) and loads its output with the same Rust test.

## A recorded run on a public manual

The public GRBL v1.1 wiki (github.com/gnea/grbl) is the source of the committed `data/ncfacts/grbl.jsonl`.
`demo/wiki_pdf.py` renders wiki pages to a local PDF so the whole pipeline can run on it; the wiki text stays
on your computer. The recorded run of 2026-12-07 (commands, model names and counts are in
`docs/decisions/6-ncfacts-extract-part2.md`):

```sh
git clone --depth 1 https://github.com/gnea/grbl.wiki.git
python3 demo/wiki_pdf.py grbl.wiki --pages Grbl-v1.1-Commands.md Grbl-v1.1-Configuration.md --out grbl-wiki.pdf
python3 -m ncfacts_extract intake grbl-wiki.pdf --control grbl \
    --doc "Grbl v1.1 wiki (github.com/gnea/grbl)" --edition v1.1 --ocr never --work work
python3 -m ncfacts_extract extract work --backend local --out grbl.facts.jsonl   # local model: 383 facts
python3 -m ncfacts_extract verify grbl.facts.jsonl --work work --backend api    # API model checks: 358 pass
python3 -m ncfacts_extract audit grbl.jsonl --work work --strict --pass-out grbl-clean.jsonl   # 351 clean
mkdir -p run-out && cp grbl-clean.jsonl run-out/grbl.jsonl   # the loader wants the control's name
cargo run -p ncfacts -- merge data/ncfacts/grbl.jsonl run-out/grbl.jsonl   # 32 disagreements to decide
```

Run B reverses the backends (the API model extracts, the local one verifies): the same commands with
`--backend api` on extract and `--backend local --out grbl-api.jsonl` on verify (the `--out` keeps run B
from overwriting run A's `grbl.jsonl`, the default name for the control). The audited output of run A is
the CI fixture `tests/golden/grbl.jsonl`.

## Provenance

Ported, after a privacy audit, from the maintainer's private extraction pipeline (intake, scan split,
extraction, verification). Removed in the port: local paths and tool locations, host hand-off, collection and
sharing labels, document-classification internals, a household scan sorter, hard-coded model servers and
browser hooks. The prompts were written fresh for this repository.
