# References and formula facts

Two data files from CamCraftLabs#20, part 1:

- [`data/refs/refs.jsonl`](../data/refs/refs.jsonl): open-access publications on CAM, toolpaths, machining and NC, one citation for each line. A citation is a fact: authors, title, year, identifier, publisher and a landing page. No text of any document is here.
- [`data/formulas/formulas.jsonl`](../data/formulas/formulas.jsonl): five published machining formulas in our own notation, each with its variables, units, valid range, properties, source and page, and the CamCraft functions it can check. [`crates/formulas`](../crates/formulas) implements them; [`harness/`](../harness) checks CamCraft's own functions against them ([results](../harness/camcraft-oracle/results.md)).

The candidates come from one contributor's own library (the "bring your own library" of CamCraftLabs#20). The documents, their file paths and the catalogue fields stay with that contributor; only the citations below are published.

## Reference fields

| Field | Meaning |
|---|---|
| `id` | Key: first author's family name, year, first word of the title (`kramer2000nist`) |
| `authors` | `Family, Given`, in the order of the publisher's metadata (empty when the metadata has none) |
| `title`, `year`, `type` | From the DOI or arXiv metadata. `type` is `article`, `preprint` or `report` |
| `doi`, `arxiv` | At least one. Both are checked at doi.org or the arXiv API |
| `publisher` | From the metadata (`arXiv` for arXiv-only records) |
| `url` | Only `https://doi.org/<doi>`, else `https://arxiv.org/abs/<id>` |
| `topics` | Our topic tags (toolpath kind, feeds and speeds, geometry, G-code, simulation, ...) |
| `used_by` | CamCraft files whose provenance comment cites the publication (CamCraft `main` at `be2be51`) |

## Inclusion rules

A publication is in `refs.jsonl` only when all of these hold:

1. **Open access, plainly.** The inventory marks it open access (an arXiv preprint, an open-access journal or proceedings, an institutional or thesis repository, or a US government publication). "Probably open" (an open-access statement seen on page 1 only), author copies of closed papers, free vendor literature and commercial books are left out.
2. **Not flagged.** Out: everything under clean-room paths; anything related to Autodesk, Fusion or HSMWorks, including copies with an Autodesk copyright and rebranded or course copies of the same text; documents of other CAM vendors; Renishaw material; a thesis whose title names commercial CAM strategies; a privately shared paper; off-topic drawings; military manuals beyond machining. One arXiv paper whose name only contains the word "Fusion" is also left out, as a precaution.
3. **Confirmed.** It has a DOI or an arXiv id, and the title is confirmed against public metadata (doi.org content negotiation, or the arXiv API; metadata only, one request a second). Confirmed means: the metadata title matches the inventory title, or, where the inventory title was a placeholder or garbled, the metadata's authors, year and subject agree with the inventory. The title written is always the metadata's (garbled titles fixed this way). An identifier that resolves to a different work (a cited reference, an erratum, a DOI shared by two documents) is dropped.

## Counts

| Step | Count |
|---|---:|
| Publications in the inventory | 653 |
| Plainly open access | 321 |
| ... flagged | 2 |
| ... military training manuals (none has a DOI or arXiv id; those beyond machining are out in any case) | 13 |
| ... no DOI or arXiv id, so not confirmable this way | 192 |
| Candidates with an identifier | 114 |
| ... dropped at verification (wrong work, duplicate, no metadata, truncated DOI) | 9 |
| ... added: a formula source whose DOI a DataCite title search found | 1 |
| **In `refs.jsonl`** | **106** |

By type: 53 articles, 49 preprints, 4 NIST reports. 60 have a DOI and 46 an arXiv id only. Years 1994-2026. One record (NISTIR 6556, the RS274/NGC interpreter) is cited by CamCraft today, from 41 files.

Most of the 192 without an identifier are US government reports and curricula (DTIC, ERIC), public-domain scans, theses and repository copies. They can come in later when the import tool can confirm them from other public catalogues.

## Formula facts

The five formulas are scallop (cusp) height of a ball-end cutter, engagement angle, mean chip thickness, chord error (sagitta), and spindle speed with table feed. Only the scallop source is open access and in `refs.jsonl`; the other four cite closed books (citation only: `ref` is null, `open_access` is false, and the record says so). Pages are PDF page numbers of the copy that was read, not printed folios.
