# References and formula facts

Two data files from CamCraftLabs#20 and its follow-up CamCraftLabs#94:

- [`data/refs/refs.jsonl`](../data/refs/refs.jsonl): open-access publications on CAM, toolpaths, machining and NC, one citation for each line. A citation is a fact: authors, title, year, identifier, publisher and a landing page. No text of any document is here.
- [`data/formulas/formulas.jsonl`](../data/formulas/formulas.jsonl): five published machining formulas in our own notation, each with its variables, units, valid range, properties, source and page, and the CamCraft functions it can check. [`crates/formulas`](../crates/formulas) implements them; [`harness/`](../harness) checks CamCraft's own functions against them ([results](../harness/camcraft-oracle/results.md)).

Only citations are published: no document, file path or catalogue field.

## Reference fields

| Field | Meaning |
|---|---|
| `id` | Key: first author's family name, year, first word of the title (`kramer2000nist`). When the metadata lists no authors, the first word of the title is used in place of the family name, then the year, then the next word of the title (`test2014results`) |
| `authors` | `Family, Given`, in the order of the publisher's metadata (empty when the metadata has none) |
| `title`, `year`, `type` | From the source metadata. `type` is `article`, `preprint`, `report`, `book`, `proceedings` or `thesis` |
| `doi`, `arxiv`, `isbn` | A record needs at least one. DOI and arXiv records are checked at doi.org or the arXiv API; an ISBN carries a book |
| `publisher` | From the metadata (`arXiv` for arXiv-only records) |
| `url` | Only `https://doi.org/<doi>`, else `https://arxiv.org/abs/<id>` |
| `topics` | Our topic tags (toolpath kind, feeds and speeds, geometry, G-code, simulation, ...) |
| `used_by` | CamCraft files whose provenance comment cites the publication (CamCraft `main` at `be2be51`) |

## Inclusion rules

A publication is in `refs.jsonl` only when all of these hold:

