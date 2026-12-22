<!-- provenance: record of the Swedish final pass of the user-guide pilot (CamCraftLabs#920); our own text. -->
# Swedish pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every sv page carries the banner and the notice that no native speaker
has read it. No native review of the glossary terms either: the sv rows of `data/glossary` are the book, vendor,
SolidCraft, wikidata and agent passes of #593/#756, not a review of this pilot.

## Passes

1. **Draft:** a Grok model (`grok-4.7`) answered the job files of tools/docs-i18n for CamCraft `docs/user-guide` at
   `1a74f4d42a`, the pilot's 8 pages, 451 segments. The issue allows "a Gemini or Grok model"; the Gemini CLI is
   retired (it refuses with an *IneligibleTierError* since 2026-12), so the draft is Grok. `apply` checked and stored
   the answers: 451 records, 0 refusals, 0 glossary violations.
2. **Meaning review:** a local open model read every segment against the English (numbers, lost or added facts,
   untranslated text).
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency).
   Passes 2 and 3 flagged 65 segments.
4. **Final pass (Claude Opus 5.5):** each flag agreed, disagreed or partly, with a reason (table below); the agreed
   and partly-agreed corrections went through the tool: the segment was opened again (its memory line deleted), the
   corrected text was an answer to `plan`/`apply` with the same token and number checks as a draft, and `model` of
   such a segment is `grok-4.7, claude-opus-5-5 final pass`; `reviewed` stays `no`. 31 segments were corrected.
5. **Review fix (Claude Opus 5.6, PR #935):** flag 58 put *fyrkanten* for *den fyrkantiga* (which lacks its noun) in
   one segment; a reviewer found the same words in four more segments of the Brother page. They went through the tool
   the same way; `model` is `grok-4.7, claude-opus-5-6 review fix`.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as the other languages of the pilot).

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 65 segments | 20 agreed, 17 partly, 28 disagreed |
| Changed code, link, number or structure; page errors | 0 | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations | 0 | **0** |

The sv check at the pilot commit: 667 glossary uses, 549 with a glossary word, 118 declared another sense,
**0 violations**. Nothing is left to explain for sv.

## The threading verb (the one real argument of the pass)

The draft split the verb for "thread the wire": *trädar* (2×), *träder* (1×), *trädd* (1×), *träda* (1×), *Träd* (2×),
and split the hole between *trådningshål* (3×) and *trädningshål* (10×) plus *trädningspunkt* (1×). The first final
answer unified everything to *träda/trädningshål* but wrote *trädd*; I read *trädd* as a form of the other verb
(*tråda*, whose participle is *trådd*) and sent the family back. Claude pushed back: Swedish has a separate verb
*trä* (variant *träda*) meaning to pass a thread, wire or cord through an opening, with forms *trär/träder, trädde,
trätt, trädd* — so *trädd* is right for threading and *tråda* is not the threading verb. I checked the public
dictionary (sv.wiktionary, fetched 2026-12-21, in my own words): *trä* means to pass something over, on, through or
into something, its example is "Har du trätt tråden genom nålsögat?" (have you threaded the wire through the
needle's eye?), and *träda* is listed as its variant; *tråda* is a different verb (removing hair with thread, and a
dialectal "to tread"); *träda* is also the stepping verb (an homograph: *träder, trätt, trädd*). Claude's family
(*träda* — *träder* present, *träd* imperative, *trädd* participle; *trädningshål*, *trädningspunkt*) stands, and the
second and third answers changed no further segment. The native reviewer should confirm the term (proposal 3 of
[sv-glossary-proposals.md](sv-glossary-proposals.md)).

## The 65 flags

Verdicts of the final pass; "reason" is its one line. The agreed and partly-agreed ones are stored in the memory
(31 segments corrected; the disagreed ones keep the draft text).

