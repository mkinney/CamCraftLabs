<!-- provenance: report of the full docs translation run (xlate-lv-job); made by the driver, our own text. -->
# CamCraft docs in Latvian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/lv` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/lv/user-guide` and `pilot/docs-full/lv/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/lv-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/lv-web.md](../../../data/glossary/lv-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: the segments with a warning, an order, a side, a limit and the like, listed by a script, read again by fresh Opus readers (see "Read 3"). Then `build` and `check` again.

The rule of the run did not ask for read 3; it was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 4 class A in 5157 warning segments (0.08 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B, with the search (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 5 / 4 (9) | 1 / 1 (2) | 1 / 6 (7) | 1 / 5 |
| site/content | 4741 | 4741 | 0 | 33 / 78 (110) | 3 / 36 (39) | 7 / 88 (95) | 4 / 132 |

**No segment is still refused.** The first version of this table said 4770 planned and 29 open for `site/content`. No open segment was found behind that number: the source has 4741 different segments there, each has an accepted text in the memory, and `status` gave 0 segments to translate before read 3 as it does now.

## Read 3

A third meaning read (2026-12-24), for changed meaning only, by Claude Opus readers that had no part in the earlier steps. They were subagents of one session, not separate `claude -p` runs, because the session did not allow that command.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; "only", "not", "never", "must" and the like; an order, an axis, a direction, a side, a sign or a limit; a clamp, a spindle or a collision. That is 3681 of 5271 segments (320 of the user guide, 3361 of the site), in 46 parts of 80 or 81, one reader for each part, at most 5 at a time. Each reader had `rules.md` and a list of returning errors, and logged each segment; a script checked that none is missing. The other 1590 segments had no third read.
- **Test of the readers:** 24 errors were planted in 12 of the parts, only in the readers' copies (a lost "only" or "not", above / below, before / after, climb / conventional, a sign, a limit). The readers found 24 of 24.
- **Search after the read:** the faults that the readers named were looked for in all segments. A script also compared all segments for a lost "only", negation, "must", direction or limit; its hits were read, and none was a fault.

| | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 7 | 63 | 70 |
| Same faults in other segments, found by the search | 1 | 31 | 32 |

The readers named 75 findings, 7 of class A and 68 of class B. Each was compared with the English; 5 of class B were not applied, and 30 of the 70 were applied with other words than the reader's. All 102 corrections went through `plan` and `apply`; none was refused.

- **A, feed and rapid override** was *korekcija*, the word for a tool offset, in the steps for the first run at the machine: "keep the corrections low". It is now a percentage, with "(override)" beside it. 6 segments: `709cc12b234df61b`, `d3c6b09c59159f0f`, `9d638fa168a2e7df`, `39be050325f4c6a1`, `1a43c6213f1316d0`, `bb14104363ecec88`.
- **A, offsets to confirm before posting** were only geometric shifts; now work zeros and tool offsets. `c85144cd74f0b426`.
- **A, "if needed"** could also cover the regeneration and contact check before posting, which is not optional. `f0143a8858ac6333`.
- **B, most frequent:** probing as scanning (*skenēšana*, now *zondēšana*); an MCP software tool as a cutting tool; the flute as a groove where the cutting part is meant; a preset as a default setting; the clearance height as a distance; a chamfer as splitting an edge off; the edge break as a removal with no edge named; a work offset as a shift.
- **Not applied:** `e85cc854f8a45345` (the sentence on the less certain shop terms is there on purpose), `8a78a5233b103c20` (*režģis* is the word for a mesh in most of the guide), `f9d96e76913e6fed` (*šķautnes noņēmums* is the word for the edge break on the operation page), `6ebe3c0e8f6896d4` and `1f18bfb4374ccab0` (*darba garums* is the word for the flute length in the whole guide).
- **Check of the corrections:** two more fresh readers read the 102 new texts beside the English: 0 of class A, 6 of class B, 3 of them applied (`618cc4f02e62f483`, `751c64faca0c1889`, `f0143a8858ac6333`).

**No fourth read:** read 3 has 8 of class A, and the limit is more than 10. The classes are a judgement: "clearance" written as a safe distance is class B here, because the number and the place it is measured from are right.

## Corrections after the review of the PR

The review of the first head named faults in the words. 67 segments of `site/content` were corrected (0 refused); they are not in the counts of read 3. No fresh reader read these 67 texts; the changes were looked at one by one.

- The wire guides of an EDM machine were *vadīklas*, the controls of a window; now *vadotnes* (4 segments).
- Climb milling was only *vienvirziena frēzēšana* in the lists of default settings, which can be read as one-way passes; now *līdzfrēzēšana (vienvirziena frēzēšana)* (3 segments).
- Operations had only a Latvian name in the lists of the ribbon, in headings and in cross-references of the turning page; now the English name of the app is there, with the Latvian beside it in lists and headings. In a few sentences 2D Contour, Face, Pocket and 2D Adaptive still have only the Latvian name.
- The page "Reading a refusal" has one name in all links to it, its own title: *Kā lasīt atteikumu*.
- "On an open contour" said that the milling is open; now the contour is. One "tool or cutting tool" for an MCP tool is now *rīks*.
- The overrides that the review named were already corrected by read 3.

**For the native reader:** these pairs are both in use, or are our choice: *režģis* / *siets* (mesh), *mērtausts* / *irbulis* (stylus), *griešanas dziļums* / *pielikšanas dziļums* (stepdown), *atvirzīšana* for both a retract and a lead-out, *atteikums* / *noraidījums* (refusal), *skenēšanas sistēma* / *zonde* / *skārienzonde* (touch probe), *drošā attāluma plakne* / *drošais augstums* (clearance plane, clearance height), *darba garums* (flute length), *šķautnes noņēmums* (edge break) and *darbgalda iestatīšanas lapa* (setup sheet). All three reads were made by a model. None is a native review.

## Glossary flags kept, with the reason

New after read 3:

- `docs/user-guide` b9ceeb6cd0cfbc8c, `site/content` a9d4ff86d085ac24, 4e525dcb8df4412b, 991edf7c40fca5fb, 24ba571deb2e3120, 3e448fa4926d2e77, e14cf2cafa4d499e, add18ecccda29afc: the tool is an MCP software tool, not a cutting tool. (other sense: tool)
- `docs/user-guide` 40e6ff305951e1a1: the workpiece list of the control holds piece records, not stock. (other sense: workpiece)
- `site/content` 942a8c0af54ba201: the part number is the catalogue number of a tool, not of a machined part. (other sense: part)
- `site/content` 14bd32034d1c96c3: "Milling 2D" is a name in the app and stays in English. (other sense: milling)

After the review of the PR, all in `site/content`:

- 5b086979f8bbeb99, 5e0c664ecd958491, f5eed098e6576b1d, e8231c48e2f66858, c6a98f012450ccbb, f53a6fa6f4efb6de, 266a2d742d62c20b, 9b1846462a67d98e, f2609ec09e5626b3: Facing, Profile Rough, Profile Finish, Groove Rough, Taper, Threading and Trochoidal slot are names of operations in the app and stay in English. (other sense: facing, rough, finish, groove, taper, threading, trochoidal)
- a5883648d8468020, bd031a7171451821: the contour is the open line itself, not the operation. (other sense: contour)
- a787015ea5e4fb2a: an MCP software tool. (other sense: tool)

From the first run:

- `docs/user-guide` 51cacb1080e91381: The installed XY datum here is the work zero set on the machine, so "nullpunkts" is right; "bāze" means a reference feature or surface on the part and would be the wrong sense. (other sense: datum)
- `docs/user-guide` ea95bc3366c1cd12: "asi" in "pa vienu asi" is the correct accusative singular of the glossary word "ass"; the checker missed the inflection.
- `docs/user-guide` e66ce27522eb1731: "face" is a verb here (mill the top of the stock flat), not a surface of a solid; "skaldne" is a model face and "gala virsma" is an end face, so "nenofrēzē sagataves augšējo virsmu" is the right sense. (other sense: face)
- `docs/user-guide` 32bec2cd861f459a: "asu" in "asu ... krāsas" is the correct genitive plural of the glossary word "ass" (axis); the checker missed the inflection.
- `docs/user-guide` 01c660d77a6e4e2a: "asu" is the correct genitive plural of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` c0cde5830ec1b400: "urbja" is the genitive singular of the glossary word "urbis" (the drill tool); the checker missed the inflection.
- `site/content` 53e9aff845edf14d: "asīm" in "pa asīm orientēts" is the plural (dative form) of the glossary word "ass"; the checker missed the inflection.
- `site/content` be7e701d74710dfd: "asi" in "nepārvieto nevienu asi" is the accusative singular of the glossary word "ass" (machine axis); the checker missed the inflection.
- `site/content` c77ba33fe7af5b6c: "tools" here are the MCP software tools that the AI agent calls, not cutting tools; "rīki" is the normal Latvian word for software tools, while "instrumenti" would read as cutting tools in a CAM text (known error). (other sense: tool)
- `site/content` 8a4a686e616cbdd3: 'Tool' is an MCP software tool here, not a cutting tool; 'rīks' is the right word and 'instruments' would read as a cutter. (other sense: tool)
- `site/content` a8c9ae4138d2c33c: 'Tool' is an MCP software tool with arguments here, not a cutting tool; 'rīks' is the right word. (other sense: tool)
- `site/content` 914f381d12643817: The text already uses the glossary word: 'asi' is the accusative singular of 'ass'; the checker missed the inflection.
- `site/content` db06a443fae43de9: 'Work datum' is the work zero here, not a reference surface or datum feature; 'darba nulles punkts' is right and 'bāze' would give the wrong sense. (other sense: datum)
- `site/content` 6b347c80fb948c44: "asu" (asu gājienu, rotācijas asu) is the correct genitive plural of the glossary word "ass"; the checker missed the inflection.
- `site/content` 1e29aa6053c18a2b: "asij" (katrai asij) is the correct dative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` 5fd8069a27540668: "axis" is already translated with inflections of the glossary word "ass": "asu vērtībām", "3 asu frēzmašīnas" (genitive plural) and "rotācijas asi" (accusative singular); the checker missed them.
- `site/content` 941e86fdad4aa957: "C asi" and "Y asi" are the accusative singular of the glossary word "ass"; the checker missed the inflection. "Multitasking 5-axis" is a machine label that stays in English.
- `site/content` 27a854cb8f7fbf4d: "specifikāciju lapu" is the accusative singular of the glossary word "lapa", correct for a specification sheet; the checker missed the inflection.
- `site/content` edbd2b01c6add0bf: "Face" is a verb here (the facing operation, "plaknes frēzēšana"), not a surface of a solid, so "skaldne" or "gala virsma" would be wrong; "datum" is already translated with the glossary word: "bāzi" is the accusative of "bāze", which the checker missed. (other sense: face)
- `site/content` 5aa079c346253963: "asi" in "ar A asi" is the correct accusative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` 138302e2a5f1be23: "asij" in "pa vienai asij" is the correct dative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` ddbe3116657b9a0b: datum: cycle 247 sets the work zero (preset) in the control, not a reference feature on the part; 'bāze' would be the wrong sense, 'nulles punkts' is correct (other sense: datum)
- `site/content` 59924df8fb4cc051: post: here it is the act of posting that the warning does not hold, not the post-processor program; 'postprocesēšana' is correct (other sense: post)
- `site/content` 7aaf0eb7c6e9f89a: The text already uses the glossary word 'ass' in correct inflections that the checker missed: 'asīm' (dative plural), 'asis' (nominative plural), 'asu' (genitive plural), and the compound 'Trīsasu'.
- `site/content` ee6f2feb220b36e5: 'clamp' here is the lock of the rotary A axis and its M-code, not a device that presses the work down; 'spīles' would be wrong, 'ass fiksācija/fiksators' is right. (other sense: clamp)
- `site/content` da761162ae73c092: The text already uses the glossary word 'ass' in correct inflections: 'asu' (genitive plural) and 'asi' (accusative singular).
- `site/content` 32d8273ac35f35f8: The text already uses the glossary word 'ass' in a correct inflection: '4. asi' (accusative singular).
- `site/content` 2d5e49b5e9f435dd: 'posts' is a verb here (the post-processor outputs code for an operation), not the noun post-processor; 'izvada' is right. (other sense: post)
- `site/content` d930ee1fd264754d: Already uses the glossary word: "asi" is the accusative singular of "ass"; the checker missed the inflection.
- `site/content` 912e0e3c6de26bf3: Already uses the glossary word: "asij" is the dative singular of "ass", required by "jāatrodas"; the checker missed the inflection.
- `site/content` 08a0052f709f5503: "posts" and "posted" are verb forms here (the .cps file outputs G73; the drill bottom in the output code), not the noun post-processor; "izvada" and "izvadītais" say this correctly. (other sense: post)
- `site/content` b5d1dda758b0977c: "application bar" is the strip at the top of the app window (UI), not bar stock for a lathe; "lietotnes josla" is correct and "stienis" would be wrong. (other sense: bar)
- `site/content` ee5b89d40b1538c0: "View" is the name of the Browser's View menu, an app label that stays in English; it is not a projection on a drawing. (other sense: view)
- `site/content` 0b1a08f68fdb16bf: "Post" is the name of a toolbar button (next to Generate and Simulate) and stays in English; it does not name the post-processor itself. (other sense: post)
- `site/content` 45add00bfc8ea455: "tool" is the Measure function of the app, correctly "rīks"; "instruments" would read as a cutting tool. (other sense: tool)
- `site/content` 0714c0f7f6d08f02: The glossary word is already there: "rotācijas asi" is the accusative singular of "ass"; the checker missed the inflection.
- `site/content` 12e276d81e244b5d: The glossary word is already there: "asu gali" (genitive plural) and "gar šo asi" (accusative singular) are inflections of "ass"; the checker missed them.
- `site/content` cbb69d90f15a2593: "when a post passes" means one posting run that succeeds, not the post-processor program; "postprocesēšana izdodas" says exactly that, and "postprocesors" would name the wrong thing. (other sense: post)
- `site/content` 0f04209110757918: "sagataves asi" already uses the glossary word: "asi" is the accusative singular of "ass" (axis); the checker missed the inflection.
- `site/content` 2a32a39d7ceddbe1: "face a block" is a verb, the milling of the top of the block flat; the glossary words name a surface of a solid or an end face, and the text says the operation correctly. (other sense: face)
- `site/content` 65644cb00d177faa: The text already uses the glossary word: "asi" is the accusative singular of "ass" (machine axis), which the checker missed.
- `site/content` 5454d1d121c85f09: The text already uses the glossary word: "asu" is the genitive plural and "asis" the nominative plural of "ass" (machine axis), which the checker missed.
- `site/content` ef9edc408c9582db: "asi" is the accusative singular of the glossary word "ass" (rotācijas asi = rotary axis); the checker missed the inflection.
- `site/content` d3f5282af855597f: "asi" (accusative singular) and "asu" (genitive plural, 3 asu = 3-axis) are inflections of the glossary word "ass"; the checker missed them.
- `site/content` 035ae04bd13eac69: "asij" is the dative singular of the glossary word "ass" (katrai asij = per axis); the checker missed the inflection.
- `site/content` 20655e76d8c65486: The text already uses the glossary word: "asij" (twice) is the dative singular of "ass"; the checker missed the inflection.
- `site/content` 4b181c4b8a913e65: "takes the tilted-tool path" means the branch of the check logic that handles a tilted tool, not a toolpath; "trajektorija" would be wrong, and the text says that the check judges the tool as tilted. (other sense: path)
- `site/content` 7dfbdcf9778363dd: 'allowance' here is the deviation the gouge check permits, not material left for a later operation, so 'uzlaide' would be wrong; 'pieļaujamā novirze' is right. (other sense: allowance)
- `site/content` 93dc0a3245e76c29: The text already uses the glossary word: 'asi' in 'gar asi' (twice) is the accusative singular of 'ass'; the checker missed the inflection.
- `site/content` 0f85c6ccae42480b: "asi" (gar asi) is the accusative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` 3d0eaece08e7ebad: "asi" (gar sagāzto instrumenta asi, gar šo asi) is the accusative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` f00a860c7febeef1: "control" is the tilted-plane setting in the app, not the CNC control unit; "iestatījums" is right and "vadības sistēma" would be wrong. (other sense: control)
- `site/content` dd92410f91d7e322: "asu" is the correct genitive plural of the glossary word "ass"; the checker missed the inflection.
- `site/content` dcfa88055519bf91: "asis" is the correct accusative plural of the glossary word "ass"; the checker missed the inflection.
- `site/content` 78f168bd4d0d17b9: "path" is the output branch of the post (G43.4 or no-TCP), not a toolpath; "izvade režīms"/"režīms" gives that sense and "trajektorija" would be wrong. (other sense: path)
- `site/content` 4b68ba432bf73d51: "no-TCP path" is the output mode of the post, not a toolpath; "izvades režīms" is right and "trajektorija" would be wrong. (other sense: path)
- `site/content` 106c18984a5e73ac: "asi" is the accusative singular of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` 2df73872f5279209: "asi" is the accusative singular of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` a7fc9215657f2e9a: "gar asi" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` dcaabc2dc3e9c61d: "operācijas vai darbgalda asi" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` 7d87df8b8dc4158f: "ap rotācijas asi" and "ap šo asi" already use the glossary word: "asi" is the accusative singular of "ass".
- `site/content` 0edc1b4ca2289c7c: "asi vai rādiusu nevar nolasīt" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` aa344b150a19814d: "gar tā piemeklēto asi" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` 71e24c46aabb5f14: "ap stieņa asi" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` e82081882628cefc: "ap rotācijas asi" already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` c1756c39ece1e257: All flagged terms stand only inside quoted messages that the program prints ("Rotary Contour" is also an operation name), and these stay in English. (other sense: bar, contour, stock, part, end mill, tool)
- `site/content` 8dd9a5b914592d0e: "asi" is the accusative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` ab1f143fae8f2445: "asi" in "gar asi" is the accusative singular of the glossary word "ass"; the checker missed the inflection.
- `site/content` 69f2a6299f5305d3: "no part of an entry" means a portion of the entry move, not a workpiece; "ieiešanas daļa" is right and "detaļa" would be wrong. (other sense: part)
- `site/content` 34579d176678f0af: "finishes its walls with a closing ring" is a verb: each roughing level ends at its walls with a ring; it is not the finishing operation, so "tīrapstrāde" would be wrong. (other sense: finish)
- `site/content` 30a9eac70e99ceb1: "rough" stands only inside quoted messages that the program prints, and these stay in English. (other sense: rough)
- `site/content` a52f8daf69e44973: "ap asi" already uses the glossary word: "asi" is the accusative singular of "ass", which the checker missed.
- `site/content` af51598d694ffbdf: "ap asi" already uses the glossary word: "asi" is the accusative singular of "ass", which the checker missed.
- `site/content` e75477ffb53b3055: "spirālurbja" (twist drill) is a compound with the genitive of the glossary word "urbis"; the checker missed the stem change.
- `site/content` 168fff8671a3b8b1: "pa asi" (twice) is the accusative of the glossary word "ass"; the checker missed the inflection.
- `site/content` 740ed85cd7160d98: "pa asi" is the accusative of the glossary word "ass"; the checker missed the inflection.
- `site/content` 80396506b33abb27: "pa asi" is the accusative of the glossary word "ass"; the checker missed the inflection.
- `site/content` 7e98847482455ec9: "pa asi" (accusative) and "asij" (dative) are inflections of the glossary word "ass"; the checker missed them.
- `site/content` d1636c55e8d1231b: "pa asi" (twice) is the accusative of the glossary word "ass"; the checker missed the inflection.
- `site/content` baf43ca403d5ff95: "plunges" is a verb here and the text has "iegremdējas", the reflexive verb form of the glossary word "iegremdēšana"; the checker missed the inflection.
- `site/content` aabcdda6ae53210c: "Geometry section" is a section of the app's operation form, correctly "sadaļā Geometry"; the glossary words mean a cut through a part on a drawing. (other sense: section)
- `site/content` ca14209dbaf22506: "Asu" is the genitive plural of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` 0cabc366e99e122f: "in equal parts" means equal portions of the distance to the wall, not a workpiece; "vienādās daļās" is correct and "detaļa" would be wrong. (other sense: part)
- `site/content` 0c1079e46d44e4fa: The English uses the verb "plunges"; "iegremdējas" is the reflexive verb form of the glossary word "iegremdēšana", which the checker missed.
- `site/content` 1edef7fadf327423: "urbja" is the regular genitive singular of the glossary word "urbis" (b > bj); the checker missed the inflection.
- `site/content` 59f4c74d03f99873: "the part of a slot" means a portion of the slot, not a workpiece; "daļa" is right and "detaļa" would be wrong. (other sense: part)
- `site/content` a428e6e71e738254: The translation already uses the glossary word: "ribu" is the accusative singular of "riba"; the checker missed the inflection.
- `site/content` c0d12a1be36ccd70: "Drill" here is the name of the app's Drill operation, whose boring cycle is meant; the name stays in English like Bore, and urbis/urbšana would wrongly suggest a drill tool or plain drilling. (other sense: drill)
- `site/content` b4894a2e1d5c142a: "plunges" is a verb here and the text has "iegremdē instrumentu", the verb form of the glossary word "iegremdēšana"; the checker missed the inflection.
- `site/content` 01f5e2c01a9969a2: "plunges" is a verb here and the text has "iegremdējas", the reflexive verb form of the glossary word "iegremdēšana"; the checker missed the inflection.
- `site/content` f85df33819f96696: Already uses the glossary word "ass" in correct inflections: "asi" (accusative singular) and "asīm" (plural after "gar"); the checker missed them.
- `site/content` 274195dc5a3db251: "actual datum" here is the work zero checked on the control, so "darba nullpunkts" is right; "bāze" would read as a reference surface or datum feature on the part (known error). (other sense: datum)
- `site/content` 37ef0f753da8d4fe: "Z asij" is the dative singular of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` 4ee216b655c191de: "paralēli asīm" (axis-aligned) has the dative plural of the glossary word "ass" (axis); the checker missed the inflection.
- `site/content` d791476ba5ae901b: "pa vienu asi" already uses the glossary word: "asi" is the accusative singular of "ass" (axis), which the checker missed.
- `site/content` c9a1f6b7b1e19ad8: "nolaidiet bāzi" already uses the glossary word: "bāzi" is the accusative singular of "bāze" (datum); the other "datum" is in the quoted program message, which stays in English.
- `site/content` 78567176cf274d26: The whole segment is a message the program prints, in straight quotes, so it stays in English; "contour" and "part" are words of that message, and "kontūru frēzēšana" (contour milling) would also be wrong for a numbered plasma cut contour. (other sense: contour, part)
- `site/content` 80521adc53e4c5c7: Already uses the glossary word: "asīm" (dative plural) and "asi" (accusative singular) are inflections of "ass".
- `site/content` 393f83b8f8b4d2a5: Already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` 89549f2872840243: Already uses the glossary word: "asi" (three times) is the accusative singular of "ass".
- `site/content` 0ea00ffd73c80e46: Already uses the glossary word: "asi" is the accusative singular of "ass".
- `site/content` e9541d32a1b25af4: Already uses the glossary word: "C asi" and "Y asi" have the accusative singular of "ass".
- `site/content` 706c6e4fa5f64fde: "Part" occurs only inside the app field names Top of Part Z and Bottom of Part Z, which stay in English. (other sense: part)
- `site/content` 92f04de05b7c8275: Already uses the glossary word: "ap savu asi" and "ap virpošanas asi" have the accusative singular of "ass".
- `site/content` f5eed098e6576b1d: "Form gauge" here is a turning tool that cuts a form, not a measuring gauge; "kalibrs" would name a measuring tool, so "fasongrieznis (form gauge)" stands. (other sense: gauge)
- `site/content` e0adc89de4125fa5: "Form gauge" here is a turning tool with cutting data, not a measuring gauge; "kalibrs" would be the wrong tool, so "fasongrieznis (form gauge)" stands. (other sense: gauge)
- `site/content` 33a3f19557ca7206: "With the tool turning" is the verb: the live tool rotates while the work is held, the opposite of lathe turning; "griežas" is correct and "virpošana" would be wrong. (other sense: turning)
- `site/content` c91c6ec75f1ffbf2: The translation already uses the glossary word: "asij" is the dative singular of "ass", which the checker missed.
- `site/content` c52e74bf06f6b4ec: "part" and "parting" are the verb here (to cut off the bar), not a finished piece; "nogriezt" / "nogriešana" is right. (other sense: part)
- `site/content` 4aed857edcfe01a0: Already uses the glossary word: "urbjiem" is the dative plural of "urbis" (s changes to j in the stem), which the checker missed.
- `site/content` f6af639cd54ed3c6: Already uses the glossary word: "urbja" is the genitive singular of "urbis", which the checker missed.
- `site/content` 1f18bfb4374ccab0: Already uses the glossary word: "lapu" in "instrumentu lapu" (tool sheet) is the accusative singular of "lapa", which the checker missed.
- `site/content` 489b0ccd29814a23: 'at the post' is the posting step (when the G-code is generated), not the post-processor itself; 'postprocesēšanas laikā' says that. (other sense: post)
- `site/content` 64868ead0ef5bdb9: 'lapu' in 'instrumentu lapu' is the accusative singular of the glossary word 'lapa'; the checker missed the inflection.
- `site/content` d01bfe573e4c794b: 'asis' (accusative plural) and 'asi' (accusative singular) are correct inflections of the glossary word 'ass'; the checker missed them.
- `site/content` 9c4a3e6d94edfd71: 'asi' in 'rotācijas asi' is the accusative singular of the glossary word 'ass'; the checker missed the inflection.
- `site/content` c4ca0036c56756e1: datum here is the work datum (the work zero, PARAM TrunnionWorkDatum), correctly 'sagataves nulles punkts'; 'bāze' would read as a reference surface or datum feature on the part (other sense: datum)
- `site/content` 68ab599085c902de: chip-break tap here is a tapping cycle with a peck (G84 with Q), correctly 'vītņošana ar skaidu laušanu'; 'vītņurbis' would read as a type of tap tool (other sense: tap)
- `site/content` fe0b3321e596a639: already uses the glossary word: 'asīm' is the dative plural of 'ass', which the checker missed
- `site/content` 4bbc9bf2a18f2876: The text already uses the glossary word: "asi" is the accusative singular of "ass" (axis); the checker missed the inflection.
- `site/content` d440b64c08abcd5c: The text already uses the glossary word twice: "asi" (accusative) and "asij" (dative) are inflections of "ass" (axis); the checker missed them.
- `site/content` 98a87bc4de1d7350: The text already uses the glossary word: "asi" is the accusative singular of "ass" (axis); the checker missed the inflection.
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion or area of the stock, not a finished workpiece; "daļai" is right and "detaļa" would be wrong here. (other sense: part)
- `site/content` 82d0b3eb465c221b: Rough, Finish and Taper occur only inside the operation names Profile Rough, Profile Finish and Taper Turning, which stay in English as the app shows them. (other sense: rough, finish, taper)
- `site/content` a5e3f24e35d80a3b: The translation already uses the glossary word: 'asi' is the accusative singular of 'ass' (detaļas asi, Z asi); the checker missed the inflection.
- `site/content` 8a577ede2741db68: The text already uses inflections of the glossary word "ass": "asīm" (axes) and "mērķa asi" (target axis); the checker missed them.
- `site/content` 86d80ab4af3c3068: "declared finish" here means the declared chamfers, deburrs and marks of the setup, not a finishing pass to size; "tīrapstrāde" would name the wrong operation, "apdare" fits. (other sense: finish)
- `site/content` 9abf686be04563b5: "Stock" occurs only as app text: the page name Stock and the label **Set stock and WCS now**, which both stay in English. (other sense: stock)
- `site/content` 057591e15a74298f: The text already uses an inflection of the glossary word "ass": "ar asīm izlīdzinātu" (axis-aligned); the checker missed it.
- `site/content` b88ddbaec3b11ced: 'cutting part' is the cutting portion of the tool, not a workpiece; 'griezējdaļa' is right and 'detaļa' would be wrong. (other sense: part)
- `site/content` e2cab3264858dbbf: The text already uses the glossary word: 'sēžu' is the accusative singular of 'sēža' (fit of the tool in the holder); the checker missed the inflection.
- `site/content` a704308877e07fe0: "sēžu" (sabojā kāda instrumenta sēžu) is the accusative singular of the glossary word "sēža", in the right sense: the fit of the tool in the holder.
- `site/content` cb56936ecb42a1f2: "asi" (gar čaulas asi) is the accusative singular of the glossary word "ass", in the right sense: the axis of the sleeve.
- `site/content` 5394f983c31bb89d: "milling" is only part of "milling cutter" here, the tool and not the process; "frēze" (frēzes datus) is the exact Latvian word for that tool, while "frēzēšana" names the process. (other sense: milling)
- `site/content` 44e732d11c331458: The translation already uses the glossary word: "Z asi un X asi" is the accusative singular of "ass", which the checker missed.
- `site/content` 4fcf5f959fd61298: "thread pitches" is already translated as "vītnes soļus", the accusative plural of the glossary term "vītnes solis" (the stem consonant l becomes ļ: solis, soļi, soļus), which the checker missed.
- `site/content` 7fe68f312a9c0328: datum is already translated with the glossary word: "bāzi" is the accusative singular of "bāze", which the checker missed.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 580 uses, 498 ok, 79 other sense, 3 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7251 uses, 6349 ok, 814 other sense, 88 violations.
- These are the numbers after read 3 and the review; the violations are the same segments as before it. The glossary of the count is a copy of `data/glossary` with `pilot/docs-i18n/lv-wordlist.tsv` as its `lv.tsv`, as in the first run.
- The word list is in `pilot/docs-i18n`, as for the other languages with a word list.

## Time and tokens (without read 3)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 444 | 3611722 | 3970712 | 1163089 | 26.48 | 105 |
| glossary | 62 | 250 | 387639 | 872013 | 31494 | 3.91 | 5 |
| read1 | 103 | 412 | 2587550 | 3203459 | 199970 | 25.34 | 28 |
| read2 | 103 | 412 | 2510476 | 3181067 | 153994 | 23.80 | 23 |
| retry | 10 | 40 | 93341 | 170709 | 11033 | 0.50 | 1 |
| wordlist | 8 | 230 | 1548570 | 10384804 | 192114 | 21.41 | 49 |

Wall time: 2026-12-23 20:08 PST to 2026-12-24 04:18 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `7610d3063e` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 150 segments that were
new or changed (148 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 26 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 150 segments | 1 / 4 / 5 / 2 |
| 3, 26 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class A:

- `48cae51c`: The condition (nothing carries the part, jaws hold it) could be read for both buttons; it belongs to Part hangs here only.

Class B:

- `a2b06200`: The relative clause hung on the plunge, not on the tool that does not state the words.
- `26bdeb1f`: "Coolant changes" read as replacing the coolant fluid; it means switching the coolant mode.
- `c7c80ec9`: "Part number" of a tool read as the workpiece number, and vendor as manufacturer; now catalogue number and supplier.
- `1258dcba`: "Live" clients was "tiešraides" (broadcast); now active clients.
- `49a91850`: "that climb" used the same word as thread lead, so the no-thread note seemed to apply below one full lead, not a quarter.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 593 uses, 471 ok, 65 other sense, 57 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7840 uses, 5901 ok, 1043 other sense, 896 violations.
- Violations in the segments of this run: 1 ("axis" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: Gauge length is *bāzes garums* and, in the export texts, a description. *Piemontētie darbgaldi* for mounted machines.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `809aaedb`: "wall" (needs sānu siena): the kept wording of the unchanged sentence says "sienu", as the earlier runs have it. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/lv.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed "tā kā" ("since") -> "tāpat kā" ("as"), "noraida" (verb) -> "noraidījums" ("a refusal"), "kā par atveres rasējumu" -> "kā atveres rasējumam", and "sieta" -> "režģa" per rules.d/lv.md.
- 809aaedb: "Sieta fasetes" -> "Režģa fasetes" per rules.d/lv.md (mesh: režģis).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 596 uses, 474 ok, 65 declared another sense, 57 violations.

This is not a native review. Tokens and time were not recorded.