1. **Open access.** It is an arXiv preprint, an open-access journal or proceedings paper, a repository copy, or a US government publication. Author copies of closed papers, free vendor literature and commercial books are not included.
2. **Clean room.** Nothing from the vendor sources that AGENTS.md rules out (Autodesk, Fusion and HSMWorks material, Renishaw material, other CAM vendors' documents), and nothing whose subject is outside machining and NC.
3. **Confirmable.** It has a DOI or an arXiv id, and the title is confirmed against public metadata (doi.org content negotiation or the arXiv API; metadata only, one request a second). An identifier that resolves to a different work (a cited reference, an erratum, a DOI shared by two documents) is not used.

The title written is the metadata's, with obvious typos in the metadata corrected. Corrections made:

- `kramer2000nist`: the metadata reads "RS274**NGS**"; written as "RS274**NGC**", the name of the interpreter.

## Counts of the published set

106 records: 53 articles, 49 preprints, 4 NIST reports. 60 have a DOI and 46 an arXiv id only. Years 1994-2026. One record (NISTIR 6556, the RS274/NGC interpreter) is cited by CamCraft today, from 41 files.

## Formula facts

The five formulas are scallop (cusp) height of a ball-end cutter, engagement angle, mean chip thickness, chord error (sagitta), and spindle speed with table feed. Only the scallop source is open access and in `refs.jsonl`; the other four cite closed books (citation only: `ref` is null, `open_access` is false, and the record says so). `pdf_page` is the PDF page number of the copy that was read, not the printed folio.

A closed book that is in the owner's library has an entry in `source.books` (CamCraftLabs#190): `author` (as the citation names the work), `title`, `edition`, `volume`, `page` (the printed page), `pdf_page` and `shows` (what the page shows, in our own words). The citation of that work gives `p. <page> (pdf page <pdf_page>): <shows>`, and a formula-check finding names the printed page. Smith (`chord-sagitta`, one-volume 1993 edition, p. 295) and Fitzpatrick (`spindle-speed-feed`, 3rd ed., p. 769) have entries; the test `smith_and_fitzpatrick_carry_edition_volume_and_printed_page` keeps them complete.

## Tool: `refs` (part 2)

`crates/refs` reads and writes these files: `refs import-bib`, `refs export-bib` and `refs merge` (usage in the [refs and formulas guide](tools/refs-formulas.md), decisions in [20-refs-tool.md](decisions/20-refs-tool.md)). The merge key is the DOI, else the arXiv id, else the ISBN, in lower case. Two records with one key must agree on title (letters and digits), year, the family names of the authors, type and publisher, and on arXiv id, ISBN and edition when both have one; if they do not, both stay and the difference is printed. A missing arXiv id, ISBN or edition is filled in from the later record. `isbn` and `edition` are optional fields for books.

## Tool: `refs` (CamCraftLabs#94): RIS and CSL-JSON

`refs import-ris <file.ris>` reads the two-character RIS tags: `AU` authors, `T1` title, `PY` or `Y1` year, `DO` DOI, `SN` ISBN, `PB`, `JO` or `T2` publisher, `ET` edition and `KW` topics. `TY` selects the record type; an unknown type is named and skipped. An arXiv id can come from a `UR` landing page. A CSL-JSON array or single item is read by `refs import-csl <file.json>`; `refs export-csl <refs.jsonl>` writes a CSL-JSON array. CSL-JSON `archive`/`archive_location` carries an arXiv id, a preprint is a `report` with `status: prepublished`, and `keyword` carries topics.

Both readers keep the record rules above: a title, a year, a publisher and a DOI, arXiv id or ISBN are needed; the url is only the landing page of the key. CSL-JSON has no field for the Labs-internal `used_by` list, so export does not write it. The readers and the writer are dependency-free and follow the public RIS tag format and the Citation Styles Language JSON schema; decisions are in [94-ris-csl-json-and-guide.md](decisions/94-ris-csl-json-and-guide.md). Use them with your own library as [bring-your-own-library.md](bring-your-own-library.md) describes.

## Tool: `refs` (part 3): PDF import and the data audit

`refs import-pdf <folder>` reads every `*.pdf` file of a folder, in file-name order, and writes one record per file (usage in the [refs and formulas guide](tools/refs-formulas.md), decisions in [20-pdf-import-and-audit.md](decisions/20-pdf-import-and-audit.md)). Fields come from the document's own metadata first: the XMP packet, the information dictionary (title, authors, dates). The identifiers are scanned in that metadata and in the text of the first and last pages, and the title falls back to the first plausible line of that page text when the metadata has none. The year prefers a publication date (`dc:date`, then the prism dates); a year taken only from the file's own date is kept and named on stderr with a note, because the file date is not the publication date. The type follows the identifier: an ISBN makes a `book`, an arXiv id a `preprint`, else an `article`; an arXiv-only record gets the publisher `arXiv`. A file is left out and named on stderr with the reason when it cannot be read, has no title, no year in its metadata, no public citation or no publisher, and the exit code is 1 when any file is left out. The page text is read for the identifiers and the title fallback only; no other document text enters a record.

`refs audit <file>` checks a refs JSONL file, the same rules the inclusion rules above state, as a program:

1. **Clean room.** No vendor CAM product name, no probing-macro wording, no call to a vendor macro program number, no post-processor file name (the AGENTS.md rules).
2. **Private data.** No e-mail address, home directory path, private IP address, private host name, or key or token shape. A broken line is checked too.
3. **Format.** Every line parses as a reference; the id is non-empty and unique.
4. **Citation.** Every record has a DOI, an arXiv id or an ISBN, and a url only as the landing page of its key (else an https page).
5. **Wording.** A metadata field of eight or more words is a passage of a document, not metadata. The title is exempt (a citation is the document's own words, quoted); the publisher gets a wider bound of twelve words, where journal names run long.

Findings go to stderr as `path: line N: check (field): detail`, with a `records, findings` summary; the exit code is 1 on any finding. CI runs the audit over `data/refs/*.jsonl` on every push and pull request, in the job that already tests the workspace.
