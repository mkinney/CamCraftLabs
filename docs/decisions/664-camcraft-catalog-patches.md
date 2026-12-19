---
issue: 664
summary: "CamCraft catalogue patches from the glossary in `data/camcraft-i18n/<tag>/`, in CamCraft's `assets/i18n/<tag>.toml` format, keys from CamCraft's zh-CN catalogue: `ready` only for a whole-string term settled by a native review or high book rows, used in its sense (zh-CN catalogue as sense filter, key-level review list); single lower-source terms, multi-use keys and our own sentences around settled terms `needs-check`; everything else left in English with the reason; zh-CN checked, not changed; fold-in plan with a draft CamCraft issue"
---

<!-- provenance: decision record for CamCraftLabs#664 (piece 5 of CamCraftLabs#662); our own text. -->
## CamCraftLabs#664 - CamCraft catalogue patches from the glossary

**Decided.** `data/camcraft-i18n/<tag>/` holds, per language, a catalogue patch in CamCraft's own format
(that of `assets/i18n/<tag>.toml`: `"English source" = "translation"`, one pair a line, `#` comments) for the
CamCraft UI strings whose English is, or contains, a term of the Labs glossary (`data/glossary/terms.tsv`,
top 300). The English keys are the keys of CamCraft's `assets/i18n/zh-CN.toml` at upstream `743f1c3ed3`:
the strings CamCraft already routes through `tr()`. Languages: ro, sv, nl, ja (the languages with a
native reviewer; only ro has returned a review so far) and de, fr, es (drafts). zh-CN already ships in CamCraft, so it gets no new lines: its
catalogue is checked against the glossary and the differences are listed.

Each string gets one status:

- `ready`: the whole string is one glossary term, the term is settled (a native review, or books at
  `high`: a technical dictionary or two sources agree), the key is used in that term's sense, and the
  word fits a label. A term the native review marks `keep-english` is `ready` with no catalogue line:
  the English fallback is the reviewed answer.
- `needs-check`: a single term from a lower source (book `medium`, termbase, a catalogue row), a key
  used in several senses or as an operation name, or a longer string written by us around settled terms.
- `left`: stays English; `left*.tsv` says why (a term with no source or not settled, another sense,
  the translator's `SKIP`, or a failed check).

Source order per term, best first: the native review (`<lang>-review.tsv`: `confirmed` or the reviewer's
own term; `see-note` and `unsure` leave the term unsettled, and no lower source overrides a native
doubt), then book rows at `high` that agree, then book `medium`, the termbase file and the catalogue
files. A reviewer's term longer than two words reads as a description, not a label, and is `needs-check`.

Sense filter: a term counts in a key only when CamCraft's own zh-CN translation of that key uses one of
the glossary's zh-CN words for the term; when the glossary knows the term in Chinese and the
translation uses none, the key is in another sense and is left. On top, a key-level review list in
`camcraft_i18n.py` (`KEY_CHECK`, `KEY_OTHER`), read where CamCraft uses the key: operation names (`Drill`,
`Bore`, `Face`, ...; the glossary word names the tool or feature) and multi-use keys (`Pitch` is a hole
spacing and a thread pitch; `Setup` is a ribbon section) cannot be `ready`; `View` is the menu, not a
drawing view.

Strings longer than one term were translated by us only where every term in them is settled, with the
term's word required in the line (its stem, for inflected languages), every placeholder kept and the
same line breaks; the script refuses a line that misses one, and the translator wrote `SKIP: <reason>`
where a glossary word did not fit. These lines are drafts for the native check, never `ready`.

**Why.** CamCraft's i18n is "English is the key" (CamCraft `docs/I18N.md`): one key is one translation
for every place that shows it, so a term is only safe as a whole label when the key has one sense.
The README of `data/glossary` already ranks the sources (a native review first, books before catalogue
rows); this keeps that order. Files in CamCraft's own format need no converter, only a join.

**Dropped.**
- Translating every string with a term: about 2,500 strings per language, most with a term that no
  native or book source settles. A guessed term in a UI is the error the glossary exists to prevent.
- Treating `high` termbase cells as settled: the glossary README says a `high` cell still needs a
  native look.
- A Fluent or JSON format: CamCraft chose its own reader (`crates/i18n/src/parse.rs`).
- Proposing changes to CamCraft's zh-CN lines: its translator's term list (file header) is a
  decision of that catalogue; the differences from the books are listed for the reviewer instead.
- Trailing `# confidence` comments on each line: CamCraft's reader allows them, but section headers
  keep the lines plain; the per-string detail is in the TSV files.

**Cost to change.** The patches are generated: `python3 -I scripts/glossary/camcraft_i18n.py <CamCraft
checkout> <ref> data/glossary data/camcraft-i18n` rebuilds them from the glossary and the hand-made
`composed*.tsv`. A new native review or book row changes the statuses on the next run. A new CamCraft
ref changes the key set: rerun, and compose the strings it lists with `--todo`.

**Data files.** CamCraft keeps one catalogue file per language (`zh-CN.toml` is over 3,600 lines), but
files here stay under 400 lines (AGENTS.md). So the patch is stored as `<tag>-ready.toml` and
`<tag>-needs-check*.toml`, in parts of 350 rows like the TSV lists, and `camcraft_catalog.py` joins them
at fold-in. It writes the `ready` lines only, unless `--with-unchecked` is given, so an unchecked line
does not reach CamCraft by default.

**Hold.** The CamCraft i18n hold is the one named in CamCraftLabs#662 (CamCraft is bugs-only while the
SolidCraft kit migration runs, merges slowed until after New Year). No comment on CamCraft#681 that
records an i18n hold was found; the owner should link the record. Nothing was opened on CamCraft.

### Fold-in plan

- **Target.** CamCraft `assets/i18n/<tag>.toml` (data) and one `REGISTRY` row per language in
  `crates/i18n/src/lib.rs` (tag and native name: `Română`, `Svenska`, `Nederlands`, `日本語`, `Deutsch`,
  `Français`, `Español`). Only the `ready` section first, or `ready` plus the lines a native reviewer
  has checked; never the unchecked `needs a native check` lines.
- **Dependencies.** None new. The picker and preference are CamCraft #4256 / PR #4259 (open), so a
  language is selectable only after it lands; before that, `CAMCRAFT_LANG=<tag>` reads the catalogue.
- **Fonts.** The bundled face is a GB2312 subset of Noto Sans SC. Latin with Romanian ș ț and the other
  accents must be checked against egui's default font; ja needs kanji outside GB2312 and so its own
  subset (a font is a new asset: named and justified in its PR).
- **Tests.** CamCraft's `crates/i18n` tests (the file reads clean) and `scripts/i18n/check.py` per file;
  `test_camcraft_i18n.py` here checks the same rules now.
- **Draft CamCraft issue.**

  > **i18n: first European and Japanese catalogues from the shop-term glossary (after #853 part 2)**
  >
  > Adds `assets/i18n/<tag>.toml` and a `REGISTRY` row for <languages>, with the strings whose
  > English is a reviewed shop term: N strings for <tag>, every one checked by a native machinist.
  > The terms come from CamCraftLabs' shop-term glossary (native review, then technical dictionaries
  > and shop books, each with its page). Every other string falls back to English. Prepared in
  > CamCraftLabs#664 (piece 5 of CamCraftLabs#662). Needs: #4256 for the picker; a font check for
  > Latin accents, and a Japanese font for ja.
