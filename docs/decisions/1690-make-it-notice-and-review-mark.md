---
issue: 1690
summary: "The Make it page carries the machine-translation notice from the plugin; the catalog scripts keep the review mark: a merge that changes a text needs --by, a save keeps the note while no text changed"
---

## CamCraftLabs#1690 - The Make it page notice, and the review mark of the catalog scripts

Follows CamCraftLabs#1633 (the notice of `plugin_panel::notice`) and #1654 (the review mark in
the `_note` of the catalogs).

### The plugin hands the notice to the Make it page

**Decided.** `machinability::worksheet::page::html` takes an `Option<&str>` notice and draws it
as `<p class="notice" dir="ltr">` under the heading, in English whatever the page's language is,
as the saved report of the plugins does. `machinability-plugin` passes
`plugin_panel::notice::report_notice(language(), REVIEWED)`: the same sentence and the same
review mark as the report. The machinability CLI passes `None`: it writes English only.

**Why.** The machinability crate knows the worksheet texts but not the review mark: `REVIEWED`
is compiled by the plugin's build script from the catalog folders it shows
(`build-support/review_table.rs`). The issue says the plugin has to hand the sentence over.
Taking the same function as the report keeps one sentence and one mark
(`crates/plugin-panel/src/notice.rs`), so the page, the report and the Settings cannot drift.

**Dropped.** A `REVIEWED` table in the machinability crate too, so the page decides on its own:
the crate would keep a second review table and a second copy of the sentence, and its mark
would not be the plugin's (the intersection of the catalogs the plugin shows). A notice
computed from the page's language inside the machinability crate: the crate has no word on
the review, and the CLI has no language choice, so it would mark pages that need no mark.

**Cost to change.** Low. Four call sites pass an `Option`; a second kind of notice would change
the signature of `page::html` and of `make_it::html` only.

### A merge that changes a machine text needs `--by`; a merge that changes nothing keeps the note

**Decided.** `translate.py merge` counts the answers that write a text the catalog does not
hold in the same form. For a catalog with such texts, without `--by` the merge writes nothing
and names the refusal in its problems; with `--by` the note becomes the "Not reviewed by a
native speaker" note of `NOTE`. For a catalog the merge leaves as it is, the `_note` stays,
reviewed or not, with `--by` too. A dropped stale key is not a change: it adds or changes no
machine text.

**Why.** The issue names both right forms - the note goes back to "Not reviewed", or the merge
is refused without `--by`. Refusing keeps the note honest: `NOTE` names the model, and demoting
a review would have to write "no model named" over a catalog a native speaker read. Keeping
the note when nothing changed is what the issue asks: an unchanged reviewed catalog stays
reviewed, so the first review is not lost by a run that only re-reads the same answers.

**Dropped.** Demoting the note instead of refusing: see above. Counting a dropped key, or the
`_language` line, as a change: neither is machine text that was added or changed.

**Cost to change.** Low. The rule is one count and one `continue` in `merge`; demoting instead
of refusing is a few lines in the same place.

### A saved locale file keeps its note while no text of it changed

**Decided.** `catalog_jobs.py save` reads the file it is about to write: when its texts are the
same as before, the file keeps its `_note`; otherwise the file carries the "Not reviewed by a
native speaker" note of `NOTE` again.

**Why.** The issue: a folder whose files say "Reviewed by a native speaker", read and saved
again with the same texts, said "Not reviewed" afterwards - safe, but the review was lost
without a word. The comparison is per file, because the mark is per file: `review_table.rs`
counts a language reviewed only when every file of it says so.

**Dropped.** Refusing the take when a text changed: `take` has no `--by` to give, and its note
is always the safe one when a text changes; the loss the issue names is the silent one, which
keeping the note fixes. Comparing the whole folder at once: the files are written and reviewed
apart, and one changed text should cost only its own file the mark.

**Cost to change.** Low. The rule is one comparison in `save`. A finer mark (per text) already
has a place in the files: `_reviewed`.
