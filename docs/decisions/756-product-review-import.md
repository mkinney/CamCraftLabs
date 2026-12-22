---
issue: 756
summary: "Validate returned product worksheets against saved originals and keep human verdicts in separate product review files"
---

<!-- provenance: product glossary review import format and trust boundary; our own design (CamCraftLabs#756). -->
## CamCraftLabs#756 - Import product terminology reviews

**Decided.** `import_product_review.py` consumes the worksheet format of
CamCraftLabs PR #868. The caller supplies an untouched original, the human
reviewer's returned copy, language and review date. The English metadata must
still match `terms-products.tsv`; fixed cells of each returned row must match
the original. A missing, empty or incomplete `terms-products.tsv` is refused
with an error that names the file. Every canonical row must have nonblank
rank, term, meaning, domain, projects and risk, including rows outside the
worksheet; whitespace-only values are refused with the product row and field
names. Optional confused-with context may be empty. Repeated canonical terms
are refused before indexing, even if their definitions match, so row order
cannot select an English sense. Duplicate worksheet terms and malformed or incomplete verdicts are refused.
Blank rows are omitted, never approved. An original with filled reviewer cells
is refused. A preview writes nothing; `--out` creates a new file only after
validation and never replaces an existing file or symlink.
Within the glossary directory, the output name must be
`<lang>-products-review.tsv`, keeping it out of legacy consumers. The default
glossary directory is guarded as well: when `--glossary` names a copy, no
output may be written into the default directory, because that review was
validated against a different `terms-products.tsv`. The filesystem says if two
paths are one directory (`os.path.samefile`), so another spelling on a
case-insensitive filesystem, or a link, does not pass the guard.

The caller is responsible for establishing that a human supplied the review
and reading it before writing. The tool authenticates no reviewer and claims
no native expertise of its own. No actual review is added in this change.

The separate `<lang>-products-review.tsv` uses the legacy review columns
`rank term meaning language shown_term verdict reviewer_term status note`,
plus `reviewer_source review_date shown_source shown_confidence shown_origin
shown_note`. The output has literal, single-line TSV cells; quoted input is
parsed, and tabs, line breaks and NUL within cells are refused. Reviewer notes
are preserved, not shortened. `correct` requires a nonempty shown candidate
and no replacement, `replace` requires a replacement, and `unsure` settles
nothing. These map to `confirmed`, `reviewer-term` and `unsure` respectively.

`termbase.py` reads this file as a native-review source before agent rows and
retains the review date and optional reference in the source. Its existing
doubt ordering applies. Agent files and legacy reviews are untouched.
`camcraft_terms.resolve` continues to exclude these product files, so importing
a review does not create a CamCraft proposal or modify any catalog.

**Why.** The old importer reads a different sheet and writes the old language
files, including owner policies for Romanian. Product worksheets have their
own identities and provenance. Comparing against the saved original detects
spreadsheet edits to the sense or candidate being judged, while storing both
original provenance and reviewer evidence keeps the judgement inspectable.

**Dropped.** Automatically trusting any completed-looking TSV, approving blank
rows, silently flattening multiline notes, replacing existing review files,
merging reviews into agent drafts, and feeding product reviews to CamCraft's
catalog proposal tool. These lose evidence or cross an unrelated trust boundary.

**Cost to change.** A worksheet column change needs coordinated exporter and
importer updates. A review schema change needs importer and termbase-reader
updates, with migration of any committed reviews. The original worksheets
remain local evidence; public changes contain only the reviewed terminology,
public citations and notes after the normal PR review.
