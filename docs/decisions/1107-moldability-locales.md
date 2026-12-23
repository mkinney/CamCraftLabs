---
issue: 1107
summary: "the Moldability plugin's texts load from one JSON catalog per language, the Make Parametric way and with its tags: de and nl complete, English fallback, each catalog turned into a static table at compile time so the plugin parses no JSON on its counted fuel budget, and tests hold every catalog to the English one (ids, placeholders, code words, numbers, units, shop terms, review mark)"
---

## CamCraftLabs#1107 - the Moldability catalogs load the Make Parametric way

**Decided.** The Moldability plugin's texts live in one JSON file per language,
`crates/moldability-plugin/locales/<tag>.json`, keyed by the stable ids the code already uses
(CamCraftLabs#711), with the same language tags as `crates/make-parametric-plugin/locales`. The
first two are `de` and `nl`, each complete for every id; English is the fallback. A build script
turns each catalog into a static table of `(&'static str, &'static str)` at compile time, so
`src/text.rs` serves the texts by binary search and the plugin parses no JSON while it runs; the
panel's declarations and the WIT records keep the `findings::catalog::Lookup` they have today. Each
translated catalog says under `_note` that no native speaker has reviewed it; a reviewed one is
marked under `_reviewed` instead, and a new translation run does not overwrite a reviewed text (the
rule is for the tooling that will one day regenerate catalogs; there is none yet). `tests/
translations.rs` holds every catalog to the English one: every id, the same placeholders, code
words, numbers and unit words, the same product names, the buttons named by their own labels, the
status lines no longer than the English, the card at most 240 characters, and the shop terms of
`data/glossary/`.

**Why.** The issue names the way: Make Parametric already ships 24 languages as JSON locale files,
and the same tags and the same tests keep the two plugins alike. The compile-time table is the
deviation from Make Parametric's runtime parse, and the fuel counts decide it: SolidCraft calls
`ui-provider.describe` before every entry on a fixed fuel (CamCraftLabs#384), the
`design.changed` listener is checked in CI on half of a fixed fuel (CamCraftLabs#566), and the
plugin-panel layout and the WIT glue take a `fn(&'static str) -> &'static str`. Parsing the English
catalog at runtime spent the listener's whole half-budget (the CI fuel check of this PR caught it),
while a static table costs one binary search per text. The JSON files stay the one source; the
machinability plugin and the shared crates stay untouched.

**Dropped.** Keeping the catalogs as Rust source files (as the machinability plugin's are): a new
language would then need a new compiled file and a slower build for data alone, and the issue asks
for the Make Parametric way. Parsing the JSON at runtime, the Make Parametric way: over the fuel
above, and Make Parametric has no fuel-capped listener test to catch it (moldability does, after
#566). Raising the plugin's fuel request: the listener budget is deliberately half (#566), so a
bigger ask would only move the failure. A `String`-returning catalog with a new `declarations` variant: more
shared-code change for no user-visible gain. The glossary test does not enforce "edge", "mold" or
"wall": "edge gate" names a gate, not an edge; "mold" names the command-line tool as often as the
tool itself; and the German plural "Wände" does not contain the stem of the glossary's "Wand", so
the stem check would demand wrong German. The finding, hint and data texts of the `mold` crate are
not in these catalogs yet: they are one catalog of their own, in English, and the next PRs translate
them with the rest of the languages (the issue's own split).

The `glossary_terms` CI lane (CamCraftLabs#1125) runs the Rust tests that read `data/glossary/`
when a pull request changes the glossary alone; `tests/translations.rs` reads it (the shop terms),
so the lane runs it beside Make Parametric's, and `scripts/workflows/test_scope.py` holds the list.

**Cost to change.** A later change of the loading way touches `build.rs`, `src/text.rs` and
`tests/translations.rs` only; the ids and the JSON files stay. Dropping the leak would mean a
`String`-returning catalog and a new `declarations` variant in `plugin-panel` and the WIT glue.
