---
issue: 1223
summary: "glossary web-source pass: `<lang>-web.tsv` with its own source list and licences, read by two readers; no Wikipedia, no page that refuses automated reading, no text hosted without its owner; `high` needs two publishers"
---

<!-- provenance: decision record for the web-source glossary pass (CamCraftLabs#1223); our own text. -->
## CamCraftLabs#1223 - Shop terms from open public pages

**Decided.** Languages with no book in the library get their terms from open public pages. Each language has files of its
own: `<lang>-web.tsv` (columns of the book files), `<lang>-web-sources.tsv` (URL, licence as stated, date read),
`<lang>-web-rejected.tsv` and `<lang>-web.md`. `termbase.py` reads the rows as books, so docs-i18n enforces the `high` and
`medium` ones.

- One reader proposes a word with the place, another opens the same place and checks the sense. Both are AI agents.
- `high` needs two independent publishers. Two papers of one university or two decrees of one government are one.
- `low` for a near or unclear sense, a private page, and a company page that is probably a translation.
- Left out: Wikipedia; every site whose robots.txt or terms refuse automated reading, and every site that answered 401 or
  403; texts that somebody else than the author, school or publisher put online.
- Only single terms are committed, never the sentence.

**Why.** The guides of eight languages had shop words with no source (CamCraftLabs#1223). A word that a school or a termbase
uses can be checked by a reader; a model's word cannot. The licence is written down per source because most pages state
none, and a later publication of the glossary has to look at it.

**Dropped.** Wikipedia rows as `low`: the articles are often translations, and the issue asks for schools, standards bodies,
termbases and makers. New rows in `book-sources.tsv`: every language PR would edit the same list.

**Cost to change.** The files of a language can be deleted as a whole; its pages keep their words, and `check` then stops
asking for them.
