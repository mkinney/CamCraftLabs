---
issue: 1633
summary: "the plugins say in one English sentence, under the Language field of the Settings and in the saved report, that the languages beside English are machine translation and no native speaker has reviewed them; the build reads the review mark from each catalog's `_note`, and the sentence goes away for a language whose catalogs say it was reviewed"
---

## CamCraftLabs#1633 - the Settings and the report say the language is machine translated

**Decided.** One sentence, in English, in `crates/plugin-panel/src/notice.rs` (`NOTICE`): "Machine
translation, not reviewed by a native speaker. Mistakes are possible; when a text is unclear, the
English one counts." The Moldability and the Machinability plugins say it under the **Language**
field of their Settings, as the field's `description`, and in the saved report, as a paragraph under
the verdict of `moldability-report.html` and of the machinability report. The sentence is the one of
the web pages' notices, after them.

**Why.** Since CamCraftLabs#1504 a user can pick a language in the Settings, and whoever picks one
gets machine-translated texts with nothing in the plugin saying so; the note was only in the `_note`
of the catalogs, and only the web pages showed it (CamCraftLabs#1633). One sentence in one place
serves both plugins and both surfaces. English, because the Settings dialog is English anyway (the
labels of `plugin.json` are made when the package is built, CamCraftLabs#1504), because the web
pages keep their notice in English on every translated page, and because a translated notice would
be a new id in 22 catalogs of each plugin for a sentence no user of the dialog can read in another
language. The field's `description` is the mechanism the plugins already use for a field's help
(`field.finding.help` and the others): SolidCraft 0.77.0 draws it as the help of the field's row. A
line that stands under the field for ever would need a dialog hook, a sandboxed script of the file
importers' kind that neither plugin declares; the issue asks for what the plugins can do now, as
CamCraftLabs#1504 did.

The review mark comes from the catalogs themselves: the `_note` of every catalog file holds one of
the two fixed words of `build-support/review.rs`, "Not reviewed by a native speaker" or "Reviewed
by a native speaker". Each plugin's build script reads them and compiles `REVIEWED`
(`src/text.rs`): a language stands in it only when both the plugin's catalogs and the analysis
crate's (`mold`, `machinability`) say it was reviewed, because the report shows the findings' texts
too. The sentence goes away for a reviewed language: in the report, for that language; under the
**Language** field, when every offered language was reviewed. A catalog without a word on the review
fails the build and the tests of the catalogs (`translation_check::file_errors`, the translations
tests of the moldability and the Make Parametric plugins), which now ask for one of the two words
instead of only the negative one.

**Dropped.** A `description` on each choice of the Language dropdown: SolidCraft 0.77.0 draws the
titles of the choices and nothing of their descriptions, so the sentence would stand nowhere. A
dialog hook whose `hint` stands under the field: the hook is the file importers' mechanism, it runs
a sandboxed script on every change of a field, and neither plugin has one; adding it for one static
sentence is out of proportion. Translating the sentence into every catalog: see above, the dialog
is English and the web pages keep their notice in English. Make Parametric: it has catalogs, but no
**Language** field in its Settings - its language stays English until SolidCraft's plugin API gives
a plugin the window's (`src/text.rs`) - so the sentence has no Settings place there; its catalogs
still fall under the test that a catalog says whether a native speaker reviewed it.

**Cost to change.** Low. When SolidCraft draws a line under a field without a hook, the `description`
becomes that line and nothing else moves. When a native speaker reviews a catalog, its `_note` takes
the second word, the build drops the language from `REVIEWED`, and the sentence goes for it; the
tests of the notice then say what happens with a mixed set.