| # | page | segment | verdict | reason |
|---:|---|---|---|---|
| 1 | agie‑wire‑edm | `187069b5` | agree | Utfall means outcome, so the slug becomes kärna on all pages. |
| 2 | agie‑wire‑edm | `869a79f6` | agree | The slug becomes kärna; the section reference also now matches the translated heading. |
| 3 | agie‑wire‑edm | `80bbe0b8` | agree | Utfallen reads as outcomes, so both slugs become kärnorna. |
| 4 | agie‑wire‑edm | `51cacb10` | agree | Slugen is untranslated English and becomes kärnan. |
| 5 | agie‑wire‑edm | `35732026` | disagree | Dyna stays as the established word; the text changes only the section references, now matching the translated headings, and återinträdande, now inåtgående. |
| 6 | agie‑wire‑edm | `c8156227` | disagree | Dynöppning is correct Swedish, while stämpel would name the punch side. |
| 7 | agie‑wire‑edm | `187069b5` | disagree | Dyna is the established Swedish press-tool word for the die and pairs with stans. |
| 8 | agie‑wire‑edm | `b5270006` | disagree | Dyna is the established Swedish word for the die. |
| 9 | agie‑wire‑edm | `456c9322` | disagree | Dynsidan is a correct compound of the established word dyna. |
| 10 | agie‑wire‑edm | `2034ce22` | disagree | Dynöppningar is correct Swedish for die openings. |
| 11 | agie‑wire‑edm | `869a79f6` | disagree | Dyna is the established Swedish word for the die and pairs with stans. |
| 12 | agie‑wire‑edm | `7aa09452` | disagree | Dynsidan is a correct compound of the established word dyna. |
| 13 | agie‑wire‑edm | `7daa0afa` | disagree | Dynöppning is correct Swedish for the die opening. |
| 14 | agie‑wire‑edm | `9fbaa058` | disagree | Dynöppning is correct Swedish for the die opening. |
| 15 | agie‑wire‑edm | `dcbbaafb` | disagree | Dynöppning and dynsidan are correct compounds of the established word dyna. |
| 16 | agie‑wire‑edm | `b362be68` | disagree | Dynöppning is correct Swedish for the die opening. |
| 17 | agie‑wire‑edm | `3584fc2f` | disagree | Dynöppningar is correct Swedish for die openings. |
| 18 | agie‑wire‑edm | `6a13437b` | disagree | Dynöppning is correct Swedish for the die opening. |
| 19 | agie‑wire‑edm | `5a35deb0` | disagree | Dyna stays as the established word; the text changes only återinträdande, now inåtgående. |
| 20 | agie‑wire‑edm | `342e0e9c` | disagree | Dynuppställningen is a correct compound of the established word dyna. |
| 21 | agie‑wire‑edm | `cab65056` | disagree | Dyna is the established Swedish word for the die and contrasts clearly with stans here. |
| 22 | agie‑wire‑edm | `85791cf4` | disagree | Dynplatta is a correct Swedish tooling word; the text changes only the two section references so that they match the translated headings. |
| 23 | agie‑wire‑edm | `51cacb10` | disagree | Dynöppning is correct Swedish for the die opening. |
| 24 | agie‑wire‑edm | `8ba0b3ab` | agree | Stigning is thread lead, while this is the lead-in move, so it becomes anlopp. |
| 25 | agie‑wire‑edm | `14caa2c8` | partly | The noun is unified to trädningshål, but the verb träda is standard; approach also becomes anlopp. |
| 26 | agie‑wire‑edm | `456c9322` | partly | The noun is unified to trädningshål, but the verb träda is standard Swedish. |
| 27 | agie‑wire‑edm | `869a79f6` | partly | The spelling is unified to trädningshål, but träda is the normal verb for threading and not a coinage. |
| 28 | agie‑wire‑edm | `7aa09452` | agree | Trädar is not a Swedish form, so it becomes träder tråden with its object stated. |
| 29 | agie‑wire‑edm | `86323e01` | partly | The mix across the page is real, but trädningspunkten already follows the chosen family. |
| 30 | agie‑wire‑edm | `83a8dd30` | partly | The mix across the page is real, but this segment already has the chosen form trädningshål. |
| 31 | agie‑wire‑edm | `b362be68` | partly | The mix across the page is real, but this segment already has the chosen form trädningshål. |
| 32 | agie‑wire‑edm | `44f71002` | partly | The mix across the page is real, but this segment already has the chosen form trädningshålet. |
| 33 | agie‑wire‑edm | `046a547c` | partly | The mix across the page is real, but this segment already has the chosen form trädningshålet. |
| 34 | agie‑wire‑edm | `4bafae25` | partly | The mix across the page is real, but this segment already has the chosen form trädningshålet. |
| 35 | agie‑wire‑edm | `e1c2bcf4` | partly | The mix across the page is real, but this segment already has the chosen form trädningshålet. |
| 36 | agie‑wire‑edm | `294b0ef0` | partly | The mix across the page is real, but this segment already has the chosen form trädningshålet. |
| 37 | agie‑wire‑edm | `5a35deb0` | partly | The mix across the page is real, but this segment already has the chosen form trädningshål. |
| 38 | agie‑wire‑edm | `8f0ce782` | partly | The mix across the page is real, but this segment already has the chosen form trädningshål. |
| 39 | brother‑hs70a‑firs | `dd7da52e` | disagree | Träda tråden is standard Swedish and is the chosen verb form. |
| 40 | brother‑hs70a‑firs | `ab393870` | disagree | Trädd is the correct participle of the chosen verb träda. |
| 41 | brother‑hs70a‑firs | `38878ab5` | disagree | Träder tråden is the correct present tense of the chosen verb träda. |
| 42 | brother‑hs70a‑firs | `ab393870` | agree | The phrase is unnatural Swedish, and utan trädd tråd says the same in normal word order. |
| 43 | vendor‑fixtures | `43515523` | agree | The word is ångrasteg; the on-screen controls also become reglagen, since kontrollsystemen means the CNC control. |
| 44 | solidcraft‑camcraf | `7d7cf728` | agree | The drafted compound is malformed, and the word is ångrasteg. |
| 45 | agie‑wire‑edm | `521d514d` | agree | Arkivroten suggests an archive, and the siblings use repositoriets rot. |
| 46 | agie‑wire‑edm | `e2dd9276` | agree | Arkivroten suggests an archive, and the siblings use repositoriets rot. |
| 47 | agie‑wire‑edm | `a464299f` | agree | Condition becomes villkor, and the role value, preview gap and field name now match the sibling segments. |
| 48 | agie‑wire‑edm | `b362be68` | agree | Condition is villkor in the rest of the pages. |
| 49 | agie‑wire‑edm | `eec86cf4` | agree | Skrift means writing or typeface, so the word is skript. |
| 50 | agie‑wire‑edm | `342e0e9c` | agree | Skrift means writing or typeface, so the word is skript. |
| 51 | work‑origin | `c7fade81` | disagree | The glossary enforces the expanded word, and it is correct Swedish here. |
| 52 | work‑origin | `ad0fb9ef` | disagree | The glossary enforces the expanded word, and the app row stays WCS through its token. |
| 53 | work‑origin | `309305a3` | disagree | The glossary enforces the expanded word, and the meaning is right. |
| 54 | work‑origin | `01c660d7` | disagree | The glossary enforces the expanded word, and the meaning is right. |
| 55 | work‑origin | `bb36ee7d` | disagree | The glossary enforces the expanded word, and it matches the page name used in the sibling segment. |
| 56 | brother‑hs70a‑firs | `b55000f6` | agree | This is a table of data, not a machine table, so it is villkorstabell. |
| 57 | brother‑hs70a‑firs | `c65cab93` | partly | Styrning is a correct word for a guide, but trådstyrningarna makes clear that the wire guides are meant. |
| 58 | brother‑hs70a‑firs | `61bc533c` | partly | Trådstyrningarna is clearer than styrningarna, and den fyrkantiga lacks its noun, so it becomes fyrkanten. |
| 59 | brother‑hs70a‑firs | `6c7dc2c7` | disagree | Testning is a normal Swedish noun for the activity of testing and fits the heading. |
| 60 | brother‑hs70a‑firs | `a0b489e4` | agree | The page already uses ärende for issue in ärendeformuläret. |
| 61 | agie‑wire‑edm | `a45a6149` | agree | Färdigbearbetning is a glossary word for both finish and finishing, so it serves both places. |
| 62 | agie‑wire‑edm | `2175b17b` | partly | Clamps become klämmor as on the brother page, but kapbit is an ordinary word and arbetsområde is the enforced word for envelope. |
| 63 | agie‑wire‑edm | `6b01c9b5` | partly | Återinträdande is a literal coinage, but inåtgående is better Swedish than the proposed bakåtkrokad. |
| 64 | agie‑wire‑edm | `44f71002` | agree | The lead-in is anlopp everywhere, and ansats is kept for shoulder. |
| 65 | agie‑wire‑edm | `dd74d35f` | agree | Inflygning is an aviation word, and the approach is anlopp everywhere. |

