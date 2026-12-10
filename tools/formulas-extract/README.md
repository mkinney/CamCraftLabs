# formulas-extract: formula records with page citations, on your own computer

`formulas-extract` reads the pages you choose from a book or paper you own (a PDF, or a scan) and writes a
**draft** of formula records: the relation in our own notation, its variables and units, where it holds,
and the PDF page it comes from. The document and its text stay on your computer. Tracking issues:
CamCraftLabs#134 (design) and CamCraftLabs#185 (design and draft step). The design is recorded in
[docs/decisions/134-formula-extract.md](../../docs/decisions/134-formula-extract.md).

It is a command set beside [`ncfacts-extract`](../ncfacts-extract/README.md) and uses that tool's `intake`,
`pdftext`, `backend` and `audit` modules: the same page text and OCR, the same model backends and
environment variables, the same 8-word copied-text test.

## Install

Python 3.10 or newer, standard library only, and `pdftotext` and `pdfinfo` (poppler-utils); the optional
OCR programs are those of ncfacts-extract. In a checkout of this repository, run from this folder with
`python -m formulas_extract ...`: the sibling `tools/ncfacts-extract` package is found automatically.
Elsewhere, install both: `pip install ./tools/ncfacts-extract ./tools/formulas-extract`.

Backends: set `NCFACTS_EXTRACT_<NAME>_BASE_URL`, `_MODEL` and, if the server needs one, `_API_KEY`, as in
the ncfacts-extract README. Only the model and backend name are written to a draft, never the URL or key.

## Use

```sh
formulas-extract intake book.pdf --name demo-book --doc "Demo Book of Shop Geometry" --ocr never
formulas-extract extract formulas-extract-work/demo-book --backend local --pages 52,56-58 \
    --citation "Author, A., Title, 2nd ed., Publisher" --isbn 9780000000000
# -> demo-book.formulas.draft.jsonl (local; never commit it)
```

- `--pages` is required: choose the pages that state the formulas. Each page is one model call.
- Give `--ref <id>` for an open-access source that is in `data/refs/refs.jsonl`, or `--citation` (and
  `--isbn`) for a closed one. The record's `source` block follows `data/formulas/formulas.jsonl`.
- `extract` also takes a PDF directly (give `--name`; intake runs first). It exits 2 and writes nothing
  when every chosen page failed.

## The draft

One JSON line per formula, with the fields of `data/formulas/formulas.jsonl`, `source.pdf_page`, and a
`draft` block (`extractor`, `date`, `verified: "no"`). A record is refused when:

- its relation or inverse is not in our notation: ASCII numbers, declared variable symbols, `+ - * / ^`,
  parentheses, `sqrt sin cos tan asin acos atan atan2 exp ln log log10 abs min max`, `pi`, one `=` per
  `;`-separated equation (no LaTeX, no Unicode symbols, no undeclared names);
- a variable has no meaning or unit, its unit is longer than 3 words, or the relation does not use it;
- any kept field (id, name, relation, inverse, `valid`, a property, a symbol, meaning or unit) repeats 8
  or more words of the page in order, or has a clean-room or private-data finding. Words split at `-`
  and `_`, so an id or symbol that spells out page words counts too.

Fields the model adds beyond these are dropped, so no quote or page text reaches the draft.

## From draft to the repository

1. Check each record against its page; add the printed page to the citation if you have it.
2. Remove the `draft` block.
3. If `crates/formulas` implements the formula, add the record to `data/formulas/formulas.jsonl` and its id
   to `formulas::IMPLEMENTED` in the same PR. Otherwise add it to `data/formulas/candidates.jsonl`;
   `crates/formulas/tests/candidates.rs` checks it.

## Tests

```sh
cd tools/formulas-extract && python -m unittest discover -s tests -t .
```

The tests write a synthetic two-page book (our own text) and run `extract` against a fake
OpenAI-compatible server. `tests/golden/demo-book.draft.jsonl` is the expected draft, produced from an
intake folder and from the PDF (with poppler). Other tests show that the draft never holds page text,
even when the model echoes the page, and that the five published records are in our notation.
