# ncfacts

An open, minimal format for claims about CNC controls (G-code dialects, words, modal groups, alarms, limits), each with its source. Format v1 of CamCraftLabs#2 (finished in #91): a v0 line (`"verified":"yes"`) still loads and means `trust: "page-checked"`. Schema: [`schema/ncfacts-v1.schema.json`](../schema/ncfacts-v1.schema.json) (the v0 schema is kept for reading old files). Loader and checks: [`crates/ncfacts`](../crates/ncfacts). A machine owner adds a `machine-confirmed` result as described in [`ncfacts-contributing.md`](ncfacts-contributing.md).

## Files

- `data/ncfacts/<control>.jsonl`: one fact per line, UTF-8, `\n` line ends, no blank lines. The last line also ends in `\n`. The loader rejects a `\r` anywhere in a line and a missing final newline; writers produce exactly this form.
- The file stem is the control id, and every line's `control` equals it.
- Lines are sorted by (control, subject, qualifier, predicate, object, source, pdf_page), compared as strings (byte order) and the page as a number. Two lines with the same sort tuple are a duplicate and are rejected.
- JSONL, so a merge is a line-level union and `git diff` shows one changed claim per line.

## Key

A fact's key is **(control, subject, qualifier, predicate)**.

| Field | Rule | Example |
|---|---|---|
| `control` | lower-case id `[a-z0-9][a-z0-9-]*` | `haas-ngc-mill` |
| `subject` | non-empty | `G43`, `G83 Q`, `#5221`, `ALARM:2` |
| `qualifier` | may be empty; narrows the subject (mode, machine type, context) | `lathe`, `""` |
| `predicate` | snake_case | `in_modal_group`, `cancels`, `takes_word` |

Several claims may share one key (for example two sources, or two values). A merge keeps all of them; it never overwrites. Disagreement = same key, different `object`.

## Claim

| Field | Required | Meaning |
|---|---|---|
| `object` | yes | The value of the claim. |
| `note` | no | A short explanation **in our own words**. Absent when the audit dropped it. |
| `source` | yes | Public title and/or part number of the source document. Never a local file name or path. |
| `edition` | no | Edition, revision or date of the source, when known. |
| `url` | no | Link to the document, only when the publisher offers it freely (for example the LinuxCNC and GRBL documentation); `https://` required. Absent for documents that are not freely published. |
| `pdf_page` | yes | 1-based PDF page index of the citation. For web sources without pages, the index of the section the extractor read. |
| `printed_page` | no | The page number printed on the cited page, when it differs from `pdf_page`. A person with a paper manual looks for this number. |
| `source_sha256` | no | SHA-256 (64 lower-case hex characters) of the source document, so that two people can confirm they cite the same edition. |
| `extractor` | yes | Person, model or tool that extracted the claim. |
| `trust` | yes | Trust level: `page-checked` (a checker pass compared the claim with the cited page and agreed; the v0 value `"verified":"yes"` reads as this), `independent-extraction-agrees` (a second, independent extraction reached the same claim) or `machine-confirmed` (a test program or a real cut on a named control and version confirmed it). |
| `extracted_at` | yes | Extraction date, `YYYY-MM-DD`, a real calendar date (`2026-02-31` is rejected). |

Text fields have no leading or trailing space and no control characters. Unknown fields are rejected, so a typo cannot pass.

## Citation

An nc-lint finding prints the citation as `<document> <edition> p.<printed_page or pdf_page>`: the edition is left out when the rule names none, and the printed page when the rule knows none. A person with a paper manual follows `printed_page`; a person with the PDF follows `pdf_page`.

## Version history and what is left out