## Terms the pass used or changed

From the sv rows of `data/glossary` (book, vendor, SolidCraft, wikidata, agent passes) and, for the threading verb,
the public dictionary above. "No source": no book or termbase row was read for it; the pages decide and a native
reviewer confirms.

| Term | Swedish in the pages | Source |
|---|---|---|
| setup | uppställning | HAAS-SV-MILL-2011 p. 8 (glossary); the SolidCraft app row *INSTÄLLNING* differs and stays the app's |
| entry | inkörning | HEIDENHAIN-TNC640-CYC-SV p. 109 (glossary, enforced) |
| WCS | arbetsstyckskoordinatsystem | SIEMENS-840D-PGF-SV-2018 p. 34 (glossary, enforced; the app row **WCS** stays English) |
| clamp | klämma | HAAS-SV-MILL-2011 p. 90 (glossary, enforced) |
| finish / finishing | färdigbearbetning | ALFALAVAL-TG-EN-RU-SV p. 15 (glossary, high; the draft mixed *slutbearbetning*/*finbearbetning*) |
| lead (thread) | stigning | glossary note: thread lead only; the lead-in sense is declared another sense |
| slug | kärna | no source (proposal 1; the glossary agent hint *utfallsbit* is replaced) |
| die | dyna | no source (proposal 2; the final pass keeps the draft's word over *stämpel*/*matris*) |
| thread the wire | träda (träder, träd, trädd) | no shop source; sv.wiktionary 2026-12-21 for the forms (proposal 3) |
| threading hole / point | trädningshål / trädningspunkt | no source (proposal 4, 5) |
| lead-in, approach | anlopp | no source (proposal 6, 7); *ansats* stays free for a shoulder |
| condition | villkor | no source (proposal 8) |
| wire guide | trådstyrning | no source (proposal 9) |
| offcut | kapbit | no source (proposal 10) |
| reentrant | inåtgående | no source (proposal 11) |

**Meaning check after the merge (2026-12-22).** All 451 segments were read again against the English, for changed
meaning only. 28 segments were corrected. The ones that touch an instruction:

- Agie: a catcher alone still lets the offcut move. The page could be read as "only a catcher lets it move".
- MCP page: the *approval controls* of the client stay on (*godkännandekontroller*); the page named the CNC control.
- MCP page: the review line blocks the post (*spärrar*), it does not "hold" it.
- Agie: the speed option is on (*aktiverat*); *inställt* can also mean cancelled.
- A holder for any tool is *verktygshållare*; *stålhållare* holds a turning tool (proposal 12).

The full list of proposed glossary rows, with what the pages do until a Swedish reader decides:
[sv-glossary-proposals.md](sv-glossary-proposals.md). None of it is applied; `data/glossary` is unchanged.

**Compared with the other languages (2026-12-22).** The segments that went wrong in two or more of the seven languages were
read once more here. 5 more were corrected: the exact file read, "refuses a file by name", the slow chamfer (two segments), "stops there by name". "2,048" is now also in words, because a comma is the decimal mark.
