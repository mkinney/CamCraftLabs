---
issue: 887
summary: "Moldability 0.3.1 (patch: fixes and clearer messages, no new check); the four changelog.d entries become its section; no new SolidCraft permission"
---

## CamCraftLabs#887 - Moldability 0.3.1

**Decided.** Moldability goes from 0.3.0 to 0.3.1, a patch step. Since 0.3.0 was published from
`7f9aa5b5`, the plugin gained no new check: the merged entries are a fix of a crash (#711), an earlier
and clearer refusal of a design that is too large (#760), a source marked as read (#646) and two more
numbers on the shrink findings (#645). A new check would be a minor step, as in #708. The four
entries of `crates/moldability-plugin/changelog.d/` move into the `## [0.3.1]` section, dated
2026-12-20, which `publish.py` publishes as the release notes.

The manifest and `package.sh` are unchanged since `7f9aa5b5`, so the plugin asks for the same
commands and permissions as 0.3.0 and the update does not ask for approval again; the section says
so.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the release needs this
version change on main first.

**Not done here.** The catalog work of #711 (texts moved into the catalog) is meant to keep the English
texts as they were (#877, for example, compared its output byte for byte), so it has no changelog
line. The plugin claims no other language: SolidCraft does not yet tell a plugin
the interface language.
