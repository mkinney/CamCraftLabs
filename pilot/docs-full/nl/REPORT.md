<!-- provenance: report of the full docs translation run (xlate-nl-job); made by the driver, our own text. -->
# CamCraft docs in Dutch: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/nl`, started from the pilot memory `pilot/docs-i18n/memory/nl`.
- Pages: `pilot/docs-full/nl/user-guide` and `pilot/docs-full/nl/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 2 / 0 (2) | 0 / 1 (1) | 0 / 1 |
| site/content | 4654 | 4654 | 0 | 75 / 126 (200) | 9 / 45 (53) | 16 / 265 |

The first version of this table had 4644 accepted and 10 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English: the refused ones had been answered later in the run.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning or a prohibition, `only`, `not`, `never`,
  `must`, `no`, `without`, `unless`, `until`, an order word, a step, an axis, a direction, a side, a sign, a limit, a
  clamp, a spindle, a rapid, a plunge, a retract, a collision or a gouge. That is 3589 of the 5227 segments with words,
  in 45 parts of about 80, one reader for each part.
- **Test of the reader:** 48 faults (a lost "niet", before/after, above/below, at least/at most, moet/kan, inside/outside
  and so on) were put by a script into a copy of 8 parts in which the readers had found nothing or little. The same
  reader found 48 of 48 and named nothing else. These faults are plainer than some real ones.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 14 | 85 | 97 |
| Same faults in other segments, found by a search after read 3 | 2 | 10 | 12 |
| Read 4 | 0 | 3 | 3 |

Each correction was compared with the English before it was applied; 17 got other words than the reader proposed (11 of them
only *tools* for *AI-tools*), and two were not taken (below). All went through `plan` and `apply`.

- **A, "air" as a place:** *lege snede* is an air cut, a move that removes nothing. Where the English means the space
  outside the stock ("cuts on its air side", "goes down in air", "4 mm into air"), the pages now say *de vrije zijde*,
  *in de lucht* or *buiten het materiaal*. 11 of the 14.
- **A, touching off:** *aantasten* also means to damage or corrode, so "`G55` was never touched off" could be read as
  "was never damaged". Now *door aanraken instellen*. 2 of the 14, and the 2 of the search.
- **A, an edit as *bewerking*,** which is a machining operation: "CamCraft refuses an edit" read as a refused operation. Now
  *wijziging*. 1 of the 14.
- **B:** a software tool (MCP, AI chat, `post`) as *gereedschap*, which is a cutter (now *tool*, *MCP-tool*); the jaws of a
  vise as *klauw*, the jaw of a chuck (now *bek*); a blank as *werkstuk*; a feed as *aanzet* beside a stepover.
- **Not taken:** *opgave* for a job, and *taptafel* for a trunnion table. Both follow the glossary (`tap` for trunnion) and
  are used on many pages. One reader found that they read as an exercise and as a tapping table. A native reader decides.
- **Still open:** the one-word titles "Tool" and "Tools" have one record for all pages. They stay *Gereedschap*, which is
  right for a cutter and wrong above a list of MCP tools (`mcp`, `solidcraft-camcraft-mcp`, `windows-troubleshooting`).

## Read 4

Read 3 had more than 10 of class A, so fresh readers read all 965 segments of the pages with a class A fault again
(`agie-wire-edm`, `operations-2d`, `post-processors`, `units-and-coordinates`, `first-router-part`, `tools`), listed or not,
and the 81 segments of the other pages that had changed after read 3 (two of these, the titles above, were put back later).
They found 0 of class A and 3 of class B: *dikke plaat* (thick plate) where the English says only "plate". *Dikke plaat* is the glossary word and stays in the other segments (proposal 1 of
`pilot/docs-i18n/nl-glossary-proposals.md`). The 3 segments that read 4 changed were not read again by another reader.

Not read a third time: the segments that the script did not list and that are not on those pages. This is not a native review.

## Answers of a native reader, 2026-12-24

A native Dutch CAM user answered on words, not on the pages: [nl-review.tsv](../../../data/glossary/nl-review.tsv). The
rules are in [rules.d/nl.md](../../../tools/docs-i18n/rules.d/nl.md) and go into each later Dutch job. The pages are
still a machine translation, and each segment still says `reviewed: no`.

- **What was read:** each text of this guide and of the pilot with a form of snijden, snede, lichaam, snijgereedschap,
  or a word for roughing or finishing: 924 texts, 1638 places. One Claude Opus reader judged each place beside the
  English and proposed; another one checked meaning and grammar and corrected 45 of the 924 (3 of meaning, 4 of
  grammar, 29 of words, 9 of style). 658 texts changed, all through `plan` and `apply`.
- **snijden, snede, sneden, snijdt, gesneden (727 places):** frezen 218, gang 106, verspanen 56, bewerken 43, other
  wording 73, stayed 231 (wire, laser, plasma, waterjet 133; fixed terms 62; a gouge 13; no machining 10; thread 8;
  turning 5).
- **Compounds of snijden (263):** stayed 161, snijgereedschap to gereedschap 42, others 60. Compounds that are always
  a fixed term (snijdiepte, snijsnelheid, snijvoeg, snijplaatje and so on; 366) were not put to the readers.
- **lichaam (118):** body 115, volumemodel 1; *omwentelingslichaam* stays, 2. **Roughing and finishing words (530):**
  nabewerken 175, voorbewerken 150, other wording 8, stayed 197 (ruw materiaal, a coarse mesh, a rough surface).
- The check has 6 glossary violations in the website and 3 in the user guide. In three the translation says the same in
  another way (*gebruiken*, *werkt met*, *in het materiaal*); the others are forms or compounds that the check does not see (*platen*, *steekt het in*,
  *opspanplaat*, *bewerk ... voor*).

The numbers and the list of flags in the other parts of this file are from before this round.

## Glossary flags kept, with the reason

- `docs/user-guide` a546f03ca0b7cfef: "Joint branch" is the inverse-kinematics solution chosen for the rotary axes in each move, not a hinge or an assembly joint; "scharnier" would be a wrong sense, and "de gekozen oplossing voor de draaiassen" says what is meant. (other sense: joint)
- `site/content` a9d4ff86d085ac24: "MCP tool" is a software tool of the Model Context Protocol, not a cutting tool; "(snij)gereedschap" would read as a cutter, and "MCP-tool" is the normal Dutch term. (other sense: tool)
- `site/content` 1733b26a2dabb47c: chip: 'spanen' is the regular plural of the glossary word 'spaan', which the checker missed. finish: here it is the surface finish as a machining topic, not the finishing pass, so 'oppervlaktekwaliteit' is right and 'eindbewerking' would be wrong. (other sense: finish)
- `site/content` c481c411aa2dc11f: facing: here it is the milling recipe, listed with two-setup squaring and pockets and apart from lathe; 'vlakdraaien' is facing on a lathe, so 'vlakfrezen' is right. (other sense: facing)
- `site/content` d9eef3c05c5bc9fb: tool: 'tool cards' are the AI Chat cards that show software tool calls, not cutting tools; 'gereedschap' or 'snijgereedschap' would mislead, so 'toolaanroepen' is right. (other sense: tool)
- `site/content` ff5ad28997b968e2: "beitelhouder" is a lathe tool holder (holds a turning tool); here "holders" means tool holders in general, including spindle-taper holders for mills and drills, so "gereedschapshouders" is the correct word. (other sense: holder)
- `site/content` f5adf93823a3ce14: 'beitelhouder' is a lathe tool holder; here the holder is the body that clamps any cutter with a shank (mill, drill), so 'gereedschapshouder' is correct (other sense: holder)
- `site/content` 91c6df1ebf914a10: holder: here the holder of a rotating cutter in the spindle of a mill with an A axis; 'beitelhouder' is a lathe tool holder (known glossary error), 'gereedschapshouder' is the correct word. (other sense: holder)
- `site/content` f179920751f54150: joint: here the URDF 'joint' element, a linear or rotary machine axis with stops; 'scharnier' is a hinge and would be wrong for a linear axis, so 'URDF-joint (lineair of roterend)' stands. (other sense: joint)
- `site/content` c77ba33fe7af5b6c: tool: here the software tools that the MCP server offers to an AI agent, not cutting tools; '(snij)gereedschap' would be wrong, 'MCP-tools' stands. (other sense: tool)
- `site/content` e3edb178c326c009: holder: 'beitelhouder' is a lathe tool holder; here it is the general holder that clamps a cutter and fits the spindle taper, so 'gereedschapshouder' is correct (known glossary error). (other sense: holder)
- `site/content` e46f6735036df128: holder: the holder library holds spindle holders for drills and milling cutters, not lathe tool holders; 'beitelhouder' would be wrong, 'gereedschapshouder' is correct (known glossary error). (other sense: holder)
- `site/content` db06a443fae43de9: datum: 'project work datum' is the work coordinate zero (werkstuknulpunt), not a reference surface or line on a drawing, so the glossary words have the wrong sense; path: already translated with the glossary word, 'in- en uitloopbanen' is a compound with the plural of 'baan' that the checker missed. (other sense: datum)
- `site/content` 37987df46495070e: The holder here is the milling tool holder in the shank and holder collision check; 'beitelhouder' is a lathe tool holder (known error), so 'gereedschapshouder' is correct. (other sense: holder)
- `site/content` 09bb87512244105e: The trunnion here is the tilting rotary table of the machine; 'tap' means a pivot pin (and also a thread tap), so 'draai-kanteltafel (trunnion)' is correct. (other sense: trunnion)
- `site/content` ca308e0f3f1de122: 'rotary axis' is any rotary axis in the machine file, correctly 'rotatieas'; 'draaitafel' is only a rotary table and would narrow the refusal rule. (other sense: rotary)
- `site/content` 0a44881de2e01792: 'rotary axis' is any rotary axis in the machine file, correctly 'rotatieas'; 'draaitafel' is only a rotary table and would narrow the rule. (other sense: rotary)
- `site/content` b4e94f70b0ac68b0: 'Rotary axes' here include a tilting head that tilts the cutter, so 'rotatieassen' is correct; 'draaitafel' (rotary table) would be wrong for a head axis. (other sense: rotary)
- `site/content` 6b347c80fb948c44: 'rotary letters and angles' are the axis letters (A, B, C) and angles of the rotary axes, correctly 'rotatieassen'; a 'draaitafel' is a table, not an axis word. (other sense: rotary)
- `site/content` 79efa7162a8a2d76: The editor sets the direction of a rotary axis, in contrast to a linear axis, so 'rotatieas' is correct; 'draaitafel' names only a table. (other sense: rotary)
- `site/content` bba726ef51784455: 'rotary' here is each rotary axis of a trunnion or a tilting head, so 'rotatieas' is correct; a tilting head has no 'draaitafel' (rotary table). (other sense: rotary)
- `site/content` b8430a97b7961e4e: The M92 Z datum is a coordinate reference point on the machine Z axis, not a surface or line on a part; 'referentie-oppervlakte' and 'referentielijn' would be wrong, 'referentiepunt' is right. (other sense: datum)
- `site/content` 5fd8069a27540668: 'Rotary axis' means any rotary machine axis, including a head axis; 'draaitafel' is only a rotary table and would narrow the statement, 'rotatieas' is right. (other sense: rotary)
- `site/content` c147ee6bc082a46a: 'Rotary work' is refused for any rotary axis, in contrast to the three linear axes; 'draaitafel' is only a rotary table and would narrow the limit, 'werk met een rotatieas' is right. (other sense: rotary)
- `site/content` 432fd8fdc3779530: "Freesbewerkingen" is the regular Dutch compound of the glossary verb "frezen" (stem "frees-"); the checker missed the s/z spelling change.
- `site/content` c7a68b3e9a53cfbe: "C rotary axis" is the C axis of rotation of a lathe or mill-turn machine, not a table; "draaitafel" (rotary table) would be the wrong device, "C-rotatieas" is correct. (other sense: rotary)
- `site/content` 73971d885f41e660: "A rotary" is any rotary axis stated in the machine file, not only a table; "draaitafel" would narrow the refusal to rotary tables, "rotatieas" is correct. (other sense: rotary)
- `site/content` 69b57a146f0269d5: Facing here is a milling operation on the top of the stock; 'vlakdraaien' is facing on a lathe, so 'vlakfrezen' is the correct word. (other sense: facing)
- `site/content` 1312fa8e8ae0e10b: "Face top" is an operation name for milling the top flat; 'vlakdraaien' is facing on a lathe, so the gloss 'bovenzijde vlakfrezen' is correct. (other sense: face)
- `site/content` df1d5ee2a317cfb9: offset is the A work offset (nulpuntverschuiving) here; the glossary words mean tool length offset, which would be the wrong correction. (other sense: offset)
- `site/content` d9bb6b8a02cd2485: offset is the work offset (nulpuntverschuiving), not a tool length offset; joint positions are the machine axis positions that the post solves (asposities), not a hinge (scharnier) between components. (other sense: offset, joint)
- `site/content` 604604e065dcc015: datum is the reference given by the A pivot and the work offset point (referentie); it is not a reference surface (referentie-oppervlakte) or a reference line (referentielijn). (other sense: datum)
- `site/content` 27c815ccd2ee916d: 'universeel-diepboren' is the Heidenhain name of cycle 205 only; here 'peck' describes cycle G200, which the sentence sets apart from G205, so the glossary word would name the wrong cycle. 'stapsgewijs boren' is correct. (other sense: peck)
- `site/content` ddbe3116657b9a0b: 'datum' is the preset point that control cycle 247 sets, not a reference surface or line on the part, so 'referentiepunt' is correct. 'Peck' is a hole type posted as explicit moves without a cycle; 'universeel-diepboren' is the name of Heidenhain cycle 205 and would wrongly suggest that cycle. (other sense: datum, peck)
- `site/content` 88a0e8095d082f96: 'clearance plane' is a plane at a set Z level, not a distance; 'veiligheidsafstand' is the incremental set-up clearance (Q200) on a Heidenhain control, so 'veiligheidsvlak' is correct. (other sense: clearance)
- `site/content` ac6410f69d7e6ed9: "spanen" is the regular plural of the glossary word "spaan" (one a in the open syllable); the checker missed the inflection.
- `site/content` 8c5827d8e5ce7e72: "Spanen"/"spanen" is the regular plural of the glossary word "spaan" (one a in the open syllable), used for all three mentions of chips; the checker missed the inflection.
- `site/content` 2e2a982561114f3c: "beitelhouder" is a lathe tool holder; this page is about holders for mills and drills, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` c9a66807d9637bc8: "beitelhouder" is a lathe tool holder; stick-out here is measured from the face of a spindle tool holder, "gereedschapshouder". (other sense: holder)
- `site/content` f9c3af57dd5c604c: "beitelhouder" is a lathe tool holder; here the holder of a rotating tool reaches into a pocket, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` c291fa0f0d41e86f: "beitelhouder" is a lathe tool holder and is a known error for the holder of a drill; "gereedschapshouder" is correct. (other sense: holder)
- `site/content` 7563b94f2c75ed14: "beitelhouder" is a lathe tool holder; this segment is about milling, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` bd79bdf1de140bca: The holder here clamps a rotating milling tool (shank, thread mill, helical moves); 'beitelhouder' is a lathe tool holder, so 'gereedschapshouder' stays. (other sense: holder)
- `site/content` a17a69510d94df6c: Holder and stick-out terms on the general tool selection page cover mills and drills; 'beitelhouder' is only a lathe tool holder, so 'gereedschapshouder' stays. (other sense: holder)
- `site/content` 679fda38b2b13ba8: Facing stands here with squaring and pockets, apart from turning, so it is face milling; 'vlakdraaien' is facing on a lathe, so 'vlakfrezen' stays. (other sense: facing)
- `site/content` e8ea866d679caef3: "air" here is empty space where CamCraft sees no stock, not a feed move that cuts nothing; "lege snede" (air cut) would be wrong, "lucht" is right. (other sense: air)
- `site/content` 079a49104cccb7d3: "rotary program" is a program in which the part turns during the cut, not a rotary table; "draaitafel" would name a device and limit the statement to it, "rotatieprogramma" is right. (other sense: rotary)
- `site/content` 793daf7373222063: The text already uses the glossary word: "banen" is the regular plural of "baan" (drill and contour paths); the checker missed the inflection.
- `site/content` 0714c0f7f6d08f02: 'rotary' is an adjective here: a type of operation that machines about a rotation axis, not the device; 'draaitafel' (rotary table) would name equipment the English does not mention, and 'bewerking om een rotatie-as' is correct. (other sense: rotary)
- `site/content` 7269d179f362709b: "beitelhouder" is a lathe tool holder; here holders are the general tool holders of the tool library (body that clamps a cutter in the spindle), so "gereedschapshouders" is correct. (other sense: holder)
- `site/content` 4060b5d511cacbca: The text already has 'banen', the plural of the glossary word 'baan', as the gloss of the ribbon label Paths; the checker missed the inflection.
- `site/content` 1a362ffef5dfdbbf: Facing a block is a milling operation here; 'vlakdraaien' is facing on a lathe, so 'vlakfrezen' is the correct word. (other sense: facing)
- `site/content` 7bb27530223df93f: 'Face' is a verb for milling the stock top flat; 'vlakdraaien' is facing on a lathe, so 'vlakfrezen' is the correct word. (other sense: face)
- `site/content` 0f04209110757918: 'Each face of the box' is a geometric surface ('vlak') and 'faced off' is milling ('vlakfrezen'); 'vlakdraaien' is facing on a lathe and fits neither. (other sense: face)
- `site/content` 019342d9a7320016: 'Face mill' is a milling cutter for flat surfaces; 'vlakdraaien' is facing on a lathe, so the wording with 'vlakfrezen' stands. (other sense: face)
- `site/content` cc125f624815d9ba: The text already has 'boren' for the drill cycle, a form of the glossary word 'boor' (also in 'diepboren'); the checker missed the inflection.
- `site/content` dc97043ba75c0305: "Spanen" is the regular plural of the glossary word "spaan"; the checker missed the vowel change.
- `site/content` 2a32a39d7ceddbe1: "boren" is the verb form of the glossary word "boor" and the correct word for drilling a bolt circle; the checker missed the vowel change.
- `site/content` 25c99157fefb0093: Here sheet metal is the flat stock that the arc cuts, not bent sheet parts; "plaatijzer" would limit it to iron or steel, while "plaatmetaal" covers any metal. (other sense: sheet metal)
- `site/content` 5454d1d121c85f09: Here rotary means the rotary axes A and B, not a table; "draaitafel" is only a rotary table, so "rotatieassen" is correct. (other sense: rotary)
- `site/content` f6cde87aa1a6539c: The English says rotary axis, which can be in a table or a head; "draaitafel" is only a rotary table, so "rotatieas" is correct. (other sense: rotary)
- `site/content` 8bb5c9a4cc6aa747: The rotary layout covers rotary axes in the table or in the head; 'draaitafel' names only a rotary table, so 'rotatieassen' is right. (other sense: rotary)
- `site/content` 55d0e29ae40b5485: Rotary axes as opposed to linear axes; 'draaitafel' is a table, not an axis, and would exclude tilting heads. (other sense: rotary)
- `site/content` fe72c392f3a966e6: Heading about the rotary axes themselves; 'draaitafel' is a rotary table, not an axis. (other sense: rotary)
- `site/content` 395e907ea04d626e: 'Rotaries' means two rotary axes, in table or head; 'twee draaitafels' would wrongly say two rotary tables. (other sense: rotary)
- `site/content` ef9edc408c9582db: The list includes a tilt-head machine and a mill-turn C axis, which are rotary axes but not a 'draaitafel'. (other sense: rotary)
- `site/content` d3f5282af855597f: The six machine files state a rotary axis, including head and C axes; 'draaitafel' would be false for those. (other sense: rotary)
- `site/content` 0a8dd4679ada05b7: Label for rotary axes in general; 'draaitafel' names only a rotary table. (other sense: rotary)
- `site/content` 450c3ab7246b53eb: A tilt head is a head that can swivel ('kantelbare kop'); 'helling' means a slope or incline, not the tilting motion. (other sense: tilt)
- `site/content` 695be43d748dd077: Names the kinematics with both tilting axes in the head ('kanteling'); 'helling' means a slope or incline. (other sense: tilt)
- `site/content` 5d551e780805bdab: 'Tilts' is a verb here ('kantelt'); the glossary noun 'helling' means a slope and does not fit. (other sense: tilt)
- `site/content` d1a9635b310bc524: "Rotary moves" are moves of any rotary axis, in the table or the head; "draaitafel" is only a rotary table, so "rotatieas" stands. (other sense: rotary)
- `site/content` 2bbb6e56a2c9645f: The tilting rotary is an axis that can sit in the head or the table; "draaitafel" would wrongly limit it to a table. (other sense: rotary)
- `site/content` b548ae6077af7f1d: "Rotary letter" is the address letter of a rotary axis (A, B, C), not of a rotary table; "rotatieas" is correct. (other sense: rotary)
- `site/content` 7738f2fb9e8c6eaf: The travel limit belongs to any rotary axis, also one in the head; "draaitafel" is only a table. (other sense: rotary)
- `site/content` 4b181c4b8a913e65: "Takes the tilted-tool path" means the branch of the check logic that is used, not a toolpath; "baan" would be wrong. (other sense: path)
- `site/content` f7ec273446bd0e96: On a tilt-head machine the rotaries are axes that carry the head, not rotary tables; "rotatieas" is correct. (other sense: rotary)
- `site/content` 91630aa308008ae2: The plate here is a plate of the setup on which the work zero lies, not flat stock; "dikke plaat" would add a thickness the English does not state, and "plaat" is correct. (other sense: plate)
- `site/content` 2c33576908627e14: This rotary carries the head, so it is not a table that turns the work; "draaitafel" would be false here. (other sense: rotary)
- `site/content` dc59ff3b26603fb8: The tilting rotary is an axis that can sit in the head or the table; "draaitafel" would wrongly limit it to a table. (other sense: rotary)
- `site/content` 84852c1c36e7be81: The angle is that of any rotary axis, in the head or the table; "draaitafel" is only a table. (other sense: rotary)
- `site/content` 62d13a39f2f37367: 'rotary axes' are the axes themselves, in the head or the table ('the tool or the part is held'); 'draaitafel' names only a table, so 'rotatieassen' is right. (other sense: rotary)
- `site/content` 2edf0957d9b080ef: 'two rotaries' means the two rotary axes A and B, and the example is a tilting-head machine (tilthead.mch); 'twee draaitafels' would wrongly say two rotary tables, so 'rotatieassen' is right. (other sense: rotary)
- `site/content` da44a7415c2cc291: 'rotary' here is any rotary axis the machine file states, with its travel, and it can sit in a tilting head; 'draaitafel' would limit the check to tables, so 'rotatieas' is right. (other sense: rotary)
- `site/content` 78f168bd4d0d17b9: "path" is the output branch of the post processor (with G43.4 or without TCP), not the toolpath of an operation; "baan" would name the wrong thing, "werkwijze" is right. (other sense: path)
- `site/content` 3be43381ac2e08ef: "rotary layout" is the arrangement of the machine's rotary axes, which can be in the head or the table; "draaitafel" would limit the warning to tables, "rotatieassen" is right. (other sense: rotary)
- `site/content` 4b68ba432bf73d51: "no-TCP path" is the output branch of the post processor doosan-dnm.cps, not the toolpath of an operation; "baan" would name the wrong thing, "werkwijze" is right. (other sense: path)
- `site/content` f221ff7f43130f6c: The text already uses the glossary word: "NC-banen" is a compound with "banen", the regular plural of "baan"; the checker missed the inflection.
- `site/content` d51a28b762b5dd40: 'botsingsbanen' already contains 'banen', the plural of the glossary word 'baan'; the checker missed the compound.
- `site/content` 52c92c4055765852: mesh: here it is the triangle mesh of the model; 'raster' means a regular grid in Dutch, so 'driehoeksnet (mesh)' is the correct term. (other sense: mesh)
- `site/content` dcaabc2dc3e9c61d: 'beitelhouder' is a holder for a lathe tool; here the holder clamps a rotating ball mill on a rotary milling page, so 'gereedschapshouder' is correct. (other sense: holder)
- `site/content` c42ef6990eaf4884: 'terugtrekhoogte' is already a correct compound of 'terugtrekken' (stem 'terugtrek-') that the checker missed; it names the Retract height setting.
- `site/content` a0ff88bc70fec873: Infeed here is the radial depth each roughing level removes from a rotating bar in milling, not the pass-by-pass step into a thread or groove; 'dwarsaanzet' would read as a sideways feed or stepover, so 'radiale aanzet' stands. (other sense: infeed)
- `site/content` b27f5ce7c5398f5f: beitelhouder is a lathe tool holder; this is the holder of a milling cutter on a multi-axis page, so gereedschapshouder is correct. (other sense: holder)
- `site/content` b88f85ff83eafcd6: beitelhouder is a lathe tool holder; this is the holder above the shank of a milling cutter, so gereedschapshouder is correct. (other sense: holder)
- `site/content` 52a29dd0ac8e3318: beitelhouder is a lathe tool holder; this is the holder of a ball-nose milling cutter, so gereedschapshouder is correct. (other sense: holder)
- `site/content` a4f837a478ef024a: The text already uses the glossary word: banen is the plural of baan; the checker missed the inflection.
- `site/content` 92c3d6baeb10dbe3: The text already uses the glossary word: banen is the plural of baan; the checker missed the inflection.
- `site/content` f9d9a182d225805c: holder: 'beitelhouder' is a lathe tool holder; here it is the holder of a rotating milling tool in the spindle, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` 813fcc361470c5a0: retract: 'terugtrekradius' is already a correct compound of 'terugtrekken' that the checker missed. holder: 'beitelhouder' is a lathe tool holder, here it is the holder of a rotating milling tool, so 'gereedschapshouder' is right. stepdown: it occurs only as the app field label (token 1) and inside  (other sense: holder, stepdown)
- `site/content` 168fff8671a3b8b1: "Rotary" occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English; no rotary table is meant. (other sense: rotary)
- `site/content` 740ed85cd7160d98: "Rotary" occurs only in the operation name Rotary Flow, which stays in English; no rotary table is meant. (other sense: rotary)
- `site/content` cc140053f71804bd: "Rotary" occurs only in the operation name Rotary Parallel, which stays in English; the rotation axis is already translated as "rotatieas", and no rotary table is meant. (other sense: rotary)
- `site/content` baf43ca403d5ff95: 'trekt het gereedschap zich radiaal terug' is the split finite form of the separable verb 'terugtrekken'; the checker missed it.
- `site/content` 16b0cd29df2e089a: 'beitelhouder' is a holder for a lathe tool; this is the holder of a ball-nose mill, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` 258f257d7b0c07e9: 'in te steken' is the split te-infinitive of the separable verb 'insteken'; the checker missed it.
- `site/content` e2525274ecc70619: 'Rotary' occurs only in the operation name Rotary Guided, which stays in English; no rotary table is meant. (other sense: rotary)
- `site/content` d89d9994b058a9b8: 'beitelhouder' is a holder for a lathe tool; this is the holder of a milling tool, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` 55ab82be6e499b77: The flank here is the side of the tool's cone lying on the chamfer plane, not a tooth flank or a clearance face ('vrijloopvlak'); 'flank van de kegel' is right. (other sense: flank)
- `site/content` 26086e24b827bf65: The flank here is the side of the cone, not a tooth flank or a clearance face ('vrijloopvlak'); 'flank van de kegel' is right. (other sense: flank)
- `site/content` e832227be6ff7c79: 'Cone flank' is the side of the chamfer mill's cone, not a tooth flank or a clearance face ('vrijloopvlak'); 'flank van de kegel' is right. (other sense: flank)
- `site/content` a7cb07dbcf11c75c: 'beitelhouder' is a holder for a lathe tool; this guard checks the holder of a milling tool, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` a74cbbfa1fd32e4e: 'beitelhouder' is a holder for a lathe tool; this is the holder of a chamfer mill, so 'gereedschapshouder' and the short form 'houder' are right. (other sense: holder)
- `site/content` 70bcc2b32083d5ad: 'Tilting rotaries' are the rotary axes of the machine, here of a tilting head, not rotary tables; 'draaitafel' would be wrong and 'rotatieassen' is right. (other sense: rotary)
- `site/content` 0d11a70f37a4c3f7: "Joint positions" are the solved positions of the machine axes (inverse kinematics), not a hinge or a weld joint; "scharnier" would be wrong, "posities van de machineassen" is right. (other sense: joint)
- `site/content` bc8c1491c7791cb8: "Rotary travel" is the angular range of the rotary axes, on a table or a head: "draaitafel" would limit it to a table, and "slag" is a linear stroke; "bereik van de rotatieassen" is right. (other sense: rotary, travel)
- `site/content` 9bcdafae32b08022: "Joint solver" solves the A/B axis positions, not a hinge ("scharnier"); "rotary dynamics" is the dynamics of the rotary axes as the control drives them, not of a rotary table ("draaitafel"). (other sense: joint, rotary)
- `site/content` c7a9ff00ae0db82c: "Sheet" is a CAD sheet body (an open surface model without thickness), not a drawing page or sheet metal; "plaat" or "plaatijzer" would be wrong, "oppervlaktemodel" is right. (other sense: sheet)
- `site/content` ff7ec6cc5c3b1448: "plunge feed" is already "insteekvoeding", the regular Dutch compound of the glossary verb "insteken" (stem "insteek-"); the checker missed the compound form.
- `site/content` 6be7d0dfbdc43b32: 'drawing direction' is the direction in which the user drew the chain, so 'tekenrichting' is right and 'tekening' (the drawing sheet) would be wrong; '2D Chamfer' is the name of an operation in the app and stays in English. (other sense: drawing, chamfer)
- `site/content` 9d27c1ff73afba9f: Already uses the glossary verb 'insteken' twice, as the inflections 'insteekt' and 'ingestoken', which the checker missed.
- `site/content` 67aba2644ed838b6: "Banen" (twice) is the regular plural of the glossary word "baan"; the checker missed the inflection.
- `site/content` 1e4ec04b17f0c9ef: "steekt ... in" is the finite form of the separable glossary verb "insteken"; the checker missed the split form.
- `site/content` 7bd7fed5b17f82fb: holder: here it is the holder of a rotating milling tool; "beitelhouder" is a lathe tool holder and would be wrong, "gereedschapshouder" is correct. (other sense: holder)
- `site/content` 0c1079e46d44e4fa: "insteekt" is the finite form of the glossary verb "insteken" in a subordinate clause; the checker missed the inflection.
- `site/content` a8e839f2453d2fba: air: here it is the empty space outside the stock from which the tool enters the cut, not a cutting move without material; "lege snede" (air cut) would be wrong. (other sense: air)
- `site/content` a29eefaf937b65a0: "wervelfreesmethode" is a correct compound of the glossary word "wervelfrezen" that the checker missed.
- `site/content` d922d01f33d8629f: "steekt daarin omlaag in" is the correct separated form of the glossary verb "insteken" that the checker missed.
- `site/content` 3ca0472ac96f3ab8: "steekt daarin in" is the separated form of "insteken", and "wervelfreesmethode" is a compound of "wervelfrezen"; the checker missed both.
- `site/content` 59fc2fb4afc636c6: "insteekkolom" (plunge column) is a correct compound of the glossary word "insteken" that the checker missed.
- `site/content` f5a2476049ff8881: "wervelfreesmethode" is a correct compound of the glossary word "wervelfrezen" that the checker missed.
- `site/content` f969380ca80a471d: "banen" in "Controleer deze banen" is the regular plural of the glossary word "baan"; the checker missed the inflection.
- `site/content` 6743a787b30e12c6: The text already uses the glossary verb 'insteken' in its separated finite form ('steekt een gleufbewerking in'); the checker missed the split verb.
- `site/content` 4e65402a7cddf817: 'Flank' here is the slanted side of the dovetail cutter's head, which sets the dovetail angle with the bottom face; 'tandflank' (tooth flank) and 'vrijloopvlak' (clearance face behind a cutting edge) name other surfaces and would give a wrong angle definition, so 'schuine zijkant' stands. (other sense: flank)
- `site/content` b7afacb6ab3b4ed8: 'air side' is the side of the edge without material, not a feed move in empty space; 'lege snede' (air cut) would be wrong, and 'de vrije kant, waar geen materiaal is' says it correctly. (other sense: air)
- `site/content` f7dcbfba8e3cf529: 'fit' is the arc fit to the path within a tolerance, not the fit of mating parts; 'passing' would be wrong, and 'benadering door de boog' is the right sense. (other sense: fit)
- `site/content` 696f5ed22f4554a6: 'cycle boring' is boring with a canned cycle on a mill, in Dutch 'kotteren'; 'uitdraaien' is a lathe word and 'uitboring' reads as the bored hole or drilling out. (other sense: boring)
- `site/content` 212a268b62787438: 'bores', 'Bore', 'Back bore' and 'Fine bore' name the machining action and cycles, in Dutch 'kotteren'; the glossary word 'boring' means the hole and would be confused with 'Boren' (Drill) in the same list. (other sense: bore)
- `site/content` bbf42e05fbc80368: 'air' is the empty distance between the R plane and the hole mouth, not a tool move at feed; 'lege snede' (air cut) would be wrong, and 'de lucht tussen het R-vlak en het gat' is correct. (other sense: air)
- `site/content` 2ec17b3945effd48: The holder here is the holder of a cross drill; 'beitelhouder' is a lathe tool holder and would be wrong, 'gereedschapshouder' is the correct general word. (other sense: holder)
- `site/content` f3e799849c24c1a3: After read 4 it says 'platen': the English does not say that the plates are thick.
- `site/content` c593038ff0924f3c: The text already uses the glossary word: 'insteekhoogte' is the normal compound of 'insteken' for plunge height, which the checker missed.
- `site/content` 718381da37e1f5ff: "retract plane" is already "terugtrekvlak", the correct compound of "terugtrekken"; the checker missed the stem form.
- `site/content` d5a3c854d7cb1ad4: "plunge feed" is already "insteekvoeding", the correct compound of "insteken"; the checker missed the stem form.
- `site/content` 1ca927d470d08219: "retract plane" is already "terugtrekvlak" in the translation of the message, the correct compound of "terugtrekken"; the checker missed the stem form.
- `site/content` 87ae94944d858cf1: "Part" occurs only in the field name "Bottom of Part Z", an app label that stays in English; the prose does not use the term. (other sense: part)
- `site/content` a07c6788fb0fb4eb: "Retract" occurs only in the parameter name "Retract Z", an app label that stays in English; the prose does not use the term. (other sense: retract)
- `site/content` b4894a2e1d5c142a: "plunges" is already translated with the glossary verb insteken in its separated form: "steekt het in boven de vrijgemaakte kern"; the checker missed the split verb.
- `site/content` be1190f0425486c3: beitelhouder is a lathe tool holder; this is the holder of a milling cutter (flutes, shank and holder) on 3D Finish, so gereedschapshouder is correct. (other sense: holder)
- `site/content` f7917fff48a3dc54: "trekt terug" is the separated present-tense form of the glossary verb "terugtrekken"; the checker missed the inflection.
- `site/content` a8ed6d9186228663: "flank" here is the sloping side of the chamfer mill's cone, along which the break height is measured, not the relief surface behind a cutting edge; "tandflank" or "vrijloopvlak" would name the wrong surface, and "schuine zijde van de kegel" is correct. (other sense: flank)
- `site/content` f4f5abed2ead3644: cut-off: 'doorslijpen' means cutting through with an abrasive wheel; here a wire EDM cuts along an open run from stock edge to stock edge, so the glossary word names the wrong process and 'afsnijding' is right. (other sense: cut-off)
- `site/content` 234e4f56cf31fe08: "From the air" is the empty space outside the material where the skim enters, not an air cut (a feed move in empty space); "lege snede" would be wrong, "vanuit de lucht, buiten het materiaal" is right. (other sense: air)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire's product name "Berco Cut", which stays as it is; the segment has no cutting action to translate. (other sense: cut)
- `site/content` 274195dc5a3db251: The datum here is the zero point set on the machine and checked on the control, not a reference surface or line on a drawing; "referentie-oppervlakte" or "referentielijn" would name the wrong thing, "referentiepunt (nulpunt)" is right. (other sense: datum)
- `site/content` 63e6136e2b3d5308: "Into air" and "air endpoints" name the empty space outside the stock where the cut ends, not an air cut; "lege snede" would be wrong, "in de lucht, buiten het ruwmateriaal" is right. (other sense: air)
- `site/content` 816d00e94844b902: "pickup offset" is the geometric distance from the electrode's top face to the pickup, not a tool length offset stored on the control; "lengtecorrectie" would be the wrong sense, "afstand" is right. (other sense: offset)
- `site/content` 5a38407625fd8a12: The segment itself defines the offset as the distance from the electrode's top face up to the pickup; "lengtecorrectie" (stored tool length offset) would be the wrong sense, "pickup-afstand" is right and matches the other segment. (other sense: offset)
- `site/content` 56f2364b64fc5976: "doorsteekpunt" (twice) is a compound of the glossary verb "doorsteken" in the right thermal-cutting sense; the checker missed the stem "doorsteek-".
- `site/content` 344467e197dc12da: "Doorsteektijd" is a compound of the glossary verb "doorsteken" and the normal term for pierce time; the checker missed the stem "doorsteek-".
- `site/content` cdd1d85e12c36688: "snijgegevens" is a compound of the glossary verb "snijden" and the correct term for cut data; the checker missed the stem "snij-".
- `site/content` 9ef4c3f12c516ec6: "doorsteekpunt" is a compound of the glossary verb "doorsteken" in the right sense; the checker missed the stem "doorsteek-". Not flagged, but worth a review: "het contour benaderen" for "the lead" reads awkwardly here.
- `site/content` a18b2de888a8e77f: "Lead out" occurs only in the name of the app tab "Lead in / Lead out", which stays in English; the sentence itself speaks only of the lead-in. (other sense: lead-out)
- `site/content` 78567176cf274d26: The whole segment is the start of a quoted message that the program prints, so it stays in English; "kerf" and "part" are literal message text. (other sense: kerf, part)
- `site/content` 15f1585288fb788f: "door te steken" is the correct separated te-infinitive of the glossary verb "doorsteken" (pierce); the checker missed the split form.
- `site/content` 706c6e4fa5f64fde: Already uses the glossary word: 'insteekvoeding' is the normal compound of 'insteken' (stem 'insteek-') for plunge feed; the checker missed it.
- `site/content` 5b086979f8bbeb99: 'In air' says where the point lies (clear of the bar), not a feed move that cuts nothing; 'lege snede' (air cut) would be wrong here. (other sense: air)
- `site/content` 5b139e02df4f3f47: 'Blade flanks' are the two sides of the parting blade that bound the kerf, not a tooth flank or clearance face; 'travels in air' is a move clear of the material, not an air cut; 'centred nose radius' is the radial position where the nose is centred, not the corner radius of the insert, so 'neusradiu (other sense: flank, air, nose radius)
- `site/content` e0adc89de4125fa5: 'The table's feed per rev' refers to a table of cutting data, not the machine table; 'tabel' is correct and 'tafel' would be wrong. (other sense: table)
- `site/content` b91bd94eaad8b3a4: The infeed here is axial, the stepdown per rung; 'dwarsaanzet' means cross (radial) infeed and would contradict 'axiale', so 'aanzet' is correct. (other sense: infeed)
- `site/content` 7aeaf0ea5d30bba7: Parting on a lathe with a blade is 'afsteken'; 'doorslijpen' is abrasive cutting with a grinding disc, the wrong process here. (other sense: cut-off)
- `site/content` bb4b3bec4b851110: 'Cut-off piece' is an app label that stays in English, and the text correctly uses 'afsteken' for lathe parting; 'doorslijpen' means abrasive cutting with a grinding disc. (other sense: cut-off)
- `site/content` bcd9137df8421eac: The flank here is the side of the parting blade that lies on the parting plane, so 'zijkant van het mes' is right; 'tandflank' is a tooth flank and 'vrijloopvlak' reads as the clearance face below the main cutting edge. (other sense: flank)
- `site/content` 3030189e569228b2: 'Rotary axes' are the axes themselves, on any machine model (table or head); 'rotatieassen' is correct, 'draaitafel' names only a rotary table. (other sense: rotary)
- `site/content` d01bfe573e4c794b: 'terugtrekt' is already an inflection of the glossary word 'terugtrekken'; 'rotary axes' are axes ('rotatieassen'), not a 'draaitafel'; 'zero' is the zero angle of a rotary axis ('nul', 'nulstand'), not the program reference point 'nulpunt'. (other sense: rotary, zero)
- `site/content` 9c4a3e6d94edfd71: The script writes a rotary axis (an axis word in the output), so 'rotatieas' is correct; 'draaitafel' names the table, not the axis. (other sense: rotary)
- `site/content` 3f9ceee688ce7e6a: 'Trunnion' here is the tilting rotary table; glossary 'tap' means a pivot pin (its own note says so) and also reads as a threading tap, so 'kantel-draaitafel (trunnion)' stands. (other sense: trunnion)
- `site/content` c4ca0036c56756e1: The work datum here is a point with X Y Z coordinates, so 'referentiepunt' is correct; the glossary words name a reference surface or line. (other sense: datum)
- `site/content` 68ab599085c902de: 'Peck' here is the Q step depth of a chip-break tapping cycle, so 'stapdiepte' is correct; 'universeel-diepboren' names a deep-drilling cycle. (other sense: peck)
- `site/content` 751c64faca0c1889: "tool" is the software command `post`, not a cutting tool; "hulpprogramma" is correct and "gereedschap" would read as a cutter. (other sense: tool)
- `site/content` d19402fb9ee4d5e9: "rotary words" are the program words (A/B/C) for rotary axes in general, not a rotary table; "draaitafel" would wrongly limit them to a table, "rotatieassen" is correct. (other sense: rotary)
- `site/content` fa8f220929606851: "rotary words" are the program words (A/B/C) for rotary axes in general, not a rotary table; "draaitafel" would wrongly limit them to a table, "rotatieassen" is correct. (other sense: rotary)
- `site/content` fb99e07c77c4ff6b: The feed limit in degrees/min is for the rotary axis of the machine, which can also be a head or spindle axis; "draaitafel" (table) is too narrow, "rotatieas" is correct. (other sense: rotary)
- `site/content` 45685fd3a944adb9: "rotary" is an adjective here for rotary-axis behavior of the post in general; "draaitafel" names only a rotary table and would narrow the statement, "rotatieassen" is correct. (other sense: rotary)
- `site/content` 01fac2f3703a7b34: The holder here clamps a rotating cutter with flutes and a shank; "beitelhouder" is a lathe tool holder (known glossary error), "gereedschapshouder" is correct. (other sense: holder)
- `site/content` e82ef516839d36c5: holder: 'beitelhouder' is a lathe tool holder; this is the milling holder behind the shank of a 3D Pocket tool, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` 2adb86149f35a42d: peck: these are the steps of a rigid tapping cycle (G84 with Q); 'universeel-diepboren' names a deep-hole drilling cycle and would be wrong for a tap. (other sense: peck)
- `site/content` 23e032b79f19a45d: peck: this is the peck depth of a tapping cycle, not drilling; 'universeel-diepboren' names a deep-hole drilling cycle, so 'stapdiepte' is right. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: peck: this is the depth of one step, a value to enter; 'universeel-diepboren' names a whole drilling cycle, not a step or its depth. (other sense: peck)
- `site/content` 18c5a3af845be88c: clearance: 'clearance height' is a Z level that is raised to a given Z; 'veiligheidsafstand' is a distance (gap), so 'veilige hoogte' is right. (other sense: clearance)
- `site/content` ec09993ce368466b: holder: 'beitelhouder' is a lathe tool holder; this is the holder of a rotating milling tool that must clear a protected area, so 'gereedschapshouder' is right. (other sense: holder)
- `site/content` c494ddb96f51b0ae: facing, face: 'vlakdraaien' is facing on a lathe; this is the milling operation, so 'vlakfrezen' is right, and 'Face' is the operation name and stays in English. (other sense: facing, face)
- `site/content` f55266a2490e41f6: 'beitelhouder' is a lathe tool holder; here the holder clamps a shank tool in the spindle, so 'houder van het gereedschap' is correct. (other sense: holder)
- `site/content` db0601396d57a0ed: 'beitelhouder' is a lathe tool holder; here it is the holder of a milling or drilling tool (stickout, step-down), so 'houder' is correct. (other sense: holder)
- `site/content` fd9cbd2208581373: 'beitelhouder' is a lathe tool holder; here it is the spindle tool holder and its clearance to part and stock, so 'houder' is correct. (other sense: holder)
- `site/content` 0d028e2ed82ec5c7: 'beitelhouder' is a lathe tool holder; here it is the same spindle tool holder as in the entry above, so 'houder' is correct. (other sense: holder)
- `site/content` c700eaff04c65ffa: 'beitelhouder' is a lathe tool holder; here it is a holder body with a collar around a necked rotating tool, so 'houder' is correct. (other sense: holder)
- `site/content` 96851b95f1cc5800: 'vlakdraaien' is facing on a lathe; here the stock top is milled down in an earlier milling operation (Heights tab, clearance plane), so 'vlakfrezen' is correct. (other sense: facing)
- `site/content` 34853e3f8ac403a2: 'beitelhouder' is a lathe tool holder; here it is the holder of a shank tool in the spindle that touches the part on a rapid, so 'houder' is correct. (other sense: holder)
- `site/content` 1c0bf4e02d1f8bd9: "beitelhouder" is a lathe tool holder; here the holder is the milling holder in the spindle, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` f701fdd361106dee: "beitelhouder" is a lathe tool holder; here the holder sits in the spindle, next to the shank and the spindle housing, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` b2924cb003c284d5: "beitelhouder" is a lathe tool holder; here the holder is in the spindle of a mill (Tormach PCNC 770 and 1100), so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` 92834bcee0be1720: "beitelhouder" is a lathe tool holder; here the library holder clamps the round shank of a fluted cutter, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` cfbe2b1643efda5f: "beitelhouder" is a lathe tool holder; here the holder takes the shank of a rotating tool and is modelled as a cylinder, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` 721c7db931218b9b: "Gereedschapshouder" is the correct word for the holder of a milling cutter or drill; "beitelhouder" is a lathe tool holder, the wrong technical sense here. (other sense: holder)
- `site/content` c2e53bb6c77e2fa5: "Gereedschapshouders" covers holders for all tools; "beitelhouder" is only a lathe tool holder, the wrong technical sense here. (other sense: holder)
- `site/content` 4761a791a45ae56a: "Rotary" is an adjective here for a type of machining with a rotary axis, not the table itself; "werk met een rotatieas" says this, and "draaitafel" would wrongly limit it to a rotary table. (other sense: rotary)
- `site/content` c0892918211845c3: holder: 'beitelhouder' is a lathe tool holder, but this is the general/spindle tool holder, so 'gereedschapshouder' is right; offset: this is the distance that places the holder in the model, not a tool length correction on the control, so 'lengtecorrectie' would be wrong. Not flagged, for review: ' (other sense: holder, offset)
- `site/content` 999e4afb14756a8a: "paths" is already translated as "banen", the regular plural of the glossary word "baan"; the checker missed the inflection.
- `site/content` 1938cbafe4cbe163: 'beitelhouder' is a lathe tool holder; this is the holder of any tool in the editor, mainly spindle holders, so 'houder' / 'Custom-houderomtrek' is correct. (other sense: holder)
- `site/content` 942a8c0af54ba201: The search covers the holder of every tool type, not only lathe tools; 'beitelhouder' (lathe tool holder) would be wrong, 'houder' is correct. (other sense: holder)
- `site/content` 7e16093a35cb06eb: **Holder** is a column label that stays in English, and the holder meant is that of any tool; 'beitelhouder' is only a lathe tool holder. (other sense: holder)
- `site/content` efb13468b1325dfc: Table header for the holder of any tool; 'beitelhouder' names only a lathe tool holder, 'Houder' is correct. (other sense: holder)
- `site/content` 0e60232a5395c404: A holder from the holder library that clamps a cutter in the spindle; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` 9b29ee019eb996fc: The drawn profile of a holder for any tool; 'beitelhouder' is a lathe tool holder, 'houderprofiel' is correct. (other sense: holder)
- `site/content` b234262916ba97e4: States that a tool of any type has no holder; 'beitelhouder' would limit it to lathe tools, 'geen houder' is correct. (other sense: holder)
- `site/content` 72b7288e973487c0: The text is about a milling tool and its holder cylinder; 'beitelhouder' is a lathe tool holder, 'houdercilinder' is correct. (other sense: holder)
- `site/content` 6b31d2751c253463: The holder clamps the round shank of a fluted cutter (clamping range); 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` f140d80298473933: The library holds holders for all tools, not only lathe tool holders; 'houderbibliotheek' is correct, 'beitelhouder' is too narrow. (other sense: holder)
- `site/content` 0f9aeae3aab19404: The holder bands and the machine-default holder belong to a tool holder in general; 'beitelhouder' is a lathe tool holder, 'houder' / 'standaardhouder' is correct. (other sense: holder)
- `site/content` b88ddbaec3b11ced: The holder drawn with the shank and flutes is that of mills, drills and taps; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` 07a1c1aacc744bac: Heading covers holders for spindle tools; 'beitelhouder' is a lathe tool holder, 'gereedschapshouder' is correct. (other sense: holder)
- `site/content` 083e1f6d31231a11: Holder of a milling tool; 'beitelhouder' is a lathe tool holder and would be wrong, 'houder' is correct. (other sense: holder)
- `site/content` 063b7502208ffed3: BT, CAT and TTS spindle holders for milling; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` e2cab3264858dbbf: Library holder of a spindle tool; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` bcfb250d3f4cdcbf: References to spindle tool holders in the project file; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` c9c7b7f5f7c4c037: Library of taper holders for a milling spindle; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` d8e3214d89768547: HSK, SK and ISO30 spindle holders, not lathe 'beitelhouders'; an ER collet chuck is a 'spantanghouder', it has no jaws, so 'klauwplaat' is wrong. (other sense: holder, chuck)
- `site/content` 109287afbbb22dc9: BT50 and CAT50 milling holders; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` 7cc382ca03c8d5aa: SK50 milling holders, not lathe 'beitelhouders'; an ER50 collet chuck is a 'spantanghouder', it has no jaws, so 'klauwplaat' is wrong. (other sense: holder, chuck)
- `site/content` 5783bbb3ad67bd79: A shrink-fit chuck is a tool holder that clamps by heat shrinking, without jaws; 'krimphouder' is correct, 'klauwplaat' is wrong. (other sense: chuck)
- `site/content` 438ccd7f680ee75b: A hydraulic expansion chuck is a tool holder with an expanding sleeve, without jaws; 'expansiehouder' is correct, 'klauwplaat' is wrong. (other sense: chuck)
- `site/content` 92ad4e6f58724899: An ER chuck is a collet holder without jaws; 'spantanghouder' is correct, 'klauwplaat' is wrong. (other sense: chuck)
- `site/content` a704308877e07fe0: Taper holders for a spindle; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` 30d749dc47529e25: Shrink-fit, ER and Weldon spindle holders; 'beitelhouder' is a lathe tool holder, 'krimphouder' and 'houder' are correct. (other sense: holder)
- `site/content` 9e4692173e8bbc88: User holders for spindle tools; 'beitelhouder' is a lathe tool holder, 'gebruikershouder' and 'houder' are correct. (other sense: holder)
- `site/content` edc6084822f90412: Holder that clamps a round shank by ER collet, Weldon or shrink fit; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` a8da0bff25a81a15: Holder from the library of spindle holders; 'beitelhouder' is a lathe tool holder, 'houder' is correct. (other sense: holder)
- `site/content` 20248fc92a8afc75: Holder model for a general tool body, here with spindle tool settings; 'beitelhouder' would limit it to lathe tools, 'houder' is correct. (other sense: holder)
- `site/content` 74d21f18a79d6de4: 'fit' is a verb here (parts that go together), correctly 'passen'; the noun 'passing' means a tolerance fit (H7/g6), which is not meant. (other sense: fit)
- `site/content` 7ace5f5f293be73e: 'fits' is a verb here (insert in seat, shank in coupling), correctly 'past'; the noun 'passing' means a tolerance fit, which is not meant. (other sense: fit)
- `site/content` 8fc4afafb7e77bde: 'a part that fits' is the verb (a compatible part), correctly 'passend stuk'; the noun 'passing' means a tolerance fit, which is not meant. (other sense: fit)
- `site/content` 9614796f3ebdbd8a: 'fit' is a verb here (compatible parts), correctly 'passen'; the noun 'passing' means a tolerance fit, which is not meant. (other sense: fit)
- `site/content` 02e9c0f8f102370b: The text already uses the glossary word: 'Vlakfrezen' and 'vingerfrezen' are compounds with 'frezen', the plural of 'frees'; the checker missed the z/s change.
- `site/content` 7b2a393e3c942ce4: 'fit' is a verb here (inserts that go on the holders), correctly 'passen'; the noun 'passing' means a tolerance fit, which is not meant. (other sense: fit)
- `site/content` f97c2a975dd5ad2d: holder: 'beitelhouder' is a lathe tool holder; here it is the holder of a rotating tool in the spindle, 'gereedschapshouder'. (other sense: holder)
- `site/content` 140f320fce2254f4: holder: 'beitelhouder' is a lathe tool holder; the imported holders here are spindle tool holders, 'gereedschapshouders'. (other sense: holder)
- `site/content` d5b61bcb669275e9: holder: 'beitelhouder' is a lathe tool holder; this is the holder geometry of PathPilot mill tools, 'gereedschapshouder'. (other sense: holder)
- `site/content` 4fcf5f959fd61298: holder: 'beitelhouder' is a lathe tool holder; this is the gauge length of a milling tool holder, 'gereedschapshouder'. (other sense: holder)
- `site/content` 962b5b4fbcb2c72b: holder: 'beitelhouder' is a lathe tool holder; this is the spindle holder of a WinMax mill tool, 'gereedschapshouder'. (other sense: holder)
- `site/content` e4626dfba4014bcb: holder: 'beitelhouder' is a lathe tool holder; 'houderlichaam' is correct for the body of a spindle tool holder. (other sense: holder)
- `site/content` e1cdd3af6a77ed4f: holder: 'beitelhouder' is a lathe tool holder; 'houderlengte' is correct for the length of a spindle tool holder. (other sense: holder)
- `site/content` b8a23c9bd2a12f5a: holder: 'beitelhouder' is a lathe tool holder; the library holder here is a spindle tool holder, 'gereedschapshouder'. (other sense: holder)
- `site/content` ee27781212f10bd6: holder: 'beitelhouder' is a lathe tool holder; 'houderprofiel' and 'houderlichaam' are correct for a spindle tool holder. (other sense: holder)
- `site/content` 2034ee52a497e652: holder: 'beitelhouder' is a lathe tool holder; this is a spindle tool holder with a gauge length, 'gereedschapshouder'. (other sense: holder)
- `site/content` 82699173835dc179: holder: 'beitelhouder' is a lathe tool holder; this is a round holder around the shank of a mill tool, 'gereedschapshouder'. (other sense: holder)
- `site/content` e0cc2bc586a22b2d: plate: these are workholding plates that parts are clamped on, 'opspanplaten'; the glossary 'dikke plaat' means flat stock or a flat part. (other sense: plate)
- `site/content` 8a4e807d6ce76461: holder: 'beitelhouder' is a lathe tool holder; the holder that could strike a vise jaw or clamp is a spindle tool holder, 'gereedschapshouder'. (other sense: holder)
- `site/content` 26dc4a4c813ff4c1: jaws: 'klauw' is the jaw of a chuck; the jaws of a vise (bankschroef) are 'bekken' in Dutch. (other sense: jaws)
- `site/content` 8cae5ee0c6593abf: "face" is a milling toolpath on stock in a vise; "vlakdraaien" is facing on a lathe, so "vlakfrezen" is correct. (other sense: face)
- `site/content` 9a206ce278cd2b13: "mesh" is a triangle-model file (STL); "rasterbestand" means a raster (pixel) image file in Dutch, so "mesh-bestand" stands. (other sense: mesh)
- `site/content` 7fe68f312a9c0328: "datum" is a placement position with X, Y, Z and three turns, not a reference surface or line; "referentiepositie" is correct. (other sense: datum)
- `site/content` 6be256a8019248d2: "holder" is the holder of a milling or drilling tool in the spindle; "beitelhouder" holds a lathe tool, so "gereedschapshouder" is correct. (other sense: holder)
- `site/content` 8d486443e7f4201d: "open mesh" is a triangle surface that is not closed; "open raster" reads as an open grid or grille in Dutch, so "mesh" stands. (other sense: mesh)
- `site/content` 2d25813de918aa04: "mesh" is the triangle surface of the fixture model; "raster" reads as a grid or pixel raster in Dutch, so "mesh" stands. (other sense: mesh)
- `site/content` dbeb97c3c905abff: "holder" is the holder of a milling or drilling tool that can strike a vise jaw; "beitelhouder" holds a lathe tool, so "gereedschapshouder" is correct. (other sense: holder)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 680 uses, 513 ok, 163 other sense, 4 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9324 uses, 7687 ok, 1581 other sense, 56 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 93 | 412 | 3102189 | 3554337 | 1067686 | 23.44 | 98 |
| glossary | 74 | 296 | 404226 | 951282 | 58402 | 4.59 | 12 |
| read1 | 93 | 372 | 2151363 | 2696635 | 189238 | 21.54 | 27 |
| read2 | 93 | 372 | 2047926 | 2683976 | 124987 | 19.42 | 21 |
| retry | 11 | 44 | 76673 | 163984 | 10083 | 0.42 | 1 |
| read3 | 45 | 90 | 1263118 | 115645 | 94921 | 12.03 | 13 |
| read3 reader test | 8 | 16 | 185756 | 22480 | 16640 | 1.82 | 2 |
| read4 | 13 | 26 | 359545 | 36530 | 18875 | 3.26 | 3 |

