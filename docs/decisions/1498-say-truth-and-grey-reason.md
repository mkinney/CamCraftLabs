---
issue: 1498
summary: "The kept Moldability panel says whether it keeps the lines of this version, each drawing keeps its two say lists for the listener, and the whole reason of a grey Fix all corners stands in the list of the tab All"
---

## CamCraftLabs#1498 - The say lists tell the truth, and the whole grey reason in the list

The review of PR #1499 left four findings that no other issue covers. Each takes one choice here.

**Decided.**

1. Moldability: the kept panel (`kept.rs` `Kept`) gains a `lines` flag, set by `overview::fill` at every check of this version. `overview::say` and `overview::items` read the flag and not `overview.is_empty()`: an empty `overview` of a panel with the flag is a clean check, and its say tells what the buttons do; a panel with neither the flag nor any line (kept by an older version) keeps the older reading, and one with lines and no flag is read as a panel of this version.
2. Machinability: with no chosen row, the whole reason why **Fix all corners** is grey (`fixarea::grey_all`, the same arms as `all_corners` but in whole) stands in the list of the tab All, after the clean block ("Not checked" stays its last rows) and before the score; the short reason stays above the list. `fixarea::chosen` drops a line of the list that `say` already says, so the reply of a click does not repeat it.
3. Machinability: each drawing of the whole panel keeps the rows of the two say lists that it draws, in a user storage entry of their own (`listen::SAY`, written by `component.rs` `redraw`, the only place where a press clears and draws). The `design.changed` listener writes them over the two lists when the shown design is the rated one, and "Press Check part first" when it is not (`listen::over`); either one empties the rows of the other. A panel of an older version left no lines: its lists stay as they are.
4. Both plugins: after a check that failed, the say lists say the todo of the failure (`failure::rate_cells`, `kept::failed_cells`) and not "Press Check part first": pressing again is not the way out.

**Why.** The reviews of PR #1499 (the delta review of 2026-12-28 and the third window test) showed a clean Moldability check whose tab All said "Press Check part first", a grey **Fix all corners** whose whole reason stood only above the list until a corner row was clicked, say lists that kept the text of an undone rating or stayed empty after a restart, and failed checks that asked for the press that had just failed. #1499 promised "short there and whole in the list" and "every tab says what to press first"; these are that promise kept. No new text: every line reuses a key the plugins already have, so no language loses a sentence.

**Dropped.** Reading the panel's version from a stored number: the `lines` flag says the one thing the code asks, and serde defaults it for older panels. Rating again inside the listener: a listener is read-only with a small fuel budget. The say lines in the record of the rating: only a rating or a fix writes it, so after **Next**, **Other way** or a click on a row the listener wrote the lines of the first step back, and **Fix this** ran another fix than its line named (review of PR #1531). Putting the whole grey reason before the clean block of a clean part: "Not checked" is the last row of that block (`clean.rs`), and the headline stays first.

**Cost to change.** The `lines` flag defaults, and the `say` entry may be missing, so a panel of an older version keeps working; dropping either would need only a new check or rating. The grey reason in the list is one `extend` in `overview::items`; removing it returns the list to the review's state.
