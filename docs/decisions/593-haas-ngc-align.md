---
issue: 593
summary: "Shop-term glossary: the 2025 Haas NGC manuals aligned in English, Polish and Italian, as low vendor rows"
---

<!-- provenance: decision record for the Haas NGC manual alignment of the shop-term glossary (CamCraftLabs#593); our own text. -->
## CamCraftLabs#593 - Shop-term glossary: the 2025 Haas NGC manuals aligned in English, Polish and Italian

**Decided.** The December 2025 Haas NGC mill and lathe operator's manuals in English, Polish and Italian
have the same pages and the same section, figure and table numbers. For each of the 57 terms of the
gap report, the English edition gave the section, figure or table, and the Polish and Italian word was
read at the same place. Each row is one term, with the printed page in `source` and the section at the
start of the note. No sentence of the manuals is copied.

**A new file kind, `<lang>-vendor.tsv`.** Rows from a maker's own translation of its manual go in their
own file, origin `vendor-manual`. They are always `low`, and the exporter reads them after the books,
termbases and catalogs and before Wikidata (`termbase.ORIGINS`). The pass-3 rows of the same Polish and
Italian mill manual (5 rows) moved from the book files into the new files, with their section.

**High-risk senses first.** The manual keeps some pairs apart and confuses others:

- *Spot drill*: Polish keeps the spot drill (*wiertło punktowe*, § 4.40) apart from the centre drill
  (*wiertło centrujące*, § 5.20). The Italian tool type is a centring word (already rejected in pass 3),
  and the lathe tool table uses a drilling-machine word (rejected).
- *Counterbore*: Polish uses conical and cylindrical reaming words, and Italian uses boring and a
  misspelt countersinking word. All are rejected. The manuals do not use *countersink*.
- *Peck*: the Polish cycle name means percussion drilling (rejected in pass 3). The Polish word for one
  peck (*dziobanie*) is kept as `low`; it is literal, and no Polish book in the library checks it.
  Italian uses *foratura a intermittenza* throughout.
- *Work offset and tool length offset*: kept apart in both languages (§ 4.42 and § 2.8, lathe § 6.85).
- *Climb*: both languages use a literal word for going uphill (rejected). The manuals do not use
  *conventional milling*.
- The check also found *setup* translated as a software configuration or setting (§ 4.38) and an
  allowance translated as a tolerance (G71); both are rejected.
- *Ramp* and *contour*: the Italian ramp word is the rise of an arc into a thread, and the Polish contour
  word is the programmed path, not the operation. Both are rejected. The Italian contour word has the
  same sense here, but a book supports it, so only its vendor row is left out.

**Why.** The same manual in three languages fixes the sense: the word sits at the same section as the
English term, so a pairing is not a guess. The translation is machine-made, so a word that a book
already gives confirms that word, and a new word is only a hint. A translator should read a book first.

**Dropped.** Counting the help *balloon* of the control screen or *rigid tapping* as CAD terms (both
are rejected). Words from the program comments where the English comment has no shop term. Moving the
other vendor-manual rows (Heidenhain, the 2023 Haas de, es and fr manuals) out of the book files: this
pass did not judge their translations, so moving them is a separate choice.

**Cost to change.** The vendor files can be dropped as a whole, and the rank is one list in
`termbase.py`. A native machinist's review replaces the confidence of these rows.
