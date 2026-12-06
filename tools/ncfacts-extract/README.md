# ncfacts-extract: control manuals into ncfacts, on your own computer

`ncfacts-extract` reads a control manual you own (a PDF, or a scan) and writes **facts** about the control: what a
G-code, an address word, a parameter or an alarm does, each with the page it comes from. The manual and its
text stay on your computer. You keep the facts private, or you contribute them (never the manual) through a
pull request. Tracking issue: CamCraftLabs#6.

Status: part 1 (pipeline and CLI). The output record is an interim format written by one module,
`ncfacts_extract/adapter.py`; a later PR points that module at the `ncfacts` schema of CamCraftLabs#2.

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
ncfacts-extract verify demo-1-mill.facts.jsonl --work ncfacts-extract-work/demo-1-mill --backend api           # -> demo-1-mill.verified.jsonl
ncfacts-extract audit demo-1-mill.verified.jsonl --work ncfacts-extract-work/demo-1-mill --strict --pass-out demo-1-mill.jsonl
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

## Tests

```sh
cd tools/ncfacts-extract && python -m unittest discover -s tests -t .
```

The tests write a two-page synthetic manual (an invented control) and use fake backends, including a fake
OpenAI-compatible HTTP server. No real manual is used or needed.

## Provenance

Ported, after a privacy audit, from the maintainer's private extraction pipeline (intake, scan split,
extraction, verification). Removed in the port: local paths and tool locations, host hand-off, collection and
sharing labels, document-classification internals, a household scan sorter, hard-coded model servers and
browser hooks. The prompts were written fresh for this repository.
