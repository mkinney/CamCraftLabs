# Bring your own library

CamCraftLabs keeps citations and facts, not documents. You can keep papers, books, standards, handbooks and control manuals on your own computer, turn their metadata into the shared data formats, and contribute only the result through a pull request.

## Keep the documents local

Build `refs` from a clone of this repository:

```sh
cargo build --release -p refs
```

`ncfacts-extract` is the Python tool under `tools/ncfacts-extract`; run it from that folder with `python3 -m ncfacts_extract`, or install it with your usual Python tooling.

Point them at a folder outside the clone, for example `~/library/machining/`. The `refs` commands read BibTeX, RIS, CSL-JSON or PDF files and write refs JSONL to stdout. Redirect that output to a file in your own folder:

```sh
target/release/refs import-bib ~/library/machining/papers.bib > ~/library/machining/papers.jsonl
target/release/refs import-ris ~/library/machining/standards.ris > ~/library/machining/standards.jsonl
target/release/refs import-csl ~/library/machining/export.csl.json > ~/library/machining/export.jsonl
target/release/refs import-pdf ~/library/machining/papers/ > ~/library/machining/papers-from-pdf.jsonl
```

The PDF reader takes metadata only: title, authors, date, DOI, arXiv id or ISBN. It does not upload anything and does not write beside the PDF. A file that cannot be read, or that has no public citation, is named on stderr and left out; the exit code is 1 so a script can notice.

Control facts about a machine or control go through `ncfacts-extract`; the format and the contribution rules are in [ncfacts-contributing.md](ncfacts-contributing.md).

## Review before you contribute

Merge your sets when they overlap. The merge key is the DOI, else the arXiv id, else the ISBN; disagreeing claims are both kept and named:

```sh
target/release/refs merge ~/library/machining/papers.jsonl ~/library/machining/standards.jsonl > ~/library/machining/merged.jsonl
target/release/refs audit ~/library/machining/merged.jsonl
```

The audit checks clean room, private data, the record format, a public citation for every record, and wording that looks like copied document text rather than metadata. Fix every finding before opening a pull request. Do not put document text, a home directory path, a hostname, a key or a private project name in the data.

You can also export the shared data back to the formats your reference manager uses:

```sh
target/release/refs export-bib data/refs/refs.jsonl > ~/library/shared.bib
target/release/refs export-csl data/refs/refs.jsonl > ~/library/shared.csl.json
```

## Contribute the data, not the library

1. Copy the records you want to share into `data/refs/refs.jsonl`, keeping the field order and one JSON object per line.
2. Add or update `topics` and `used_by` only when they name public CamCraftLabs or CamCraft material.
3. Run the checks that CI runs:

   ```sh
   cargo fmt --all --check
   cargo clippy --all-targets -- -D warnings
   cargo test --all
   for file in data/refs/*.jsonl; do cargo run -q -p refs -- audit "$file"; done
   ```

4. Open a pull request. CI runs the same audit over every refs file. A reviewer who did not write the change reviews it; the data stays reviewable as text.

The published set holds open-access publications only. A closed book, a vendor document or a manual can stay in your local library and still be cited as metadata; whether its citation belongs in the shared file is a question for the pull request, not for the import tool.

Formula extraction with page citations is a separate tool, [`tools/formulas-extract`](../tools/formulas-extract/README.md) (CamCraftLabs#134, design in [docs/decisions/134-formula-extract.md](decisions/134-formula-extract.md)). Its `extract` command writes a local draft of formula records from the pages you choose, `verify` has a second model check each record against its page, and `audit` fails copied words, a missing page, a closed source without the citation-only note and private paths ([docs/decisions/186-formula-verify-audit.md](decisions/186-formula-verify-audit.md)). Check each record that passed against its page yourself, and add it to `data/formulas/candidates.jsonl` (or to `data/formulas/formulas.jsonl` in the same PR that implements it in `crates/formulas`). You can still write a record by hand, in our own notation, and let the formula tests check it.
