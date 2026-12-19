<!-- provenance: CamCraft catalogue patches prepared from the Labs shop-term glossary (CamCraftLabs#664, piece 5 of CamCraftLabs#662); our own text. -->
# CamCraft translations, ready to drop in

Catalogue patches for CamCraft's interface, one folder per language, built from the shop-term glossary
in [`data/glossary`](../glossary/README.md). They wait here until the CamCraft i18n hold lifts (see
CamCraftLabs#662). Nothing in this folder has been sent to CamCraft.

Languages: **ro, sv, nl, ja** (languages with a native reviewer; so far only ro has returned a review),
**de, fr, es** (drafts), and **zh-CN** (CamCraft already ships it: checked, not changed).

The counts per language are in [`counts.tsv`](counts.tsv).

## What is in a language folder

| File | What it holds |
|---|---|
| `<tag>-ready.toml` | the `ready` lines of the patch, in CamCraft's catalogue format (`assets/i18n/README.md` in CamCraft): `"English source" = "translation"`, one pair a line |
| `<tag>-needs-check*.toml` | the lines that need a native check, in the same format |
| `native-check*.tsv` | the strings that need a native check, for the review sheets: key, proposed translation, the glossary terms in it (word, tier, source) and why it needs the check |
| `left*.tsv` | the strings with a glossary term that stay in English, with the reason |
| `keep-english.tsv` | (ro) strings that the native review keeps in English: `ready`, with no catalogue line |
| `composed*.tsv` | our own translations of the longer strings, around settled terms (the input of the build; a draft) |
| `translator-notes.md` | glossary words the draft pass found doubtful, for the reviewer |

zh-CN has `native-check*.tsv` (strings whose Chinese uses none of the glossary's words for a term: another
sense, or a different word), `left.tsv` (no zh-CN word in the glossary) and `term-differs.tsv` (terms where
the catalogue's word differs from the books' `high` word, with the number of strings that use it).

Long files are split into parts of 350 rows (`left-1.tsv`, `left-2.tsv`, ...), because files in this
repository stay under 400 lines. `camcraft_catalog.py` joins the `.toml` parts into the one file that
CamCraft reads. Keys and translations
in the TSV files are escaped as in the catalogue (`\n`, `\"`, `\\`).

## The three statuses

- **ready**: the whole string is one glossary term (`Tool`, `Spindle`, `Tolerance`), the term is settled
  by a native review or by books at `high`, CamCraft uses the key in that sense, and the word fits a
  label. In `<tag>-ready.toml`.
- **needs-check**: in `<tag>-needs-check*.toml`. A single term from a lower source, a key
  that CamCraft uses in several senses or as an operation name (`Drill` is the drilling operation, the
  glossary word is the drill bit), or a longer string that we wrote around settled terms.
- **left**: no line; CamCraft shows English. The reason is in `left*.tsv`.

Which source settles a term, best first: the native review, then books at `high` that agree; then book
`medium`, termbase and catalogue rows, which never make a string `ready`. A `keep-english` term from the
native review stays English inside a translated sentence too.

## How it becomes a CamCraft PR, when the hold lifts

1. Rebuild against the CamCraft commit you will target (keys change with CamCraft's code):

   ```sh
   python3 -I scripts/glossary/camcraft_i18n.py <CamCraft checkout> upstream/main data/glossary data/camcraft-i18n --todo <scratch dir>
   ```

   New strings that need composing are written to `<scratch dir>/<tag>-todo.tsv`; translate them into
   `composed.tsv` (same columns) and run again.
2. Send `native-check*.tsv` to the language's native reviewer. An accepted term goes into the glossary
   review file, and the next build moves the strings that are that one term to `ready` (not the keys held
   back by `KEY_CHECK` in `camcraft_i18n.py`, and not the longer strings: see step 3). A build writes the `.toml` files again,
   so do not edit them by hand.
3. In a CamCraft branch (a normal CamCraft PR, under CamCraft's AGENTS.md), join the parts into
   `assets/i18n/<tag>.toml`:

   ```sh
   python3 -I scripts/glossary/camcraft_catalog.py data/camcraft-i18n <tag> <CamCraft checkout>/assets/i18n/<tag>.toml
   ```

   This writes the `ready` lines only. When a native has checked other lines too, add
   `--with-unchecked` and delete every line that the native has **not** checked. Add a `REGISTRY` row in
   `crates/i18n/src/lib.rs` (tag and native name).
4. Run `python3 scripts/i18n/check.py assets/i18n/<tag>.toml` and `cargo test -p camcraft-i18n` there.
   Check the glyphs: CamCraft bundles a Chinese font only; Latin accents (Romanian ș ț) need a look with
   egui's default font, and Japanese needs a font of its own.
5. The CamCraft issue links back to CamCraftLabs#664. The draft issue text is in
   [`docs/decisions/664-camcraft-catalog-patches.md`](../../docs/decisions/664-camcraft-catalog-patches.md).

zh-CN: send `native-check*.tsv` and `term-differs.tsv` to the zh-CN reviewer; any change goes into
CamCraft's existing `assets/i18n/zh-CN.toml` by the same kind of PR.

## Sources

The terms and their sources are the glossary's (see its README for IATE, TERMIUM Plus, books with
pages, SolidCraft and CamCraft catalogue rows, and the Romanian native review). The keys are CamCraft's
English UI strings. The composed sentences are our own drafts; no other program's translation was used.
