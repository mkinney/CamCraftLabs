---
issue: 593
summary: "glossary second pass: book rows for hi id th he bg tr (and sv, ro) with page, the first-pass rows after a high-risk review (centre-drill and deep-hole words rejected, kept apart in `rejected-senses.tsv`), Hindi from two public PDFs (NIMI, BIS) read as page images, Wikidata labels (CC0) as `<lang>-wikidata.tsv`, always `low`; he id th book-only languages; no Romanian `keep-english` from books"
---

<!-- provenance: decision record for the second shop-term glossary pass (CamCraftLabs#593); our own text. -->
## CamCraftLabs#593 - Shop-term glossary, second pass: weakest languages, Wikidata, high-risk senses

**Decided.** The second pass fills the seven weakest languages (hi id th he bg sv tr) and two
Romanian terms. It adds:

- the first-pass book rows of id, th, he, bg, tr and sv (read 2026-12-19, term and page only), after
  a high-risk review, as `<lang>-books.tsv` with the note `first pass 2026-12-19`;
- new book rows with the note `second pass 2026-12-19`, high-risk terms first (rapid, dwell, climb
  and conventional, feed, lead-in and lead-out, peck);
- `<lang>-wikidata.tsv` (hi he id sv): labels of Wikidata items, source `wikidata Q<id>`, always
  `low`, only where no book filled the term;
- he, id and th as book-only languages: book and Wikidata files, no `<lang>.tsv`, because IATE and
  TERMIUM do not cover them.

High-risk review of the first pass: the bg, he, tr and th words for *spot drill* name a **centre
drill** (a different tool), and the bg, he and th words for *peck* mean **deep-hole drilling**. Low
confidence says that a word is uncertain, not that its sense is known to be wrong, and the exporter
offers every native term. So these seven words are in `rejected-senses.tsv` (word, page and the sense
the page gives), not in a `native_term` column, and a test fails when any row but an app UI string
offers one for that term.

The same rule moved eight more words there, whose notes said that they are not the wanted sense: tr
*datum*, *lead-in*, *lead-out* and *stepover*, he and id *helix*, id *datum* and hi *deburr*. A `low`
row may name a near sense in its note; it may not deny the wanted one. A test holds this for hi id th
he bg tr, whose book rows all came with this pass. Older rows of other languages with such
notes are not changed here.

The bg, th and tr words for *helix* may also name only the curve. Their pages were not read again, so
they are not in `rejected-senses.tsv`, which records what a page shows. They are `low` with the note
`sense not confirmed`, so `camcraft_terms.resolve` proposes none of them. Every `low` book row of these
six languages now has a note beyond the pass name; a test holds this.

Setup rows that mean clamping say `sense: clamping` and are `low`, as for any nearby sense. In Turkish, *havşa*
(countersink) was found for counterbore and not used.

Terms with no rank of their own (tool length offset, revolute, slider, cylindrical joint, rigid)
are filed under the ranked term (`offset`, `joint`) with the sense in the note, because the file
checks allow only ranked terms.

Romanian: no Romanian book in the library keeps the English word for stepover, ramp or peck, so no
`keep-english` row was added from books. That status stays the native reviewer's.

**Sources and licences.**

- Hindi has no source in the library. Two public PDFs from the publishers' sites were read: the
  NIMI *Machinist* 1st-year trade practical (Hindi, 2022, Directorate General of Training) and the
  Bureau of Indian Standards English-Hindi technical glossary. Their text layers are broken, so
  the cited pages were read as page images. As with every book, only a single term and a page are
  recorded. The BIS glossary is a general standards glossary, so its rows are at most `medium`,
  unless a second source agrees (*thread*, which NIMI confirms, is `high`).
  Its *Feed* entry (filling or feeding in general) was not used for the cutting feed, and its
  single *Weld* row is misaligned, so *weld* comes from its compound entries and is `low`.
- Wikidata labels and aliases are CC0. An item is used only after its English description was read
  for the shop sense. For example, *rigid body* was not used for the rigid joint type, and
  *hatching* is the drawing technique (said in the note).
- The Haas online operator manuals (sv, tr) were tried as bilingual vendor manuals. The site refused
  automated fetches (HTTP 403) and the PDFs are over the fetch limit, so none are cited.

**Why.** Hindi had no sourced word at all, and Indonesian, Thai, Hebrew and Bulgarian were next.
A word that changes what the machine does (a centre drill for a spot drill) is worse than a blank
cell, so the review checked those senses before it counted coverage.

**Dropped.** Committing the first-pass rows of the other 22 languages in this PR: they were not
reviewed for the high-risk senses in this pass. Machine-reading the BIS glossary text: the Hindi
glyphs extract wrongly. Taking Wikidata rows where a book row exists.

**Cost to change.** Rows are plain TSV. `book_fill.py` rewrites a language's book file from a local
review folder. The Wikidata files are separate and can be dropped as a whole. No native speaker
has checked any new word; a native review would replace these rows' confidence, as `ro-review.tsv`
does for Romanian.
