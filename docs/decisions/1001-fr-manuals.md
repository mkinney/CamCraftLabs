---
issue: 1001
summary: "French manuals pass: fr-manuals.tsv reads the French control and machine manuals for the shop sense; high only when two independent sources agree"
---

<!-- provenance: decision record for the French manuals glossary pass (CamCraftLabs#1001); our own text. -->
## CamCraftLabs#1001 - French control and machine manuals read for the shop sense

**Decided.** The new file `data/glossary/fr-manuals.tsv` holds one native term per row, with the
columns of `fr-books.tsv` (`rank term meaning language native_term source confidence note`),
`language` is `fr` on every row, and `source` is the manual id and the printed page. The 15 manuals
enter `book-sources.tsv` as `manual` rows with maker, title, edition and the first 8 hex digits of
the PDF's SHA-256. Confidence follows the pass-4 rule: `high` only where a second independent source
(another maker or another book) agrees and the note names it; one source gives `medium`; where a
manual uses another word than the glossary, both stay and the note says who uses which. A term whose
word is not found on any page in the shop sense gets no row.

**Why.** 184 of the 497 French terms had only a machine translation behind them (CamCraftLabs#1001),
and the French control and machine manuals of the local knowledge base had never been read for the
glossary. Every candidate was searched with its variants, the hit page was read, and the word was
accepted only where the page uses it in the shop sense; OCR-damaged text was not copied. The molding
and CAD terms of the machine-translation list stay without rows, as the issue expects: these manuals
are milling, turning and G-code manuals.

**Dropped.** `tilting table` gets no row: no page uses *table inclinable*; Hermle writes *orientable
et inclinable* of its circular-table option and Anilam *table rotative / basculante* for 5-axis
work, and neither is the term. The rejected words *approche* (lead-in) and *dégagement* (lead-out)
were not reused. Near-misses were left out: *soufflage* (air blast) appears only as maintenance and
taper cleaning, Anilam's *marquage* means highlighting a block, and *paramètre* in these manuals is a
machine parameter, not a design parameter. The agent word *pièce moulée* for casting is not used:
the manuals name the cast part *pièce de fonderie* (see the review fixes below), and *fonderie*
alone is the foundry or the process. The row for *flood coolant* (512) is taken out in the second
review round: no cited page gives the flood sense — EMCO p. 77 (M08/M09) and Anilam 4200T p. 115
(M8/M9) give the coolant function in general, with no flood-versus-mist distinction — so the
manuals offer no word for the term, and the sense stays with *arrosage abondant*
(fr-products-agent.tsv, rank 512).

**Review fixes.** The review of the first commit found sense errors of the kind this pass exists to
avoid: a page carries the same words as the English term but not the same sense. Every row was read
again on its page for the sense, with these results:

- *start hole* (112) gets no row. The term asks for the wire-threading hole, the hole the wire is
  threaded through; no page of the 15 manuals gives that sense, and none mentions wire EDM at all
  (no *enfilage*, no *électroérosion* on any page). The manuals' *avant-trou* is the pilot hole
  drilled before a milling cycle (Anilam 5300 p. 110, G178), a different sense, so the row is taken
  out rather than kept low: a low row would still offer the wrong word for the term. The pilot page
  keeps its own word *trou d'enfilage prépercé*.
- *casting* (320) now reads *pièce de fonderie*, the wording of the page for the part
  (SINUMERIK-ISO-TOURNAGE p. 83, *pièces de fonderie*, cited in the singular the file uses); the row
  had *fonderie*, which is the foundry or the process, not the part. FANUC-16I p. 1006 writes
  *pièce brute de fonderie* of the raw cast part before machining; both pages name the part, so the
  row stays high with the note naming them.
- *thread depth* (478) gets no row. The row claimed *profondeur de filetage* for the axial thread
  length; every page that uses the term gives it radially (SINUMERIK-ISO-TOURNAGE p. 91, *valeur
  radiale*; Anilam 4200T p. 132, 134, 135, *profondeur de filetage par côté*), and no page gives it
  for the axial length. The axial length is another word, *longueur de filetage* (FANUC-16I p. 113)
  or *longueur du filet*, so the term gets no row here rather than a row for the wrong sense.
- *flood coolant* (512) drops to low. EMCO p. 77 (M08/M09) and Anilam 4200T p. 115 (M8/M9) give the
  coolant function in general, with no flood-versus-mist distinction; the second review round takes
  the row out entirely, because a low row would still offer *arrosage* where no cited page gives the
  flood sense (see Dropped).
- *air cut* (543) is re-cited. The page the row cited, Anilam 5300 p. 257, uses *usinage à vide* for
  the tool cutting air at sharp corners during radius compensation, the other sense of the English
  word; the trial-run sense the term asks for is *essai à vide* (p. 380, the run before producing
  pieces) and *passages à vide* (p. 353), so the row now cites *essai à vide* p. 380 and the note
  names the other readings. EUROTURN-NUM1040 p. 18 (*enregistrés à vide*, the first run before the
  first piece) supports the same sense in another manual.

The other 32 rows were read again on their pages: each page uses its word in the shop sense of the
English term, and each *agrees with* claim was checked on the cited page (the WFT pages are the
printed pages the book pass cites; the term stands on them).

**Review fixes, second round.** The review of the fix round found two more points; both are answered
here, and every row was compared once more with the other fr-*.tsv files of the folder:

- *flood coolant* (512) gets no row: the row is taken out, because no cited page gives the flood
  sense (see Dropped).
- The notes of *ball end mill* (501), *quench* (516) and *stock block* (545) now name the word
  fr-products-agent.tsv already holds for the rank — *fraise hémisphérique*, *tremper* and *bloc
  brut* — as the issue asks where the files disagree. The note of 501 also stops offering *frais
  boule*: read on the page itself, Anilam 5300 p. 323 prints the tool name FRAIS BOULE inside a
  program example, a misprint of the manual; the page's own well-formed names are *fraise à pointe
  en boule* and *fraise à pointe hémisphérique* (p. 251), and those are what the note offers.
- Where another file has a different French term for the same rank, the note now names it: *pièce
  moulée* and *usinage 5 axes* (fr-gaps-agent.tsv, ranks 320 and 389), *relatif* (540), *usinage à
  vide* (543), *fraise hémisphérique* (501), *tremper* (516) and *bloc brut* (545)
  (fr-products-agent.tsv). The file now holds 34 rows.

**Cost to change.** `scripts/glossary/termbase.py` does not read `fr-manuals.tsv` yet; folding it
into `lookup` and `export` needs a new file kind there and a test for it. The rows copy `rank`,
`term` and `meaning` from `terms.tsv`, `terms-more.tsv` and `terms-products.tsv`, so a renumbering
of those files touches this one too.
