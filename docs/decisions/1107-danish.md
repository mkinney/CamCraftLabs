---
issue: 1107
summary: "Danish completes both Moldability catalogs; a mold is støbeform and never form alone, an undercut is modslip and a wall thickness godstykkelse, where Machinability has the words of cutting; one word per thing in senses/da.json"
---

<!-- provenance: decision record for the Danish Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Moldability in Danish

The format, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md).
This file records what the Danish PR adds.

**Decided.**

- *Words* are in `scripts/plugin-text/senses/da.json`. A word that both plugins use is that of Machinability
  (`words/da.json`): a boss is a *knast*, though the glossary has *skruebøsning*, and a finding is an *anmærkning*.
- *Two words differ from Machinability on purpose.* An undercut is a *modslip* and a wall thickness is *godstykkelse*:
  the glossary has them for molding, and `words/da.json` says so.
- *A mold is a "støbeform"*, and *form* stands only in compounds (*formhalvdel*, *formhulrum*). A shape is a *facon*, so
  that no text can mean both.
- *A cavity or a master that is scaled for the shrinkage is "forstørret"* where it is larger than the part. The title of
  RESIN-SCALE says *skaleret*, because the factor can be below 1.
- *Filled values* get no article, no ending and no genitive -s. `tests/danish.rs` holds the last of these.
- *Numbers* keep the decimal point and the comma of the English (`5,000`), as in every other catalog. A Danish reader can
  take that comma for a decimal one; a change would be for all languages together.
- *One text of the Ukrainian catalog changes too*: `air.thin` said that the grid reads a thin rib wider by a step, and it
  reads it a step wide. The first Danish text had the same fault.

**Why.** Danish is the next language of the issue: Machinability has it since #1561.

**Dropped.** *Underskæring* for an undercut: it is the word of cutting. *Værktøj* for a mold, but for *topladeværktøj* and
*trepladeværktøj*, which are the glossary's.

**Cost to change.** A native speaker's correction edits the text and marks it `reviewed`, and the tool never replaces
such a text.
