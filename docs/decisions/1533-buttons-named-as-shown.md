---
issue: 1533
summary: "a translated text of a panel names a button, a menu row or a tab by the English label the panel shows (Check part, Settings, the tab Fix), because SolidCraft 0.75.0 shows the labels of plugin.json in English in every language; the tests hold the names in the texts to those labels"
---

## CamCraftLabs#1533 - A translated text names a button by the label that is shown

**Decided.**

- In both plugins and in every language of `locales/`, a text of the panel that names a button, an entry of the Plugins menu or a tab names it by the English label the panel shows: "Check part", "Settings", "Make mold", the tab Fix. The text keeps the quotes of its language around the label.
- The places that put a button name into a panel sentence (the fix lines of Machinability, the lines of the steps and of the Mold tab in Moldability) take the shown label from the new `text::label`, not the text of the language.
- The tests turn from the translated name to the shown one: `a_text_names_a_button_by_its_label` of Machinability and the two `a_message_names_a_button_by_its_label` and `a_tab_is_named_as_its_label` of Moldability ask for the English label; Machinability gains `a_tab_is_named_as_its_label`; Moldability's button check reaches every text, not only the status, error and failure ones.
- The refusals of Make mold in the catalogs of the `mold` crate (`make.no_seat`, `make.no_seat_depth`, `make.no_orifice`) follow the same rule, because the panel shows them.
- Only a name becomes the label. An ordinary word that is spelled as the translated label ("the mold did not fit", "every finding") stays in its language, and so does `page.settings`, the heading over the settings table of the saved report: a page has no button. `tests/shown_labels.rs` of both plugins counts each label in the text and in its English, so a label too many fails as one too few does.
- The translations of the `button.*`, `ribbon.*` and `entry.*.title` ids stay as they are: the catalogs hold every text of every language, and no panel shows them; the texts name the buttons by the shown label.

**Why.** SolidCraft 0.75.0 takes the labels of the panel only from `plugin.json`, which is made when the package is built, and refuses every call of a plugin whose `ui-provider.describe` gives others (CamCraftLabs#1514). So a button, a menu row and a tab read the same English in every language. A translated text that named a button by its translated name ("Drücken Sie zuerst Teil prüfen") sent the user to a name the panel does not show; the issue asked for texts whose names a user can find on the panel.

**Dropped.**

- Both names in every text ("Teil prüfen (Check part)"): the panel is 250 points wide and `tests/narrow.rs` and the translation tests hold every row to it; about 25 texts of each language would carry two names each, and the long ones would need shorter words for the sake of a second name.
- A list of the two names shown once in the panel: it takes a row of the width the issue and #1498 hold tight, and the user would still match each mention by hand.
- Changing the rule in one place only (the tests, or the texts): the tests hold the texts, so both must turn together.

**Cost to change.** If a later SolidCraft shows translated labels, or the language of #1504 reaches `describe`, the same tests name every text again: the rule is one assertion per test and one `text::label`, and the texts would turn back with a script as this one did.
