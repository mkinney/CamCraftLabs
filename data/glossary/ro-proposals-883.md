<!-- provenance: glossary-change proposals from the Romanian pilot of CamCraft's user guide
(CamCraftLabs#883); our own text, by the agent labs-q883-qwen4. Nothing here is applied. -->
# Romanian glossary proposals from the #883 pilot

Proposals only. No row of `data/glossary` changes until someone who reads Romanian decides. Each proposal names
the term, what the pilot's text needed, and why the rows of today do not cover it. The evidence is the run of
`tools/docs-i18n check` on `pilot/docs-i18n` at CamCraft `1a74f4d42a` (see `pilot/docs-i18n/check.json`).

## The five enforced terms the pilot could not satisfy (23 violations)

1. **face** (18 violations). Today's ro rows give only the phrases *față a suprafeței*, *suprafață frontală* and
   *strunjire frontală* (RO-VOICU-1989). The guide says "face" as any bounded surface of a solid: *fața de
   montare* (the mounting face), *fețele exterioare* (the outside faces), *fețe înclinate* (angled faces).
   Proposal: add *față* as a use row for the general sense, with a note that the plural *fețe* is the usual form.
   Note for whoever reads this: the check compares the whole short word *față* (4 letters), so even a *față* row
   will not match *fețe*; the row may need a note, or the check may need a stem rule for short words. A Romanian
   reader should decide which.
2. **condition** (2 violations). The row gives *regim de așchiere* (the cutting condition, e.g. AGIE_QN2). The
   guide also says "these conditions apply", where the conditions are rules, not a regim. Proposal: keep the row
   for the cutting sense and add a note (or a second term, e.g. *condiție* for the rule sense) so the two senses
   are told apart; do not let *regim de așchiere* be pushed into the rule sense.
3. **blind** (1 violation). The row has only *gaură înfundată* (blind hole). The guide has a blind **pocket**
   (*buzunar înfundat*). The zh-CN pilot met the same gap. Proposal: add *buzunar înfundat* for the pocket sense.
4. **air** (1 violation). The row has only the phrase *așchiere în gol* (cutting in air). The guide has the
   adjective: "air tails" (*cozi din gol*), the tails of wire left outside the part. Proposal: add *din gol* or
   note the adjectival use, so *așchiere în gol* is not forced into "air tails".
5. **axis** (1 violation). The row gives *axă*. The check wants the whole short word *axa*, so the natural
   plural *axele* and *axelor* can never match ("triada axelor WCS"). Proposal: a note on the row that the
   plural is *axe*, and a decision on the check's whole-word rule for short words (the same rule already blocks
   *cote* for *cotă* and *file* for *filă*).

## Senses the guide uses that the rows do not cover (declared `other_sense`, 56 times)

These are not violations (the translator declared them), but each is a sense of the term with no Romanian row.
A Romanian reader may want rows or notes for them:

- **control** (6): a UI control widget ("the turn and Align WCS controls"); the rows name the machine's control
  unit (*Comandă CNC*, *sistem de control*). The meaning covers the widget; no ro word does.
- **cut** (4): inside product names kept in English (*Agie Classic Cut 2S*, *Cobra Cut*), never translated.
- **square** (7): the shape *pătrat*; the rows are about squaring a work or a right angle.
- **clearance** (5): a physical gap to check against real hardware, and a run-out clearance; the row is the
  programmed safe height (*înălțime de lucru sigură*).
- **contour** (4): as an adjective or inside names where the row's noun does not fit.
- **rough** (3): the role label **rough** of a page, kept in English.
- **path** (7): a file path, not a toolpath (*traseu*); the rows are the toolpath sense.
- **table** (2): a data table (*tabel*), not the machine table (*masa mașinii*).
- **fit** (2): an encumbrance ("must fit that span"), not a tolerance fit.
- **thread** (2), **bore** (1): verb and adjectival uses the noun rows do not cover.
- **round** (2): the adjective/arithmetic sense, not a fillet or a round tool.
- **through** (2): the preposition ("through its occurrences"), not "all the way through the part" (*străpuns*).
- **entry** (2): a library entry, not the tool's entry into the material (*intrare*).
- **insert** (1): the verb "insert a component", not the cutting tip (*plăcuță din carburi metalice*).
- **turning** (1): "a turned origin" (rotated), not lathe work (*strunjire*).
- **reach** (2): "extends to reach", the verb of arriving at a face.
- **ID** (2), **part** (1), **pass** (1), **block** (1), **wire** (1): kept in English or used as part of a name.

## What was deliberately not proposed

- No row was added or changed: the glossary stays as it is until a Romanian reader decides (the issue #883).
- The pilot's own words were not bent to the rows: where a row pushed a wrong word (as *blind* did in German),
  the translation kept the right word and the violation stands, as above.
