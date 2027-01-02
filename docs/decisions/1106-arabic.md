---
issue: 1106
summary: "Arabic completes both Machinability catalogs under the tag ar; the web page offers العربية, the plugin's Settings do not until SolidCraft puts a panel's right-to-left texts in order; counts are written so that one form fits every number; digits stay 0 to 9; a quote after a joined prefix does not take the next inch mark"
---

<!-- provenance: decision record for the Arabic catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Arabic, the first language from right to left

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md),
the order of values in a right-to-left text in [1106-right-to-left-page.md](1106-right-to-left-page.md).
This file records what the Arabic PR adds.

**Decided.**

- *The page offers Arabic, the plugin does not yet.* SolidCraft 0.77.0 puts its own Arabic texts in the order of the screen
  (its `crates/ui-text/src/bidi.rs`). We found no such step for the texts of a plugin's panel, and have not seen a panel in
  Arabic. Without it the words of a warning stand in the wrong order. `NOT_IN_PANEL` in `src/text/names.rs` holds the tag
  with this reason, and a test refuses a right-to-left language in the Settings.
- *One form for every count.* Arabic has six plural forms. The texts put the count after a colon or before "من"
  (`عدد الثقوب: 3`, `3 من المواضع`), which fits every number, so `findings::plural` does not change.
- *Digits are 0 to 9*, for a user copies the numbers, and the decimal point stays. A test refuses Arabic-Indic digits.
  The comma, the semicolon and the question mark are the Arabic ones.
- *No letter is joined to a filled value.* A prefix such as `ب` stands before a word, never before a placeholder.
- *Codes and button names stay as they are.* A button is named by its English label where the page shows it in English.
- *A quote after a joined prefix* (`الـ"ثقب"`) or after a fraction (`½"`) opens no name in `findings::bidi`, so the next inch
  mark stays with its number.
- *A text that starts with a value goes from right to left too.* `textDir` in `bidi.js` looks for a right-to-left letter
  anywhere in the text; `dir="auto"` takes the first letter, and "3 mm or more" starts with the `mm`.
- *Words* are in `scripts/plugin-text/words/ar.json`, one word per thing. "Setup" is وضعية تثبيت, never إعداد (a setting).
  "Mill it" is شغّلها بالتفريز, never افرزها, which also says "sort it".
- *The reads of item 4 ran inside this PR.* Six agents translated. Four that did not translate read every text beside the
  English, and three more read the 958 texts that warn or limit a second time: about 36 texts corrected, no reversed
  warning found. After these reads the author changed some texts again (one word per thing, the 4th axis), and no second
  reader has read those changes. The catalogs say "not natively reviewed" until a native speaker reads them.

**Why.** Arabic is a language of the issue, and the page for it is ready since CamCraftLabs#1574.

**Dropped.** Six plural forms: each count text six times, with no native speaker to check the endings. Arabic in the panel now:
a warning with its words in the wrong order is worse than one in English.

**Cost to change.** When SolidCraft orders a panel's texts, move `ar` from `NOT_IN_PANEL` to `LANGUAGES`. A native speaker's
correction edits the text and adds its id to `_reviewed`, and the tool never replaces such a text.
