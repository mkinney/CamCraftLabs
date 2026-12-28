---
issue: 1504
summary: "the plugin's language is a setting of each plugin: a Language field in the Settings, kept with the other settings and mirrored on its own cheap key for the listener; the run that saves it speaks it, and a kept panel stays in its own until the next check; the labels of plugin.json and of describe stay English, because SolidCraft refuses a plugin whose two differ"
---

## CamCraftLabs#1504 - the plugin's language is a setting, not the window's

SolidCraft's plugin API does not tell a plugin the language of its window (its `docs/plugins.md` of v0.75.0 names the window's language once, for SolidCraft's own error messages, and has no field, capability or call for a plugin), so with SolidCraft in German both plugins stayed English (the window test of CamCraftLabs#1499, point 14). Refs CamCraftLabs#1106 and CamCraftLabs#1107, which made the catalogs.

### The language is a Language field in each plugin's Settings, kept with the other settings

**Decided.** Each plugin's settings dialog (the `rate` dialog of Machinability, the `check` dialog of Moldability) has a **Language** field: English and every language of the plugin's catalogs, each by its own name, which no translation changes. The chosen tag is one more dialog value, so it is kept with the other settings and the dialog shows it again. Every entry run, the `design.changed` listener too, wraps its work in `machinability::text::with_language`, the one thread-local of the analysis crates, for the plugin's texts, the findings' texts and the refusals. Which language a run takes is the decision after the next one.

**Why.** The issue asks for what a plugin can do itself: a setting, not a window fact. `with_language` already sets both catalogs (the plugin's own and the findings'), so one wrap covers the panel, the refusals and the findings with no second lookup path. A language is named by its own name (Deutsch, 日本語), as Moldability's web page already does, so no translation of the name itself is needed.

**Dropped.** Waiting for SolidCraft to give the window's language: the API has no call for it, and the issue asks what can be done now; when the API has it, `language()` stays the one place to read it and the setting becomes the default. A language list hard-coded in the web page's sense for Machinability: its locales had no names, so `LANGUAGES` in `src/text.rs` lists them and `tests/narrow.rs` holds the list to `locales/` and to the machinability crate's catalogs, so no language is offered without its texts.

**Cost to change.** Low. When SolidCraft gives the window's language, the component reads it instead of the stored tag; the field and the catalogs stay.

### The chosen tag is mirrored on its own user-storage key, because the listener runs on a fixed fuel

