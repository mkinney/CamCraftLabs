<!-- provenance: report of the full docs translation run (xlate-hr-job); made by the driver, our own text. -->
# CamCraft docs in Croatian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/hr` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/hr/user-guide` and `pilot/docs-full/hr/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/hr-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/hr-web.md](../../../data/glossary/hr-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: the segments with an instruction in them, listed by a script, read again by fresh Opus readers (see "Read 3").
7. Read 4: read 3 still had more than 10 of class A, so the pages with a class A fault, and every other segment that read 3 changed, were read a fourth time (see "Read 4").

The first run stopped after read 2: its rule asks for a third read when read 2 makes more than 1 class A correction in 100 warning segments, and read 2 made 15 in 5157 (0.29 in 100). Read 3 was asked for later, and it found more than that rate suggested.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Read 4: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 6 / 7 (13) | 3 / 2 (5) | 1 / 13 (14) | 0 / 0 (0) | 1 / 18 |
| site/content | 4741 | 4741 | 0 | 28 / 64 (89) | 12 / 19 (30) | 34 / 108 (142) | 1 / 27 (28) | 6 / 203 |

**No segment is still refused.** The first version of this table said 4770 planned and 29 open for `site/content`. That was a fault of the count, not 29 open texts: the source has 4741 different segments there, each one has an accepted text in the memory, and `status` gives 0 segments to translate for both parts.

## Read 3

- **What was read:** a script listed each segment whose English has a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3848 of 5271 segments (349 in the user guide, 3499 in the site). The other 1423 did not get a third read.
- **How:** 49 parts of 78 or 79 segments, one fresh Claude Opus reader for each, with the rules and the list of returning errors. Each reader logged every segment; no segment is missing from the logs. The readers were subagents of the job, not separate `claude -p` runs, which the job could not start. No planted errors were used, so the share of faults that a reader misses is not measured.
- **What the readers named:** 134 findings, 5 of class A and 129 of class B. Each was checked beside the English before it was applied.
- **The count in the table:** the readers did not class the same fault in the same way, so the classes were made even afterwards. A clearance height, plane or radius that was called a gap (*zračnost*) is class A everywhere. That gives 35 of class A: 26 in segments that a reader named, and 9 that only a search for the same fault over all segments found. In all, 156 segments changed, 22 of them found only by the search and one while applying.
- **Class A faults:** clearance height as a gap; low feed and rapid overrides as small "corrections"; offsets to confirm, narrowed to one kind; a setup (*stezanje*) called a setting in a stop instruction; "nearer than the clearance" turned round.
- **Class B, most frequent:** setup as *postavka* (setting); V-bit as a drill; edge break as a fracture; flute as a groove where the tooth or the cutting length is meant; a facet budget as a step count; added words.
- **Not taken:** `e85cc854f8a45345` (the sentence on the less certain shop terms is there on purpose). Some others were taken with other words than the reader's.
- One correction was refused by the tool, because it had lost an app label; it was written again with the label and accepted.

## Read 4

- **What was read:** 1334 segments (51 in the user guide, 1283 in the site): the instruction segments of the 12 pages with a class A fault in read 3, and every other segment that read 3 changed. 17 parts, one fresh Opus reader for each, the same method; no segment is missing from the logs.
- **What the readers named:** 21 findings, 1 of class A and 20 of class B, most of them marked "unsure".
- **Class A:** `bb14104363ecec88`, the feed and rapid overrides to set low before the first single-block run, still called "corrections". All other segments on overrides were then checked: no other has this fault.
- **Class B:** leftover stock called the whole blank; "the box" (a check box) as a frame; "clear" as "go round"; a stock margin as the stock edge; two segments that did not say which overrides are low.
- **Applied:** 28 segments: 20 of the 21 findings, and 8 more that a search for the same faults and two notes of the first run gave. Not taken: `a01ddee9d10894cf` (*utor* is the word for a groove in the whole guide).
- Read 4 is under the limit of 10 of class A, so there was no fifth read.

**For the native reader:** these pairs are both in use, or are our choice: *obaranje* / *lomljenje brida* (edge break), *polumjer* / *radijus*, *poravnavanje čela* / *čeono glodanje* (facing), *override* kept in English, *postprocesor*. All four reads were made by a model. None is a native review.

## After the review of the first version

The review of PR #1191 at `0c362dac` named eight points. They are not counted in the table above.

- Fixed: the word list is out of the language folder, where it stopped the site build (1); a setup is *stezanje* also in the last place, `b893edd92d390684` (2); clearance heights and planes are *sigurnosna visina/ravnina* (4, read 3); the spark gap has one name in the wire and sinker EDM page, *radni razmak* (5); ten segments with *sirovac* for the stock now say *pripremak* (6).
- Partly fixed: the operation names (3). The headings and lists of the turning kinds, the list of milling kinds, the electrode passes and the probing kinds now show the name in the app with the Croatian in brackets. Inside the sentences of the turning page the Croatian names stay.
- Open, for the native reader: the names of the boring bar, facet, radius and cylinder (7), the dry run (8), and *iskrišni razmak* for the spark gap in the Brother first test page.

These changes touch 32 segments.

## Glossary flags kept, with the reason