Wall time of the first run, without reads 3 and 4: 2026-12-23 08:35 PST to 2026-12-23 09:43 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `322142d5cf` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 203 segments that were
new or changed (201 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 203 segments | 0 / 6 / 7 / 11 |
| 3, 42 safety paragraphs | 0 / 2 / 0 / 0 |
| 4, final pass | 1 / 3 / 0 / 0 |

Class A:

- `413ecf4c`: 'plunges under it' could read as plunging under the part.

Class B:

- `c2c8f0eb`: Said the drill itself is machined with its point cone; the drill does the cutting.
- `26bdeb1f`: "G50 S alone before G96" read as "only before G96"; the two-block G76 now says NC-regels.
- `b9025335`: "dwells alone in their block" read as "only in their block".
- `fa5dcdbb`: Clearance of the "Do not touch" items: "daarvan" attached to the lead, so whose clearance was lost.
- `79002156`: "lower flat face" had lost "flat".
- `33476226`: "its" belongs to the size only; the text spoke of the model and stock of the fixture.
- `03dc75ef`: "rotary operation" said rotary-table operation only; operations on any rotary axis, also a rotary head, are refused.
- `8cc602e6`: "The heights stay the radial part" was literal and unclear; the heights still mean the radial distance only.
- `2aa76d08`: did not say that the post is held.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.
- `5fe489ae`: 'field engine' is the height-field simulation.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 794 uses, 569 ok, 168 other sense, 57 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 11237 uses, 9009 ok, 1728 other sense, 500 violations.
- Violations in the segments of this run: 14 ("holder" 12, "tool" 1, "plunge" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: "instelhoek", "programmalezer" and "draaitafelbewerking" need the native reader. *Vrijloopvlak* for the flank of a V-bit.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `809aaedb`: "stock" (needs uitgangsmateriaal): the kept wording of the unchanged sentence says "ruwmateriaal", the established word of the pages (33 earlier flags keep it). Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/nl.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "een vast lichaam" -> "een body" per native-reader rule in rules.d/nl.md.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 801 uses, 574 ok, 170 declared another sense, 57 violations.

This is not a native review. Tokens and time were not recorded.
