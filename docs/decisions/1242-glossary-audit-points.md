---
issue: 1242
summary: "The points left from the review of the glossary page: the EUR-Lex citations in notes are cut, one stale mark no longer stops a reader's whole text, the first click on the issue link is kept, nb and zh get their language on the first visit, the SURE label matches the legend; the two old pictures are still to renew"
---

<!-- provenance: decision record for the points left from the review of #1227 (CamCraftLabs#1242); our own text. -->
## CamCraftLabs#1242 - The points left from the review of the glossary page

**Decided.** Six of the seven points, as one pull request. The pictures (point 7) remain, so the issue stays open:

1. *Terms without a word.* Already done by CamCraftLabs#1243 before this PR: `load()` keeps every term of the term
   files, the page marks the 41 that have no word yet ("Open: no word in any language yet", the open count and the
   open filter), and `open_terms()` counts them as `glossary.js` does. Nothing changed here; checked against
   `terms.tsv`, `terms-more.tsv` and `terms-products.tsv` (568 terms, 41 open).
2. *EUR-Lex citations in notes.* Cut from the 16 notes of the shown words (nl 9, sv 5, ro 2) in the data files, and a
   test now refuses any note of a shown word that names `EURLEX`. Two rows depended on the EUR-Lex agreement for
   their standing: the sv `control` note now names `SV-MFGGUIDE-ORDLISTA`, a real publisher of `Styrsystem` in
   `sv-web.tsv`, and the nl `spindle` row lost its only second source, so its confidence goes from `high` to
   `medium` as the rule of `test_glossary.py` asks. The EUR-Lex rows themselves stay in the data files: the decision
   of CamCraftLabs#1225 brings them back when someone has read the terms.
3. *The lost first click.* The name field now listens to `input`, not `change`: the panel updates while the reader
   types, and no longer replaces the issue link between the first press and release of the click on it. The
   native-speaker box keeps `change`.
4. *First-visit languages.* `firstChoice()` maps `nb` and `nn` to `no`, and a plain or simplified `zh` to `zh-CN`,
   the two codes the glossary has. A browser that asks for Traditional Chinese (`zh-TW`, `zh-HK`, `zh-MO`, `zh-Hant`)
   does not get the simplified column for it, also not through the plain `zh` that such a browser lists as well: with
   no other language of the glossary it shows the four default columns, as before.
5. *One stale mark.* `page_feedback.py` lists every line that does not fit the glossary (unknown language or term, a
   word that has changed since, a review already there, "right" without a word) on standard error, skips it, and
   converts the rest; it refuses the whole text only when the reader is not a native speaker or a line does not fit
   the form. When two lines that fit name one term, both are listed and skipped: the tool cannot know which one the
   reader meant, and the first one must not become a native review. `suggestions.py` reads the same parse and follows.
6. *The SURE label.* Grade 3 now reads "book, termbase, school, maker or reviewed catalog", the wording of the
   legend of `glossary_page.py`.
7. *The two pictures: not done here.* `docs/images/glossary-390-light.png` and `glossary-1200-dark.png` were taken
   before the languages got their web sources, and they are still the old ones. CI makes new ones in each run of the
   `site` job (`scripts/site/glossary-test.mjs`, artifact `glossary-screenshots`); somebody has to commit them. The two
   `glossary-suggestions-*` pictures are newer than that change and stay.

**Why.** The audit of #1227 collected these points after three review rounds; each was reproduced before the fix.
The EUR-Lex decision of CamCraftLabs#1225 says the terms of that source are not on the page, and a note that quotes
them publishes the very words the decision leaves out, so cutting them is the fix that keeps the decision true.

**Dropped.** Letting the decision say that citations in notes stay: the notes would still quote EUR-Lex for its words
("toevoer", "besturingssysteem"). A word that another source has as well can stay in a note under that source, as
"toevoer" does in the notes of nl `feed` that cite MARKOV-1984 and IATE. Skipping only the exact stale-mark case in
`page_feedback.py` and keeping the other refusals whole: every per-line mismatch has the same shape, and the reader
loses the same good lines.

**Cost to change.** The EUR-Lex rows come back by removing one entry of `LEFT_OUT` in `glossary_data.py`; the cut
notes would then be worth restoring from the history. The alias map in `glossary.js` grows with any new language
code the glossary does not use verbatim.
