<!-- provenance: report of the full docs translation run (xlate-pl-job); made by the driver, our own text. -->
# CamCraft docs in Polish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`. The first run used `8384d13d6b`;
  the second run used `c39e07785e`. It is at the end of this page.
- Memory: `pilot/docs-full/memory/pl` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/pl/user-guide` and `pilot/docs-full/pl/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. The 29 segments that were open after that were answered later in the same run, so none is refused now.
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Third meaning read, by fresh readers that had no part in the steps above: see [Read 3](#read-3). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 5 (7) | 5 / 0 (5) | 1 / 2 (3) | 1 / 7 |
| site/content | 4697 | 4697 | 0 | 33 / 72 (104) | 8 / 17 (24) | 1 / 84 (85) | 6 / 136 |

## Read 3

A third meaning read (2026-12-23) by 43 Claude Opus readers with an empty context.

- **What was read:** a script listed each segment whose English has a warning or a prohibition, `only`, `not`, `never`,
  `must`, an order word, an axis, a direction, a side, a sign, a limit, `clamp`, `spindle` or `collision`. That is 3269 of
  the 5227 segments (286 of the user guide, 2983 of the website), in 41 parts of about 80.
- **Test of the readers:** 164 faults (for example a lost "not" or "only", before/after, above/below, "must" turned into "may") were
  put into the readers' copies. They found 161. The 3 that they missed all drop "tylko" (only), so a lost "only" is the fault
  that this read is most likely to have passed. Two more parts gave the true text of these 164 segments to other readers.
- **How the readers ran:** as subagents of the job, at most 5 at a time, and not as separate command-line calls. Their
  tokens were not recorded, so the table at the end leaves them out.

| Read 3 | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 2 | 86 | 88 |
| Same faults in other segments, found by a search after the read | not classed | not classed | 264 |

Each correction was compared with the English before it was applied; some got other words than the reader proposed. All 352
went through the tool's checks with no refusal. Four fresh readers then read the changed segments again, with 16 planted
faults: they found 15 (the missed one again drops "tylko") and one real class B fault, which was fixed and not read again.
Class A is not above 10, so there was no fourth read.

- **A, the first cut (39be0503):** the text said "through the whole program", which the English does not, and called the
  overrides only "korekcje", the word for tool compensation. Now "z nisko ustawionymi korekcjami (override)".
- **A, offsets (c85144cd):** "offsets" was only the tool compensation. Now the work offsets are named too.
- **B, one word for one thing:** gouge is "wcięcie w część" (was also "podcięcie", which is an undercut); infeed is
  "dosuw"; the setup is "zamocowanie"; wear is "zużycie"; the swing of an index is "przestrzeń obrotu przy indeksowaniu".
- **B, names on the screen:** operation names stay in English, as the app shows them. Headings and the names of settings are
  "English (Polish)". Clearance is a height where the English means a height.

Open for the native reader: the words for wood routers, for EDM skim passes and for flutes; "ball-nose", "viewport" and
"trunnion"; some variants of link names on the posting page.

Not read a third time: the 1958 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: "installed work datum" is already "ustawioną bazę przedmiotu"; "bazę" is the accusative singular of the glossary word "baza", which the checker missed.
- `docs/user-guide` 51cacb1080e91381: "bazę XY" already uses the glossary word: "bazę" is the accusative singular of "baza"; the checker missed the inflection.
- `docs/user-guide` 81d2c6f6d76b5bfb: "poziomu dna" already uses the glossary word: "dna" is the genitive singular of "dno"; the checker missed the inflection.
- `docs/user-guide` 1a69306e02bb8a5b: "poziomu dna" already uses the glossary word: "dna" is the genitive singular of "dno"; the checker missed the inflection.
- `docs/user-guide` a546f03ca0b7cfef: The text already uses the glossary word: "par obrotowych" is the genitive plural of "para obrotowa" (revolute joint), which fits the joint branch of the rotary axes; the checker missed the inflection.
- `docs/user-guide` a2b31a736f72dc2b: "slots" is already translated as "rowki", the accusative plural of the glossary word "rowek" (fleeting e: rowek -> rowki); the checker missed the inflection.
- `docs/user-guide` 7657b2db8f99c20b: offset here is a distance by which the part is moved in the fixture when it is placed, not a stored control correction; 'korekcja' would be the wrong sense, 'odsunięcie' is right (other sense: offset)
- `site/content` c481c411aa2dc11f: Here 'facing' is the milling recipe (listed with squaring and pockets, apart from the lathe); 'planowanie' is the right word, while the glossary words 'toczenie poprzeczne/czołowe' mean facing on a lathe only. (other sense: facing)
- `site/content` fa958180d24fa016: "cuts stock" is a verb (skrawa), and "without a cut that the stock grid can show" means material removal visible in the grid (skrawanie), not a machining pass; "przejście" would read as a tool pass, which the move itself already is, so it would be the wrong sense. (other sense: cut)
- `site/content` db06a443fae43de9: "datum" is already translated with the glossary word: "roboczej bazy projektu" uses "bazy", the genitive singular of "baza", which the checker missed.
- `site/content` 8fc2f947484bc592: "The simulated cut" is the whole simulated machining result, not one cutting pass; "przejście" would narrow it to a single pass, so "symulowaną obróbkę" stands. (other sense: cut)
- `site/content` 8ecd4fada3352ad9: "The cut" is the whole simulated machining compared with the stock and model, not one cutting pass; "przejście" would mean a single pass, so "symulowaną obróbkę" stands. (other sense: cut)
- `site/content` b7ed1f178d12c69f: offset here is the physical distance (dx, dy) from the cutting head to the marking head, not a stored tool or work correction; 'korekcja' would be the wrong sense, 'przesunięcie' is right. (other sense: offset)
- `site/content` 1763ecda24d5e6b4: 'Thread the wire' is a verb: feed the EDM wire through the start point ('nawlecz drut'); no screw thread is meant, so 'gwint' would be wrong. (other sense: thread)
- `site/content` edbd2b01c6add0bf: 'datum' is already translated with the glossary word: 'bazę' is the accusative of 'baza'.
- `site/content` 6af3e681a9b8eb9f: 'datum face' is already 'ściankę bazową': 'bazowa' is the adjective of the glossary word 'baza' and the normal shop form for a datum face.
- `site/content` 56c1106e17fc2006: 'pocket floor' is already 'dna kieszeni': 'dna' is the genitive of the glossary word 'dno'.
- `site/content` ddbe3116657b9a0b: The text already uses the glossary word: "ustawia tam bazę" has "bazę", the accusative singular of "baza", for "sets a datum there"; the checker missed the inflection.
- `site/content` db748af1d1c0a5d8: "slot" is already "rowku" and "rowkach", correct inflections of "rowek" that the checker missed.
- `site/content` dfd02a7d435df612: "slots" is already "rowkach", the correct locative plural of "rowek" that the checker missed.
- `site/content` 70cd58ef387d6b3c: The text already uses the glossary word: "dnie" in "Na płaskim dnie" is the locative of "dno"; the checker missed the inflection.
- `site/content` cc942d8b7b79fb31: The text already uses the glossary word: "bazy" in "od wspólnej bazy" is the genitive of "baza"; the checker missed the inflection.
- `site/content` 79219c0b5625672a: "rowkach" (głębokich rowkach) is the locative plural of the glossary word "rowek"; the checker missed the inflection.
- `site/content` 158334c20d548829: "Do dna" is the genitive of the glossary word "dno"; the checker missed the inflection.
- `site/content` 0000632d7e136712: "rowkiem poprzecznym" is the instrumental of the glossary word "rowek"; the checker missed the inflection.
- `site/content` 009a9a857984a21d: The text already uses the glossary word: "rowka" is the genitive singular of "rowek" (fleeting e), missed by the checker.
- `site/content` c2fd7778f261f6b2: The text already uses the glossary word: "rowka" is the genitive singular of "rowek" (fleeting e), missed by the checker.
- `site/content` c30b537f2f585d18: The text already uses the glossary word: "rowków" is the genitive plural of "rowek" (fleeting e), missed by the checker.
- `site/content` b9215ba549e3dfb6: The text already uses the glossary word: "rowków" is the genitive plural of "rowek"; the checker missed the inflection.
- `site/content` e8ea866d679caef3: "air" here means that CamCraft assumes there is no material past the end of the stock, not a tool move at feed in empty space; "puste przejście" (air cut) would be the wrong sense. (other sense: air)
- `site/content` 39be050325f4c6a1: "First cut" here is the first run of the program in material, not one pass; "pierwsze przejście" would limit the low overrides and the hand on feed hold to the first pass, so "pierwsze skrawanie" stands. (other sense: cut)
- `site/content` 596c2903ef5b1a9e: "floor" is already translated with the glossary word: "na dnie kieszeni" has "dnie", the locative of "dno", which the checker missed.
- `site/content` 0549d9af614034b6: "floor" is already translated with the glossary word: "powierzchnię dna" has "dna", the genitive of "dno". "Pocket" occurs only in the menu path "2D tab > Pocket", an app label that stays in English; the feature itself is called "recess" (zagłębienie) in the English. (other sense: pocket)
- `site/content` 6339ad1dab6691ea: Already uses the glossary word: "dna" is the genitive singular of "dno" (ścianę dna kieszeni = the pocket's floor face); the checker missed the inflection.
- `site/content` 6b8ec50286e733e1: Already uses the glossary word: "dnie" is the locative singular of "dno" (na dnie kieszeni = at the pocket floor); the checker missed the inflection.
- `site/content` 7dfbdcf9778363dd: Here 'allowance' is the deviation the radial field check permits, from which the mesh's excess error is deducted; 'naddatek' would wrongly mean stock left on the part, so 'odchyłka dopuszczalna' stands. (other sense: allowance)
- `site/content` fc75b2cada990c0a: "offsets" here are the operation's geometric shifts read in the tilted plane; "korekcja" is a correction stored on the CNC control, so "odsunięcia" is right. (other sense: offset)
- `site/content` 5219e3c6cc9315ce: "kąty par obrotowych" already uses the glossary word "para obrotowa" (genitive plural) for "joint"; the checker missed the inflection.
- `site/content` 413aa0151f1c018f: "stan par obrotowych" already uses the glossary word "para obrotowa" (genitive plural) for "joint"; the checker missed the inflection.
- `site/content` c93301a1e0d06c29: 'Rotary' occurs only in the operation names Rotary Parallel and Rotary Guided, which stay in English; the segment does not mention a rotary axis as such. (other sense: rotary)
- `site/content` 646bb1dd6b5c1727: 'path' occurs only inside the quoted program message ('of the posed path'), which stays in English; the translated prose has no 'path' to render as 'tor'. (other sense: path)
- `site/content` 83a40d10c8769246: 'tool' occurs only inside the quoted program message ('tilts the tool'), which stays in English; the translated prose has no 'tool' to render as 'narzędzie'. (other sense: tool)
- `site/content` a0ff88bc70fec873: Here infeed is the radial depth that each roughing level removes from a turned bar, not the stepping into a thread or groove; 'wcięcie' would read as a notch or undercut in the bar, so 'dosuw' is the correct word. (other sense: infeed)
- `site/content` 72d5fb61f51c4646: "Contour" occurs only inside the operation name Rotary Contour, which stays in English as a product name; the shop term is not used on its own. (other sense: contour)
- `site/content` 3cabc4fbf22072bf: The text already uses the glossary word: "w rowku" is the locative of "rowek" (fleeting e), which the checker missed.
- `site/content` d807fd4767e3158d: "floor" is already translated with the glossary word: "poza swoim dnem" is the instrumental singular of "dno", which the checker missed.
- `site/content` cc140053f71804bd: "datum face" is already "ścianę bazową": "bazowa" is the adjective of the glossary word "baza" and the normal Polish shop term for a datum face; the checker missed the form.
- `site/content` 0d11a70f37a4c3f7: joint: here the 'joint positions' are the positions of all machine axes (linear and rotary) that the post solves without TCP, not an assembly joint; 'połączenie' would be wrong and 'para obrotowa' would leave out the linear axes, so 'położenia osi maszyny' stands. (other sense: joint)
- `site/content` 9bcdafae32b08022: joint: the text already uses the glossary word 'para obrotowa' in the genitive plural ('solver par obrotowych A/B'); the checker missed the inflection.
- `site/content` 0c359ef074ba9030: offset: here it is the geometric shift of the machining boundary, not a stored correction on the control, so 'korekcja' would be wrong and 'odsunięcie' stands. datum: the text already uses 'baza' in the genitive ('wskazania bazy'); the checker missed the inflection. (other sense: offset)
- `site/content` 9b112e2358d46e30: slot is already translated with the glossary word: "rowka" (three times) is the genitive singular of "rowek"; the other Slot words are operation names that stay in English.
- `site/content` c65bfb27ff80baa9: "floor" is already translated with the glossary word: "dnie" in "na ściance i dnie" is the locative singular of "dno"; the checker missed the inflection.
- `site/content` e30c999bba5ccdc1: "Tool and cutting data" is the name of a parameter group in the app, so it stays in English as the user sees it on screen; neither term is used as running text here. Separate from the flag: "po wyłączeniu przejścia" can be misread as switching off the passes; "po wyłączeniu tej opcji przejścia" woul (other sense: tool, cutting data)
- `site/content` a5883648d8468020: The text already uses the glossary word: "rowka" is the genitive of "rowek" ("do wąskiego otwartego rowka").
- `site/content` 6d3bd5f6b82181c0: The text already uses the glossary word: "dna" is the genitive of "dno" ("aż do dna").
- `site/content` 6d2ee1ad4f22751d: The text already uses the glossary word: "dna" is the genitive of "dno" ("powierzchnia dna").
- `site/content` 7bd7fed5b17f82fb: "Pocket" occurs only in the operation name 2D Pocket, which stays in English. (other sense: pocket)
- `site/content` 0c1079e46d44e4fa: "zagłębia się" is the finite verb of the glossary word "zagłębianie", so plunge is already correct; "Entry" is only the app label of the Entry method and of the switch Entry positions (pre-drilled), which stay in English. (other sense: entry)
- `site/content` 4141db0db4230a2e: "w rowku" is the locative of the glossary word "rowek"; the checker missed the inflection.
- `site/content` d04a94c7745146ca: "Pocket" occurs only in the operation names 2D Pocket and 3D Pocket, which stay in English; "zagłębiają się" is the finite verb of the glossary word "zagłębianie", so plunge is already correct. (other sense: pocket)
- `site/content` d922d01f33d8629f: "zagłębia się" is the finite verb of the glossary word "zagłębianie"; the checker missed the inflection.
- `site/content` 3ca0472ac96f3ab8: "zagłębia się" is the finite verb of the glossary word "zagłębianie"; the checker missed the inflection.
- `site/content` ce5d6f8385f957b9: "zagłębia się" is the finite verb of the glossary word "zagłębianie"; the checker missed the inflection.
- `site/content` acde5e0476a46f08: "od dna" already uses the glossary word: "dna" is the genitive singular of "dno", which the checker missed.
- `site/content` a47340126e21222b: "rowków" already uses the glossary word: it is the genitive plural of "rowek", which the checker missed.
- `site/content` 591e6811f41c6f24: Already uses the glossary word: 'zagłębia się' is the finite verb of 'zagłębianie' (plunges in air) and 'zagłębienia' is its perfective verbal noun (plunging onto the floor); the checker missed these forms.
- `site/content` 8b9df914c64b3b23: Already uses the glossary word: 'rowka' is the genitive singular of 'rowek'; the checker missed the inflection.
- `site/content` fe80c9036a69236f: Already uses the glossary word: 'rowka' is the genitive singular of 'rowek'; the checker missed the inflection.
- `site/content` 17407a5cdc3dcf4c: Already uses the glossary word: 'dna' is the genitive singular of 'dno'; the checker missed the inflection.
- `site/content` cc3088c1abb89432: Already uses the glossary word: 'szerokość rowka' (genitive of rowek) explains the Slot width field.
- `site/content` cd819a2d666578eb: Already uses the glossary word: 'w istniejącym wąskim rowku' (locative of rowek).
- `site/content` 655ed7ec17bf9cc2: Already uses the glossary word: 'koniec dna' (genitive of dno).
- `site/content` 65d53ace7fb240f6: Already uses the glossary word: 'dnie' and 'dna' (locative and genitive of dno) for every floor.
- `site/content` c66bbe9b21eba010: Already uses the glossary word: 'wzdłuż długości rowka' (genitive of rowek).
- `site/content` 1fb2b824b539004a: Already uses the glossary word: 'wzdłuż rowka' (genitive of rowek).
- `site/content` f8fb0f8177816236: Already uses the glossary word: 'wzdłuż rowka' (genitive of rowek).
- `site/content` 4a3e6dd48e1c59d8: Already uses the glossary word: 'Podcięcie rowka' (genitive of rowek).
- `site/content` 1291f4d4d931b56d: Already uses the glossary word: 'Szerokość rowka' (genitive of rowek).
- `site/content` e9487a745d0a808b: Already uses the glossary word: 'wzdłuż linii rowka' (genitive of rowek).
- `site/content` 846ecb0a3412f4c5: Already uses the glossary word: 'braku rowka pod szyjkę lub zbyt wąskiego rowka' (genitive of rowek).
- `site/content` 5ba32f13db1fc554: Already uses the glossary word: 'rowki' (nominative plural of rowek) for grooves.
- `site/content` d869eda891d5bf28: "is cut first / is cut last" is the verb (the loop is machined), not the noun for one pass; "jest wykonywana" says this, and "przejście" would wrongly name a single pass. (other sense: cut)
- `site/content` f4d45a364f2af54d: "dna" is the genitive singular of the glossary word "dno"; the checker missed the inflection.
- `site/content` e2c0e601c8efa476: Already uses the glossary word: "Dna" is the genitive singular of "dno" (after the negated verb); the checker missed the inflection.
- `site/content` ad4050ea69bd7f3e: Already uses the glossary word: "dnem" is the instrumental singular of "dno"; the checker missed the inflection.
- `site/content` 8b6368cce07d3222: Already uses the glossary word three times: "dna" (genitive, twice) and "dnem" (instrumental) of "dno"; the checker missed the inflections.
- `site/content` 2cb0e8bdcfef82f8: The text already uses the glossary word "dno" for each "floor", in the locative "dnie" (przy dnie, na dnie); the checker missed the inflection.
- `site/content` c593038ff0924f3c: The text already uses the glossary word "dno" for each "floor", as genitive "dna" (do dna otworu, poniżej dna) and locative "dnie" (na dnie); the checker missed the inflections.
- `site/content` af17fdcf1866cf0c: Already uses the glossary word: "po dnie" is the locative of "dno" (first floor circle); the checker missed the inflection.
- `site/content` 6bec3b4761a539f0: Already uses the glossary word twice: "do dna" (genitive) and "po dnie" (locative) of "dno"; the checker missed the inflections.
- `site/content` 32cd1f7b8ddecf1f: Already uses the glossary word: "na dnie" is the locative of "dno" (core at the floor); the checker missed the inflection.
- `site/content` b30797e86b554c70: "Pocket" occurs only in "3D Pocket", the name of a CamCraft operation, which stays in English; the segment does not speak of a pocket as a recess. (other sense: pocket)
- `site/content` 099bca547b66a5cd: "dna" is the plural of the glossary word "dno" (floor); the checker missed the inflection.
- `site/content` 041c3e25b9b64c71: "cuts every straight stretch to size" is the verb (the option cuts to a dimension), not one cutting pass; "tnie ... na wymiar" is correct and the noun "przejście" does not fit. (other sense: cut)
- `site/content` 274195dc5a3db251: The translation already uses the glossary word: "rzeczywistą bazę" is the accusative singular of "baza" (datum); the checker missed the inflection.
- `site/content` 2e31c30b8993c825: "przy dnie" already uses the glossary word: "dnie" is the locative of "dno", which the checker missed.
- `site/content` 816d00e94844b902: "offset" here is the pickup distance of the electrode in its holder, a geometric dimension given to the command; "korekcja" means a correction stored on the control and would be wrong. (other sense: offset)
- `site/content` d79e16f558b7d9f9: floor is already translated with the glossary word: "nad dnem wypalania" (dnem = instrumental of dno).
- `site/content` 11c4de87240bf35c: floor is already translated with the glossary word: "na dnie" (locative of dno).
- `site/content` a3c48a342442abc3: floor is already translated with the glossary word: "Baza dna gniazda" (dna = genitive of dno).
- `site/content` e607200b916796cb: datum is already translated with the glossary word: "od wybranej bazy", "bazy dna gniazda" (bazy = genitive of baza).
- `site/content` abf60c26970470a5: floor is already translated with the glossary word: "na dnie wypalania" (locative of dno).
- `site/content` 31e22f2917174dc3: datum is already translated with the glossary word: "głębokość i bazę", "bazę dna gniazda" (bazę = accusative of baza).
- `site/content` 7e20ec005ee97d2d: floor is already translated with the glossary word: "Odstęp końcówki od dna" (dna = genitive of dno).
- `site/content` 121de8cacbc7c6b0: floor is already translated with the glossary word: "kontrolom dna i długości elektrody" (dna = genitive of dno).
- `site/content` d344f7cab09d5c8c: floor: the text already uses the glossary word, 'dna' is the genitive singular of 'dno' ('baza dna gniazda').
- `site/content` c9a1f6b7b1e19ad8: floor: 'dna' is the genitive singular of 'dno'; datum: 'bazę' is the accusative singular of 'baza'; both glossary words are already used.
- `site/content` 78567176cf274d26: Message text that the program prints, in straight quotes: it stays in English, so "contour" and "part" are literal output here, not terms to translate. (other sense: contour, part)
- `site/content` 5350a94f7d258ee3: "Probe" names the probing move here (how far it travels to look for the surface), not the touch sensor; "sonda impulsowa" would read as a distance of the device, and "sondowania" is correct. (other sense: probe)
- `site/content` 264041bc7cf76650: plunge: 'zagłębia się' is the finite verb of the glossary word 'zagłębianie'; the English is a verb here too.
- `site/content` d1e3fa1183cb6df1: plunge: 'zagłębień' is the countable (perfective) form of 'zagłębianie', needed for single successive plunges; groove: 'rowków' and 'rowka' are inflections of 'rowek'.
- `site/content` f53a6fa6f4efb6de: plunge: 'zagłębienie po zagłębieniu' is the countable (perfective) form of 'zagłębianie', needed for 'plunge by plunge'; floor: 'dnie' is the locative of 'dno'.
- `site/content` 95e6656b0b940292: plunge: 'zagłębień' is the countable (perfective) form of 'zagłębianie'; groove: 'rowka' is the genitive of 'rowek'; floor: 'dna' is the genitive of 'dno'.
- `site/content` 266a2d742d62c20b: plunge: 'jedno zagłębienie' is the countable (perfective) form of 'zagłębianie', needed for one single plunge.
- `site/content` 0ec526c6a8c6e104: Already uses the glossary word: 'rowka' is the genitive singular of 'rowek' (fleeting e); 'Groove Rough' is an operation name and stays in English.
- `site/content` c66c95d7cfbb422f: Already uses the glossary word: 'dna otworu' has 'dna', the genitive singular of 'dno', for the hole's floor.
- `site/content` c4ca0036c56756e1: datum: the text already uses inflections of the glossary word baza ('bazy przedmiotu', 'bazę w środku płyty osi C'); offset: 'zero part offset' is the X Y Z displacement of the part on the trunnion (TrunnionWcsOffset), not a stored correction on the control, so 'korekcja' would be the wrong sense an (other sense: offset)
- `site/content` 7bd7199ad35b7cea: Here offset is the geometric U/V displacement of the wire EDM upper guide in mm, not a correction stored in the control; 'korekcja' would be the wrong sense, 'przesunięcia' is right. (other sense: offset)
- `site/content` 6cf7d0198fc8f57a: Already uses the glossary word: "rowka" is the genitive singular of "rowek"; the checker missed the inflection.
- `site/content` 0a21e171af4ab2fa: Already uses the glossary word: "Na dnie" has the locative singular of "dno"; the checker missed the inflection.
- `site/content` a58b659412b212ae: 'wear register' is the control's wear offset, in Polish 'rejestr zużycia'; glossary 'zużywanie' names the ongoing process of wearing and is wrong for a register. 'cut' is a verb here (cut into the wall), not a pass, so 'wciąć się' is right. (other sense: wear, cut)
- `site/content` 941f496d21483923: '4-axis wire cut' is the wire EDM operation as a whole, 'cięcie drutem'; glossary 'przejście' means a single pass, and one cut can have several passes. (other sense: cut)
- `site/content` 531a69df64bf8362: 'one-profile cuts' are wire cutting operations defined by one profile, as opposed to 4-axis cuts; 'przejście' would wrongly say single passes. (other sense: cut)
- `site/content` 9e84c67cfdafabc4: 'cut type' is the kind of cutting the post is verified for, 'rodzaj cięcia'; 'rodzaj przejścia' would mean the type of pass (rough or skim). (other sense: cut)
- `site/content` c0892918211845c3: offset: here it is the distance that places the holder in the CAM document, not a correction stored on the control; "korekcja" would name the wrong thing, "odsunięcie" is the right sense. (other sense: offset)
- `site/content` dba000fe3837f457: "offset" here is the work offset (G54 to G59, a zero point shift), in Polish "przesunięcie punktu zerowego"; "korekcja" is the stored tool correction and would be the wrong technical sense. (other sense: offset)
- `site/content` d5c6b3fa7eededc2: slot: the text already uses 'rowków' and 'rowka', the genitive plural and singular of the glossary word 'rowek' (the e drops out), so the checker missed the inflection.
- `site/content` 1007297858b03ea3: cutting data: the text already uses 'danych skrawania', the genitive of the glossary term 'dane skrawania'.
- `site/content` 20bcfd556dedf075: cutting data: the text already uses 'danych skrawania' ('wierszami danych skrawania'), the genitive of the glossary term 'dane skrawania'.
- `site/content` fc0fd92fc4cf384f: cutting data: the text already uses 'danych skrawania' ('tabel danych skrawania'), the genitive of the glossary term 'dane skrawania'.
- `site/content` 74d21f18a79d6de4: 'do not fit' is a verb: the parts of the stack do not go together; 'do siebie nie pasują' says this, while the noun 'pasowanie' means a tolerance fit (such as H7/g6). (other sense: fit)
- `site/content` 8fc4afafb7e77bde: 'a part that fits' is a verb for a compatible part; 'pasującą część' says this, while the noun 'pasowanie' means a tolerance fit between mating parts. (other sense: fit)
- `site/content` 9614796f3ebdbd8a: 'parts that fit the selected part' is a verb for compatibility; 'części pasujące do' says this, while the noun 'pasowanie' means a tolerance fit between mating parts. (other sense: fit)
- `site/content` 1f9a359655ce069d: "stock presets" means ready-made standard size presets, not the raw block the part is cut from; "półfabrykat" would be wrong, and "gotowych, standardowych zestawów wymiarów" says it correctly. (other sense: stock)
- `site/content` 7fe68f312a9c0328: The text already uses the glossary word: "bazę" is the accusative singular of "baza"; the checker missed the inflection.
- `site/content` 38b88ec3eac4b0dc: "rowka" is a form of the word "rowek"; the checker missed the inflection.
- `site/content` 5e0c664ecd958491: "rowka" is a form of the word "rowek"; the checker missed the inflection.
- `site/content` 9b1846462a67d98e: "rowka" is a form of the word "rowek"; the checker missed the inflection.
- `site/content` ccfc566e4c2b7b4d: "rowka" is a form of the word "rowek"; the checker missed the inflection.
- `site/content` f5eed098e6576b1d: "rowków" is a form of the word "rowek"; the checker missed the inflection.
- `site/content` 4a211dffd50d9858: "narzędzia kulkowego" is a form of the word "narzędzie kulkowe"; the checker missed the inflection.
- `site/content` 71f76d16046ada99: "narzędzia kulkowego" is a form of the word "narzędzie kulkowe"; the checker missed the inflection.
- `site/content` baf43ca403d5ff95: "zagłębia się" is a form of the word "zagłębianie"; the checker missed the inflection.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 543 uses, 446 ok, 91 other sense, 6 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7597 uses, 6249 ok, 1242 other sense, 106 violations.

## Time and tokens

Without read 3.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 438 | 3363625 | 3617540 | 1134474 | 25.16 | 102 |
| glossary | 60 | 240 | 329284 | 784585 | 34672 | 3.49 | 7 |
| read1 | 102 | 410 | 2411428 | 3076833 | 167592 | 23.26 | 27 |
| read2 | 102 | 408 | 2334369 | 3037404 | 130177 | 21.89 | 22 |
| retry | 9 | 36 | 63606 | 135671 | 7495 | 0.34 | 1 |

Wall time: 2026-12-23 09:48 PST to 2026-12-23 10:53 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-25)

CamCraft's pages changed between `8384d13d6b` and `c39e07785e`. The run translated the 164 segments that were new or changed, with steps 1 to 5
above.
This section was the whole report for a time: the run had written it over the records above. They came back on 2026-12-25 (CamCraftLabs#1315),
and the segments of the run were compared with the decisions in them.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 164 warning segments (0.00 in 100).

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 2 | 2 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 162 | 162 | 0 | 3 / 2 (5) | 0 / 2 (2) | not run | 0 / 1 |

### Compared with the decisions above (2026-12-25)

The comparison was a search for the words of the decisions and a look at each hit beside the English, by one Claude Opus agent; it was not
a new meaning read. It found no segment
that had lost one.

### Glossary flags kept, with the reason

- `site/content` 0954e768dd96158f: "cut it as a plain Slot" and "a larger tool ... cuts it" use cut as a verb (to machine the channel), not the noun for one pass; "wykonaj" and "wytnie" are right, "przejście" would be wrong. (other sense: cut)

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 545 uses, 454 ok, 91 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7797 uses, 6520 ok, 1269 other sense, 8 violations.

### Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 8 | 32 | 253800 | 244599 | 64818 | 1.69 | 6 |
| glossary | 1 | 4 | 5462 | 13366 | 250 | 0.05 | 0 |
| read1 | 8 | 32 | 176829 | 212462 | 12206 | 1.70 | 2 |
| read2 | 8 | 32 | 165963 | 221198 | 9998 | 1.57 | 1 |

Wall time: 2026-12-25 07:23 PST to 2026-12-25 07:26 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-28)

CamCraft's pages changed between `c39e07785e` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 47 segments that were
new or changed (46 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 13 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 47 segments | 1 / 0 / 4 / 1 |
| 3, 13 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class A:

- `49a91850`: Pitch and lead were both "skok"; on a multi-start thread the default break-through read as one lead, not one pitch. Pitch is now "podziałka".

Class B:

- `54bd2f2c`: "cut" with the spindle stopped was "przejście" (a pass) twice, which can read as a move that does not cut; now "skrawanie".

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 545 uses, 454 ok, 91 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7833 uses, 6554 ok, 1271 other sense, 8 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Przejścia sprężynujące* (spring passes) and *nos wrzeciona* (spindle nose).

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/pl.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/pl.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 550 uses, 458 ok, 92 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
