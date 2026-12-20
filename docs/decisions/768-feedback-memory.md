---
issue: 768
summary: "Translated pages: a reader's suggestion becomes a reviewed segment only when a person has read it and runs `feedback --accept`; the issue text is untrusted and nothing in it is stored by itself"
---

## CamCraftLabs#768 - a reader's suggestion in the translation memory

**Decided.**

- `docs_i18n.py feedback` reads a docs feedback issue from a file, finds the segment and shows the old and the new text. It stores the text only with `--accept`, and the segment is then `reviewed: yes`.
- `--accept` is for a person who knows the language. It is not for a job that runs on each new issue.
- The record names the issue (`feedback CamCraftLabs#N`) in `model`, not the reader. The format of the memory does not change.
- A suggestion passes the same checks as a machine translation (code, links, numbers, names), and also one for app labels and one for characters that a person does not see: control, format and text-direction characters, line and paragraph separators, variation selectors, fillers, private and unassigned ones. The two joiners U+200C and U+200D are not refused, because Persian and the Indic languages need them; the command prints them as codes.

**Why.** The owner asked that feedback on a translation goes back into the memory as a segment reviewed by a user suggestion (CamCraftLabs#768, 2026-12-19). Anybody can open an issue, and `reviewed: yes` removes the machine translation notice of a page when all its segments have it. The checks cannot see a wrong meaning: a suggestion that drops a "not" passes them.

**Dropped.**

- A workflow that takes each issue by itself: text from anybody would become a reviewed translation.
- A third state such as `suggested`: it changes the format, and the open issue already is that state.

**Cost to change.** Small: the records have no new field.
