---
issue: 1633
summary: "the plugins mark each language that no native speaker has reviewed in its name in the Language field of the Settings, and say one English sentence in a saved report of such a language; the build reads the review mark from the `_note` of every catalog whose texts the plugin shows, and the mark and the sentence go for a language when all of them say it was reviewed"
---

## CamCraftLabs#1633 - the Settings and the report say the language is machine translated

**Decided.** The texts are English and in one place, `crates/plugin-panel/src/notice.rs`.

- **Settings** of Moldability and Machinability: the name of each unreviewed language has the mark
  "machine translation, not reviewed" (`MARK`): "Deutsch - machine translation, not reviewed".
  English and a reviewed language have only their name. The tooltip of the field (`MARK_HELP`) says
  what the mark means: mistakes are possible in a marked language, and the English text counts. It
  goes when no language has the mark.
- **Saved report:** under the verdict, "Machine translation, not reviewed by a native speaker.
  Mistakes are possible; when a text is unclear, the English one counts." (`NOTICE`), when the
  language of the report is unreviewed.

**Why.** Since CamCraftLabs#1504 a user can pick a language in the Settings and gets
machine-translated texts with nothing in the plugin saying so. The Settings offer all languages in
one field, and what they say must be right for the one that is chosen, also when only some are
reviewed. SolidCraft's `docs/plugins.md` gives a field one fixed `description`, drawn as its tooltip;
it does not change with the value. The closed field shows the title of the chosen choice, so a mark
in the title is right at all times. English, because the dialog is English (the labels of
`plugin.json` are made when the package is built, CamCraftLabs#1504) and the web pages keep their
notice in English too.

The review mark comes from the catalogs: the `_note` of every catalog file holds one of the two fixed
sentences of `build-support/review.rs`, "Not reviewed by a native speaker" or "Reviewed by a native
speaker". Each plugin's build script compiles `REVIEWED` (`build-support/review_table.rs`): the
languages that every catalog whose texts the plugin shows says were reviewed. For Machinability these
are its own and the `machinability` crate's; for Moldability its own, the `mold` crate's, the
`machinability` crate's, whose cards, pictures and part readers its report uses
(CamCraftLabs#1107), and the `machinability-plugin` crate's, whose names of the faces its report
uses. A catalog without a word on the review fails the build and the tests of the catalogs.

The build scripts open folders and files only with `build-support/inputs.rs`, which names each one
to cargo. Without that, a build after a change of another crate's catalog kept the old `REVIEWED`,
and a needed warning could stay away. `crates/plugin-panel/tests/build_inputs.rs` refuses another way
to read, and builds the real build scripts again after a change of each catalog.

**Dropped.** One sentence as the field's `description`: it stood for English and for each reviewed
language too, until all were reviewed. A `description` on each choice: SolidCraft reads it and draws
only the title. A text field that is shown for the unreviewed languages (`x-solidcraft-visible-when`):
it is an input that the user can change and that is sent with the settings. A dialog hook, whose
`hint` stands under the field and can follow the choice: it needs the capability `dialog@0.1`, a new
export and a run of the plugin for each change of a field, for one sentence. Translating the texts
into every catalog: see above. Make Parametric: it has catalogs, but no **Language** field - its
language stays English until SolidCraft's plugin API gives a plugin the window's (`src/text.rs`);
its catalogs still fall under the test that a catalog says whether a native speaker reviewed it.

**Cost to change.** Low. A plugin that gets a **Language** field calls
`plugin_panel::notice::language_field` with its languages and its `REVIEWED`. When a native speaker
has reviewed a language, the `_note` of its files takes the second sentence, and the next build drops
the mark and the sentence for it.
