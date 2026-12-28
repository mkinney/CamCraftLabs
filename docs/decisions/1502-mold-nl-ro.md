---
issue: 1502
summary: "mold (399): the nl rows go low with the reason because no source gives the casting words; ro takes formă de turnare as a second row, so both right words are accepted"
---

<!-- provenance: decision record for the two right words of the glossary term mold in nl and ro (CamCraftLabs#1502); our own text. -->
## CamCraftLabs#1502 - 'mold' in nl and ro: both right words, or one low word with the reason

**Decided.** The nl rows of *mold* (rank 399) become `low`: *matrijs* from NL-MIKRONIEK-1989 p. 66 and from
NL-TUD-GIETEN p. 18 keep word and source, and their note carries the reason; the count table and a bullet in
`nl-web.md` record it. In ro the casting word gets a row of its own: *formă de turnare*, `medium`, from
RO-TUIASI-TURNARE PDF p. 29, beside *matriță* (`medium`, RO-UORADEA-HARAGAS-2006 p. 730), and each row names the
sense it covers, so the word of an injection or pressing mold and the word of a casting mold are both accepted;
`ro-web.md` records it, and its count does not change. A test has a right sentence with each of the five words
(`tools/docs-i18n/tests/test_web_other_words.py`). The other six languages of CamCraftLabs#1496 are checked for
the term and keep their rows: fr *moule* and sv *form*, *formverktyg* and *gjutform* cover both senses; es and
zh-CN enforce no word; de and ja keep one enforced word each, with the limit named in the record (below).

**Why.** The docs-i18n check enforces a term when a `high` or `medium` row gives a word, and reports a translation
that uses none of them (`tools/docs-i18n/glossary.py`). The meaning of the term covers a molded or cast part, so a
guide that writes the casting word would be reported as an error: nl *gietvorm* and *mal*, ro *formă de turnare*
(the product-term agent rows of 2026-12-19 record these words, and the review of CamCraftLabs#1496 named them).
ro has a source for its casting word: the course PDF uses *formă de turnare* as the term (PDF p. 13, 29, 34, 95
and 123; p. 29 is cited), and the PDF was read for this decision. nl has none: an agent note is not a source
(`web-sources.md`), and the TU Delft casting article NL-TUD-GIETEN writes *matrijs* itself, so no page in the
repository gives *mal* or *gietvorm* for the term. Lowering is what CamCraftLabs#1496 did for 55 such words: the
row stays, the reason goes in the note and the report, and the check makes no other right word an error. For de
and ja the same shape is kept and recorded, not changed: the de book (DE-SW-SPRITZGUSS-2008) is not local to
verify p. 39, where its book-pass note already names *Gussform*, and the rejected-senses file of the book pass
says the general mold is wanted for de; ja has no source for *型*, its agent note shows on the page, and
`questions/ja.md` is at its limit of 25 cards.

**Dropped.** Lowering *matriță* in ro: unnecessary, the casting word has a source, and the enforcement stays.
Adding rows for *mal* and *gietvorm* without a source: an agent note is not a source, and the web rules refuse it.
A question card for nl instead of the lowering: the issue offers the low option with the reason in `nl-web.md`,
and the lowering follows the CamCraftLabs#1496 precedent. Changing the de and ja rows: above.

**Cost to change.** When the product terms enter the guide check (`compile_terms` reads `terms.tsv` alone today),
the nl rows can be raised again if a source for *mal* or *gietvorm* is found: the word, source and rank stay, and
only the confidence and note change, with the count table of `nl-web.md`. The ro row is one line; removing it
leaves the term `medium` through *matriță*, and the count of `ro-web.md` does not change either way.
