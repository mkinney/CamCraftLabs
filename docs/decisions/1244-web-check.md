---
issue: 1244
summary: "Web check of doubtful glossary words: when an older row of one publisher becomes `low`, how a maker's translated page counts, and the format of the question cards for native readers"
---

<!-- provenance: decision record for the web check of doubtful glossary words (CamCraftLabs#1244); our own text. -->
## CamCraftLabs#1244 - Doubtful words checked on the web

**Decided.** Languages that have books and termbases now also have the `<lang>-web*` files of CamCraftLabs#1223, for the
words that a second model called wrong and for the first 150 terms with a weak source. The rules of
[1223-web-sources.md](1223-web-sources.md) hold, with these additions:

- A maker's page that is, or may be, a translation is `low` alone. It can be the second publisher beside a page that was
  written in the language. An older `high` or `medium` row of another publisher can be the second one too.
- Two pages with the same text, one maker's text in two magazines, or a thesis made at a maker and that maker's pages are
  one voice. All pages of one publisher are one.
- An older `high` or `medium` row becomes `low` only when both readers call the word wrong or too narrow, the word has one
  publisher, and another word has two. Its note keeps the old value, the date and the reason. The row is not deleted.
- A word that a native reader settled is never changed. A word that the translator's rules of a language refuse, from the
  answers of its native reader (`tools/docs-i18n/rules.d/<lang>.md`; only Dutch has them), becomes `low`. A refusal that is
  only in `<lang>-review.tsv` changes no row: in Romanian the books and pages often use the refused word (*ajustaj*, *avans*,
  *așezare*). The reader's own word is read first, and both stay.
- A word for a part or one kind of the thing is a near sense, `low`, when it would be the only word that the check accepts:
  Dutch *klauw* is the jaw of a chuck, and would make the right word for a vise jaw an error. The same holds for a word that
  covers one of two shop senses of the term (Italian *orbitazione* is the EDM orbit, not the view), for a phrase whose
  qualifier would make the bare word an error (Spanish *pestaña de sujeción*), and for one of two spellings (Korean
  *노오즈*, *노즈*).
- What stays open is a card in `data/glossary/questions/<lang>.md`. The format is in the README of that folder, and
  `scripts/glossary/questions.py` is its one reader.

**Why.** The docs pipeline accepts each `high` or `medium` word, so a wrong row of one translated manual lets a wrong word
pass. `low` takes it out of the check and keeps the record. A hint of a model is no source, and that a reader never met a
word does not prove it wrong: such hints are *partly right* and change nothing.

**Dropped.** Deleting the wrong rows: the book does have the word on that page. Counting two translated pages of two makers
as `high` in these files, as pass 4 does for manuals aligned with their English edition: web pages have no such edition
beside them.

**Cost to change.** The `<lang>-web*` files can be deleted as a whole. A lowered row has its old value in the note. A new
card format needs a change in `questions.py` and in the files that exist.
