---
issue: 1107
summary: "the Moldability plugin's texts load from one JSON catalog per language, the Make Parametric way and with its tags: de and nl complete, English fallback, each catalog parsed once and kept as &'static str for the panel's fuel path, and tests hold every catalog to the English one (ids, placeholders, code words, numbers, units, shop terms, review mark)"
---

## CamCraftLabs#1107 - the Moldability catalogs load the Make Parametric way

**Decided.** The Moldability plugin's texts live in one JSON file per language,
`crates/moldability-plugin/locales/<tag>.json`, keyed by the stable ids the code already uses
(CamCraftLabs#711), with the same language tags as `crates/make-parametric-plugin/locales`. The
first two are `de` and `nl`, each complete for every id; English is the fallback. `src/text.rs`
parses each catalog once, when it is first asked for, and keeps its texts as `&'static str`, so the
panel's declarations and the WIT records keep the `findings::catalog::Lookup` they have today. Each
translated catalog says under `_note` that no native speaker has reviewed it; a reviewed one is
marked under `_reviewed` instead, and a new translation run does not overwrite a reviewed text (the
rule is for the tooling that will one day regenerate catalogs; there is none yet). `tests/
translations.rs` holds every catalog to the English one: every id, the same placeholders, code
words, numbers and unit words, the same product names, the buttons named by their own labels, the
status lines no longer than the English, the card at most 240 characters, and the shop terms of
`data/glossary/`.

**Why.** The issue names the way: Make Parametric already ships 24 languages as JSON locale files,
and the same tags and the same tests keep the two plugins alike. The `&'static str` catalog is the
small deviation from Make Parametric's `String`: SolidCraft calls `ui-provider.describe` before
every entry on a fixed fuel (CamCraftLabs#384), and the plugin-panel layout and the WIT glue take a
`fn(&'static str) -> &'static str`; parsing each catalog once and leaking its few hundred short
texts keeps that path allocation- and parse-free after the first call, and keeps the machinability
plugin and the shared crates untouched.

**Dropped.** Keeping the catalogs as Rust source files (as the machinability plugin's are): a new
language would then need a new compiled file and a slower build for data alone, and the issue asks
for the Make Parametric way. A `String`-returning catalog with a new `declarations` variant: more
shared-code change for no user-visible gain. The glossary test does not enforce "edge", "mold" or
"wall": "edge gate" names a gate, not an edge; "mold" names the command-line tool as often as the
tool itself; and the German plural "Wände" does not contain the stem of the glossary's "Wand", so
the stem check would demand wrong German. The finding, hint and data texts of the `mold` crate are
not in these catalogs yet: they are one catalog of their own, in English, and the next PRs translate
them with the rest of the languages (the issue's own split).

**Cost to change.** A later change of the loading way touches `src/text.rs` and
`tests/translations.rs` only; the ids and the JSON files stay. Dropping the leak would mean a
`String`-returning catalog and a new `declarations` variant in `plugin-panel` and the WIT glue.
