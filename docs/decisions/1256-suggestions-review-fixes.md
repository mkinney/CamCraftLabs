---
issue: 1256
summary: "Suggestions of readers, the fixes of the reviews of #1257: a plain dash splits a list, words of other languages and a full stop at the end, a note in brackets, no star for more than one native language, every rejected-sense file is read, more language names"
---

<!-- provenance: decision record for the review fixes of the button "Got suggestions?" (CamCraftLabs#1256); our own text. -->
## CamCraftLabs#1256 - Suggestions: the fixes of the reviews

The seven nits of the reviews of #1257, one choice each. The rule behind all of them is the one of #1256: a word from
outside reaches a row only through a check, and every unclear text ends at the person who reads or at a question, never
in a silent wrong row.

**A dash with a space on each side splits a list.** `LINE` now has the separator ` - ` (and ` – `, ` — `) beside `=`,
`:`, `->` and the full-width signs. Why: the review of 0a602f33 found that `chuck - nyttord` as the only line gave the
row the word `chuck - nyttord`. A hyphen inside a word (`spänn-chuck`) is no separator, because the spaces are needed.
A remark after the dash is still a remark. Dropped: splitting on a dash without spaces, which would cut every
hyphenated word.

**`fine`, `bad` and `is` are IN_WORDS, and `would`, `say`, `bra`, `stämmer` are TALK.** Why: the reviews found that
`chuck = fine corsa`, `chuck = Bad` and `chuck = stämmer` were called a remark or taken for a word wrongly. The three
are words of other languages, so in a phrase they are no remark; alone they are no word either (one_word reads TALK),
so the reader gets the question. `would`, `say`, `bra` and `stämmer` are opinion words: `I would say nyttord` and
`chuck = bra` end at the question. The cost: a reader who means the English word `fine` alone gets a question, and a
reader who writes `chuck = bad` as an opinion gets a row a person reads and drops. Chosen because the audit put the
lost word first. Dropped: judging a whole phrase by its first word, which would call `fine corsa` a remark again.

**One full stop at the end is the end of the reader's sentence.** `word` cuts one trailing `.` (`nyttord.` gives
`nyttord`); `remark` cuts the trailing dots of each word, so `chuck = no.` stays a remark. Why: the review of 0a602f33
found that `chuck = nyttord.` was refused with no question for the reader. `...` and `x..` still fail. Dropped: cutting
every dot, which would read an abbreviation as a word.

**A note in brackets at the end of a word is not part of the word.** `chuck = nyttord (in a lathe)` gives the word
`nyttord`, and the person is told that the note stays on the issue. Why: the same review found that the bracket went
into the word. Only a bracketed group at the very end is cut, and only when a word stays; the note is on the issue
either way, because a row names the issue and keeps no note.

**More than one language with "native: Yes" gets no star.** The star needs one language in the field; with more, no row
is starred and the person is told to ask on the issue which language is the reader's. Why: the last audit found that a
`Yes` to `Swedish (sv), German (de)` starred both. The rows still go to `<lang>-reader.tsv`, always low. Dropped:
guessing the language of the first mark.

**Every `*rejected*.tsv` file is read, and the row names the file.** Besides `rejected-senses.tsv`:
`rejected-senses-products.tsv`, `rejected-senses-vendor-2.tsv` and the `<lang>-web-rejected.tsv` files. Why: the last
audit found that a word of another record could reach a row with no hint. The refusal names the file so the person can
read the sense. These files are a record, not a ban, so the hint is for the person, never a silence of the script.

**More language names are understood.** A qualifier that is no code (`Swedish (Finland)`, `Spanish (Mexico)`), the word
`language` after a name (`Swedish language`), `Mandarin` (zh-CN, the standard speech as the page has it) and `Flemish`
(nl, Dutch in Belgium) are read. Why: the review of 0a602f33 listed them. A text that is still not understood in full
gives no row and the question, as before; `Klingon (Empire)` is still out. Dropped: mapping `Mandarin` to zh-TW, which
the page does not have as a name.

**Open for the owner.** The label choice of #1257 (`translation-feedback`, `documentation` and `needs-owner`, so the
pick order skips the issue) has not been asked of the owner; it stays open on #1256. Part 2 of #1256, for people
without a GitHub account, waits for the owner too.

**Cost to change.** Each choice is a set or a regex in `suggestions.py`, `suggestion_form.py` or `suggestion_langs.py`,
with a test of `test_suggestions_review.py`; the tests use a small fixed glossary, so no row of `data/glossary` is
touched.
