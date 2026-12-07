# ncfacts v0

An open, minimal format for claims about CNC controls (G-code dialects, words, modal groups, alarms, limits), each with its source. Proposal for CamCraftLabs#2. Schema: [`schema/ncfacts-v0.schema.json`](../schema/ncfacts-v0.schema.json). Loader and checks: [`crates/ncfacts`](../crates/ncfacts).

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
| `pdf_page` | yes | 1-based PDF page index of the citation. For web sources without pages, the index of the section the extractor read. |
| `extractor` | yes | Person, model or tool that extracted the claim. |
| `verified` | yes | Trust level. v0 has one value: `yes` = a second (checker) pass compared the claim with the cited page and agreed. |
| `extracted_at` | yes | Extraction date, `YYYY-MM-DD`, a real calendar date (`2026-02-31` is rejected). |

Text fields have no leading or trailing space and no control characters. Unknown fields are rejected, so a typo cannot pass.

## What v0 leaves out (and where it goes later)

- **Trust levels** from CamCraftLabs#2 (`page-checked`, `independent-extraction-agrees`, `machine-confirmed`): `verified: yes` maps to `page-checked`. v1 widens the enum.
- **Model / family and firmware version** as key dimensions: today the control id carries the family (`fanuc-0if-mc`), and `qualifier` carries the rest.
- **Method** (how the claim was extracted): today implied by `extractor`.
- **CI intake checks** beyond the loader: the loader test (`crates/ncfacts/tests/data.rs`) already loads every committed file, pins the fact count of each control, and fails on any rule break. The copied-text check (below) is not in CI: it needs the text of the cited pages, which are private (see the decision file).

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
- Clean room (AGENTS.md): no facts from probing-macro code, Autodesk/Fusion/HSMWorks posts or their output.
- No private data: no paths, hostnames, personal names or emails.
- Bulk alarm/message lists from proprietary manuals stay out of `data/` until the owner decides on the database-right question (see the audit).
- A source with no public title or part number is not exported; its facts are held and listed in the audit by key and page only.

## Example

A line from `data/ncfacts/grbl.jsonl`:

```json
{"control":"grbl","subject":"G10 L2","qualifier":"","predicate":"takes_word","object":"P","note":"selects which G54-G59 work coordinate system to modify","source":"Grbl v1.1 wiki (github.com/gnea/grbl)","edition":"v1.1","pdf_page":1,"extractor":"gemini","verified":"yes","extracted_at":"2026-11-28"}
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
