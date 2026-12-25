---
issue: 1256
summary: "Suggestions of readers, the findings of the round-2 review of #1282: an opinion inside a remark, the record files give a row with the record, a cut full stop is told to the person, the country of the language itself"
---

<!-- provenance: decision record for the round-2 review fixes of the button "Got suggestions?" (CamCraftLabs#1256); our own text. -->
## CamCraftLabs#1256 - Suggestions: the findings of the round-2 review of #1282

The six findings of the review at ec458788 that the merge left, one choice each. The rule behind all of them is the
one of #1256: a word from outside reaches a row only through a check, and every unclear text ends at the person who
reads or at a question, never in a silent wrong row.

**An opinion inside a sentence is a remark.** `is` is out of `IN_WORDS`: no word of any language of the glossary has
it as a separate word (checked over the 17,436 stored words), so `nyttord is more common` is a remark. `looks` and
`seems` join `FILLER`, so `looks fine` and `seems bad` are remarks. And `fine` or `bad` in a text with a comma or a
semicolon, or of more than two words, or beside a name of a language (`bad Swedish`), is a remark. Why: the review
found that all six of its examples gave a starred word where the review of #1257 had a remark. Dropped: putting every
language name in `FILLER`, which is never complete; calling every text with `fine` or `bad` a remark, which would
break `fine corsa`, `passe fine` and `Bad`. In Italian, French, Danish and Norwegian `fine` is a word of the language,
so there the number of words does not count (`filettatura a passo fine`, `rugosité très fine`), unless `bad` or an
English word of `ENGLISH` stands beside it (`fine for chuck`). The cost: in the other languages a reader who means a
word of three or more words with `fine` or `bad` in it gets a question, and in these four an English remark with
`fine` and none of those words gives a row that the person reads (`is it a word, and no remark?`). No stored word is
called a remark.

**Only `rejected-senses.tsv` refuses a row; the other record files give the row and name the record.**
`rejected-senses.tsv` is the book pass read against the sense the term wants (it has the `sense_wanted` column), so
it refuses, except a word that the glossary shows for the term: a reader who writes that word confirms it, as the
mark `right` does (3 of its 124 records: `boss = ressalto` and `counterbore = rebaixo` in pt, `countersink = зенковка`
in ru). The other `*rejected*.tsv` files say of themselves that they are "a record of the page, not a ban": they
give the row, and the person reads every record of the word with the sense it gives. The word as the reader wrote it
is looked up too, so a record with a note in brackets (`masa mendahulu (lead time)`) is found when the bracket is
cut from the word. Why: the review measured that 434 of the 652 stored rejected words gave a row before #1282 and
none gave one after it; three records say "right sense" and 39 "near sense", so "it names another thing" was not
true of them, and `--write` could not take the word when the reader was right. Dropped: refusing every file, which
is the choice of #1282 that the review found too far; naming only the first record, because one word stands in more
than one file (`origine` of `datum` is in two). The cost: a word the page read in another sense reaches `--write`
unless the person reads the line; the line is the guard, as it has been since #1257. The sweep, with
the word alone, with a full stop, with a note in brackets, and with a full stop before the note: the 593 records of the
other files that have a term give a row with their file named, and 121 of the 124 of `rejected-senses.tsv` refuse. One
gap is left: 8 Malay records that hold a bracket themselves are not named when the reader writes a second note after it.

**A cut full stop is told to the person.** The one full stop at the end stays the end of the reader's sentence
(`nyttord.` reads, as the review of #1257 asked), and every suggestion whose word ends in a cut full stop, from the
free text or from a mark of the page, gets a line: the stop is read as the end of the sentence, so an abbreviation
(`innendurchm.`) loses its stop and the person catches it. Why: the round-2 review found the abbreviation reaches a row with no word of its own; `main` before
#1282 refused every `X.`, which is the bug the review of #1257 found. Dropped: refusing every word that ends in a
stop, which is that bug again; keeping the stop for abbreviations, for no rule tells an abbreviation from the end of
a sentence and the glossary holds no word with a stop. The cost: one line per suggestion that ends in a stop.

**The country of the language itself is set aside.** `PLACES` gains the countries and the written forms of each
language in the language itself: `Deutsch (Österreich)`, `Norwegian (Bokmål)`, `Japanese (Japan)`,
`Spanish (España)`, `Swedish (Sverige)`, and so on; `Mandarin Chinese` is zh-CN. Why: the review listed the four
names that gave the question. Dropped: a country in a script that is not Latin (`Japanese (日本語)`), which gives
the question as every other text in brackets does, because a guess about the script is what #1282 refuses;
`Norwegian (Nynorsk)`, the other written standard, because the names of `no` are Bokmål; and
`Mandarin` to zh-TW, which the page does not have as a name. The cost: a reader who writes the country in another
script gets the question.

**Open for the owner.** The label choice of #1257 (`translation-feedback`, `documentation` and `needs-owner`, so the
pick order skips the issue) has not been asked of the owner; it stays open on #1256. Part 2 of #1256, for people
without a GitHub account, waits for the owner too.

**Cost to change.** Each choice is a set or a regex in `suggestions.py` or `suggestion_langs.py`, with a test of
`test_suggestions_review.py`; the tests use a small fixed glossary, so no row of `data/glossary` is touched.
