---
issue: 593
summary: "Glossary cross-check 2026-12-19: two cold second-model reviews plus a third view; 160 flags where two of three views agree on the fix are marked in place, the rest stay in the report"
---

## CamCraftLabs#593 - Glossary cross-check by two second models (2026-12-19)

**Decided.** Two other models (Grok and Codex/GPT) each reviewed `data/glossary` at `main` 744fb863
cold, with the same prompt and without seeing each other's output. A third view (the author of this
PR) then judged every flag against the row's own source, its note and the other rows for the same term
and language. This PR changes only the flags where at least two of the three views give the same fix
(the same suggested term, case ignored): 160 flags, 165 rows in 43 files (a flag on a native term that
two book rows share changes both rows). Each changed row's note gets an `x-check 2026-12-19: ...` part
that gives the reason and the suggested term. How each row changes depends on what the row records:

- *Spelling in a termbase cell* (10 rows: de Formschraege, Ueberlappung, Fraesen, geschweisstes
  werkstueck; fi kiinitysleuka, tasupotus; fr machoire, construction soudee; sv svetskontruktion; nl
  voedingsnelheid): the native term is corrected to the same word in its correct spelling, and the note
  keeps the export's spelling. The word and the termbase entry stay the same.
- *Wrong sense in a termbase cell* (`<lang>.tsv`): the native term and its IATE/TERMIUM source stay,
  the confidence drops to `low` (59 rows were `high` or `medium`; the note says which), and the note
  gives the suggested term with "needs a source and a native check". README's `low` already covers
  "we judged the match uncertain".
- *Book rows and catalog rows*: only the note changes. A book row says what a book prints, and a catalog
  row says what the app shows. Both stay true even where the word is the wrong one for the shop sense,
  so the native term and confidence are left as they are.

**Why.** The glossary's rule is that a native term has a source (a termbase entry, a book page, a
catalog message or a native review; `test_glossary.py` enforces it for `<lang>.tsv`). A term that a
model suggests is not a source. So none of the suggestions is put in as a native term. Each one is a
lead for the native speaker, written next to the row that it corrects. Lowering the confidence keeps
the export's ordering honest: a row that three views call the wrong sense should no longer be listed
first.

**Dropped.**
- *Fixing flags that only one view raised.* Left in the report: 73 flags with no agreed fix (a real
  problem with different suggested fixes, a flag the third view disagrees with or is unsure of), and 51
  that the glossary already records (a `low` cell or a sourced row whose note already says the same).
- *The Romanian `compensa` (offset) flag.* It is the reviewer term that the owner accepted on
  2026-12-18 (recorded in `native_review_fill.py` and the README). The owner decides it, not a
  cross-check. It is left unchanged and raised as a question on this PR.
- *Rewriting the stale cross-references* (for example a catalog note "differs from termbase:
  Formschraege" once the termbase cell reads Formschräge). Only the flagged rows change, so the diff
  stays reviewable; a later pass can refresh those notes.
- *Changing a catalog row's word.* That would misquote the app; the fix belongs in the SolidCraft or
  CamCraft catalog, by its translators.

**Cost to change.** The generators (`fill.py`, `book_fill.py`, `solidcraft_ui_fill.py`) write their
files from inputs that are not committed. A full re-run would drop these notes and the lowered
confidences. Before a re-run, carry the `x-check 2026-12-19` rows over (grep the tag). Undoing the PR
is a revert of 43 TSV files and this file.
