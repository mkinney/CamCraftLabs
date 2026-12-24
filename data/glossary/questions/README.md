<!-- provenance: format of the question cards for native readers (CamCraftLabs#1244); our own text. -->
# Questions for native readers

One file for each language, at most 25 cards, the most useful first. A card asks which word a shop says when the pages
that we read did not settle it, or when they disagree with an earlier answer of a native reader.

```markdown
## sv-217

- **Term:** peck
- **Meaning:** drilling in steps, backing out to clear chips
- **Our word:** stick
- **Other word:** urspåning, steg
- **Sentence:** Borra med 3 mm per ___ och lyft ur borren.
- **Why we ask:** one line in English
```

- The heading is the language and the rank of the term. It is the id of the card: an answer names it.
- All six fields are there, in this order, each on one line. `Term` and `Meaning` are the words of the term files.
- `Our word` is what the glossary has now, `(none yet)` if it has nothing. `Other word` can be several, with commas.
- `Sentence` is our own example, written by a model, with `___` for the word. A reader may also correct the sentence.

`python3 -I scripts/glossary/questions.py sv` prints the cards of a language as a TSV with empty `answer` and
`reader_note` columns: a review sheet, or the input of a bot. Nothing sends the cards by itself. An answer goes into
`<lang>-review.tsv` with its date, like the earlier native reviews. Then the card is deleted.
