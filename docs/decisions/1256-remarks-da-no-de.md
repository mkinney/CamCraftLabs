---
issue: 1256
summary: "The audit after the merge of #1325: `for`, `to` and `bad` are words of Danish and Norwegian, and `Bad` the bath a German noun, so those phrases are words, not remarks"
---

<!-- provenance: decision record for the remark fix of the audit after the merge of #1325 (CamCraftLabs#1256); our own text. -->
## CamCraftLabs#1256 - The remarks of Danish, Norwegian and German

**Decided.** `remark()` in `scripts/glossary/suggestions.py` sets `for` and `to` aside in Danish and Norwegian, and
`bad` there too: beside `fine`, they no longer say that the text is an English opinion. In German, `Bad` written with
its capital is the bath, a word of the language, and no opinion; the lower-case `bad` there stays the English opinion.
The five phrases of the audit after the merge of #1325 (`værktøj for fine gevind`, `to fine gevind`, `galvanisk bad til
emne` in da, `verktøy for fine gjenger` in no, `heißes Bad mit Öl` in de) give a row again, as `main` before #1325 gave.

**Why.** The delta review of #1325 at `db77b67a` reproduced all five on the real glossary with a native `Yes`: #1325
made them a question where the `main` before it gave a row, because `for`, `to` and `bad` are words of these languages
too, and the round-2 rule read them as English words beside `fine` or `bad`. The review left it open as a P3
SHOULD-FIX: the shapes are rare, nothing wrong is written, and the person gets a line.

**Dropped.** Reading the case of every opinion word in every language: only German writes the noun with a capital, and
Danish and Norwegian write `bad` (the bath) in lower case, so the case rule works for `Bad` in de alone. A check of
every word against the words of the language in `data/glossary`: the glossary has few words of a language, and a phrase
of the reader is not in it, so the check would refuse most true phrases. Keeping the question for these five phrases:
that is the finding of the audit, and the reader did nothing wrong.

**Cost to change.** In da and no an English opinion that holds `for`, `to` or `bad` and no other trigger word (`fine for
chuck` there) now gives a row instead of a question, and the person who reads the row catches it, as every row is read
before the merge. In de, an English opinion with the capital `Bad` and no opinion or filler word of its own gives a row
too. Each choice is a set or a branch in `remark()`, with the tests of `test_suggestions_review.py`; the tests use the
small fixed glossary, which gains the da and no books of the audit, so no row of `data/glossary` is touched.
