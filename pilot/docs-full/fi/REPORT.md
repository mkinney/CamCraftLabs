<!-- provenance: report of the full docs translation run (xlate-fi-job); made by the driver, our own text. -->
# CamCraft docs in Finnish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `43d50b41e4`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/fi` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/fi/user-guide` and `pilot/docs-full/fi/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

The run made no third meaning read; it came later, see "Read 3". Rule of the run: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 21 class A in 5125 warning segments (0.41 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 8 / 9 (17) | 1 / 0 (1) | see "Read 3" | 2 / 23 |
| site/content | 4738 | 4709 | 29 | 105 / 142 (246) | 20 / 29 (49) | see "Read 3" | 20 / 388 |

## Read 3

A third meaning read (2026-12-26) by fresh Claude Opus readers that had no part in the earlier steps: 6 subagents of the agent that ran
the read, in 24 parts.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, an order of steps, an axis, a direction, a
  side, a sign, a unit or a limit. That is 3961 of the 5239 segments with words. A reader had the English beside each one and had to
  name its critical words; a script checked that no segment was left out (2 of 8565 of the named words are not in the text as written).
- **Search:** each fault that came back was searched for in all segments, also those that were not listed.
- **Last read:** other fresh readers read the segments that this work had changed most (381), beside the English.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 4 | 110 | 114 |
| Same faults in other segments, found by the search | 39 | 239 | 278 |
| Last read | 0 | 4 | 4 |

Class A: a person could do something wrong at the machine by it. Class B: other. Two small steps came after the search and are not in the
table: the clamp clearance of a sheet job (3 segments) and two headings of `agie-wire-edm.md`; and 4 segments after the last read, cells with height fields (Clearance Z, Top Z, Bottom Z), whose names now
stand in English as in the app. All corrections went through `plan` and `apply`; none was refused.

- **A, regenerate:** *luoda uudelleen* tells the reader to make a new operation (3 segments), or to pick the edges again (1), where the
  English says to regenerate the path. Now *generoida uudelleen*. 11 more of class A in the search.
- **A, clearance as a level** (28 of the 39 in the search): the clearance height, plane or radius was *varmuusetäisyys*, a gap. Now
  *varmuuskorkeus*, *varmuustaso*, *varmuussäde*. *Varmuusetäisyys* stays where the English means a gap.
- **B:** *lastu* (chip) for a cut; an air cut as an empty chip; names of the app in Finnish only; the boundary as a restriction; a gouge;
  *koneenosa* for the part.

The word decisions are in `tools/docs-i18n/rules.d/fi.md`, and `scripts/site/test_docs_reports.py` has the clearance rule as a test.

**Limits.** The readers were not tested with planted faults. The 1278 segments that the script did not list were searched for the
returning faults, not read. The clearance words were corrected in a step of their own. This is not a native review.

**Open.** The glossary rows `boundary` (*rajoitus*), `datum` (*perusviiva*), `component` (*kone-elin*) and `peck` give words that these reads did not take. The rows are not changed: a native reader decides. The same for *ylileikkaus*, which stands for a gouge and, on the plasma page, for an overcut.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: 'work datum' is the work zero set on the control, correctly 'työkappaleen nollapiste'; 'perusviiva' is a baseline or reference line for dimensions and would be the wrong sense here. (other sense: datum)
- `docs/user-guide` 3573202677212b23: The glossary word is already used: 'rouhintaradat' (rough paths) is a compound with 'radat', the plural of 'rata' (t changes to d), which the checker missed.
- `docs/user-guide` dd3c71d2e0f3bb8c: The glossary word is already used: 'Suljetussa muodossa' (for a closed contour) is the inessive of 'muoto' (t changes to d), which the checker missed.
- `docs/user-guide` 0a6aaadf6b265acc: 'Contour' occurs only in 'Wire Contour', the name of the operation in the app, which stays in English. (other sense: contour)
- `docs/user-guide` 86323e0129a74a35: contour: the text already uses the glossary word 'muoto' in the genitive, 'nimellisen muodon' (t/d gradation missed by the checker).
- `docs/user-guide` 0e95d0d32a9a2801: lead: here the wire's lead-in move, correctly 'sisäänajoliike'; glossary 'nousu' is only the thread lead (advance per revolution) and would be wrong. (other sense: lead)
- `docs/user-guide` 44f71002b3c6d8d0: lead: here the 3 mm lead-in move of the wire, correctly 'sisäänajoliike'; glossary 'nousu' is only the thread lead and would read as a 3 mm pitch. (other sense: lead)
- `docs/user-guide` 2175b17b72b9872a: path: the text already uses the glossary word 'rata' in the genitive, 'langan radasta' (t/d gradation missed by the checker).
- `docs/user-guide` 20ecf5527eb643b6: The cut here is the wire EDM cut (the path of the wire); wire erosion makes no chips, so 'lastuaminen' (chip-forming machining) and 'lastu' (chip) have the wrong technical sense. 'leikkaus' is the correct word for a wire cut. (other sense: cut)
- `docs/user-guide` 828e1932ff25ac4c: 'cuts' is a verb here and the process is wire EDM, which makes no chips; 'lastuaminen' and 'lastu' (chip) would be wrong. 'leikkaa' is the correct verb for the wire. (other sense: cut)
- `docs/user-guide` 51cacb1080e91381: "XY datum" is the work zero set on the machine, so "nollapiste" is right; "perusviiva" is a baseline or reference line that dimensions are measured from, the wrong sense here. (other sense: datum)
- `docs/user-guide` cb966ab62d2d3a45: "radassa" is the inessive of the glossary word "rata" (consonant gradation t > d); the checker missed the inflection.
- `docs/user-guide` 2e431e81935ac099: "Radan" is the genitive of the glossary word "rata" (consonant gradation t > d); the checker missed the inflection.
- `docs/user-guide` 3bed715e9c69615e: "radalla" is the adessive of the glossary word "rata" (t/d gradation); the checker missed the inflection.
- `docs/user-guide` badc9a9e8424f571: "vetäytymisasema" is a compound of the glossary word "vetäytyminen" (stem vetäytymis-); the checker missed it.
- `docs/user-guide` 8855d943241e38d5: "Reiässä" is the inessive of the glossary word "reikä" (k drops in gradation); the checker missed the inflection.
- `docs/user-guide` 63c67ec26179945f: 'absolute path' is a full file-system path, not G90 positioning; 'absoluuttisella polulla' is the normal Finnish computing term and is an inflection of the glossary word 'absoluuttinen' that the checker missed. (other sense: absolute)
- `docs/user-guide` f92855f84ac8181f: 'component' is a CAD design component (a placed instance that holds bodies); 'kone-elin' means a machine element such as a screw, bearing or gear, so it is the wrong sense; 'komponentti' is the correct CAD term. (other sense: component)
- `docs/user-guide` ffa187ea499c3888: 'component' is a CAD design component (linked design, placed copy, moved component); 'kone-elin' means a machine element such as a screw, bearing or gear, so it is the wrong sense; 'komponentti' is the correct CAD term. (other sense: component)
- `docs/user-guide` fe7ba3a7c85d0e28: The text already uses the glossary word: 'vanhentuneen radan' has 'radan', the genitive of 'rata' (consonant gradation t to d), for the stale toolpath; the checker missed the inflection.
- `docs/user-guide` 341a0aa6d0eaccc5: "Absoluuttiset" is the correct plural of the glossary word "absoluuttinen", which the checker missed; also, "absolute" here describes file paths, not G90 positions. (other sense: absolute)
- `docs/user-guide` 89f6e7fe50d34c9a: The glossary word 'poranvarsi' means the shank of a drill only; here it is the shank of any tool in the preview and library, so 'työkalun varsi' is correct. (other sense: shank)
- `docs/user-guide` 0d5395eed6a1a566: The glossary word 'poranvarsi' means the shank of a drill only; here it is the shank of any tool in the 3D preview, so 'työkalun varsi' is correct. (other sense: shank)
- `site/content` c481c411aa2dc11f: Facing here is the milling recipe (listed with squaring, pockets and holes, apart from lathe), so 'tasojyrsintä' is right; the glossary word 'tasosorvaus' means facing on a lathe and would be wrong. (other sense: facing)
- `site/content` f5adf93823a3ce14: The glossary word 'poranvarsi' means the shank of a drill only; here the shank is that of any tool of the operations (end mills, taps, drills), so the general word 'varsi' is correct and 'poranvarsi' would narrow the meaning. (other sense: shank)
- `site/content` 3fda516a75113d16: "absolute path" is a full file path, not G90 positioning; the text already has "absoluuttista", the partitive of the glossary word "absoluuttinen", which the checker missed. (other sense: absolute)
- `site/content` d549e6e52684119e: "Tool components" are the parts of a cutting tool assembly (cutter, holder, extension); "kone-elin" means a machine element such as a bearing or shaft, so "työkalukomponentit" is right. (other sense: component)
- `site/content` dc0e2395e017ec8a: "exit" here is where the hole ends in open space instead of on a floor, not the tool leaving the material; "ulosajo" would be a lead-out move, so "päättyy avoimeen tilaan" stands. (other sense: exit)
- `site/content` db06a443fae43de9: "work datum" is the work zero (työkappaleen nollapiste), not a reference line, so "perusviiva" would be wrong; "path" is already translated with "rata" in the compound "ulosajoradat" (plural, t to d gradation). (other sense: datum)
- `site/content` a43bcce1468e054a: "component" here is a building block of a cutting tool (holder, cutter body, insert) in the app's component library; "kone-elin" means a machine element such as a bearing or shaft, so "komponentti" stands. (other sense: component)
- `site/content` e822ded331cccddf: "path" is already translated with the glossary word: "radan" is the genitive of "rata" (t to d gradation), which the checker missed.
- `site/content` 37987df46495070e: shank: 'poranvarsi' means the shank of a drill only; here the verifier checks the shank of any cutter, mostly milling tools, so the general 'työkalun varsi' (työkalun varren) is correct and the glossary word would be too narrow. (other sense: shank)
- `site/content` 59b94d04b638a0a0: The translation already uses the glossary word: "turvallista vetäytymistä" is the partitive of "vetäytyminen" (safe retract), which the checker missed.
- `site/content` b8430a97b7961e4e: The M92 Z datum is a machine reference position on the Z axis, a point; 'perusviiva' means a baseline (a line) and would be wrong, so 'peruspiste' stands. (other sense: datum)
- `site/content` f38dd8a3222414d6: The text already uses the glossary word: 'radan' is the genitive of 'rata' (consonant gradation t > d), which the checker missed.
- `site/content` 3a02f7253e280bd5: The text already uses the glossary word: 'vetäytymistä' and 'vetäytymisen' are the partitive and genitive of 'vetäytyminen', which the checker missed.
- `site/content` 834278b6a930cc66: The text already uses the glossary word: 'vetäytymistä' is the partitive of 'vetäytyminen', which the checker missed.
- `site/content` df2998311c1c52c9: The text already uses the glossary word: 'vetäytymistä' and 'vetäytymisen' are the partitive and genitive of 'vetäytyminen', which the checker missed.
- `site/content` 5bd83b3f640ee811: "postatun radan" already uses the glossary word: "radan" is the genitive of "rata" (consonant gradation t > d), which the checker missed.
- `site/content` 25bd01a5bd9d1b2a: "aksiaalisen Drill-työvaiheen" already uses the glossary word: "aksiaalisen" is the genitive of "aksiaalinen", which the checker missed.
- `site/content` 73971d885f41e660: "plasma table" is the plasma cutting machine as a type, in contrast to a mill-turn machine; "plasmapöytä" is the right word, while "työpöytä" means the machine table that holds the work. Outside this flag: "lastuaminen" (chip cutting) is used for the plasma cut in three places, where "leikkaus" woul (other sense: table)
- `site/content` edbd2b01c6add0bf: facing: 'tasosorvaus' is face turning on a lathe, but this page covers facing in general, milling included, so 'pinnan tasaaminen' stands; datum: 'perusviiva' is a baseline (a line), but the datum here is a flat face, so 'peruspinta' is right. (other sense: facing, datum)
- `site/content` 4847215f5bc16294: surface: the text already uses the glossary word; 'pinnan' is the genitive of 'pinta' (consonant gradation nt > nn), which the checker missed.
- `site/content` b393bea8b2981a39: rib: the text already uses the glossary word; 'rivat' is the nominative plural of 'ripa' (consonant gradation p > v), which the checker missed.
- `site/content` 6af3e681a9b8eb9f: datum: 'a clean datum face' is a reference face that locates the part; 'perusviiva' is a baseline (a line), so 'peruspinta' is right. (other sense: datum)
- `site/content` 24cc337a4c0f49a2: shank: 'poranvarsi' is the shank of a drill only, but the check here covers the shank of any tool, so 'työkalun varsi' (here 'työkalun vartta') is right. (other sense: shank)
- `site/content` fe94cb688c26dfc8: cut: these are wire EDM cuts, made by erosion without chips; lastuaminen/lastu mean chip-forming machining or a chip, so leikkaukset is the right word. (other sense: cut)
- `site/content` 409e9a76e01c273d: retract: the text already uses the glossary word vetäytyminen, inflected as "vetäytymisen" (genitive) and "vetäytymistä" (partitive); the checker missed the -nen/-s- stem change.
- `site/content` 43a799ea3acadad1: retract and absolute: the text already uses both glossary words in the genitive, "vetäytymisen" (vetäytyminen) and "absoluuttisen" (absoluuttinen); the checker missed the -nen/-s- stem change.
- `site/content` 604604e065dcc015: "datum" here is the trunnion pivot point and the point the work offset is set on, not a line or feature that dimensions are measured from; "perusviiva" (baseline) would be the wrong sense, "peruspiste" is right. (other sense: datum)
- `site/content` 27c815ccd2ee916d: peck: 'yleispistoporaus' is the name of universal pecking (cycle 205) only; here PECK is an operation name and the second peck is the pecking form of G200, so 'pistoporaava' is right and the glossary word would name the wrong cycle. (other sense: peck)
- `site/content` 49688cf23e87d921: path: the translation already uses 'radan', the genitive of the glossary word 'rata' (consonant gradation t > d), which the checker missed.
- `site/content` 873c334b6fbe37ab: retract: the translation already uses 'vetäytymisen', the genitive of the glossary word 'vetäytyminen', which the checker missed.
- `site/content` ddbe3116657b9a0b: dwell and path: already there as 'odotusajan' (odotusaika) and 'radan' (rata), inflections the checker missed. datum: cycle 247 sets the work zero, a point, so 'peruspiste' is right and 'perusviiva' (a datum line) is wrong. peck: 'yleispistoporaus' names universal pecking (cycle 205) only, but these (other sense: datum, peck)
- `site/content` dcba215915e4322c: boring: 'avartamistyökierrot' is a correct compound of the glossary word 'avartaminen' (stem avartamis-); the checker missed it. Not flagged, but worth a check: 'Yleispistoporaus' adds 'Yleis-' (general), which the English 'Peck drilling' does not say.
- `site/content` dfd02a7d435df612: slot: 'urissa' is the correct inessive plural of the glossary word 'ura'; the checker missed the inflection.
- `site/content` ac6410f69d7e6ed9: "radalle" is the allative of the glossary word "rata" (consonant gradation t > d); the checker missed the inflection.
- `site/content` e71a8ef8af910c19: "lastu-urien" is the genitive plural of the glossary word "lastu-ura"; the checker missed the inflection.
- `site/content` a940c3548ffb8c98: "absoluuttisen" is the genitive of the glossary word "absoluuttinen"; the checker missed the inflection.
- `site/content` 5e6c058a018fe018: The text already uses the glossary word: 'aksiaalisen' is the genitive of 'aksiaalinen'; the checker missed the inflection.
- `site/content` e5a87a187ae0fa43: The text already uses the glossary word: 'pinnan-' in 'Pinnanlaatu' is the genitive of 'pinta' in a compound (nt > nn gradation); the checker missed it.
- `site/content` 70cd58ef387d6b3c: surface: 'pinnan' is the genitive of 'pinta', missed by the checker. overlap: here a verb for neighbouring passes that must overlap sideways, not the distance a closed cut continues past its start; 'oltava limittäin' says this correctly. (other sense: overlap)
- `site/content` cc942d8b7b79fb31: datum: 'perusviiva' means a baseline, but the datum here is a bored hole or a machined face; 'peruselementti' is the correct Finnish term for a datum feature, so the glossary word would be wrong. (other sense: datum)
- `site/content` f9c3af57dd5c604c: 'poranvarsi' means the shank of a drill only; the text is about any cutting tool in a holder, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 8a78a5233b103c20: 'poranvarsi' means the shank of a drill only; the text describes the stored data of any tool, so 'varren halkaisija' (of the tool) is right. (other sense: shank)
- `site/content` 7563b94f2c75ed14: 'poranvarsi' means the shank of a drill only; the text is about milling cutters, so 'työkalun varren' is right. (other sense: shank)
- `site/content` bd79bdf1de140bca: 'poranvarsi' means the shank of a drill only; the text is about any tool, including a thread mill, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 13980a04157a9451: The glossary words are already used, inflected: 'radan' is the genitive of 'rata', and 'aksiaalisen' is the genitive of 'aksiaalinen'.
- `site/content` 0e52712b524317fe: The glossary word is already used, inflected: 'pinnan' is the genitive of 'pinta'.
- `site/content` 6e3f1fbb2d02eafb: The glossary word is already used, inflected: 'tangon' is the genitive of 'tanko'.
- `site/content` 679fda38b2b13ba8: 'tasosorvaus' is facing on a lathe; here facing is a milling job listed with squaring and pockets, apart from turning, so 'tasojyrsintä' is right. (other sense: facing)
- `site/content` faa7e4ddfeb10e32: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` 58339866b53ee365: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` 89951e0b827a12a1: Already uses the glossary word: 'Tangon akseli' has the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` 337679a6fa0a1c9a: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` ffbbd380bb50da56: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` 6ecd9229bc20aa36: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` e7d9b87d4f156a5d: Already uses the glossary word twice: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` 55c37f14f3f08104: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` c2fd7778f261f6b2: Already uses the glossary word: 'tangon suuntaisesti' has the genitive of 'tanko' (nk -> ng); the checker missed the inflection.
- `site/content` c30b537f2f585d18: Already uses the glossary word: 'uria' is the partitive plural of 'ura'; the checker missed the inflection.
- `site/content` a733349d5d40625c: The glossary word 'poranvarsi' means the shank of a drill; here it is the shank of any tool, on a milling page, so 'varsi' is correct. (other sense: shank)
- `site/content` cd4b98e34fb0fc29: The table here is the rotary table that the A word turns, so 'pyöröpöytä' is correct; the glossary word 'työpöytä' is the machine table that the work is mounted on and does not turn with A. (other sense: table)
- `site/content` 03b77aae04dbfdfa: Already uses the glossary word: "Tangon" is the genitive of "tanko" (nk -> ng gradation).
- `site/content` ee43b1ea1101a629: The table here is the rotary table that holds the A position, so "kiertopöytä" is right; "työpöytä" is the fixed machine table, which has no A angle. (other sense: table)
- `site/content` b20a03cb6e885d0c: Already uses the glossary word: "tangon" is the genitive of "tanko" (nk -> ng gradation).
- `site/content` c4b3fc9acafd0a3b: The table that turns is the 4th-axis rotary table, so "kiertopöytä" is right; "työpöytä" is the machine table, which does not turn. (other sense: table)
- `site/content` e226b3be92d64eb2: Already uses the glossary word: "Tangon" is the genitive of "tanko" (nk -> ng gradation).
- `site/content` 9fe52ffa86f535a7: Already uses the glossary word: "tangon" is the genitive of "tanko" (nk -> ng gradation).
- `site/content` 33b53fe400c58f3b: Already uses the glossary word: "tangosta" is the elative of "tanko" (nk -> ng gradation).
- `site/content` 55941c8f7cb51bbd: Already uses the glossary word: "Tangon" and "tangon" are the genitive of "tanko" (nk -> ng gradation).
- `site/content` 9b2f165f4307d016: The table here is the rotary table that turns the part about A, correctly 'pyöröpöytä'; 'työpöytä' is the flat machine table, which does not turn. (other sense: table)
- `site/content` bca6785f989c73f6: Already uses the glossary word: 'pyörötangon' is a compound with the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` 49878ec167f54ffc: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` 55bad7b069cc31ee: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` 5f091a5fd41487eb: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` e966b5c17b5e4319: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` 33083cd1ee902ecb: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` fd747726829d254c: Already uses the glossary word: 'tangon' and 'tangosta' are the genitive and elative of 'tanko' (nk -> ng), which the checker missed.
- `site/content` ab9d9a2b346f78f3: Already uses the glossary word: 'tangon' is the genitive of 'tanko' (nk -> ng), which the checker missed.
- `site/content` 737b3dddabafadeb: "radallaan" is the adessive of the glossary word "rata" (t > d gradation) with a possessive suffix; the checker missed the inflection.
- `site/content` d301d470dab1b9c9: "tangon" is the genitive of the glossary word "tanko" (nk > ng gradation); the checker missed the inflection.
- `site/content` 144614c44b7fddd7: "tangon" (used twice) is the genitive of the glossary word "tanko" (nk > ng gradation); the checker missed the inflection.
- `site/content` e27789487fefe1c6: "vetäytymiskorkeus" is a correct compound of the glossary word "vetäytyminen" (stem vetäytymis-); the checker missed it.
- `site/content` 596c2903ef5b1a9e: "poranvarsi" means the shank of a drill; here it is the shank of a flat end mill, so "varsi" is right and the glossary word would be wrong. (other sense: shank)
- `site/content` 0549d9af614034b6: "Pocket" is here only the name of the operation button on the 2D tab, a bold app label that stays in English; the recess itself is called "central recess" in the English. (other sense: pocket)
- `site/content` 793daf7373222063: "radoista" is a correct inflection (elative plural, t to d gradation) of the glossary word "rata"; the checker missed it.
- `site/content` 0339f11d7a8a910e: "vetäytymisen" is the correct genitive of the glossary word "vetäytyminen"; the checker missed it.
- `site/content` a81216f3c517d545: "poranvarsi" means the shank of a drill; here it is the shank of the milling tool in deep cutouts, so "työkalun varsi" is right and the glossary word would be wrong. (other sense: shank)
- `site/content` 74e73ea6ae3f6522: "absoluuttisiksi" is a correct inflection (translative plural) of the glossary word "absoluuttinen"; the checker missed it.
- `site/content` b2d7df422b4585ca: "pinnalle" is a correct inflection (allative, nt to nn gradation) of the glossary word "pinta"; the checker missed it.
- `site/content` 1f714edf0da1517c: "Post" here is the name of the app command that downloads the program, like Save and Save As beside it, so it stays in English; it does not name the post-processor. (other sense: post)
- `site/content` 9338a482bfa99724: Already uses the glossary word: 'radan', 'radat' and 'työstöratojen' are inflections of 'rata' (t/d gradation) that the checker missed.
- `site/content` 7f6c8ffb7a06eee7: Already uses the glossary word: 'radalla' (twice) is the adessive of 'rata' (t/d gradation) that the checker missed.
- `site/content` 4060b5d511cacbca: The translation already has 'radat', the nominative plural of the glossary word 'rata' (consonant gradation t to d), which the checker missed; 'Paths' itself is the ribbon label and stays in English.
- `site/content` 4eba6da9696f1deb: "Pinnan" is the genitive of the glossary word "pinta" (consonant gradation nt > nn); the checker missed the inflection.
- `site/content` f2b4bd1ed5050751: "Cut" is a verb here: cutting a part out of sheet, which is "leikkaaminen" in Finnish; "lastuaminen" means chip-forming machining and "lastu" a chip, both wrong for sheet cutting. (other sense: cut)
- `site/content` 52c4ea4d75d518c1: "Cutting" is the general process of removing material as opposed to printing, and "cuts" is the slicer dividing the model; "lastuaminen" covers only chip-forming machining and would leave out the wire and sheet cutting that CamCraft also programs. (other sense: cut)
- `site/content` b5d1f5c5961abbfe: The text already uses the glossary word: "radan" is the genitive singular of "rata" (consonant gradation t to d), which the checker missed.
- `site/content` 4b181c4b8a913e65: "takes the tilted-tool path" means the branch of the check logic that handles tilted tools, not a toolpath; "rata" would wrongly say that the tool follows another toolpath. (other sense: path)
- `site/content` 33fd1d10fc8f4e7c: "poranvarsi" means the shank of a drill only; this check covers the shank of any tool, mostly milling cutters, so "työkalun varsi" is the right term. (other sense: shank)
- `site/content` c96e69748bca0a85: "poranvarsi" means the shank of a drill only; here it is the shank of any tool in tilted 5-axis moves, mostly milling cutters, so "työkalun varsi" is the right term. (other sense: shank)
- `site/content` fcd20f42aaa343c1: The text already uses the glossary word: "vetäytymisen" is the genitive of "vetäytyminen"; the checker missed the inflection.
- `site/content` 38f5dd5c81be860c: "poranvarsi" means the shank of a drill only; this multi-axis check covers the shank of any cutter, so "työkalun varsi" is the correct term. (other sense: shank)
- `site/content` 8a82a493123c9c51: "Rotary" occurs only in the operation name Rotary Parallel, which stays in English. (other sense: rotary)
- `site/content` f5d7aaccb07ce075: "tangon" is the genitive of the glossary word "tanko" (nk > ng); the checker missed the inflection.
- `site/content` e94dd814fe9dd6fb: "Rotary" occurs only in the operation names Rotary Parallel and Rotary Offset, which stay in English. (other sense: rotary)
- `site/content` b80d8b611b6182ae: "tangosta" is an inflection of "tanko". The shank here is that of a ball-nose milling tool; "poranvarsi" means a drill shank and would be wrong, so "työkalun varsi" stands. (other sense: shank)
- `site/content` afdc3d0ae4340938: "tangolle" is the allative of the glossary word "tanko"; the checker missed the inflection.
- `site/content` 93dc0a3245e76c29: The flute is a groove in the twisted workpiece, not the chip flute of a cutter ("lastu-ura"). "Overlap" is a verb for guides that cover the same axial range, not a closed cut that runs past its start; "limittyvien" says this. (other sense: flute, overlap)
- `site/content` 2cf3eb8651d20a38: "tangon" is the genitive of the glossary word "tanko". Outside this flag: "ohittaa tyhjät lastut" for "skips the air" reads as skipping empty chips and needs a review.
- `site/content` 0687dc7c8f03da11: "aksiaaliselle" is the allative of the glossary word "aksiaalinen"; the checker missed the inflection.
- `site/content` d23aee13c7a30faa: Glossary 'poranvarsi' is a drill shank only; here it is the shank of any milling tool, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 3cebcf0cc2fee6b9: Glossary 'tasosorvaus' is facing on a lathe; this is indexed face milling, so 'tasojyrsintä' is right. (other sense: facing)
- `site/content` 3d0eaece08e7ebad: Already uses the glossary word: 'radan' is the genitive of 'rata'.
- `site/content` 2eb024012ef28356: Already uses both glossary words: 'radassa' is an inflection of 'rata', and 'viimeistelypinnan' is a compound with the genitive of 'pinta'.
- `site/content` c193838398e7ec2c: Glossary 'rajoitus' means a restriction or limitation, not a limit curve; the cutting boundary is the edge of the cut area, so 'lastuamisalueen raja' is right. (other sense: boundary)
- `site/content` 55dc79600113c764: Glossary 'poranvarsi' is a drill shank only; the check covers the shank of any tool, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 6d279a86c6c5e5e4: Already uses the glossary word: 'radalla' is the adessive of 'rata'.
- `site/content` f221ff7f43130f6c: Glossary words are already there, inflected: 'vetäytymisen' (genitive of vetäytyminen) and 'NC-ratoja' (partitive plural of rata, in a compound).
- `site/content` a4708dca80daee16: Glossary word is already there, inflected: 'pinnan normaalista' (genitive of pinta).
- `site/content` cd9e59c734a47e87: 'poranvarsi' means a drill shank; here it is the shank of a deburring/milling tool, so 'työkalun varren' is right. (other sense: shank)
- `site/content` 646bb1dd6b5c1727: 'poranvarsi' means a drill shank; here it is the shank of a 5-axis milling tool, so 'työkalun varsi' is right. 'path' is already there, inflected: 'radan' (genitive of rata). (other sense: shank)
- `site/content` f89173813920858d: Glossary word is already there, inflected: 'vetäytymisen' (genitive of vetäytyminen).
- `site/content` e38bc66199ca46c2: 'poranvarsi' means a drill shank; here it is the shank of a milling tool that finishes steep walls, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` c34d36978a8ee39d: 'poranvarsi' means a drill shank; this option is about the shank of a 5-axis milling tool, so 'työkalun varren' is right. (other sense: shank)
- `site/content` ec2d5c39758c15b9: Glossary word is already there, inflected: 'pinnan työstökerroista' (genitive of pinta).
- `site/content` 5b5afcc4d2df04f8: surface: 'pinnan' is the genitive of the glossary word 'pinta' (nt > nn gradation); the checker missed the inflection.
- `site/content` 49e61d47723399d8: surface: 'pinnan' is the genitive of the glossary word 'pinta'; the checker missed the inflection.
- `site/content` d51a28b762b5dd40: path: 'törmäysradat' is a compound with 'radat', the plural of the glossary word 'rata' (t > d gradation); the checker missed it.
- `site/content` 05786fb118244a8d: shank: 'poranvarsi' means a drill shank, wrong for the milling cutter of a swarf pass; 'työkalun varsi' is the correct general word. retract: 'vetäytymisen' is the genitive of the glossary word 'vetäytyminen'. (other sense: shank)
- `site/content` 2fab5da858dfb01e: retract: 'Vetäytymisen' is the genitive of the glossary word 'vetäytyminen'; the checker missed the inflection.
- `site/content` dcaabc2dc3e9c61d: axial: 'aksiaalisessa' and 'aksiaaliset' are inflections of the glossary word 'aksiaalinen'. shank: 'poranvarsi' means a drill shank, wrong for the ball cutter of Rotary Contour; 'työkalun varsi' is the correct general word. (other sense: shank)
- `site/content` aa344b150a19814d: bar: 'tangon' and 'tangolle' are inflections of the glossary word 'tanko' (nk > ng gradation); the checker missed them.
- `site/content` 71e24c46aabb5f14: 'tangon' is the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` c64557b6f04db055: 'tangon' is the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` 3bd76f34a127b74b: 'porrastetun tangon' has the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` 8a5d83ac53ff7904: 'tangon suunnassa' has the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` 38d2d90d68e10b83: 'tangon' (twice) is the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` a0ff88bc70fec873: bar: 'tangon' is the genitive of 'tanko'. infeed: here it is the radial depth that each level removes, not the infeed of a thread or groove pass; 'syöttö' would read as the feed, so 'säteittäinen lastuamissyvyys' stands. (other sense: infeed)
- `site/content` c4dccfa13e7dda68: 'tangon ympäri' has the genitive of the glossary word 'tanko' (nk -> ng); the checker missed it.
- `site/content` 69f2a6299f5305d3: bore: 'reiän' is the genitive of the glossary word 'reikä'. part: 'no part of an entry' means a portion of the entry move, not a workpiece, so 'osa' is right. (other sense: part)
- `site/content` e1a2c10549f010fa: shank: this is the shank of a ball mill; 'poranvarsi' is a drill shank and would be wrong on this milling page, so the general word 'varsi' stands. (other sense: shank)
- `site/content` 34579d176678f0af: boundary: here it is the edge curve of the level's area that the closing ring follows, not a user limit on the toolpath; 'rajoitus' would read as a restriction, so 'rajaviiva' stands. (other sense: boundary)
- `site/content` a69a636b7f8f15cb: "Vetäytymissäde" is a correct compound of the glossary word "vetäytyminen" (stem vetäytymis-); the checker missed it.
- `site/content` 975eab4b45b1c007: "lead" here is the lead-in and lead-out move; the glossary word "nousu" is the thread lead (axial advance per revolution) and would be wrong. (other sense: lead)
- `site/content` 139bac0cd1d74883: "pinnan normaalin" already uses the genitive of the glossary word "pinta"; the checker missed the inflection.
- `site/content` 1346a26ae58bcab9: "kasvatetulla pinnalla" already uses the adessive of the glossary word "pinta"; the checker missed the inflection.
- `site/content` 39f9e1cd9d622818: "vetäytymisen säteet" already uses the genitive of the glossary word "vetäytyminen"; the checker missed the inflection.
- `site/content` b88f85ff83eafcd6: Glossary word 'poranvarsi' means a drill shank; here it is the shank of a milling cutter, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 3eb91e85e225b650: 'vetäytymisen' is the genitive of the glossary word 'vetäytyminen'; the checker missed the inflection.
- `site/content` 52a29dd0ac8e3318: Glossary word 'poranvarsi' means a drill shank; here it is the shank of a ball nose milling cutter, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` a4f837a478ef024a: 'ratojensa' is the plural genitive of the glossary word 'rata' with a possessive suffix; the checker missed the inflection.
- `site/content` 92c3d6baeb10dbe3: 'ratoja' is the plural partitive of the glossary word 'rata'; the checker missed the inflection.
- `site/content` 2bb7187a1bdf740e: 'AI-muodonohjaus' is a compound with 'muodon', the genitive of the glossary word 'muoto'; the term is the Fanuc function AI contour control, not the Contour operation. (other sense: contour)
- `site/content` b0164b41178512bd: 'AI-muodonohjaus' is a compound with 'muodon', the genitive of the glossary word 'muoto'; the term is the Fanuc function AI contour control, not the Contour operation. (other sense: contour)
- `site/content` 0f859b1308eb6589: 'vetäytymisen' is the genitive of 'vetäytyminen' and 'tangossa' is the inessive of 'tanko'; the checker missed both inflections.
- `site/content` f9d9a182d225805c: Glossary word 'poranvarsi' means a drill shank; here it is the shank of a milling cutter, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 182b906ba9d847b7: Glossary words are already there, inflected: 'vetäytymisen' and 'vetäytymissiirtymää' (vetäytyminen), 'pinnan' (genitive of pinta).
- `site/content` 813fcc361470c5a0: 'lähestymisen', 'lähestymis-' (lähestyminen) and 'vetäytymissäteen' (vetäytyminen) are already there; 'poranvarsi' is the shank of a drill, but this is the shank of a ball-end milling tool, so 'varsi' is right. (other sense: shank)
- `site/content` d4929d34be8fa89a: 'tangon' is the genitive of the glossary word 'tanko'.
- `site/content` e75477ffb53b3055: 'tangon' is the genitive of the glossary word 'tanko'.
- `site/content` 80396506b33abb27: 'vetäytymisen' and the compound 'vetäytymissäteelle' already use the glossary word 'vetäytyminen'.
- `site/content` cc140053f71804bd: 'vetäytymisen' and 'vetäytymissäteelle' already use 'vetäytyminen'; 'perusviiva' is a datum line, but the text means a datum face ('peruspinta'); 'poranvarsi' is a drill shank, but this is the shank of a milling tool ('varsi'). (other sense: datum, shank)
- `site/content` 4a8f1ab46b07f0b2: lead is the lead-in/lead-out move here; glossary 'nousu' is only thread lead (advance per revolution), so 'sisään-/ulosajoliike' is right. (other sense: lead)
- `site/content` 42a350d7ea0a95aa: retract is already there as the compound 'vetäytymissäteen' (vetäytyminen + säde), missed by the checker; shank is that of a ball-nose or flat mill, and glossary 'poranvarsi' means a drill shank, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 16b0cd29df2e089a: shank is that of a ball-nose mill; glossary 'poranvarsi' means a drill shank, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 277ca1ed83c88fc8: lead is the lead-in/lead-out move here; glossary 'nousu' is only thread lead, so 'sisään-/ulosajoliike' is right. (other sense: lead)
- `site/content` e2525274ecc70619: axial is already there as 'aksiaalisessa', an inflection of 'aksiaalinen' missed by the checker; lead is the lead-in/lead-out move, and glossary 'nousu' is only thread lead, so 'sisään-/ulosajoliike' is right. (other sense: lead)
- `site/content` d89d9994b058a9b8: shank is that of a milling tool in pocket roughing; glossary 'poranvarsi' means a drill shank, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` a7cb07dbcf11c75c: poranvarsi means the shank of a drill; this guard is for the shank of any milling tool, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` a74cbbfa1fd32e4e: poranvarsi means the shank of a drill; here it is the shank of a deburring mill, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 995f327fae6dd752: poranvarsi means the shank of a drill; here it is the shank of a 5-axis milling tool, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` bc8c1491c7791cb8: poranvarsi means the shank of a drill; here it is the shank of any leaning milling tool, so 'työkalun varsi' is right. (other sense: shank)
- `site/content` 30e313325f0bc053: The text already uses the glossary word: 'kone-elimelle' is the allative of 'kone-elin'; the checker missed the inflection.
- `site/content` 17f193c08d05cdff: The text already uses the glossary word: 'vetäytymisen' is the genitive of 'vetäytyminen'; the checker missed the inflection.
- `site/content` 2943ffab4197af76: The text already uses the glossary word: "pinnan" is the genitive of "pinta" (consonant gradation nt > nn), which the checker missed.
- `site/content` e9060d78ffeec60e: The text already uses the glossary word: "radan" in "kunkin työvaiheen oman radan" is the genitive of "rata" (consonant gradation t > d), which the checker missed.
- `site/content` ff7ec6cc5c3b1448: retract: 'vetäytymistaso' (retract plane) is already the regular compound of the glossary word 'vetäytyminen' (stem vetäytymis-); the checker missed it.
- `site/content` 9a430e3a638d42c3: overlap: 'limittymisen' is already the genitive of the glossary word 'limittyminen', missed by the checker; boundary: here it is the outline of a sampled region or chain, not a limit curve that restricts a toolpath, so 'reunaviiva' is right and 'rajoitus' (restriction) would be wrong. (other sense: boundary)
- `site/content` 57757270fec7258c: shank: 'poranvarsi' is a drill shank only, but here it is the shank of any milling tool, so 'varsi' is right; facing: 'tasosorvaus' is facing on a lathe, but this is a milling page, so 'tasojyrsintä' is right. (other sense: shank, facing)
- `site/content` 6ba8994850fe548f: facing: 'tasosorvaus' is facing on a lathe; this is face milling, so 'tasojyrsintä' is right. (other sense: facing)
- `site/content` 26925375e2142a88: bore: 'reiät' is the nominative plural of the glossary word 'reikä'; the checker missed the inflection.
- `site/content` 48229dbff4bac008: boundary: here it is the open chain picked as the wall geometry to follow, not a limit curve that restricts the toolpath; 'rajoitus' would read as a restriction, so 'raja' is right. (other sense: boundary)
- `site/content` c65bfb27ff80baa9: path: 'seinärataa/seinäradan' is a compound of the glossary word 'rata' (genitive 'radan'); the checker missed the inflection.
- `site/content` fc91aa9885e8dd83: lead: 'nousu' is the lead of a thread; here it is the lead-in and lead-out moves, so 'sisään- ja ulosajo' is right. (other sense: lead)
- `site/content` 5a790e85d9b48198: path: 'radan' is the genitive of the glossary word 'rata'; the checker missed the inflection.
- `site/content` 43bf9d5678a96d1f: path: 'terän radasta' is the elative of the glossary word 'rata' (rata : radan). overlap: here it is a verb for two tabs that cover each other ('limittyvät'), not the distance a closed cut continues past its start. (other sense: overlap)
- `site/content` a7a226cffd7bb61a: bore: 'ei-läpimenevän reiän' and 'reiän pohja' use the genitive of the glossary word 'reikä' (reikä : reiän).
- `site/content` a331496251762211: path: 'radan huomautukset' uses the genitive of the glossary word 'rata' (rata : radan).
- `site/content` 636db0ed6c4ccdb2: contour: 'Ulkopuolisessa muodossa' uses the inessive of the glossary word 'muoto' (muoto : muodon).
- `site/content` e49a9dd92fd95462: contour: 'Ulkopuolisen muodon' uses the genitive of the glossary word 'muoto' (muoto : muodon).
- `site/content` f74371baaee0f646: helix: it is the name of the app option Helix under Entry > Type, so it stays in English. lead-in: 'lähestymistä' is the partitive of the glossary word 'lähestyminen'. path: 'radan' is the genitive of the glossary word 'rata'. (other sense: helix)
- `site/content` 9d27c1ff73afba9f: lead-in is already translated with the glossary word: 'lähestymistä' is the partitive of 'lähestyminen'.
- `site/content` 0cabc366e99e122f: 'in equal parts' means equal steps or portions, not a workpiece; 'yhtä suurin askelin' is correct. (other sense: part)
- `site/content` fbea8a653e42d4ed: 'tool path' is one term, the toolpath, translated 'työstörata' as elsewhere on the page; 'työstöradan' is the genitive compound of 'rata', and 'tool' does not name the cutting tool on its own here. (other sense: tool)
- `site/content` 67aba2644ed838b6: path is already translated with the glossary word: 'radat' is the plural of 'rata'.
- `site/content` a0e9b38dc04a958b: 'lähestymisen' (lähestyminen) and 'pyörötangossa' (tanko) are inflections of the glossary words; 'overlaps' is a verb for the disc covering part of the stock cover, not a closed cut running past its start, and 'limittyy' is correct. (other sense: overlap)
- `site/content` 1e4ec04b17f0c9ef: path is already translated with the glossary word: 'radan' in 'radan huomautus' is the genitive of 'rata'.
- `site/content` a7f2a7cefda3027d: Both glossary words are already used: 'vetäytymistasolle' is a compound of 'vetäytyminen', and 'radan' and 'rengasratoja' are inflections of 'rata'.
- `site/content` 7bd7fed5b17f82fb: 'poranvarsi' is the shank of a drill; this is a 2D Pocket milling page, so 'työkalun varren' (tool shank) is correct. (other sense: shank)
- `site/content` a29eefaf937b65a0: 'Radan huomautuksissa' already uses 'rata' (genitive 'radan').
- `site/content` e5da80d9e9f98937: 'overlap' is a verb here (the rest area overlaps the earlier cut), not the distance a closed cut runs past its start; 'limittyy' is the matching verb. Separate from the flag: 'aiemman lastun' says 'chip' for 'cut' and should be reviewed. (other sense: overlap)
- `site/content` 6a1e2882052e2b99: 'tool' occurs only in the app option name 'Entered tool', which stays in English. Separate from the flag: 'tallennettu lastu' says 'chip' for 'cut' and should be reviewed. (other sense: tool)
- `site/content` 4141db0db4230a2e: 'ripoja' is already the partitive plural of 'ripa'.
- `site/content` d1a1782b5d4cd6c5: 'radan huomautuksessa' already uses 'rata' (genitive 'radan').
- `site/content` 59fc2fb4afc636c6: Already uses the glossary word: 'radassa', 'radan' and 'Ratojen' are inflections of 'rata' (consonant gradation t > d).
- `site/content` acb04c06249aceb4: The boundary here is the outline of the pocket itself, where the rings start, not a limit curve that restricts the toolpath; 'rajoitus' would read as a restriction, and 'taskun reunaviiva' is right. (other sense: boundary)
- `site/content` f969380ca80a471d: Already uses the glossary word: 'radat' is the plural of 'rata' (consonant gradation t > d).
- `site/content` 53dd53c4f72af952: Already uses the glossary word: 'radalla' is an inflection of 'rata' (consonant gradation t > d).
- `site/content` 373eb99b1531d075: Helix and Plunge here are the option names of the entry Type list in the app, so they stay in English like Ramp and Arc. (other sense: helix, plunge)
- `site/content` 2f833d718acf5482: The glossary word 'poranvarsi' means the shank of a drill; here it is the shank of any milling tool in the assembly, so 'työkalun varsi' is correct. (other sense: shank)
- `site/content` 7db3d0cbad456b3f: The text already uses the glossary word: 'radan' is the genitive of 'rata' (consonant gradation t to d), which the checker missed.
- `site/content` f8fb0f8177816236: The text already uses the glossary word: 'sisäänajoreiän' is a compound with 'reiän', the genitive of 'reikä' (k drops by consonant gradation).
- `site/content` 9679a8010bd4a479: The text already uses the glossary word: 'vetäytymispaluuta' is a compound with 'vetäytymis-', the compound stem of 'vetäytyminen'.
- `site/content` 4e65402a7cddf817: 'poranvarsi' means the shank of a drill; here it is the shank field of a T-slot, keyseat, dovetail or lollipop cutter, which holds the neck size, so 'varsi' is correct. (other sense: shank)
- `site/content` 846ecb0a3412f4c5: 'poranvarsi' means the shank of a drill; here it is the shank of an undercut milling cutter, so 'jyrsimen varsi' is correct. (other sense: shank)
- `site/content` 3384ac76fe896e5c: The text already uses the glossary word: 'keskilinjaradasta' is a compound with 'radasta', the elative of 'rata' (t becomes d by consonant gradation).
- `site/content` ed5ae7b08713cf1f: The text already uses the glossary word: 'kaiverrusradasta' is a compound with the elative of 'rata' (t changes to d).
- `site/content` ec3e31df8fcb0f3c: 'poranvarsi' is the shank of a drill only; here it is the shank of an engraving cutter, so 'työkalun varsi' is correct. (other sense: shank)
- `site/content` f27c198ba6720b52: 'cuts that floor flat' is a verb (machines the floor flat), not the noun for a cutting action or a chip; 'työstää' is correct. (other sense: cut)
- `site/content` 99e2344c58fa34d3: The text already uses the glossary word: 'reiän reunoja' has the genitive of 'reikä' for the bore edges.
- `site/content` cf0862074cd6beee: 'radan' is the genitive of 'rata', so path is already correct; 'boundaries' are the sampled outlines of the sketch chains, not a limit on where the toolpath cuts, so 'reunaviivat' stands. (other sense: boundary)
- `site/content` a6a9316ba159c8dd: 'boundary' is the outline of a region in a geometry check, not a curve that restricts the toolpath; 'rajoitus' (restriction) would be wrong. (other sense: boundary)
- `site/content` c4927a981ba11f51: The text already uses the glossary word: 'limittymisiä' is the partitive plural of 'limittyminen'.
- `site/content` 7ce805042845b311: 'grid boundaries' are region outlines rounded to the grid, not a curve that restricts the toolpath; 'rajoitus' (restriction) would be wrong. (other sense: boundary)
- `site/content` c05a163c5986f76c: "poranvarsi" means the shank of a drill; here it is the shank of a chamfer milling tool, so "työkalun varsi" is correct and the glossary word would be wrong. (other sense: shank)
- `site/content` 6ad45bafcccb0e24: "radan huomautus" already uses the glossary word: "radan" is the genitive of "rata" (consonant gradation t > d), which the checker missed.
- `site/content` 8b6368cce07d3222: "jyrsimen hampaat" already uses the glossary word: "hampaat" is the nominative plural of "hammas" (mm > mp), which the checker missed.
- `site/content` 11bd7bb2b7afb16f: Already uses the glossary words, inflected: 'aksiaalisesta' (aksiaalinen) and 'vetäytymisestä' (vetäytyminen).
- `site/content` 9a914c516a415a2b: 'peck' here is one single infeed step and its depth; 'yleispistoporaus' names a whole universal peck drilling cycle, so it would be wrong in this parameter name. (other sense: peck)
- `site/content` 385ae123edb933ef: 'peck depth' here is the depth of one step of a chip-break tapping cycle; 'yleispistoporaus' is a peck drilling cycle, which is the wrong operation for a tap. (other sense: peck)
- `site/content` a6e2df2831990038: Already uses the glossary words, inflected or in compounds: 'vetäytymistä' and 'pikavetäytymistä' (vetäytyminen), 'odotusajan' (odotusaika), 'avartamista' (avartaminen).
- `site/content` c0d12a1be36ccd70: Already uses the glossary word in a compound: 'avartamistyökierron' (avartaminen); 'avarrinta' is the boring bar.
- `site/content` 723ee65a934a9086: 'hole entry' here is the mouth of the hole, a place ('reiän suu'); 'sisäänajo' is the tool's entry move into the material. (other sense: entry)
- `site/content` c593038ff0924f3c: "retracts" is a verb here and is already translated with "vetäytyy", the finite form of the glossary word vetäytyminen; the checker missed the inflection.
- `site/content` af17fdcf1866cf0c: "path notes" is already "radan huomautukset"; "radan" is the genitive of the glossary word rata (consonant gradation t > d), which the checker missed.
- `site/content` 9e149e04038ba048: "shank" is the shank of a milling cutter in 3D Pocket; the glossary word "poranvarsi" means a drill shank and would be wrong here, so "työkalun varsi" stands. (other sense: shank)
- `site/content` 718381da37e1f5ff: "retract plane" is already "vetäytymistason", a compound of the glossary word vetäytyminen (stem vetäytymis-), which the checker missed.
- `site/content` 1ca927d470d08219: 'vetäytymistaso' is already a compound of the glossary word 'vetäytyminen' (stem vetäytymis-); the checker missed it.
- `site/content` 87ae94944d858cf1: The shank here is that of a milling cutter in 3D Pocket; 'poranvarsi' means a drill shank only, so 'työkalun varsi' / 'varsi' is correct. (other sense: shank)
- `site/content` d1f84b9197cb0b37: 'kupolipinnan' is already a compound with the genitive of the glossary word 'pinta' (pinta -> pinnan); the checker missed it.
- `site/content` be1190f0425486c3: The shank here is that of a milling cutter in 3D Finish; 'poranvarsi' means a drill shank only, so 'varsi' in the tool assembly is correct. (other sense: shank)
- `site/content` 2526862841aaf519: 'Boundary pass' is a cutting pass along the edge of the area, not the limit that restricts a toolpath; 'rajoitus' (restriction) would read as a limited pass, so 'reuna-ajo' is correct. (other sense: boundary)
- `site/content` 65b12df0e7298c00: This is the feed of the pass along the edge of the area; 'rajoitus' (restriction) would read as a feed limit, so 'reuna-ajon syöttö' is correct. (other sense: boundary)
- `site/content` 503cecd3eb60807a: "vetäytymishypyn" is a compound of the glossary word vetäytyminen (stem vetäytymis-); the checker missed it.
- `site/content` 9267d847b272aab3: "vetäytymiskorkeudella" and "vetäytymiskorkeuden" are compounds of the glossary word vetäytyminen (stem vetäytymis-); the checker missed them.
- `site/content` 78c2a11365af21af: "todellisen pinnan" is the genitive of the glossary word pinta (consonant gradation nt > nn); the checker missed it.
- `site/content` 5cda0ce180297ed5: "pinnalle" is the allative of the glossary word pinta (consonant gradation nt > nn); the checker missed it.
- `site/content` 996c7c864cdad8b5: "pinnan" is the genitive of the glossary word pinta (consonant gradation nt > nn); the checker missed it.
- `site/content` 615710fcae0dfe08: "open boundary" is the open edge of the model's mesh (the opposite of a closed shell), not a limit curve that restricts the toolpath, so "avoimen reunan" is right and rajoitus would be wrong. (other sense: boundary)
- `site/content` f7917fff48a3dc54: "Radan" is the genitive of the glossary word "rata" (consonant gradation t > d); the checker missed the inflection.
- `site/content` f388d69509c943af: "radalle" is the allative of the glossary word "rata" (consonant gradation t > d); the checker missed the inflection.
- `site/content` 6cbf77c803d14188: The part contour is already 'kappaleen muodon', the genitive of the glossary word 'muoto'; the other 'Contour' is in the operation name Wire Contour.
- `site/content` 234e4f56cf31fe08: The text already uses 'limittymisen', the genitive of the glossary word 'limittyminen'; the first 'overlap' is the field name Closing overlap, which stays in English.
- `site/content` a086c4df25175d38: The text already uses 'pinnan', the genitive of the glossary word 'pinta', for the model's true surface.
- `site/content` c054d8ce4837a2a2: 'Cut' occurs only in the wire product name Berco Cut, which stays as it is; the nominal contour is already 'nimellisen muodon', the genitive of the glossary word 'muoto'. (other sense: cut)
- `site/content` 274195dc5a3db251: 'Actual datum' is the work zero on the control, correctly 'työkappaleen nollapiste'; 'perusviiva' is a reference line for dimensions and would be the wrong sense. (other sense: datum)
- `site/content` beda518acd763069: The text already uses the glossary word: 'pinnan' in 'pinnan laatu' (surface finish) is the genitive of 'pinta' (nt -> nn), which the checker missed.
- `site/content` 0c9bf4c792aa867d: The text already uses the glossary word: 'radalla' (on the path) is the adessive of 'rata' (t -> d), which the checker missed.
- `site/content` f5683e1f8b924722: 'cuts' is a verb for spark erosion with a sinker electrode; 'lastuaminen'/'lastu' mean chip cutting and a chip, which is the wrong process for EDM. 'työstää' is correct. (other sense: cut)
- `site/content` eb83dd88f21d0d41: 'cuts the stock' is a verb for the simulated removal of stock by an electrode; 'lastuaminen'/'lastu' mean chip cutting and a chip, which is wrong for EDM. 'poistaa aihiosta materiaalia' is correct. (other sense: cut)
- `site/content` 8c1bcfaf3c25142a: The text already uses the glossary word: 'rivalle' is the allative of 'ripa' (consonant gradation p:v), which the checker missed.
- `site/content` abf60c26970470a5: The text already uses the glossary word: 'vetäytymistä' is the partitive of 'vetäytyminen', which the checker missed.
- `site/content` 31e22f2917174dc3: The text already uses the glossary word: 'radan' is the genitive of 'rata' (consonant gradation t:d), which the checker missed.
- `site/content` 121de8cacbc7c6b0: The text already uses the glossary word: 'Radan' is the genitive of 'rata' (consonant gradation t:d), which the checker missed.
- `site/content` 9759e91e0a774326: The text already uses the glossary word: 'radan' is the genitive of 'rata' (consonant gradation t:d), which the checker missed.
- `site/content` c05bf9b910cf3159: "Lähestymisen" is the genitive of the glossary word "lähestyminen" (stem -nen > -se-); the checker missed the inflection.
- `site/content` 4831e0a629b2c417: "cuts" is a verb for plasma cutting inside a quoted program message; lastuaminen/lastu mean chip-forming machining, which a plasma torch does not do, so plasmaleikkaus is right. (other sense: cut)
- `site/content` c2aa10aad283e55b: Already uses the glossary word: "lähestymisliikkeen" is a compound of lähestyminen (stem lähestymis-) that the checker missed.
- `site/content` 28adb0c52fe2992f: Already uses the glossary word: "odotusajan" is the genitive of odotusaika that the checker missed. Not flagged, but worth a review: the lastuamis- compounds here (lastuamissyöttö etc.) mean chip-forming cutting; leikkaus- fits plasma.
- `site/content` 301408b4caab6e98: Already uses the glossary word: "lähestymisliikettä" and "Lähestymis- ja poistumisliikkeet" are compounds of lähestyminen that the checker missed.
- `site/content` 513229044dab14ae: "cut" is the plasma cut along the contour; lastuaminen/lastu mean chip-forming machining or a chip, the wrong process for a torch, so leikkaus/leikataan is right. (other sense: cut)
- `site/content` 78567176cf274d26: The whole segment is a message that the program prints, in straight quotes, so it stays in English; contour, kerf and part have their glossary sense but are not translated here.
- `site/content` e91af20278dda688: "odotusajaksi" is the translative of the glossary word "odotusaika" (dwell); the checker missed the inflection. Not flagged, for review: "lastuamisliikettä" (chip cutting) for the plasma "cutting move" may be better as "leikkausliikettä".
- `site/content` 80521adc53e4c5c7: "reiän" in "reiän tai tapin keskipiste" is the genitive of the glossary word "reikä" (bore); the checker missed the consonant gradation.
- `site/content` e3f3c9d268f9dced: "Reiän" in "Reiän keskipiste" is the genitive of the glossary word "reikä" (bore); the checker missed the consonant gradation.
- `site/content` 136b8d1fd758872d: bore: "Reiän" is the genitive of the glossary word "reikä" (consonant gradation k -> 0), which the checker missed.
- `site/content` 9afb5f33e2dd5ab6: bore: "reiän" is the genitive of the glossary word "reikä" (consonant gradation k -> 0), which the checker missed.
- `site/content` 5b086979f8bbeb99: bar: "tangon" is the genitive of the glossary word "tanko" (nk -> ng), which the checker missed.
- `site/content` 5e0c664ecd958491: bar: "tangon" is the genitive of "tanko" (nk -> ng); path: "radalla" is the adessive of "rata" (t -> d); the checker missed both.
- `site/content` 5b139e02df4f3f47: path "radalle" (rata), nose radius "nirkon säteellä" (nirkon säde) and axial "aksiaalisen" (aksiaalinen) are inflections the checker missed; flank here is the side face of the parting blade ("kyljet"), not the clearance face "päästöpinta"; shank here is the shank of a boring tool ("varren"), not a d (other sense: flank, shank)
- `site/content` f5eed098e6576b1d: Already uses the glossary term in the genitive: 'uran pistosorvaamisen terää' (grooving blade).
- `site/content` e0adc89de4125fa5: Already uses both glossary terms inflected: 'uran pistosorvaamisen terälle' (genitive) and 'avartimelle' (allative of avarrin).
- `site/content` 33a3f19557ca7206: Already uses the glossary word: 'radalle' is the allative of rata.
- `site/content` ec52cd70f16eb8fa: Already uses the glossary word: 'tangon' is the genitive of tanko.
- `site/content` 2c8e3ed2b9a531fa: Already uses the glossary term: 'nirkon säteen' is the genitive of nirkon säde.
- `site/content` 480bc88d36c2a633: Already uses the glossary word: 'tangon pituutta' has the genitive of tanko.
- `site/content` a95b7af8732c9529: Already uses the glossary word: 'tangon pituutta' has the genitive of tanko.
- `site/content` f53a6fa6f4efb6de: Already uses the glossary term in the genitive: 'uran pistosorvaamisen terällä' (with a grooving blade).
- `site/content` 9b1846462a67d98e: Already uses the glossary word: 'tangon pituutta' has the genitive of tanko.
- `site/content` c2105208de00d4d6: Already uses the glossary word in a compound: 'katkaisuradasta' is the elative of katkaisurata (rata).
- `site/content` 0052848801b1e5b9: Already uses both glossary terms inflected: 'tangosta', 'tangon' (tanko) and 'uran pistosorvaamisen terällä' (genitive).
- `site/content` 8d97a3aa20226d43: Already uses the glossary word in a compound: 'Tangonsyöttölaite' contains the genitive of tanko.
- `site/content` bcd9137df8421eac: Flank is the side face of the grooving blade that lies on the parting plane, so 'kylki' is right; 'päästöpinta' would mean the clearance face behind a cutting edge. (other sense: flank)
- `site/content` 28f3ec060be600f3: Already uses the glossary word in a compound: 'Tangonsyöttölaite-välilehti' contains the genitive of tanko.
- `site/content` c52e74bf06f6b4ec: Already uses the glossary word: 'tangon pään' and 'tangon yläpään' have the genitive of tanko.
- `site/content` 17953340857efd0e: Already uses the glossary word: 'tangolla' is the adessive of tanko.
- `site/content` 8a1e1a5851add092: Already uses the glossary words, inflected: 'tangon' (genitive of tanko) for bar and 'pinnasta' (elative of pinta) for surface.
- `site/content` 8bdcac1df6d62e71: Already uses the glossary words, inflected: 'tangosta' (elative of tanko) for bar and 'avartamiseen' (illative of avartaminen) for boring.
- `site/content` cb2f5180fbd4bce0: Already uses the glossary word, inflected: 'avartimesta' (elative of avarrin) for boring bar.
- `site/content` fd4ed86e9b255094: Already uses the glossary word, inflected: 'avartimella' (adessive of avarrin) for boring bar.
- `site/content` 8fda0157ed3d514c: Already uses the glossary words, inflected: 'Reiän' (genitive of reikä) for bore and 'nirkon säteestä' (elative of nirkon säde) for nose radius.
- `site/content` 8b9f3cdb60a85727: path: the text already uses the glossary word; "radassa" is the inessive of "rata" (consonant gradation t > d), which the checker missed.
- `site/content` d4b15daa5c421ce2: shank: the glossary word "poranvarsi" means the shank of a drill only; this entry is about the shank of any tool, so "työkalun varsi" is correct. (other sense: shank)
- `site/content` 47fcd00e97ad364e: Already uses the glossary word: "tangon" is the genitive of "tanko" (nk -> ng gradation), in "tangon puoleisella puolella" = on the bar side.
- `site/content` c83661ff63ebda9f: "poranvarsi" means the shank of a drill only; this field is the shank of any cutter, so "työkalun varren" (tool shank) is the correct general term. (other sense: shank)
- `site/content` 489b0ccd29814a23: Already uses the glossary word: "pinnat" is the nominative plural of "pinta" (nt -> nn gradation), in "sen pinnat" = its surfaces.
- `site/content` d01bfe573e4c794b: "vetäytyy" is the finite verb form of the glossary word "vetäytyminen"; the English also has a verb here, so the checker missed a correct form.
- `site/content` 36168f0b2f3cf2c8: Both glossary words are there in inflected form: "vetäytymisen" (genitive of vetäytyminen) and "X/Y-radan" (genitive of rata, in a compound).
- `site/content` c4ca0036c56756e1: "work datum" is the work zero point that the program coordinates start from, so "työkappaleen nollapiste" is right; "perusviiva" is a reference line for dimensions and would be wrong here. (other sense: datum)
- `site/content` 68ab599085c902de: "peck" is the Q depth step of a tapping cycle; "yleispistoporaus" names a peck drilling cycle, which is the wrong operation here. "askelsyvyys" is right. (other sense: peck)
- `site/content` 953e8f5d42c60ee6: "absoluuttisia" is the partitive plural of the glossary word "absoluuttinen"; the checker missed the inflection.
- `site/content` 98dd9bbfb57ed41b: "vetäytymiskorkeus" is a compound of the glossary word "vetäytyminen"; "peck" is the value of the Q word (depth per peck), not the drilling operation "yleispistoporaus", so "askelsyvyys" is right. (other sense: peck)
- `site/content` fa8f220929606851: "absoluuttisista" is the elative plural of the glossary word "absoluuttinen"; the checker missed the inflection.
- `site/content` 933d984cf630f6be: retract: 'vetäytymis-' is already the compound form of 'vetäytyminen'. peck: here it is the depth of one peck in mm (a cycle value), so 'pistoaskel' is right; 'yleispistoporaus' names a peck drilling operation and would be the wrong sense. (other sense: peck)
- `site/content` f079d4ac53b73a94: path: 'radan' is already the genitive of the glossary word 'rata' (t changes to d); the checker missed the inflection.
- `site/content` 703286ce6fcda329: retract: 'vetäytymiskorkeus' is already a compound of the glossary word 'vetäytyminen'; the checker missed it.
- `site/content` 63558435973c3763: boring: 'Hienoavartamisessa' is already an inflected compound of the glossary word 'avartaminen'; the checker missed it.
- `site/content` 01fac2f3703a7b34: 'poranvarsi' means a drill shank only; here it is the shank of any cutter, mostly a mill, so 'työkalun varsi' is correct. (other sense: shank)
- `site/content` bd031a7171451821: 'Contour-muodolla' already has the glossary word 'muoto' (adessive 'muodolla', consonant gradation t > d); the checker missed the inflection.
- `site/content` e82ef516839d36c5: 'poranvarsi' means a drill shank only; a 3D Pocket uses a milling cutter, so 'työkalun varsi' is correct. (other sense: shank)
- `site/content` 68aaf4d0f831edc6: 'vetäytymistä' is the partitive of the glossary word 'vetäytyminen'; the checker missed the inflection.
- `site/content` f07cd985ade71965: 'reiän' is the genitive of 'reikä' (bore) and 'avartimen' is the genitive of 'avarrin' (boring bar); the checker missed both inflections.
- `site/content` 4bbc9bf2a18f2876: 'reiän' is the genitive of the glossary word 'reikä'; the checker missed the inflection.
- `site/content` 2f3ea8f896fb452e: 'kone-elimelle' and 'kone-elimiltä' are inflections of the glossary word 'kone-elin'; the checker missed them.
- `site/content` b1935101b6e97401: 'reiän' is the genitive of the glossary word 'reikä'; the checker missed the inflection.
- `site/content` 621fb3269d9d284a: shank: 'poranvarsi' means a drill shank, but this is the shank of a boring bar or adapter in a turning assembly; 'varsi' ('varresta') is correct. (other sense: shank)
- `site/content` 5654548c4b9b62f3: shank: 'poranvarsi' means a drill shank, but this is the shank of a boring bar, so 'varren' is correct; bore: 'reiän' is the genitive of the glossary word 'reikä'. (other sense: shank)
- `site/content` d440b64c08abcd5c: shank: 'poranvarsi' means a drill shank, but this is the round or Weldon shank of an adapter or root, so 'varsi' and 'pyörövartinen' are correct; bore: 'reiässään' is an inflection of the glossary word 'reikä'. (other sense: shank)
- `site/content` 98a87bc4de1d7350: 'reiän' is the genitive of the glossary word 'reikä'; the checker missed the inflection.
- `site/content` 9eada0432b625455: 'reiän' and 'reiässään' are inflections of 'reikä', and 'nirkon säteen' is the genitive of 'nirkon säde'; the checker missed them. Not a glossary matter, for review: 'X-suunnassa' in the first sentence is not in the English.
- `site/content` 8826ff9ee814e6d1: 'reiässään' is an inflection of the glossary word 'reikä'; the checker missed it.
- `site/content` 525ce54467bac572: 'reiässään' is an inflection of the glossary word 'reikä'; the checker missed it.
- `site/content` 60a3c2fa1cd335c8: 'reiässään' is an inflection of the glossary word 'reikä'; the checker missed it.
- `site/content` d7d195fea6d01d6e: Already uses the glossary word: "vetäytymistä" is the partitive of "vetäytyminen"; the checker missed the inflection.
- `site/content` 06c0aab253d86d67: Already uses the glossary word: "vetäytymisen" (tasoa) is the genitive of "vetäytyminen"; the checker missed the inflection.
- `site/content` f55266a2490e41f6: "poranvarsi" means the shank of a drill only; here it is the shank of any tool, so "työkalun varsi" is correct. (other sense: shank)
- `site/content` 96851b95f1cc5800: "tasosorvaus" is facing on a lathe; here the stock is faced by milling, so "tasojyrsintä" is correct. (other sense: facing)
- `site/content` 34853e3f8ac403a2: "poranvarsi" means the shank of a drill only; here it is the shank of any tool, so "sen varsi" is correct. (other sense: shank)
- `site/content` 3a4d9428108fd44c: The text already uses the glossary word: "vetäytymisen" is the genitive of "vetäytyminen"; the checker missed the inflection.
- `site/content` f701fdd361106dee: "poranvarsi" means the shank of a drill only; the fixture check covers the shank of any tool, so "varsi" is correct. (other sense: shank)
- `site/content` b2924cb003c284d5: "poranvarsi" means the shank of a drill only; the fixture check covers the shank of any tool, so "varren" (genitive of "varsi") is correct. (other sense: shank)
- `site/content` 1544c9278b86e3de: "overlap" is a verb here (vise and stock occupy the same space), not the run of a closed cut past its start; the verb "limittyvät" is correct. (other sense: overlap)
- `site/content` cfbe2b1643efda5f: The shank here is that of any tool in a holder; the glossary word 'poranvarsi' means a drill shank only, so the general 'varsi' (työkalun varsi) is correct. (other sense: shank)
- `site/content` f5b3d4f0f1df5242: Already uses the glossary word: 'pinnasta' is the elative singular of 'pinta' (consonant gradation nt > nn), which the checker missed.
- `site/content` 22cb16835d2addfd: Already uses the glossary word: 'pinnoistaan' (off their surfaces) is the elative plural of 'pinta' with a possessive suffix, which the checker missed.
- `site/content` b6bd91ccb095d487: Already uses the glossary word: 'pinnat' is the nominative/accusative plural of 'pinta' (consonant gradation nt > nn), which the checker missed.
- `site/content` f604ba96eb9d7e91: Plasma cutting is thermal and makes no chips, so lastuaminen/lastu (chip removal, chip) is the wrong technical sense; leikkausjärjestys is the correct word for cut order. (other sense: cut)
- `site/content` 15e98d062d9b4cc5: The cut order of a plasma torch is thermal cutting without chips, so lastuaminen/lastu (chip removal, chip) is the wrong technical sense; leikkausjärjestys is correct. (other sense: cut)
- `site/content` 1822e07a57963fa2: Already uses the glossary word: "3D-pinnan" is the genitive of "pinta" (consonant gradation nt > nn), which the checker missed.
- `site/content` 819b3de316c246da: Already uses the glossary word: "limittymissääntö" is a compound of "limittyminen" (stem limittymis-), which the checker missed; it fits the overlap of regions here.
- `site/content` 95e45f7665d5e576: shank: the check covers the shank of any cutter, mills included; 'poranvarsi' means a drill shank only, so 'työkalun varsi' (here 'työkalun varren') is the right term. (other sense: shank)
- `site/content` 0005210c1a86bc00: cavity: here it is any recess machined into the stock, where a fixture can sit, not a mould cavity; 'muotin syvennys' would wrongly bring in a mould, and 'syvennys' is right. (other sense: cavity)
- `site/content` bf3e9511b3cfe5cb: "odotusajat" is the nominative plural of the glossary word "odotusaika" (k drops in inflection); the checker missed it.
- `site/content` cf8bcf665ea92cdf: flute: "lastu-urien" is the genitive plural of the glossary word "lastu-ura", missed by the checker. shank: "poranvarsi" means the shank of a drill only, but this is the shank of any tool type, so "varren" is right. (other sense: shank)
- `site/content` be8c89bd0209162d: component: "kone-elin" is a machine element (bearing, gear, screw); here it is a part of a cutting tool assembly in the library, so "työkalukomponentti" is right. (other sense: component)
- `site/content` 1938cbafe4cbe163: component: "kone-elin" is a machine element (bearing, gear, screw); here it is the stack of tool and holder components, so "komponenttipino" is right. (other sense: component)
- `site/content` 6ccbcf6b133708be: component: "kone-elin" is a machine element (bearing, gear, screw); here it is the stack of tool and holder components, so "komponenttipino" is right. (other sense: component)
- `site/content` 6b31d2751c253463: shank: "poranvarsi" means the shank of a drill only; here it is the shank of any tool, mills included, so "työkalun varsi" is right. (other sense: shank)
- `site/content` b88ddbaec3b11ced: 'poranvarsi' means a drill shank only; here the shank is that of any tool, mostly milling cutters, so 'työkalun varren' is correct. (other sense: shank)
- `site/content` d5c6b3fa7eededc2: 'poranvarsi' means a drill shank only; here it is the shank (neck) of T-slot, keyseat and dovetail cutters, so 'varren' is correct. (other sense: shank)
- `site/content` bb9bbf7d415e7c6c: 'poranvarsi' means a drill shank only; here it is the shank (neck) of a lollipop cutter, so 'varren' is correct. (other sense: shank)
- `site/content` 1007297858b03ea3: The glossary word is already used: 'lastuamistietojen' is the genitive plural of 'lastuamistiedot'.
- `site/content` 20bcfd556dedf075: The glossary word is already used in a compound: 'lastuamistietorivinsä' (lastuamistieto + rivi).
- `site/content` 2430f37edf53a132: The glossary word is already used: 'lastu-urien' is the genitive plural of 'lastu-ura'.
- `site/content` 95107766be672c30: The glossary word is already used: 'lastu-urien' is the genitive plural of 'lastu-ura'.
- `site/content` fc0fd92fc4cf384f: The glossary word is already used in a compound: 'lastuamistietotaulukoista' (lastuamistieto + taulukko).
- `site/content` 083e1f6d31231a11: 'aksiaaliset' is the nominative plural of the glossary word 'aksiaalinen'; 'poranvarsi' means a drill shank only, and here it is the shank of a milling tool, so 'varren' is correct. (other sense: shank)
- `site/content` 063b7502208ffed3: 'poranvarsi' means a drill shank only; here it is the shank of any tool in a holder and the straight-shank holders themselves, so 'varsi' and 'suoravartiset' are correct. (other sense: shank)
- `site/content` 438ccd7f680ee75b: "rei'ille" is the allative plural of the glossary word "reikä" (consonant gradation); the checker missed the inflection.
- `site/content` a704308877e07fe0: "poranvarsi" means a drill shank only; the shank range of a holder covers all tools, so "työkalunvarsi" is right. (other sense: shank)
- `site/content` 30d749dc47529e25: "kone-elin" is a machine element (bearing, gear); here the component is a building block of a tool in the app's component editor, so "komponentti" is right. (other sense: component)
- `site/content` edc6084822f90412: "poranvarsi" means a drill shank only; the holder clamps the shank of any tool, so "työkalunvarsi" is right. (other sense: shank)
- `site/content` 039f2e749d188f91: "kone-elin" is a machine element; these are the components that a tool is built from, so "komponentti" is right. (other sense: component)
- `site/content` 74d21f18a79d6de4: "kone-elin" is a machine element, not a component of a tool; "parts" are the members of the component stack, not machined workpieces, so "osat" is right. (other sense: component, part)
- `site/content` 7ace5f5f293be73e: "fits" is a verb ("sopii"), not the noun for a tolerance fit "sovite"; "poranvarsi" is a drill shank only, while this shank is that of any tool or holder, so "varsi" is right. (other sense: fit, shank)
- `site/content` 9dd95f69153f912a: "kone-elin" is a machine element; these are the components that a tool is built from, so "komponentti" is right. (other sense: component)
- `site/content` 8fc4afafb7e77bde: "part" is a member of the tool stack, not a machined workpiece, so "osa" is right; "fits" is a verb ("sopiva"), not the noun "sovite". (other sense: part, fit)
- `site/content` 9614796f3ebdbd8a: "kone-elin" is a machine element, not a tool component; "parts" are tool components, not workpieces ("osat"); "fit" is a verb ("sopivat"), not the noun "sovite". (other sense: component, part, fit)
- `site/content` 090f2e6b6c565f4c: "kone-elin" is a machine element, not a tool component; "part" is the edited tool component, not a machined workpiece, so "osa" is right. (other sense: component, part)
- `site/content` 02e9c0f8f102370b: "kone-elin" is a machine element; these are the document's tool components, so "komponentti" is right. (other sense: component)
- `site/content` cb56936ecb42a1f2: "aksiaaliseen" is the illative of the glossary word "aksiaalinen", which the checker missed; "poranvarsi" is a drill shank, but this is the shank of a boring bar, so "varsi" is right. (other sense: shank)
- `site/content` b5a391a3d6e9a848: shank: 'poranvarsi' is a drill shank, but here it is the shank of a boring bar or adapter, so 'varsi' is right; boring bar: 'avartimelle' is already the allative of 'avarrin'. (other sense: shank)
- `site/content` 7b2a393e3c942ce4: Both glossary words are already there, inflected: 'avartimesta' is the elative of 'avarrin', and 'nirkon säteen' is the genitive of 'nirkon säde'.
- `site/content` ee27781212f10bd6: component is a piece of a stacked tool holder assembly; 'kone-elin' means a machine element (bearing, screw, gear), the wrong sense, so 'komponenttipino' stands (other sense: component)
- `site/content` 2034ee52a497e652: component is a piece of a stacked tool holder assembly; 'kone-elin' means a machine element (bearing, screw, gear), the wrong sense, so 'komponenttipino' stands (other sense: component)
- `site/content` 82699173835dc179: shank is that of any tool here; 'poranvarsi' means only a drill shank and would narrow the rule to drills, so 'työkalun varren' stands (other sense: shank)
- `site/content` 7fe68f312a9c0328: The datum here is a placement position (X, Y, Z and three turns) for the inserted fixture, not a line that dimensions are measured from; 'perusviiva' (baseline) would be the wrong sense, 'sijoituspiste' is right. (other sense: datum)
- `site/content` ba804eca63f168f2: 'Turning the work on the C axis' with live tooling means rotating the part as a C-axis move, not lathe cutting with a fixed tool; 'sorvaus' would be wrong, 'pyörittäminen' is right. (other sense: turning)
- `site/content` e8bb0055a6b00f60: 'C-axis turning' is the rotation of the work by the C axis, judged by the C rate, not lathe turning; 'sorvaus' would be wrong, 'pyöritys' is right. (other sense: turning)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 545 uses, 462 ok, 70 other sense, 13 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8490 uses, 6954 ok, 1207 other sense, 329 violations.

These are the numbers after the corrections of 2026-12-26. The list of flags above is from the run. The flags that came with
the corrections were not judged one by one; part of them are names of the app that now stand in English.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 444 | 3566682 | 3886682 | 1246669 | 27.12 | 113 |
| glossary | 91 | 364 | 730380 | 1388917 | 85494 | 7.83 | 15 |
| read1 | 102 | 408 | 2625189 | 3181464 | 254337 | 26.73 | 37 |
| read2 | 102 | 408 | 2488282 | 3165461 | 156007 | 23.66 | 26 |
| retry | 9 | 36 | 70365 | 143858 | 6067 | 0.36 | 1 |

Wall time: 2026-12-23 11:54 PST to 2026-12-23 13:50 PST. List price is what the tokens would cost on the API; the run used a subscription.

## State when these pages came to main (2026-12-26)

Compared with NeoTech/Camcraft `6656284c99`: the English of 25 of the 75 pages has changed since this translation, and
these pages still say what the older English said. The other 50 are up to date. Nothing was translated again. Each page of
the site names the CamCraft commit that it was translated from; the site has no other mark for a page that is behind.

| Page | Segments whose English changed or is new |
|---|---:|
| `site/content/developers/crates.md` | 1 |
| `site/content/guide/automate/cli.md` | 15 |
| `site/content/guide/automate/mcp.md` | 5 |
| `site/content/guide/check-and-post/machines.md` | 5 |
| `site/content/guide/check-and-post/posting.md` | 14 |
| `site/content/guide/fundamentals/post-and-machine.md` | 1 |
| `site/content/guide/getting-started/first-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-continuous-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-run.md` | 23 |
| `site/content/guide/getting-started/keyboard-and-mouse.md` | 2 |
| `site/content/guide/getting-started/workflows.md` | 10 |
| `site/content/guide/multi-axis/operations-multiaxis.md` | 24 |
| `site/content/guide/operations/_index.md` | 3 |
| `site/content/guide/operations/operations-2d.md` | 14 |
| `site/content/guide/operations/operations-3d.md` | 13 |
| `site/content/guide/operations/operations-probing.md` | 1 |
| `site/content/guide/operations/operations-turning.md` | 1 |
| `site/content/guide/reference/glossary.md` | 1 |
| `site/content/guide/reference/units-and-coordinates.md` | 1 |
| `site/content/guide/reference/windows-troubleshooting.md` | 2 |
| `site/content/guide/set-up/setups.md` | 3 |
| `site/content/guide/set-up/tools.md` | 12 |
| `site/content/guide/set-up/workholding.md` | 25 |
| `docs/user-guide/start-options.md` | 1 |
| `docs/user-guide/vendor-fixtures.md` | 1 |

The table "Numbers" says that 29 segments of `site/content` are still refused. None is open: `check` at the source commit
gives 0 segments missing in both parts.

## Second run (2026-12-28)

CamCraft's pages changed between `43d50b41e4` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 197 segments that were
new or changed (195 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 197 segments | 2 / 10 / 10 / 2 |
| 3, 42 safety paragraphs | 1 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class A:

- `413ecf4c`: Said the tool plunges beneath the part; it plunges from the leaned pose down to the part. "C stamp" was a literal, meaningless word.
- `2aa76d08`: Said that what is further off is kept with its distance; the post is blocked and the message gives the distance.
- `49a91850`: Pitch and lead were the same word (nousu): a quarter of the lead read as a quarter pitch, so too little free space below.

Class B:

- `fa5dcdbb`: Pass lead was explained as the lead-in only, lead-out was lost; also a wrong case in "along the mirrored half circle".
- `c1756c39`: Pass lead was explained as the lead-in only, lead-out was lost; unclear note about the bull-nose variant of the message.
- `438c8717`: Pass lead was given as the lead-in only; lead-out was lost.
- `23b285a1`: Part turned about Y read as a part flipped about Y; it is a part that rotates about Y.
- `f9e704d4`: "Cut in shorter pieces" was translated as machining; the move is split into shorter pieces.
- `aabcdda6`: First explanation called Rotary Guided a rotary-axis function and left out "pick them in the Geometry section"; levels now tasot as elsewhere.
- `49a91850`: "That climb" used the same word as thread lead, so the limit read as a full lead, not the climb of the arc.
- `bc1a2fdc`: Added explanation of Rotary Offset said "shift of the rotary axis", which is false; explanations of operation names removed.
- `5fe489ae`: Field engine was an electric field motor; side-on setup read as machining from the side; trunnion was left in English.
- `cf1c7fee`: "Its floor" read as the floor of the stock; it is the floor of the vise.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 547 uses, 464 ok, 70 other sense, 13 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8745 uses, 7156 ok, 1242 other sense, 347 violations.
- Violations in the segments of this run: 25 ("shank" 5, "retract" 4, "component" 3, "dwell" 2, "bar" 2, "axial" 2, "peck" 1, "path" 1, "bore" 1, "clearance" 1, "rib" 1, "lead-in" 1, "flute" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: *Päästöpinta* for the flank of a V-bit is the clearance face of a tool.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/fi.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## First corrections of a native reader (2027-01-01)

A native reader corrected sentences of `guide/model-to-machine.md`. Three are in the text word for word and marked as reviewed:
CamCraftLabs#1711, CamCraftLabs#1714 and CamCraftLabs#1715. CamCraftLabs#1713 waits for an answer: its wording lacks the button name **Show work
envelope**, so that text is as it was and not marked.

The same words in 11 other segments were changed by an agent, and these are **not** marked as reviewed:

- *koodi* for *sana*, G, M and T words or the words of a program in general (7): three in `model-to-machine.md`, one each in `posting.md`,
  `post-and-machine.md`, `post-processors.md` and `tools.md`.
- *tapa* for *reitti*, a way to do something (4): `model-to-machine.md` (3D printing), `migrating.md`, `windows-troubleshooting.md`, `cli.md`.

**Left as they were.** *Sana* for a word with one other letter and its value (F, S, O, P, Q, H, D, A, B, C, X), for EDM, axis and taper
words, for the words of an option and for a word of the language: the reader has not said that *koodi* fits there. *Reitti* where it is a
way through space, such as a tool that feeds back out the same way.

## More corrections of the same native reader (2027-01-01)

Three more segments have the reader's text and are marked as reviewed:

- CamCraftLabs#1719, `guide/model-to-machine.md`: *ohjelman ylätunniste* for *ohjelman alku*, *jäähdytys* for *lastuamisneste*. The
  sentence is word for word, so it has *sanat* again, where an agent had put *koodit* after CamCraftLabs#1714.
- CamCraftLabs#1721, `guide/getting-started/_index.md`: a long paragraph in lines. Only the full stop at its end was added, and
  the empty line after the first line is a line break: the page keeps its one paragraph.
- CamCraftLabs#1713, `guide/model-to-machine.md`: the reader answered that the button name **Show work envelope** stays. So the text is
  the one that was there.

The same words in 30 other segments were changed by an agent, and these are **not** marked as reviewed:

- *ohjelman ylätunniste* for *otsikko*, *otsikkotiedot*, *otsake* and *alkuosa*, where the English is the header of an NC program (9).
- *jäähdytys* for *lastuamisneste* and *jäähdytysneste*, where the English is the function, a setting, a code or what a machine has (23; two
  segments have both words).

**Left as they were.** *Lastuamisneste* where the fluid itself is meant: it reaches the tip, flushes chips or goes through the tool. *Otsikko*
and *otsake* for the header of a file, a record, a list or a window. *Ohjelman alku* for "program start". The segment of
CamCraftLabs#1715 has *alkutiedot* and *lastuamisneste*: it is the reader's own text.

Check of `site/content`: 0 page errors, 0 segments missing; glossary: 8745 uses, 7132 ok, 1263 other sense, 350 violations. The three new
violations are "cut": the check had taken *lastuamisneste* for *lastuaminen*.

## One case in a list after a colon (2027-01-01)

CamCraftLabs#1728, `guide/getting-started/first-run.md`: the same native reader put the list of what the browser shows into the object form:
*aihion, koneen, postprosessorin* for *aihio, kone, postprosessori*. The words are the reader's own, the icons and the bold of the page are as
they were, and the segment is marked as reviewed.

An agent then read the lists after a colon in all Finnish segments. One more had mixed cases and was changed, **not** marked as reviewed:
`72c6b157` in `operations-3d.md`, *valinnat useasta mallista* for *valintoja useasta mallista*, between *seinä* and *peittoalue*.

**Left as they were.** A list with all its words in the basic form, also after a verb with an object (*lisää levyn: koko, reikäjako, kierre*): its words
agree with each other. Names of the app and of controls, which are not inflected. A partitive after a negation (*ei karaa, kiertoakselia*).

Check of `site/content`: 0 page errors, 0 segments missing; glossary as before (350 violations).

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/fi.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: restored omitted "(STEP-mallin)", fixed "avauksen" -> "aukon" and typo "suoriina" -> "suorina".
- 809aaedb: "karkeat nurkat" ("coarse corners") -> "niiden rouhintanurkat" ("their rough corners", matching "rouhintasiirto").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 553 uses, 469 ok, 71 declared another sense, 13 violations.

This is not a native review. Tokens and time were not recorded.

## Five pages read by a native reader (2027-01-02)

The same native reader read five pages at the Labs commit `e0733433f5` and says that they are good. `page_read.py` marked their
segments as reviewed; no text changed, and none had changed since that commit.

| Page | Issue | Segments | Marked now | Reviewed before |
|---|---|---|---|---|
| `_index.md` | CamCraftLabs#1744 | 4 | 4 | 0 |
| `guide/_index.md` | CamCraftLabs#1745 | 12 | 12 | 0 |
| `guide/model-to-machine.md` | CamCraftLabs#1746 | 261 | 255 | 6 |
| `guide/getting-started/_index.md` | CamCraftLabs#1747 | 3 | 2 | 1 |
| `guide/getting-started/install.md` | CamCraftLabs#1748 | 48 | 48 | 0 |

**Not marked.** The descriptions in the front matter of the last four pages: the Labs page does not show them, so the reader has
not seen them.

Check of `site/content`: 0 page errors, 0 segments missing; glossary as before (350 violations).
