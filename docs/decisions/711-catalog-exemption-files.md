---
issue: 711
summary: "Collect pending mold catalog migrations from one exemption file per module"
---

## CamCraftLabs#711 - Independent catalog migration exemptions

**Decided.** The mold catalog test collects pending module names from
`tests/catalog_pending/<module>.rs.txt`, one regular file per source module.
The filename identifies the source; the contents explain its pending state.
The collector refuses unexpected suffixes and missing source files. Existing
checks refuse stale exemptions and display text in migrated files.

**Why.** Removing modules from a shared array makes independent catalog PRs
conflict, contrary to the repository's one-file-per-entry rule. Each migration
can now remove its own exemption without editing the test implementation.

**Dropped.** Keeping the central array or adding a second central index would
keep the conflict. Automatically exempting files that contain text would let
new untranslated text pass unnoticed.

**Cost to change.** This is test-only metadata, with no runtime or public data
format change. A different layout must update the collector and move the
remaining exemption files together. Catalog entry assembly is unchanged.

**Fold-in.** Keep this guard with the Moldability catalog migration tests when
moving the plugin into CamCraft. No dependency is added.
