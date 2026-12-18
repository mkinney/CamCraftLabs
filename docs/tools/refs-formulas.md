# refs and formulas

[All tools](../../README.md#utilities)

[`data/refs/refs.jsonl`](../../data/refs/refs.jsonl) holds 106 open-access references (citations only). [`data/formulas/formulas.jsonl`](../../data/formulas/formulas.jsonl) holds 5 published machining formulas with variables, units, range and source. The crate `formulas` implements them (`cargo test -p formulas`). The harness [`harness/camcraft-oracle`](../../harness/camcraft-oracle) checks CamCraft's own functions against them: 4 of 5 formulas agree, and the scallop stepover differs ([results](../../harness/camcraft-oracle/results.md)). Run it with `harness/run.sh` (it clones CamCraft main read-only). The crate `refs` (`cargo build --release -p refs`) imports and exports your own references:

```sh
target/release/refs import-bib mine.bib > mine.jsonl     # BibTeX to refs; entries with no DOI, arXiv id or ISBN are named and skipped (exit 1)
target/release/refs import-ris mine.ris > mine.jsonl     # RIS to refs; records with no DOI, arXiv id or ISBN are named and skipped (exit 1)
target/release/refs import-csl mine.csl.json > mine.jsonl # CSL-JSON to refs; items with no public citation are named and skipped (exit 1)
target/release/refs import-pdf papers/ > mine.jsonl      # a folder of PDFs to refs; metadata only; files left out are named (exit 1)
target/release/refs export-bib data/refs/refs.jsonl      # refs to BibTeX
target/release/refs export-csl data/refs/refs.jsonl      # refs to CSL-JSON
target/release/refs merge a.jsonl b.jsonl > merged.jsonl # by DOI, arXiv id or ISBN; keeps all claims, prints DISAGREE lines (exit 1)
target/release/refs audit data/refs/refs.jsonl           # clean room, private data, citations, copied text (exit 1 on a finding)
```

Use your own library with [docs/bring-your-own-library.md](../bring-your-own-library.md). Fields and rules: [docs/refs.md](../refs.md). Formula extraction with page citations: [tools/formulas-extract](../../tools/formulas-extract/README.md) writes a local draft, has a second model verify it and audits the result; checked records that `crates/formulas` does not implement go to `data/formulas/candidates.jsonl` (CamCraftLabs#134).

The [cutting-data scope](../cutting-data-scope.md) proposes the sourced milling
model for CamCraftLabs#662, piece 6. It contains no verified cutting ranges yet.