- **v1** (CamCraftLabs#2, finished in #91): the trust-level enum `page-checked`, `independent-extraction-agrees`, `machine-confirmed` replaces `verified` (a v0 line still loads and reads as `page-checked`); the citation fields `url`, `printed_page` and `source_sha256` are added; the CI source denylist (`crates/ncfacts/tests/denylist.rs`) checks the clean room of every source.
- **Model / family and firmware version** as key dimensions: today the control id carries the family (`fanuc-0if-mc`), and `qualifier` carries the rest.
- **Method** (how the claim was extracted): today implied by `extractor`.
- **CI intake checks** beyond the loader: the loader test (`crates/ncfacts/tests/data.rs`) loads every committed file, pins the fact count of each control, and fails on any rule break; the denylist test checks every source. The copied-text check (below) is not in CI: it needs the text of the cited pages, which are private (see the decision file).

## Merge

`cargo run -p ncfacts -- merge <A> <B> [--out DIR] [--thin N]` reads two fact sets (each a `.jsonl` file or a data directory), matches claims by key, and prints:

- **matched**: claims in both sets (same key, object, source and page), and keys where both sets claim the same objects;
- **added from B**: claims under keys only B holds, and claims that give a known key a new source or page;
- **only in A**: claims under keys only A holds;
- **disagreements**: a shared key whose object sets differ, with the objects only A has, only B has, and both have. Both are kept; a person decides;
- **coverage**: claims, subjects and predicates for each control in the merged set; a control with fewer than `--thin` claims (default 10) is marked THIN.

The merged set holds every claim of both sets, and `--out DIR` writes it as `<control>.jsonl` files in the sorted form above. Nothing is overwritten. Tests and fixtures: `crates/ncfacts/tests/merge.rs`, `crates/ncfacts/tests/merge/{a,b}`.

## Intake rules (content, not checkable by the loader)

- No text copied from a manual: no run of 8 or more consecutive words (lower-cased, punctuation removed) identical to the cited page. See [`ncfacts-audit.md`](ncfacts-audit.md) for how the pilot export was checked.
- Clean room (AGENTS.md): no facts from probing-macro code, Autodesk/Fusion/HSMWorks posts or their output. The CI denylist test (`crates/ncfacts/tests/denylist.rs`) fails on a source that names a denied derivation; the list is in that file.
- No private data: no paths, hostnames, personal names or emails.
- Bulk alarm/message lists from proprietary manuals stay out of `data/` until the owner decides on the database-right question (see the audit).
- A source with no public title or part number is not exported; its facts are held and listed in the audit by key and page only.

## Keeping up with the knowledge graph

The facts come from a private control knowledge graph (kg) on one machine. CamCraftLabs#435 brought `data/ncfacts` up to the kg (batches 8-11). Two kg controls export nothing on purpose: `renishaw-okuma` (probe-vendor software manual only, batch 6) and `num-760t` (probing-cycle manual only, batch 11). `crates/ncfacts/tests/data_issue_435.rs` checks this list. `agie-agievision` was the third until CamCraftLabs#539: it now exports facts of its input-format manual.

Standing rule (CamCraftLabs#435): when the kg finishes a batch of controls, the kg chain on that machine exports it within a day in the same way:

1. One PR per batch, at most 15 controls, from a branch off the latest `main`.
2. Same format and audit rules as batches 1-11: behaviour facts only, our own words, source and page on every fact, the clean-room drops, alarm and message lists held.
3. The PR adds `data/ncfacts/<control>.jsonl`, `docs/ncfacts-audit/batch-<n>.md` and `batch-<n>-held.md`, a decision file, and `crates/ncfacts/tests/data_batch_<n>.rs` with the pinned counts. It regenerates the issue forms with `support/gen_form.py`.
4. A control that exports nothing gets no file. Its audit says why, and a test pins its count at 0.

So Labs is never more than one kg batch behind. The rule sets for new controls are separate issues.

## Example

A line from `data/ncfacts/grbl.jsonl`:

```json
{"control":"grbl","subject":"G10 L2","qualifier":"","predicate":"takes_word","object":"P","note":"selects which G54-G59 work coordinate system to modify","source":"Grbl v1.1 wiki (github.com/gnea/grbl)","edition":"v1.1","pdf_page":1,"extractor":"gemini","trust":"page-checked","extracted_at":"2026-11-28"}
```

## Loader

```rust
let set = ncfacts::FactSet::load_dir(Path::new("data/ncfacts"))?;
for f in set.by_subject("linuxcnc", "G43") {
    println!("{} {} {} [{} p{}]", f.subject, f.predicate, f.object, f.source, f.pdf_page);
}
```

`FactSet` offers `by_control`, `by_subject` (ASCII case-insensitive) and `by_key`. Every load checks the schema, the key rules, the sort order and duplicates, and returns an error with the file and line.

## Web sources

For web sources (the Grbl wiki, Tormach knowledge-base pages) `pdf_page` is the index of the page or section the extractor read, not a printed page number.