Changes after reads 3 and 4: `2943ffab4197af76` and `41fca171d8c727fe` below are no longer flagged. New:

- `site/content` 6f5246b5753700a5: "se provjerava" is a present form of "provjeravati", the imperfective partner of the glossary verb "provjeriti"; the checker missed the form.
- `site/content` b3d7b7a0fe5f2d96, 8c64f90aac6d0191, e71a8ef8af910c19, 8a78a5233b103c20, c291fa0f0d41e86f, f9d9a182d225805c, a8ed6d9186228663, 4fcf5f959fd61298: the flute is the tooth or the cutting length here, not the chip groove. (other sense: flute)
- `site/content` 2f7cd5fa839fa260: "Bore" is the name of the operation, which stays in English. (other sense: bore)
- `site/content` 4dc454590c70a60f: "a round edge" is a circular edge, not a rounded one. (other sense: round)
- `site/content` 53788d744d25712e: the boundaries are two picked edge loops, not the machining boundary setting. (other sense: boundary)

From the first run:

- `docs/user-guide` b4419e565014b6c3: The text already uses the glossary word: "kote" is the nominative plural of "kota"; the checker missed the inflection.
- `docs/user-guide` ae977f0019338907: part: "izratku" is already the locative of the glossary word "izradak" (stem izratk-, d becomes t); the checker missed the inflection.
- `docs/user-guide` c578256a19f741f1: part: "izratka" is already the genitive of the glossary word "izradak" (stem izratk-, d becomes t); the checker missed the inflection.
- `docs/user-guide` 5a35deb0e96c5ddc: "parts of the plate" means portions of the plate, not a finished piece; the text already says "dijelovi ploče", the correct plural of "dio" that the checker missed, and "izradak" would be wrong here. (other sense: part)
- `docs/user-guide` 2e431e81935ac099: "izratka" is the genitive singular of the glossary word "izradak" (fleeting a, d>t); the checker missed the inflection.
- `docs/user-guide` 22e7eae5993d17e6: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` 81d2c6f6d76b5bfb: "dijelom" is the instrumental singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` c1c813219c60dc49: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` edb10cff640d94dc: "dijela" (twice) is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` 8a137c394591fa81: "zero" is the angle value 0 that the A and B axes turn back to, not the reference point the program measures from; "na nulu" is right and "nultočka" would wrongly name a datum. (other sense: zero)
- `docs/user-guide` 3d05c6325b038b38: "brzog hoda" is the genitive singular of the glossary word "brzi hod"; the checker missed the inflection.
- `docs/user-guide` ff47272f42c098c4: The text already uses the glossary word: "neočekivane kote" is the genitive singular of "kota"; the checker missed the inflection.
- `docs/user-guide` fbd5ef4180f00a78: The text already uses the glossary word: "potvrdite kote" is the accusative plural of "kota"; the checker missed the inflection.
- `docs/user-guide` 6ceb46b9a8ba48f5: "kote" is the accusative plural of the glossary word "kota"; the checker missed the inflection.
- `docs/user-guide` c9877f05b22cc307: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` 8cbfda86efc476c4: The text already uses the glossary word: "kotu" is the accusative singular of "kota" (dimension).
- `docs/user-guide` 06da20aef5f90b2e: The text already uses the glossary word: "dijelu" is the locative singular of "dio" (part).
- `docs/user-guide` c7fade81899dc8ed: The text already uses the glossary word: "dijela" is the genitive singular of "dio" (part).
- `site/content` 7dd6874febe72654: "later parts" are the later PRs of a series, not a machined piece; the text already says "dijelovi", the regular plural of "dio", which the checker missed. (other sense: part)
- `site/content` 2398dd336b85f1f7: "dijelovi" / "dijelove" are the nominative and accusative plural of the glossary word "dio"; the checker missed the inflection.
- `site/content` 17a8cd6c68de28d7: "izratka" is the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` bff33253e53c2d1a: "three parts" are the sections of the system prompt, not a workpiece; "tri dijela" is correct (and is the genitive of "dio", which the checker missed). (other sense: part)
- `site/content` 6328189a720770e0: The text already uses the glossary word: "kote" (twice) is the accusative plural of "kota", which the checker missed.
- `site/content` 88d11a8a70ed80e3: "provjerava" is the present tense of "provjeravati", the imperfective partner of the glossary verb "provjeriti"; the checker missed the form.
- `site/content` 03dc75ef96c37646: "dijela" (in "nema pripremka ili dijela") is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` c8b494c429eb8f8e: The text already uses the glossary word 'dio' for every 'part', in the inflections dijelove, dijelovi, dijela and dijelova, which the checker missed because the stem changes (dio -> dijel-).
- `site/content` 09bb87512244105e: "part" is already translated with the glossary word: "izratkom" in "način rada s izratkom u vretenu" is the instrumental singular of "izradak" (stem change d to t), which the checker missed.
- `site/content` ca308e0f3f1de122: "zero" is the numeric value of the spindle rpm (rpm must be 0), not a reference point; "nula" is correct and "nultočka" would be wrong. (other sense: zero)
- `site/content` 0a44881de2e01792: "rpm zero" is the numeric value of the spindle speed, not a reference point; "nula" is correct and "nultočka" would be wrong. (other sense: zero)
- `site/content` 90e68dba4f8f3b8e: "iznad izratka" already uses the glossary word: izratka is the genitive singular of izradak (d becomes t), which the checker missed; the other "Part" is in an app label that stays in English.
- `site/content` 2e0889f5d8230233: "konturu izratka" already uses the glossary word: izratka is the genitive singular of izradak (d becomes t), which the checker missed.
- `site/content` 85edf25c2216bea5: "ispod dijela" already uses the glossary word: "dijela" is the genitive singular of "dio" (part), which the checker missed.
- `site/content` 2ffe1b267f7fc371: "three-axis operation" means running the machine in three axes (working mode), not one machining step with one tool and strategy; "troosni rad" is correct and "operacija" would be the wrong sense. (other sense: operation)
- `site/content` c00c2936e9b8d223: "obratka" is the genitive singular of the glossary word "obradak" (d becomes t); the checker missed the inflection.
- `site/content` d32c295031486bcc: "izratkom" is the instrumental singular of the glossary word "izradak" (d becomes t); the checker missed the inflection.
- `site/content` 4a054d76f152cba7: "dijela" is the genitive singular of the glossary word "dio" (part); the checker missed the inflection.
- `site/content` d3c6b09c59159f0f: "brzog hoda" is the genitive singular of the glossary word "brzi hod" (rapid); the checker missed the inflection.
- `site/content` 7c56774cc5a77578: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part flex = savijanje izratka).
- `site/content` 3815655e1f0cc778: Already uses the glossary word: "dijela" is the genitive singular of "dio" (part tolerance = tolerancije dijela).
- `site/content` 0da4e07e354ebddf: Already uses the glossary word: "dijelu" is the locative singular of "dio" (in this part = u ovom dijelu).
- `site/content` 158334c20d548829: Already uses the glossary word: "dijelova" is the genitive plural of "dio" (most 3D parts = većini 3D dijelova).
- `site/content` 496dff56e0899025: "dijela" is the genitive singular of the glossary word "dio" (dio, dijela); the checker missed the stem change, so the term is already correct.
- `site/content` 2fa7aa67b84747a9: The text already uses the glossary word: "brzog hoda" is the genitive singular of "brzi hod" (override of feed and rapid); the checker missed the inflection.
- `site/content` f3c01d4e86fd8c94: "brzog hoda" is the genitive singular of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` 09253957241b1764: "izratka" is the genitive singular of the glossary word "izradak" (fleeting a, d to t); the checker missed the inflection.
- `site/content` cebc4914d03fcafc: "iznad obratka" already uses the glossary word: "obratka" is the regular genitive singular of "obradak" (fleeting a, d becomes t), which the checker missed.
- `site/content` b5d1dda758b0977c: "Origin" here is the name of a command in the Operations menu, listed with Setups and Stock, so it stays in English as an app label; it is not the zero point in running text. (other sense: origin)
- `site/content` 45add00bfc8ea455: The text already uses the glossary word: 'na dijelu' is the locative singular of 'dio' (part), an inflection that the checker missed.
- `site/content` 19c7ea17194c7234: "the outside of the part" is already "vanjsku stranu dijela"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 95b675f58482cecd: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` c9bac8af64a3370c: "dijelu" is the locative singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 6b0857365a2a50d0: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` f2b4bd1ed5050751: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 3c524ab7c55afead: "dijela" is the genitive singular of the glossary word "dio" (irregular stem dio/dijel-), which the checker missed.
- `site/content` ee2e9f16e65a27d4: "dijela" in "Model dijela" is the genitive singular of the glossary word "dio" (irregular stem dio/dijel-), which the checker missed.
- `site/content` 36325035b27ef48d: "izratka" is the regular genitive singular of the glossary word "izradak" (d becomes t when the a drops); the checker missed the inflection.
- `site/content` 1a43c6213f1316d0: "iznad izratka" uses the genitive singular of the glossary word "izradak" (d becomes t when the a drops); the checker missed the inflection.
- `site/content` a8e884195b29fddd: "nultočka izratka" uses the genitive singular of the glossary word "izradak" (d becomes t when the a drops); the checker missed the inflection.
- `site/content` c96e69748bca0a85: "izratku" is the locative of the glossary word "izradak" (stem izratk-); the checker missed the inflection.
- `site/content` 38f5dd5c81be860c: "izratku" is the locative of the glossary word "izradak" (stem izratk-); the checker missed the inflection.
- `site/content` 2fe1c40e649c1606: "izratku" is the dative of the glossary word "izradak" (stem izratk-); the checker missed the inflection.
- `site/content` 774b08c85a47d757: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` b2e86c38ebb88c19: "Contour" occurs only in the operation name Rotary Contour, which stays in English; "izratka" is the genitive of the glossary word "izradak", missed by the checker. (other sense: contour)
- `site/content` e8de5fbcc4729470: "promjer izratka" uses the genitive of the glossary word "izradak" (stem izratk-); the checker missed the inflection.
- `site/content` 7dfbdcf9778363dd: Here 'allowance' is the deviation that the gouge check permits, not material left for a later operation, so 'dodatak za obradu' would be wrong; 'odstupanje koje provjera dopušta' gives the right sense. (other sense: allowance)
- `site/content` 8a82a493123c9c51: The text already uses the glossary word: 'izratka' in 'Orijentacija izratka' is the genitive of 'izradak', which the checker missed.
- `site/content` 71760ffbbecf36f5: "izratka" in "poravnanjem izratka" is the regular genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 3cebcf0cc2fee6b9: "obratku" in "na pravokutnom obratku" is the regular locative singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` 3d0eaece08e7ebad: "any part of the stock" means any portion of the stock, not a finished piece; "bilo kojeg dijela pripremka" says this correctly ("dijela" is the genitive of "dio"). (other sense: part)
- `site/content` f00a860c7febeef1: The text already uses the glossary word: 'izratka' is the genitive singular of 'izradak' (part alignment = poravnanje izratka); the checker missed the inflection.
- `site/content` 78f168bd4d0d17b9: 'path' here is the mode or code branch of the post processor (G43.4 or no-TCP output), not the toolpath of an operation; 'putanja alata' would be wrong. (other sense: path)
- `site/content` 4b68ba432bf73d51: 'no-TCP path' is the output mode of the post doosan-dnm.cps, not a toolpath; 'putanja alata' would be wrong. (other sense: path)
- `site/content` cd9e59c734a47e87: The text already uses the glossary word: 'provjeravaju' is the present tense of 'provjeravati', the imperfective pair of 'provjeriti', which a repeated action needs; the checker missed the form.
- `site/content` f9f758dbf447cdf9: The translation already uses the glossary word: "dijela" in "Vrh/Dno Z dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` 37bd455e4bf148e7: "do dijela" already uses the glossary word: dijela is the genitive of dio, which the checker missed.
- `site/content` 19a3cd4206b262a6: "na dijelu" already uses the glossary word: dijelu is the locative of dio, which the checker missed.
- `site/content` 8a5d83ac53ff7904: "iz dijela" already uses the glossary word: dijela is the genitive of dio, which the checker missed.
- `site/content` c1756c39ece1e257: All five terms occur only inside quoted program messages, which stay in English; 'contour' is also only part of the operation name Rotary Contour, while bar, part, operation and end mill have their glossary sense but are not translated in quotes. (other sense: contour)
- `site/content` 30a9eac70e99ceb1: All four terms occur only inside quoted program messages, which stay in English; also 'all the way round' is an adverb, 'to rough' is a verb and 'feature' is a shape on the part, not a modelling step; 'mesh' has its glossary sense but is not translated in quotes. (other sense: feature, round, rough)
- `site/content` e3b15c30ac57f2d6: The text already uses the glossary word: 'dijelu' in 'na tokarenom dijelu' is the locative of 'dio', which the checker missed.
- `site/content` 413ecf4c7f074361: The text already uses 'dio': 'iznad dijela' is its genitive, which the checker missed.
- `site/content` 3fdf9a286596d515: The text already uses 'dio': 'po samom dijelu' is its locative, which the checker missed.
- `site/content` 139bac0cd1d74883: The text already uses 'dio': 'na dijelu' (locative) and 'od dijela' (genitive), which the checker missed.
- `site/content` 1346a26ae58bcab9: The text already uses 'dio': 'prema dijelu' is its dative, which the checker missed.
- `site/content` 06e6ee81edb95132: The text already uses 'dio': 'na dijelu' is its locative, which the checker missed.
- `site/content` b88f85ff83eafcd6: The text already uses 'dio': 'prema dijelu' is its dative, which the checker missed.
- `site/content` e75477ffb53b3055: Already uses the glossary word: 'izratka' is the genitive singular of 'izradak' (fleeting a, d becomes t), which the checker missed.
- `site/content` 168fff8671a3b8b1: Already uses the glossary word: 'izratka' (twice) is the genitive singular of 'izradak' (fleeting a, d becomes t), which the checker missed.
- `site/content` b8b8d28feed02d6b: Already uses the glossary word: 'izratku' is the locative singular of 'izradak' (fleeting a, d becomes t), which the checker missed.
- `site/content` 369e3483e73cd4f5: Already uses the glossary word: 'na dijelu' is the locative singular of 'dio' (stem change dio/dijel-), which the checker missed.
- `site/content` 16b0cd29df2e089a: Already uses the glossary word: 'prema dijelu' (twice) is the dative singular of 'dio', which the checker missed.
- `site/content` 277ca1ed83c88fc8: Already uses the glossary word: 'prema dijelu' and 'iza kraja dijela' are the dative and genitive singular of 'dio', which the checker missed.
- `site/content` aabcdda6ae53210c: Already uses the glossary word: 'uzduž dijela' is the genitive singular of 'dio'; the other uses of 'part' are in quoted program messages that stay in English.
- `site/content` c557a57a99a3b009: Already uses the glossary word: 'Ostali dijelovi' is the nominative plural of 'dio', which the checker missed.
- `site/content` 2943ffab4197af76: The text already uses the glossary word: "iza dijela" is the genitive of "dio" (irregular stem dijel-), which the checker missed. Side note, not a term issue: "Kroz nju" refers to the front surface, where the English "it" is the part ("kroz njega").
- `site/content` 81494ea8e8db6df1: The text already uses the glossary word: "materijal obratka" is the genitive of "obradak" (d becomes t before k), which the checker missed.
- `site/content` e9060d78ffeec60e: "an operation's part of the timeline" means a portion of the timeline, not a workpiece or finished piece; "dijela vremenske crte" says this correctly. (other sense: part)
- `site/content` 8f606668f3cf7d76: Already uses the glossary word: 'izratka' in 'brida na strani izratka' is the genitive of 'izradak' (part-side edge); the checker missed the inflection.
- `site/content` 9b112e2358d46e30: Already uses the glossary word: 'izratka' in 'otvorenog brida izratka' is the genitive of 'izradak' (open edge of the part); the checker missed the inflection.
- `site/content` 9a430e3a638d42c3: Already uses the glossary word: 'dijela' in 'skošenje dijela koji se zadržava' is the genitive of 'dio' (a kept part); the checker missed the inflection.
- `site/content` 1545a530931d1f3c: Already uses the glossary word: 'izratka' in 'provjere izratka, pripremka i stezne naprave' is the genitive of 'izradak' (part checks); the checker missed the inflection.
- `site/content` 4e756cf52ff053ee: The text already uses the glossary word: "izratkom" is the instrumental singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 6be7d0dfbdc43b32: "Drawing direction" is the direction in which the user drew the sketch chain, so "smjer crtanja" (the act) is right; "crtež" would mean the direction of a drawing sheet. (other sense: drawing)
- `site/content` 41fca171d8c727fe: 'material' occurs only inside the quoted program message ('stands in the part material'), which stays in English; the running text has no 'material' to translate.
- `site/content` a331496251762211: Already uses the glossary word: 'izratku' is the locative/dative singular of 'izradak' (d changes to t), which the checker missed.
- `site/content` 9d27c1ff73afba9f: Already uses the glossary word: 'obratka' is the genitive singular of 'obradak' (d changes to t), which the checker missed.
- `site/content` 34e33eb7c2d21bb5: "iz brzog hoda" is the genitive of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` 6d3bd5f6b82181c0: "otoci" is the nominative plural of the glossary word "otok" (k changes to c); the checker missed the inflection.
- `site/content` c99fde650c9fa77b: "izratka" is the genitive of the glossary word "izradak" (d changes to t, the a drops); the checker missed the inflection.
- `site/content` a7f2a7cefda3027d: "oko izratka" uses the genitive of the glossary word "izradak" (d changes to t, the a drops); the checker missed the inflection.
- `site/content` 26da1fef6bfa1c85: "oko dijela" is the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` a6371347ce0f2b23: "brida dijela" already uses the genitive of "dio"; "Pocket" is the name of the operation in the app and stays in English. (other sense: pocket)
- `site/content` a29eefaf937b65a0: "pocket-family" means the group of operations named after Pocket, not a recess; the operation name stays in English. (other sense: pocket)
- `site/content` d7fb576ccdd97105: "materijala dijela" already uses the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` d04a94c7745146ca: 2D Pocket, 3D Pocket and Slot are names of operations in the app and stay in English. (other sense: pocket, slot)
- `site/content` 8e7642fdc92e10a8: Pocket and 2D Pocket are names of operations in the app and stay in English. (other sense: pocket)
- `site/content` f70452e0366b6437: "2D or 3D Pocket" is the name of the operations in the app and stays in English. (other sense: pocket)
- `site/content` b3a8c37f70b674b2: "part" is already "izratka", the genitive singular of the glossary word "izradak" (stem change d to t); the checker missed the inflection.
- `site/content` fdbc9c9a18741ff9: "part" is already "izratka" ("Oko izratka"), the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` a47340126e21222b: "part wall" is already "stijenka izratka", with the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 6d4d58070b8a2efc: "part" is already "izratka" ("na stijenci izratka ili otoka"), the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 15069b5d1c6b05ec: "part wall" is already "stijenku izratka", with the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` f1d4cef1b91cab83: "ring-shaped part" is already "prstenastog izratka", with the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 5e4567248214eff7: "part" is already "izratka" in all three places, the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` d7e212cde0615013: "part wall" is already "stijenku izratka", with the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 3f5f13e1c21c4c0e: "part wall" is already "stijenka izratka" and "stijenci izratka", with the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 12514f8ba73a089e: part: the text already uses the glossary word izradak in its genitive form 'izratka' (oko izratka, stijenke izratka, preko izratka); the checker missed the inflection.
- `site/content` 591e6811f41c6f24: part: the text already uses the glossary word izradak in its genitive form 'izratka' (oko izratka, do izratka); the checker missed the inflection.
- `site/content` 2f833d718acf5482: rapid: the text already uses the glossary word brzi hod in its locative form 'u brzom hodu' (spojnog pomaka u brzom hodu); the checker missed the inflection.
- `site/content` c66bbe9b21eba010: "provjere izratka" already uses the glossary word: "izratka" is the genitive singular of "izradak", which the checker missed.
- `site/content` 846ecb0a3412f4c5: "unutar izratka" already uses "izradak" (genitive singular "izratka"); "undercut" occurs only as the cutter name inside the quoted program message, which stays in English. (other sense: undercut)
- `site/content` 5ba32f13db1fc554: "žljebovi" already uses the glossary word: it is the nominative plural of "žlijeb", which the checker missed.
- `site/content` 66e3298033a17271: "bez 3D izratka" already uses the glossary word: "izratka" is the genitive singular of "izradak", which the checker missed.
- `site/content` d5d3890bc543098f: "broj dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` 13fd60da58761677: "Z vrha dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` 99e2344c58fa34d3: "bez modela dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` cf0862074cd6beee: "rezanje dijela koji se zadržava" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` b28e777358247b65: "any other part of that same drawing" means a portion of the drawing, not a workpiece; the text already says "dijela", the genitive of "dio", which the checker missed. (other sense: part)
- `site/content` b7afacb6ab3b4ed8: "only part of a solid model's edge loop" means a portion of the loop, not a workpiece; the text already says "dijela", the genitive of "dio", which the checker missed. (other sense: part)
- `site/content` 2ec17b3945effd48: "rapid" is already translated with the glossary word: "brzog hoda" (twice) is the genitive singular of "brzi hod"; the checker missed the inflection.
- `site/content` 77db5496b885d214: "part" is already translated with the glossary word: "izratkom" is the instrumental singular of "izradak" (d changes to t when the a drops out), which the checker missed.
- `site/content` 5b3fbdb4e9eb16f8: "parts" is already translated with the glossary word: "izratci" is the nominative plural of "izradak" (d changes to t when the a drops out), which the checker missed.
- `site/content` 72c6b157eb5d8a7c: "part edge" is already "rubu dijela": "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 78c2a11365af21af: "oko izratka" already uses the glossary word: "izratka" is the regular genitive singular of "izradak" (d becomes t before k), which the checker missed.
- `site/content` 5a11a5be565035f9: 'u izratku' is the locative singular of the glossary word 'izradak' (izradak, izratka, izratku); the checker missed the inflection with the d/t change.
- `site/content` 58521c51c3b2a74f: "obratka" is the regular genitive singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` ed518702ab9b147e: "obratka" is the regular genitive singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` 6cbf77c803d14188: "konturu izratka" already uses the glossary word: "izratka" is the regular genitive singular of "izradak"; the checker missed the inflection.
- `site/content` fe04e633ce2e499a: "Kote" is the nominative plural of the glossary word "kota" and has the right sense (sizes in the table); the checker missed the inflection.
- `site/content` 0c9bf4c792aa867d: "dijela" is the genitive singular of the glossary word "dio" (stem change dio/dijel-), so the term is already used correctly; the checker missed the inflection.
- `site/content` 08ce63707b0ccb82: "obratka" is the genitive singular of the glossary word "obradak" (fleeting a, d becomes t), so the term is already used correctly; the checker missed the inflection.
- `site/content` 5862e7240ec984d7: "dijela" is the genitive singular of the glossary word "dio" (part); the checker missed the irregular inflection.
- `site/content` 352772e35cf07f50: The text already uses the glossary word izradak: "izratka" is its regular genitive singular (d becomes t), which the checker missed.
- `site/content` c74b921a55b0d3c0: The text already uses the glossary word izradak: "izratku" is its regular locative singular (d becomes t), which the checker missed.
- `site/content` 78567176cf274d26: The whole segment is a fragment of a message the program prints, so it stays in English, including 'part' (usual sense, but printed text). 'contour C...' is the printed label of a plasma cut contour, not contour milling, so 'konturno glodanje' would be wrong. (other sense: contour)
- `site/content` 0893372640a65315: The translation in parentheses already uses the glossary word: 'izratka' is the genitive of 'izradak' (stem change d to t), which the checker missed; the quoted message stays in English.
- `site/content` 4d265cc6581a1fbf: The text already uses the glossary word twice: 'izratka' is the genitive of 'izradak' (stem change d to t), which the checker missed.
- `site/content` 706c6e4fa5f64fde: "part" is already translated with the glossary word "dio": "dijela" (in "Z vrha dijela" and "Z dna dijela") is its genitive singular, which the checker missed.
- `site/content` 5b086979f8bbeb99: "part" is already translated with the glossary word "dio": "dijela" (in "podalje od dijela") is its genitive singular, which the checker missed.
- `site/content` c91c6ec75f1ffbf2: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part).
- `site/content` a8bc44d8e7734de6: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part).
- `site/content` 874b6c88353af466: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part).
- `site/content` 896f35fbd46d417b: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part), twice.
- `site/content` 33cf44bf810836a8: "cannot fit" is a verb here: the groove has no room in the window ("ne stane"); "dosjed" is the tightness of mating parts and would be wrong. (other sense: fit)
- `site/content` 0052848801b1e5b9: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part).
- `site/content` c83e0986ea649140: Already uses the glossary word: "izratka" is the genitive singular of "izradak" (part).
- `site/content` 28f3ec060be600f3: "gotovog izratka" already uses the glossary word: "izratka" is the regular genitive of "izradak", which the checker missed.
- `site/content` c52e74bf06f6b4ec: "to part" is the verb for cutting off the bar, not a finished piece; "odrezati" is correct. Side note, not changed: "gdje nema izratka" is a gloss that the English does not have. (other sense: part)
- `site/content` f7fbc1e91b025612: "od izratka" is the genitive singular of the glossary word "izradak" (d becomes t before k); the checker missed the inflection.
- `site/content` da320e8f344edf69: "brzog hoda" is the genitive singular of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` 3c59815d79c4d900: "na izratku" is the locative singular of the glossary word "izradak" (d becomes t before k); the checker missed the inflection.
- `site/content` 2da9c4bf37c09ea1: The text already uses the glossary word: "kotu" is the accusative singular of "kota" ("jednu poznatu kotu" = one known dimension); the checker missed the inflection.
- `site/content` deb53d2706235388: "izratka" is the genitive singular of the glossary word "izradak" (part); the checker missed the inflection.
- `site/content` ecf56b7664658000: "iz izratka" uses the genitive singular of the glossary word "izradak" (part); the checker missed the inflection.
- `site/content` bf7f88e4715ca25e: "kotu" is the accusative singular of the glossary word "kota" (dimension); the checker missed the inflection.
- `site/content` 3f9ceee688ce7e6a: "u brzom hodu" is the locative singular of the glossary term "brzi hod" (rapid); the checker missed the inflection.
- `site/content` c4ca0036c56756e1: "izratka" (nulti odmak izratka) is the genitive singular of the glossary word "izradak" (d becomes t, the a drops); the checker missed the inflection.
- `site/content` d838af5baea7c3ef: "izratkom" and "izratka" are the instrumental and genitive singular of the glossary word "izradak"; the checker missed the inflections.
- `site/content` e1d5d4460b87120c: "izratkom" is the instrumental singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` d356c24d96262b60: "brzog hoda" is the genitive singular of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` ea047c6fdb7bcfc5: "izratka" (kontura izratka) is the genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` d97fa13ffe2133d7: "izratkom" is the instrumental singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` d4d66ba660ed2b56: "parts" are the text pieces of an output line, not a workpiece; "dijelove" is the right plain word. (other sense: part)
- `site/content` fb99e07c77c4ff6b: "brzog hoda" is the genitive of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` 67db7e8495228a70: "brzog hoda" is the genitive of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` c4d404003232c681: "part" is already translated with the glossary word: "na izratku" is the locative singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 5959069ec244ce13: "part" is already translated with the glossary word: "s izratka" is the genitive singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 2d31bb98c0a88176: "part" is already translated with the glossary word: "mjesto na izratku" has the locative singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 225b08f9e930fc40: "part" is already translated with the glossary word: "na izratku" is the locative singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 698e048cf0e68b5c: "part" is already translated with the glossary word: "materijala izratka" and "između pripremka i izratka" have the genitive singular of "izradak" (stem izratk-), which the checker missed.
- `site/content` 7c6779ef5b07b93a: The text already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` c80d636522e2151e: The text already uses the glossary word: "kote" is the accusative plural of "kota", which the checker missed.
- `site/content` 713c9435afd721bf: Here a cavity is an internal void in a mesh model, not a mould cavity; "kalupna šupljina" would wrongly limit it to moulds, and "unutarnju šupljinu" is correct. (other sense: cavity)
- `site/content` b6e3a2bd09af736e: "parts in angle brackets" are portions of the message text, not a workpiece; "dijelovi" is the right plain word (and is also the plural of "dio"). (other sense: part)
- `site/content` 6b6dd74a2ee3b31b: "s dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` fd9cbd2208581373: "izratku" is the dative singular of the glossary word "izradak" (d changes to t before k); the checker missed the inflection.
- `site/content` 3a4d9428108fd44c: "izratka" is the genitive singular of the glossary word "izradak" (d changes to t before k); the checker missed the inflection.
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion of the stock, not a finished piece; "bilo kojeg dijela pripremka" says this correctly. (other sense: part)
- `site/content` 1ee5a7fcd8a4e861: "izratka" (twice) is the regular genitive singular of the glossary word "izradak" (stem izratk-); the checker missed the inflection.
- `site/content` 9c9a20070cce2e17: "izratka" in "vanjsku stranu izratka" is the regular genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 0c017001543c67d9: "izratka" in "STL izratka" is the regular genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 358a8ac2b6ebecf2: "izratka" in "mjerilo vašeg izratka" is the regular genitive singular of the glossary word "izradak"; the checker missed the inflection.
- `site/content` a5e3f24e35d80a3b: "dijela" is the genitive singular of the glossary word "dio" ("os dijela" = the part's axis); the checker missed the inflection.
- `site/content` 25ccf8f6541149db: dimension: the text already uses "kotu", the accusative of the glossary word "kota"; the checker missed the inflection.
- `site/content` 4761a791a45ae56a: part: the text already uses "izratka", the genitive of the glossary word "izradak"; the checker missed the inflection.
- `site/content` 5b018240e360648e: square: here it means aligned with the setup axes, not tilted; "okomito" would read as perpendicular to the setup or vertical, so "poravnat s osima stezanja" stands. part: the text already uses "izratka", the genitive of "izradak". (other sense: square)
- `site/content` 013bf1aa3e52071d: "izratka" (twice) is the genitive singular of the glossary word "izradak" (fleeting a, d>t), so "part corner" already uses the glossary term; the checker missed the inflection.
- `site/content` a7ad96ad8459bb32: "ispod dijela" already uses the glossary word: "dijela" is the genitive singular of "dio" (part), which the checker missed.
- `site/content` e43a951767aa378c: Already uses the glossary term: "brzog hoda" is the genitive of "brzi hod"; the checker missed the inflection.
- `site/content` bf3e9511b3cfe5cb: Already uses the glossary term: "brzog hoda" is the genitive of "brzi hod"; the checker missed the inflection.
- `site/content` 942a8c0af54ba201: "part number" is the catalogue number of the tool, not a finished or machined piece; "broj dijela" stands and already has "dijela", the genitive of "dio". (other sense: part)
- `site/content` ea0cd2ec20d501cf: "part number" is the vendor's catalog number of the tool, not a workpiece; the text already says "broj dijela" / "broju dijela", an inflection of "dio" that the checker missed. (other sense: part)
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool, not a finished piece; the text already says "s reznim dijelom", an inflection of "dio" that the checker missed, and "izradak" would be wrong here. (other sense: part)
- `site/content` a8da0bff25a81a15: The text already uses the glossary word: "kote" is the accusative plural of "kota"; the checker missed the inflection.
- `site/content` 74d21f18a79d6de4: "parts" here are the components of a tool stack, not a finished workpiece; the text says "dijelovi", the irregular plural of "dio", and "izradak" would be wrong. (other sense: part)
- `site/content` 9614796f3ebdbd8a: "parts" here are tool components in the library, not a finished workpiece; the text says "dijelove" and "dijelu", inflections of "dio", and "izradak" would be wrong. (other sense: part)
- `site/content` 090f2e6b6c565f4c: "part" here is a tool component, not a finished workpiece; the text says "dijelom", the instrumental of "dio", and "izradak" would be wrong. (other sense: part)
- `site/content` d5b61bcb669275e9: Here 'flute' is the cutting edge or tooth, not the chip groove: 'loc:' is the length of cut ('duljina rezne oštrice') and '<n>FL' is the number of teeth ('broj zubi'); a groove word would give the groove length, which can differ from the cutting length. (other sense: flute)
- `site/content` 07187487b9c526e0: The text already uses the glossary word: "kote" is the accusative plural of "kota"; the checker missed the inflection.
- `site/content` ddd1a197cbbc5645: "part" is already translated with the glossary word: "izratkom" is the instrumental singular of "izradak" (stem change izradak -> izratk-), which the checker missed.
- `site/content` e0426eca978ecd5b: "part" is already translated with the glossary word: "izratka" is the genitive singular of "izradak" (stem change izradak -> izratk-), which the checker missed.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 364 uses, 277 ok, 71 other sense, 16 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 5523 uses, 4670 ok, 679 other sense, 174 violations.
- These are the numbers after read 4. The glossary of the count is a copy of `data/glossary` with `pilot/docs-i18n/hr-wordlist.tsv` as its `hr.tsv`; without it the tool finds no enforced Croatian word.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 458 | 3589347 | 4212134 | 1146962 | 26.25 | 104 |
| glossary | 85 | 340 | 546325 | 1194743 | 47813 | 5.57 | 9 |
| read1 | 103 | 412 | 2494667 | 3151783 | 164565 | 23.88 | 24 |
| read2 | 103 | 412 | 2428831 | 3136561 | 135444 | 22.77 | 21 |
| retry | 26 | 104 | 235999 | 427502 | 18598 | 1.17 | 3 |
| wordlist | 8 | 196 | 1535503 | 8454378 | 210956 | 21.67 | 34 |

Wall time: 2026-12-23 19:16 PST to 2026-12-23 22:59 PST. List price is what the tokens would cost on the API; the run used a subscription. Reads 3 and 4 are not in this table.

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
| 2, all 150 segments | 0 / 5 / 3 / 5 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `900ff88b`: 'operacija stezanja' reads as clamping operations; now two operations of the same setup.
- `1791ce79`: tooltip as 'opis alata' reads as description of the cutting tool; now 'skočni opis'.
- `35b0292c`: tooltip as 'opis alata' reads as the cutting tool's description, right beside 'has no tool'; now 'skočni opis'.
- `23b285a1`: part turned about Y is a part rotating about Y, not re-oriented; also stepdown now 'dubina reza' as in the glossary.
- `9d08eba5`: 'određuje smije li' (determines whether it may) changed 'states whether it can'.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 612 uses, 471 ok, 62 other sense, 79 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8318 uses, 6741 ok, 881 other sense, 696 violations.
- Violations in the segments of this run: 12 ("part" 8, "floor" 4). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: Stepover is *bočni pomak*, the hint is *širina zahvata*. A held post is *zaustavljeno*; *blokirano* may be clearer.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `6c595ab1`: "chain" (needs lanac): the quoted section title has "lanca", a valid inflection that the closed list does not hold. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/hr.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 617 uses, 473 ok, 64 declared another sense, 80 violations.

This is not a native review. Tokens and time were not recorded.