**Decided.** Wherever a plugin saves the settings, it also writes the chosen tag under the user-storage key `language`, as one small JSON string (SolidCraft's user storage keeps JSON values only). The start of every entry reads that key: one storage call and a six-byte parse.

**Why.** SolidCraft calls `describe` before every entry, the listener's too, on the listener's fixed 1,000,000 fuel (CamCraftLabs#384); the JSON way cost about 700,000 of it once (#389). Parsing the whole settings object there would put the listener's cap at risk, and the issue says the cap has to hold. The tag is a few bytes of JSON.

**Dropped.** Reading and parsing the stored settings at the start of every entry: the fuel risk above. A language in the design's data: the language is the user's, not the design's, and the design data is read by the listener too.

**Cost to change.** Low. If SolidCraft raises the listener's fuel, the mirror can go and each entry can read the settings.

### A check speaks the language that it saves, and a kept panel stays in its own

**Decided.** The language of a run is found before the run, from its entry and its parameters (`src/language.rs` `of_run` of both plugins):
- A run that checks (Check part, Export report, and Make it in Machinability) speaks the language that its parameters save, or else the saved one.
- Every other run speaks the language of the panel that it works on, or the saved one when there is no panel. Machinability keeps a panel per open design, so there it is the language of the open design's rating.

The kept panel has its language as data (`Saved.language`, `Kept.language`; a panel without one is English), and draws itself in it. The language of the panel on the screen has its own small user-storage key, `language_drawn`, written by each run that clears and draws the panel; the listener reads that key. No line of a kept panel is found by its translated text: `mold_tab.rs` knows its lines by their place, and `clicks.rs` knows a row by its kind. A call that gives settings and no `language` keeps the saved one.

**Why.** Both reviews of the pull request at 3e2c528c0 found the same fault. The check that saved German was drawn and kept in English; the next click then looked for the German heading in English lines and put the whole tab Make mold above its list. The first half made every user meet it, and the second half was the fault itself. A panel that changes its language on a click would also mix two, because the texts of the findings are kept as they were made.

**Dropped.** Writing the language before the run and reading it back: the same result for a check that works, but a check that is refused must save neither the settings nor the language. SolidCraft takes back the user storage of a call that fails, so today both ways save nothing; the parameters do not depend on that. Making the kept texts again in the new language on a click: a click would need a whole check.

**Cost to change.** Low: the rule is one function per plugin, tested natively in `tests/language.rs`.

### The listener stays under its cap in every language

**Decided.** `machinability::jaws::prefix()`, the name by which the plugins know a drawn fixture, reads the English table directly. A tag that a catalog has is found as it is, without taking it apart (`findings::catalog`), and `plugin_panel::wrap` measures each character once. The CI's listener checks of both plugins run in English and in Hungarian, whose texts cost the most fuel in Moldability: 479,043 on the draft part, with English at 412,862, Chinese at 393,368 and the other 13 between English and Hungarian (Linux x86_64).

**Why.** CI held the 500,000 fuel in English only. With another language saved, the listener of both plugins ran over it. In Machinability, comparing the design's shape asked for the fixture's name, and the first finding text of a language unpacks its whole table (CamCraftLabs#1435); the name is the same in every language (`tests/jaws_names.rs`). In Moldability, which used 451,478 in English, each text looked up took the tag apart again, and each word put on a row measured the row again, a long Japanese one three times.

**Dropped.** A higher cap: half of SolidCraft's fixed 1,000,000 is the room for other computers (CamCraftLabs#384). The listener in English always: the panel would change its language with each edit of the design.

**Cost to change.** Low.

### The labels of plugin.json and of describe stay English

**Decided.** `ui-provider.describe` gives the labels of `plugin.json` as they are, in English, whatever language is saved: the panel's buttons, tabs and list headers do not follow the setting. The texts that the plugin draws into the panel's lists do, and so do the refusals and the findings. The docs pages of both plugins say what stays English and why.

**Why.** SolidCraft 0.75.0 compares what `describe` returns with the `runtime.ui` that the user approved and refuses the call when they differ (`ui-provider.describe differs from the manifest's approved declarations`), before the entry runs. The first form of this change translated `describe`; one saved German check then stopped every later call, **Settings** included, so nobody could take the choice back (the reviews of the pull request). `describe` does not read the saved language at all, so a language that is already saved, by any build, cannot stop the plugin.

**Dropped.** Translated labels in `describe`: refused, as above. Translating `plugin.json` per language: one package per language, and SolidCraft installs by id.

**Cost to change.** Low. When SolidCraft takes labels per language, `describe` and the manifest can give them; the translations are in the catalogs already.

### An installed plugin with a saved language is run in CI

**Decided.** `sequence-tests/language-saved.json`, `language-kept.json` and `language-clicked.json` of both plugins run on the installed release zip: a check that saves German, then more calls and **Settings**; a plugin that starts with German already saved; and a language that changes between a check, the clicks and the next check. Headless SolidCraft has no window, so **Settings** ends with its `interactive_required`, which it reaches only when the plugin is not refused.

**Why.** Only SolidCraft checks that `describe` and `plugin.json` agree, and only on a call after the language is saved.

**Dropped.** A test that reads the source of `describe`: it says how the code looks, not that SolidCraft takes it.

**Cost to change.** Low: three files per plugin.

### The translated names of the buttons and the tabs are held to the panel's width

**Decided.** `tests/narrow.rs` of both plugins checks every button and tab label of every language that the Settings offer against `plugin_panel::WIDTH`. No panel shows them today; the check keeps them short enough for the day one can.

**Why.** The issue asks for the labels that can be shown to fit. Today those are the English ones, which the same file holds to the room of a whole row.

**Dropped.** Shorter words now for a row of buttons in every language: no user can see them.

**Cost to change.** Low. If SolidCraft narrows the panel, `WIDTH` changes in one place.
