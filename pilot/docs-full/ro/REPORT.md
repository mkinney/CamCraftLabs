<!-- provenance: report of the full docs translation run (xlate-ro-job); made by the driver, our own text. -->
# CamCraft docs in Romanian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ro`, started from the pilot memory `pilot/docs-i18n/memory/ro`.
- Pages: `pilot/docs-full/ro/user-guide` and `pilot/docs-full/ro/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like: see "Read 3". Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 58 | 58 | 0 | 2 / 2 (4) | 2 / 0 (2) | 0 / 9 (7) | 2 / 11 |
| site/content | 4698 | 4698 | 0 | 55 / 126 (181) | 12 / 28 (40) | 1 / 425 (396) | 8 / 459 |

The read 3 column has what the readers named, and in brackets how many of these were applied. The first version of this table
had 1 segment of `site/content` still refused. `status` gives 0 segments to translate and `build` leaves 0 in English, so
no segment is open.

## Read 3

A third meaning read (2026-12-24) by 44 Claude Opus readers (`claude -p`) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, `only`, `not`, `never`, `must`,
  an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision. That is 3522 of the
  5227 segments (310 of `docs/user-guide`, 3212 of `site/content`), in 44 parts of about 80, one reader for each part. Each
  reader had `rules.md` and a list of returning errors. A script checked that each answer names every segment of its part as
  read.
- **Result:** 435 segments named, 1 of class A and 434 of class B. The agent that ran the read compared each correction with
  the English: 403 were applied (1 A, 402 B; 6 of them were reworded first) and 32 were not. No text was refused by `apply`.
- **No read 4:** the limit is more than 10 of class A, and read 3 has 1.

| Applied | A | B | Segments |
|---|---:|---:|---:|
| Read 3, named by the readers | 1 | 402 | 403 |
| Same faults in more segments, found by a search of all 5227 | 0 | 100 | 100 |

- **A, a limit that was reversed** (operations-2d, the Bore page): a ramp or helix entry works down to a hole 0.025 mm wider
  than the tool. The text read as an upper limit; now it is `cel puțin`, at least.
- **B, setup** is most of the 402. It was `prindere` (the clamping) or `așezare`; now it is `amplasare`, the word of the
  glossary (`data/glossary/README.md`, "Native review and `keep-english`"). `Prindere` stays for the clamping and the
  workholding, and a placement is now `poziționare`.
- **B, gouge** was `pătrundere`, which is also the plunge, or a notch (`crestare`); now `supraașchiere`.
- **B, the post** as `postul` (a station) and to post as `a posta` (to publish); now `post-procesor` and `a post-procesa`,
  with one spelling.
- **B, others:** the sinker electrode as a piercing electrode; a clearance as play (`joc`) or as a relief (`degajare`); an
  infeed as a feed; tapping as threading in general; a sheet on a router as a sheet of paper; the parts of a tool stack as
  workpieces; "the top face" as the top face of the surface.
- **Not applied (32):** 22 that changed `filă` to `punte` for a holding tab, 9 that changed `regim de așchiere` for an EDM
  condition, and 1 that changed `caroiaj` for a mesh. The first two are the words of the native reviewer
  (`ro-review.tsv`), and the last is the word of the glossary.

Open for the native reader:

- `filă` is the holding tab and also the tab of a page. A few segments, not changed here, already have `punte`.
- `Regim de așchiere` for an EDM condition: other segments have `regim de prelucrare` or `regim de erodare`.
- `Față a suprafeței` (the reviewer's word) and plain `față` are both used for the face of a model.
- "Inch" has more than one word (`inci`, `inchi`, `inch`, `țoli`).

Not read a third time: the 1705 segments that the script did not list; the search for the same faults did cover them. The
100 texts of the search and the 6 reworded texts were checked by the agent that wrote them, not by another reader. This is
not a native review.

## Glossary flags kept, with the reason

Read 3 declared another sense in more uses (31 more than before), mostly `face` (a face of the model, `față`), `drill` (the
operation, `găurire`), `part` (a component of a tool) and `travel` (the movement of the tool). It added one flag:

- `site/content` c413e0d7849686a4: "plăcuței" is an inflection of "plăcuță", the short form that the glossary note allows; the longer term would add a material that the English does not give.

The flags of the first run:

- `docs/user-guide` 0a6aaadf6b265acc: blind: the glossary word 'gaură înfundată' names a blind hole; here it is a blind pocket, correctly 'buzunar înfundat' with the same adjective. (other sense: blind)
- `docs/user-guide` c34b671e8f098525: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `docs/user-guide` edb10cff640d94dc: cut: a verb here ('cuts the face'), correctly 'așchiază'; the glossary words are nouns for the action or the material removed. (other sense: cut)
- `docs/user-guide` b6b24fd44f7a4da5: table: 'mesei rotative a mașinii' and face: 'suprafeței frontale superioare' are inflected glossary words that the checker missed; pass: a verb here (lines pass through the origin), correctly 'trec prin', not a machining pass. (other sense: pass)
- `docs/user-guide` 0ecfffbf0a256114: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `docs/user-guide` 2ecd4e6451e0a9cb: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `docs/user-guide` 9ac7972612c87e0c: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `docs/user-guide` abdf394378bddfc7: face: 'suprafeței frontale superioare' is the genitive of the glossary word 'suprafață frontală'; the checker missed the inflection.
- `docs/user-guide` afc23801e6f72d92: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `docs/user-guide` a546f03ca0b7cfef: reach: a verb here (the program arrives at a slide limit), correctly 'să ajungă la'; the glossary word is a noun for the reach capacity of a tool or axis. (other sense: reach)
- `docs/user-guide` f003271c7e599d2d: axis: 'axei A' is the genitive of 'axă'; table: 'mesei B a mașinii' and 'mesei mașinii' are the genitive of 'masa mașinii'; the checker missed the inflections.
- `site/content` a9d4ff86d085ac24: "MCP tool" is a software tool of the Model Context Protocol, not a cutting tool; "sculă" would be the wrong sense, "instrument" is correct. (other sense: tool)
- `site/content` 6328189a720770e0: dimension: the text already uses the glossary word cotă in its plural forms, "cotele" and "aceste cote"; the checker missed the inflection.
- `site/content` 8c0e07eae2c22661: Already uses the glossary word: 'cotele' is the definite plural of 'cotă'; the checker missed the inflection.
- `site/content` 78c70ae4521ea8d6: 'face' is a picked B-rep face of the model, correctly 'față'; 'suprafață frontală' means an end face, 'strunjire frontală' is lathe facing, and 'față a suprafeței' (face of the surface) does not name a model face. (other sense: face)
- `site/content` 174d09cb6ee30386: 'this face' is the selected planar pocket floor, correctly 'față'; it is not an end face ('suprafață frontală') or lathe facing ('strunjire frontală'), and 'față a suprafeței' does not name a model face. (other sense: face)
- `site/content` 3e4ff002d6c8408b: 'face' is the selected model face and its row in the feature list, correctly 'feței' (inflection of 'față'); the glossary words mean an end face or lathe facing, and 'față a suprafeței' does not name a model face. (other sense: face)
- `site/content` 53e9aff845edf14d: Already uses the glossary word: "axele" is the definite plural of "axă"; the checker missed the inflection.
- `site/content` 8a6281f3048d23e4: Already uses the glossary term: "numerele sculelor" is the plural of "numărul sculei", matching the English plural "tool numbers"; the checker missed the inflection.
- `site/content` f179920751f54150: link: here a URDF link is a rigid body of the machine model, not a non-cutting connection move or a hyperlink, so 'legătură' would be wrong; 'elemente rigide (link)' is right. axis: 'litera axei' already uses 'axei', the genitive singular of the glossary word 'axă', which the checker missed. (other sense: link)
- `site/content` 0f38be81ec87814d: The tools are MCP software tools with permissions; 'sculă' is a cutting tool, 'instrument' is correct. (other sense: tool)
- `site/content` befa9d9748b06f91: The CamCraft tools under Connectors are MCP software tools, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` 12c96c5863b121d6: The available tools are MCP software tools listed by the client, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` d0a10f6037cad2cc: Tool approval is the approval of MCP software tool calls, not of cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` bf925374b8543b5e: The tool list is the list of MCP software tools; 'listă de scule' would read as a cutting tool list. (other sense: tool)
- `site/content` b5ef799d7c1f80e2: The missing tools are MCP software tools in the client, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` c22345e75e0a9c17: An MCP software tool refuses the file path; a cutting tool ('sculă') cannot. (other sense: tool)
- `site/content` 3fda516a75113d16: The restrictions are those of an MCP software tool, not of a cutting tool; 'instrument' is correct. (other sense: tool)
- `site/content` 28226bd9147ecda9: The tool list and groups are MCP software tools returned by the server; 'sculă' would mean cutting tools. (other sense: tool)
- `site/content` ea93d6a262ecb87a: Heading for the MCP software tools on the MCP page, not for cutting tools; 'Instrumente' is correct. (other sense: tool)
- `site/content` b91edfa442c415c4: The text already uses the glossary word: 'cote' is the plural of 'cotă'; the checker missed the inflection.
- `site/content` 4623661767af6a69: A flat face of a solid is 'față plană', as in the text; 'suprafață frontală' is an end face, 'strunjire frontală' is lathe facing, and 'față a suprafeței' does not name a picked model face. (other sense: face)
- `site/content` f178e846f804b87f: The document tab tools and other MCP tools are software tools, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` 603ee349f7939bc2: The rename and delete tools are MCP software tools, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` 229c9b1b57abea3c: The core tool set is the set of MCP software tools sent to a local model; 'set de scule' would mean cutting tools. (other sense: tool)
- `site/content` 8a4a686e616cbdd3: The tool reference describes the MCP software tools, not cutting tools; 'instrument' is correct. (other sense: tool)
- `site/content` bdbb333ba55148d1: Wire EDM operation: "condition" is the stored set of generator settings; "regim de așchiere" means chip-cutting parameters, which is wrong for EDM. "regim de prelucrare prin electroeroziune" is the correct sense. (other sense: condition)
- `site/content` 61ff7a5d417af68c: Already uses the glossary word: "cotele" is the definite plural of "cotă"; the checker missed the inflection.
- `site/content` a43bcce1468e054a: Already uses the short form "plăcuță" that the glossary note allows ("plăcuțe amovibile", "plăcuță amovibilă"); adding "din carburi metalice" would state a material that the English does not give.
- `site/content` 09bb87512244105e: "tool" here is a software (MCP) tool that the model calls, not a cutting tool; "sculă" would be wrong, "instrument" is correct. (other sense: tool)
- `site/content` 7e7fa6e7eeb4f75c: "will cut" is already translated as "va așchia", the verb form of the glossary word "așchiere"; the checker missed the inflection.
- `site/content` d096dbf6a42088f7: These are EDM generator conditions; 'regim de așchiere' means a chip-cutting regime, which is wrong for spark erosion. 'regimurile de electroeroziune' is the correct sense. (other sense: condition)
- `site/content` 6b347c80fb948c44: Already uses the glossary words: 'axelor' is the genitive plural of 'axă', and 'axelor rotative' is the genitive plural of 'axă rotativă'.
- `site/content` 59b94d04b638a0a0: Already uses the glossary word: 'axei +X' and '3 axe' are inflections of 'axă'; the other uses are product names or an on-screen title.
- `site/content` cae0d531986bc4b7: Already uses the glossary word: 'comenzii CNC' is the genitive of 'comandă CNC'.
- `site/content` 485d3fc1e66c6121: Already uses the glossary word: 'comenzii CNC' is the genitive of 'comandă CNC'.
- `site/content` e124d81af214304f: "the control's real limit" is already "limita reală a comenzii CNC": "comenzii CNC" is the genitive of the glossary word "comandă CNC", which the checker missed.
- `site/content` c147ee6bc082a46a: "rotary work" is already "lucrul cu axe rotative": "axe rotative" is the plural of the glossary word "axă rotativă", which the checker missed.
- `site/content` 15c4a1fabf3497d7: "Setups" occurs only as the name of an app page ("On the Setups page"), which stays in English; the text does not speak of a clamping of the work. (other sense: setup)
- `site/content` df2998311c1c52c9: "axis rate" is already "viteza axelor": "axelor" is the genitive plural of the glossary word "axă", which the checker missed; the other uses are the product names "grblHAL 3-axis" and "TinyG 3-axis".
- `site/content` 6925bb120a0e3fa8: "cuts" is a verb here and the process is laser cutting: "taie" is correct; "așchiere" means chip removal, which a laser does not do, and the noun "tăietură" does not fit the verb. (other sense: cut)
- `site/content` aba59a8fa5754291: "conditions" are EDM generator settings: "regim de așchiere" means chip-cutting parameters (speed and feed) and is wrong for wire EDM; "regim de prelucrare EDM" is the correct sense. (other sense: condition)
- `site/content` 27a854cb8f7fbf4d: "conditions" are EDM generator settings, so "regim de prelucrare EDM" stands and "regim de așchiere" (chip cutting) is wrong; "before you cut" is a verb for wire EDM, so "înainte de a tăia" is correct and "așchiere" is not. (other sense: condition, cut)
- `site/content` d650ac96b0e2e4fa: The text already uses the glossary word: 'altei comenzi CNC' is the genitive of 'comandă CNC'; the checker missed the inflection.
- `site/content` b7791ebebc0736c6: The condition here is a sinker EDM generator setting; 'regim de așchiere' means chip-cutting conditions and is wrong for erosion, so 'regim de electroeroziune' stands. (other sense: condition)
- `site/content` ba7e7df2c5feb5e0: 'cut faster' is a verb; the glossary gives nouns, and the text uses the matching verb 'așchia'. (other sense: cut)
- `site/content` 4847215f5bc16294: 'cuts' is a verb; the glossary gives nouns, and the text uses the matching verb 'așchiază'. (other sense: cut)
- `site/content` f1106b4e37361fa8: These are any part faces that meet at an edge: 'fețele' is right; 'suprafață frontală' is only an end face, 'strunjire frontală' is lathe facing, and 'față a suprafeței' (face of the surface) does not fit. (other sense: face)
- `site/content` 6af3e681a9b8eb9f: A datum face can be any face of the part: 'față' is right; 'suprafață frontală' would limit it to an end face, 'strunjire frontală' is lathe facing, and 'față a suprafeței' does not fit. (other sense: face)
- `site/content` 4e053c56da6ba8fa: 'reach' and 'reaches' are verbs here (the flute gets to a depth); the text uses the verb 'ajunge', and the glossary noun phrase 'capacitatea de a ajunge' does not fit. (other sense: reach)
- `site/content` 1312fa8e8ae0e10b: The gloss of the operation name already has 'suprafeței frontale', the genitive of the glossary word 'suprafață frontală'; the checker missed the inflection.
- `site/content` 09005efe38678219: 'unei comenzi CNC' is the genitive of the glossary word 'Comandă CNC'; the checker missed the inflection.
- `site/content` 82d89c2a500cd798: 'unei comenzi CNC' is the genitive of the glossary word 'Comandă CNC'; the checker missed the inflection.
- `site/content` 03f764d31099e726: 'unei comenzi CNC' is the dative of the glossary word 'Comandă CNC'; the checker missed the inflection.
- `site/content` a2994f7a0f5b2d9e: These are wire EDM generator conditions; 'regim de așchiere' means chip-cutting parameters (speed, feed, depth) and is wrong for EDM, so 'condițiile de electroeroziune' stands. (other sense: condition)
- `site/content` 154f9dbefcf60229: 'unei comenzi CNC' is the genitive of the glossary word 'Comandă CNC'; the checker missed the inflection.
- `site/content` 138302e2a5f1be23: On this lathe the clearance is a distance from the stock in X and Z, not a height above the work; 'înălțime de lucru sigură' would be wrong, so 'distanța de siguranță' stands. (other sense: clearance)
- `site/content` 47a6b68b3737ad54: "axei rotative" is the genitive of the glossary word "axă rotativă"; the checker missed the inflection.
- `site/content` 43a799ea3acadad1: "cuts" is a verb here (the post runs the moves as cutting moves in G94); the glossary means the noun. The text has the matching verb "așchiază", from the same root as "așchiere". (other sense: cut)
- `site/content` d9bb6b8a02cd2485: Already uses the glossary word: "vitezele axelor" has "axelor", the genitive plural of "axă", for "axis rates"; the checker missed the inflection.
- `site/content` 5e73f6da4e9a7fba: Already uses the glossary word: "axelor rotative" and "axele rotative" are plural inflections of "axă rotativă"; the checker missed them.
- `site/content` 5e841f739627c367: "comenzii CNC" is the genitive of the glossary word "Comandă CNC"; the checker missed the inflection.
- `site/content` f480f7354b838788: Q200 set-up clearance is the distance from tool tip to workpiece surface ("distanță de siguranță"), not a safe height for rapid moves above work and clamps, so "înălțime de lucru sigură" would be wrong. (other sense: clearance)
- `site/content` 4c2fadb533901aa2: "fiecărei axe" is the genitive singular of the glossary word "axă"; the checker missed the inflection.
- `site/content` 52c916162b276ca2: The text already uses the glossary word: 'cursa unei axe' has 'axe', the genitive singular of 'axă', which the checker missed.
- `site/content` 4426ea1525be1d15: 'suprafeței' is the genitive of the glossary word 'suprafață', which the checker missed; 'finish' here is the surface quality (roughness) of the part, not the finishing pass 'finisare' or the verb 'termina', so 'calitatea suprafeței' is right. (other sense: finish)
- `site/content` 5c9f400a21574d1d: 'air entry' is a data entry for air in the machine file, not the tool entering the material, so 'intrare' would be wrong (it would read as an air inlet); 'înregistrare' is right. (other sense: entry)
- `site/content` 7aaf0eb7c6e9f89a: The text already uses inflections of the glossary word axă: plural 'axe', 'axele' and genitive plural 'axelor'; the checker missed them.
- `site/content` dc3e622965f0ecea: The text already uses the glossary word axă in the genitive plural: 'cursa axelor'; the checker missed it.
- `site/content` afacd3ee8c6f3217: The text already uses the glossary word Comandă CNC in the genitive: 'manualul comenzii CNC'; the checker missed the inflection.
- `site/content` da2ebc93968269fa: 'pass' is the verb 'checks pass' (succeed), correctly 'sunt trecute'; it is not a tool pass, so 'trecere' would be wrong. (other sense: pass)
- `site/content` 276a78b7d19f7a32: 'cut' is a verb here; the text uses 'așchiază' and 'așchia', the verb of the glossary noun 'așchiere', which the checker missed. (other sense: cut)
- `site/content` 5e6c058a018fe018: 'gets cut' is a passive verb; the text uses 'este așchiat', the verb of the glossary noun 'așchiere', which the checker missed. (other sense: cut)
- `site/content` 4ec667bb7eccfbb5: 'cut' is an imperative verb; the text uses 'așchiați' and 'neașchiat', from the same verb as the glossary noun 'așchiere', which the checker missed. (other sense: cut)
- `site/content` 9ad40b1e1934a6e2: 'Passes' is the name of an app tab and stays in English; it is not a tool pass in the sentence. (other sense: pass)
- `site/content` 340b5676c49cf61c: 'is cut' is a passive verb; the text uses 'este așchiat', the verb of the glossary noun 'așchiere', which the checker missed. (other sense: cut)
- `site/content` e5a87a187ae0fa43: The text already uses the glossary word: 'suprafeței' is the genitive of 'suprafață', which the checker missed.
- `site/content` be0260b4f1719c51: 'cut' is an imperative verb; the text uses 'așchiați-l', the verb of the glossary noun 'așchiere', which the checker missed. (other sense: cut)
- `site/content` cc942d8b7b79fb31: 'cut' is a passive verb, rendered 'să fie așchiate' from the verb of 'așchiere'. 'Machined face' is any machined flat face used as a datum, correctly 'față prelucrată'; 'suprafață frontală' (end face) and 'strunjire frontală' (lathe facing) have the wrong sense. (other sense: cut, face)
- `site/content` c9a66807d9637bc8: "reaches" is a verb here (the tool gets to the feature), not the noun for usable length; the text uses the verb of the glossary phrase, "ajunge". (other sense: reach)
- `site/content` 7bdd59d9544532c9: "cut" is a verb here (cannot cut a corner), not one cut or the removed material; the text uses the matching verb "așchia". (other sense: cut)
- `site/content` 7563b94f2c75ed14: "cuts deeper" is a verb here, not the noun; the text uses the matching verb "așchiază". (other sense: cut)
- `site/content` 8fc8cda8f4d4cca3: The glossary word is already there: "suprafețe" is the genitive of "suprafață"; the checker missed the inflection.
- `site/content` 2dde9b35252e2c96: "cuts what the levels leave" is a verb here, not the noun; the text uses the matching verb "așchiază". (other sense: cut)
- `site/content` 6e3f1fbb2d02eafb: "bare" is the genitive of "bară", already correct. The faces are the four sides of the bar ("fețe"), not an end face or a facing operation. The table is a rotary table ("masă rotativă"), not the machine table. (other sense: face, table)
- `site/content` 2589455e59dd10fd: "Cut" is an imperative verb here, not the noun; the text uses the matching verb "Așchiați". (other sense: cut)
- `site/content` 0000632d7e136712: The table is a rotary table ("masă rotativă"), not the machine table. The faces are the four indexed sides of the bar ("fețe"), not an end face or a facing operation. (other sense: table, face)
- `site/content` faa7e4ddfeb10e32: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 58339866b53ee365: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` a3903513b4c80d63: "de-a lungul barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 89951e0b827a12a1: "Axa barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` b8f2c2bd656b2808: the faces are the four sides that the job cuts, now plain "fețe" (read 3), the plural of "față"; "fețe ale suprafeței" would say the faces of the surface.
- `site/content` 337679a6fa0a1c9a: "capătul liber al barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` ffbbd380bb50da56: "capătul liber al barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 6ecd9229bc20aa36: "laturi ale barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` e7d9b87d4f156a5d: "barei" (twice) is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 55c37f14f3f08104: "partea de sus a barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` e5d16463c530232a: "axei sculei" is the genitive of the glossary term "axa sculei"; the checker missed the inflection.
- `site/content` c2fd7778f261f6b2: "de-a lungul barei" uses the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 991ef57916972bf1: the four faces of the part, now plain "fețe" (read 3), the plural of "față".
- `site/content` 03b77aae04dbfdfa: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` ee43b1ea1101a629: The table here is the rotary table on the A axis ("masa rotativă"); "masa mașinii" is the fixed machine table and would be wrong. (other sense: table)
- `site/content` b20a03cb6e885d0c: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` c4b3fc9acafd0a3b: The table that turns is the rotary table ("masa rotativă"); "masa mașinii" does not turn and would be wrong. (other sense: table)
- `site/content` e226b3be92d64eb2: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` e91edda109c657ac: "reaches" is a verb for a position ("ajunge"), not the noun for tool reach; "clearance" is the gap between nut and chuck ("distanța liberă"), not a safe height for rapid moves. (other sense: reach, clearance)
- `site/content` 2d5e49b5e9f435dd: "posts" is a verb here (the post writes out the operation, "scrie"); the glossary word is the noun for the post-processor. (other sense: post)
- `site/content` 795b63ab45293cd3: "unei bare" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 9fe52ffa86f535a7: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 33b53fe400c58f3b: "barei"/"ale barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 55941c8f7cb51bbd: "barei" is the genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` bca6785f989c73f6: "bare" (unei bare rotunde) is the genitive singular of the glossary word "bară"; the checker missed the inflection.
- `site/content` 49878ec167f54ffc: "barei" is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 55bad7b069cc31ee: "barei" (raza barei) is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 5f091a5fd41487eb: "barei" (axa barei) is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 47de7fe1533581f4: "axei" (deasupra axei) is the definite genitive of the glossary word "axă"; the checker missed the inflection.
- `site/content` c56444039d0aa13f: "cuts" is a verb here, the glossary row is the noun; "așchiază" is the verb of the same root as "așchiere". (other sense: cut)
- `site/content` e966b5c17b5e4319: "barei" is the definite genitive of "bară"; "cuts" is a verb here, the glossary row is the noun, and "așchiază" is the verb of the same root as "așchiere". (other sense: cut)
- `site/content` 33083cd1ee902ecb: "barei" (de-a lungul barei) is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` cd8735bf68a4ebe6: "barei" (de-a lungul barei) is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` 3906cc83fe79d254: "barei" is the definite genitive of "bară" and "suprafeței frontale" is the definite genitive of "suprafață frontală"; the checker missed both inflections.
- `site/content` ab9d9a2b346f78f3: "barei" (de jur împrejurul barei) is the definite genitive of the glossary word "bară"; the checker missed the inflection.
- `site/content` d301d470dab1b9c9: "barei" is the genitive singular (definite) of the glossary word "bară"; the checker missed the inflection.
- `site/content` d5d5bb9c54f74423: "barei" is the genitive singular (definite) of the glossary word "bară"; the checker missed the inflection.
- `site/content` 144614c44b7fddd7: "barei" (twice) is the genitive singular (definite) of the glossary word "bară"; the checker missed the inflection.
- `site/content` f54ac4b24925749d: "cotelor" is the genitive plural (definite) of the glossary word "cotă"; the checker missed the inflection.
- `site/content` 596c2903ef5b1a9e: 'cuts' is a verb here (taie) and 'uncut' an adjective (netăiat); the glossary row means the noun, one cutting action or the material removed. (other sense: cut)
- `site/content` fdeb9e87a7775837: 'clearances' means the gaps between tool, holder, stock and fixtures checked in simulation (distanțe libere); 'înălțime de lucru sigură' names only a safe Z height for rapid moves. (other sense: clearance)
- `site/content` 793daf7373222063: 'clearance' means the free space below and around the contour and drill breakthrough at negative Z (distanța liberă); 'înălțime de lucru sigură' is a safe height above the work and would be wrong. (other sense: clearance)
- `site/content` 93d317c96c5b7b1e: "rândului de file" already uses "file", the regular plural of the glossary word "filă" (UI tab); the checker missed the inflection.
- `site/content` 9ff4eb8bcf933bc0: "rândul de file" already uses "file", the regular plural of the glossary word "filă" (UI tab); the checker missed the inflection.
- `site/content` 67f4010544190d57: "bară de file" already uses "file", the regular plural of the glossary word "filă" (UI tab); the checker missed the inflection.
- `site/content` 7269d179f362709b: "numerele sculelor" is the correct plural inflection of the glossary term "numărul sculei" (English "tool numbers"); the checker missed the plural.
- `site/content` 765bb06b1f2052ee: The text already uses the glossary term: "unei fețe a suprafeței" is the genitive of "față a suprafeței", in the right sense (face of a solid).
- `site/content` 41e4dfb9759cb3be: The text already uses the glossary word: "unei axe" is the genitive singular of "axă", in the right sense.
- `site/content` d65d0cf4556fcc5d: tool: here a mouse tool of the app (software mode), not a cutting tool; 'sculă' would be wrong, 'instrument' is right. (other sense: tool)
- `site/content` eafcafaa5c5857ab: face: the text already uses the glossary word 'față a suprafeței', inflected as 'unei fețe a suprafeței'; the checker missed the inflection.
- `site/content` 4d6b957b28f94872: face: the text already uses the glossary word 'față a suprafeței', in the definite genitive 'feței suprafeței'; the checker missed the inflection.
- `site/content` 70667d6f790c556b: face: the text already uses the glossary word 'față a suprafeței', in the definite genitive plural 'fețelor suprafeței'; the checker missed the inflection.
- `site/content` 5eb146d731a2b8f9: tab: a holding bridge of material (and the Tab key), while 'filă' is only a page tab; wire: short name of the wire EDM operation ('EDM cu fir'), not the electrode wire itself; condition: EDM generator settings, while 'regim de așchiere' means chip-cutting data and EDM cuts no chips. (other sense: tab, wire, condition)
- `site/content` 4eba6da9696f1deb: "suprafețe" is the genitive singular of the glossary word "suprafață"; the checker missed the inflection.
- `site/content` f2b4bd1ed5050751: "Cut" is a verb here (cut a part out of sheet), not one cut or the material removed; "Tăierea" is the right word and the glossary note also allows "tăiere". (other sense: cut)
- `site/content` 0baff560f7179a10: "filelor" and "filele" are plural forms of the glossary word "filă" (UI tab); the checker missed the inflection.
- `site/content` 526a0f18fc7d0c30: "comenzii mele CNC" is the dative of the glossary word "comandă CNC" with a possessive inside; the checker missed it.
- `site/content` 55df56ba9f819bf8: "comenzi CNC" is the genitive singular of the glossary word "comandă CNC"; the checker missed the inflection.
- `site/content` 2a32a39d7ceddbe1: "face a block" is a verb for face milling; the glossary words mean a face of a part or facing on a lathe, so "frezarea plană" is right. (other sense: face)
- `site/content` ac4becc4d5cf8993: Faces of a CAD model are "fețe", the plural of "față"; "față a suprafeței" would say a face of a surface, "suprafață frontală" is an end face and "strunjire frontală" is lathe facing, all wrong here. (other sense: face)
- `site/content` 5454d1d121c85f09: Already uses the glossary words: 'axelor' is the genitive plural of 'axă', and 'axele rotative' is the plural of 'axă rotativă'.
- `site/content` 1173da20513b4e68: Already uses the glossary word: 'Numerele sculelor' is the plural of 'numărul sculei'.
- `site/content` b2fe61fa92c81757: Already uses the glossary word: 'numerele sculelor' is the plural of 'numărul sculei'.
- `site/content` c3036bf8778751ea: condition: these are wire EDM generator settings, and 'regim de așchiere' means chip-cutting data, which is wrong for EDM. cut: a verb here ('before you cut') for wire EDM, which makes no chips; 'tăiere' names the process correctly. (other sense: condition, cut)
- `site/content` 8bb5c9a4cc6aa747: Already uses the glossary word: 'axelor rotative' is the genitive plural of 'axă rotativă'.
- `site/content` 55d0e29ae40b5485: "axe rotative" is the plural of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` fe72c392f3a966e6: "Axele rotative" is the definite plural of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` 395e907ea04d626e: "axe rotative" is the plural of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` 0a8dd4679ada05b7: "Axe rotative" is the plural of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` d1a9635b310bc524: "cele cu axe rotative" already uses the plural of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` 7738f2fb9e8c6eaf: "acelei axe rotative" is the genitive singular of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` 33fd1d10fc8f4e7c: "cozii" is the genitive singular of the glossary term "coadă"; the checker missed the inflection.
- `site/content` 3a69f72c29ea8b60: "cut" is a participle here ("cut stock" = stock that has been machined), not the noun for one cutting action; "semifabricatul așchiat" is the correct adjective from the same root as "așchiere". (other sense: cut)
- `site/content` 0fbfb73e1d8b398b: "a axei rotative" is the genitive singular of the glossary term "axă rotativă"; the checker missed the inflection.
- `site/content` 7bea6a60999a5114: "axei rotative" and "axe rotative" are inflections of the glossary term "axă rotativă"; the checker missed them.
- `site/content` 3ba37109c5c19716: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 0ea6b84be867bef9: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 2c33576908627e14: 'unei axe rotative' is the dative singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 1832bfbded076f14: 'mesei rotative' and 'axei rotative' are genitive forms of the glossary words 'masă rotativă' and 'axă rotativă'; the checker missed the inflections.
- `site/content` 84852c1c36e7be81: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 5c19881c75c669ce: clearance here is the free gap between the spindle nose or tool and the work as it swings to an index angle, not a safe height for rapid moves; 'înălțime de lucru sigură' would be wrong, 'distanță liberă' is right. (other sense: clearance)
- `site/content` dec22e4e9d193e48: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` cba8d54340cce746: 'unei axe rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` e8715134cae46277: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 348c1db47db2e3a2: 'Suprafețele frontale' is the definite plural of the glossary word 'suprafață frontală', in the right sense (end face of a part); the checker missed the inflection.
- `site/content` ac6d23b9b034e7d0: 'axei rotative' and 'comenzii CNC' are genitive forms of the glossary words 'axă rotativă' and 'comandă CNC'; the checker missed the inflections.
- `site/content` 3d634e0907fd228a: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `site/content` 90f52f13bc9d6ed4: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii'; the checker missed the inflection.
- `site/content` 3a7e4e6ed4261a7a: 'axei rotative' and 'mesei mașinii' are genitive forms of the glossary words 'axă rotativă' and 'masa mașinii'; the checker missed the inflections.
- `site/content` 4a211dffd50d9858: "axei" is the genitive singular of the glossary word "axă"; the checker missed the inflection.
- `site/content` 71f76d16046ada99: "bare" (unei bare răsucite) is the genitive of "bară" and "axei" the genitive of "axă"; the checker missed both inflections.
- `site/content` 93dc0a3245e76c29: "barei" is the genitive of "bară" and "axei" the genitive of "axă"; the checker missed both inflections.
- `site/content` 2cf3eb8651d20a38: "barei" is the genitive singular of the glossary word "bară"; the checker missed the inflection.
- `site/content` 0f85c6ccae42480b: "axei" is the genitive singular of the glossary word "axă"; the checker missed the inflection.
- `site/content` 62d13a39f2f37367: "axele rotative" is the definite plural of the glossary term "axă rotativă"; the checker missed the inflection. Not flagged, but worth a review: "fețe ale suprafeței" and "față a suprafeței" are awkward for "face".
- `site/content` 3563a144edf01e0b: 'cotele' is the definite plural of the glossary word 'cotă'; the checker missed the inflection.
- `site/content` 3d0eaece08e7ebad: 'axei sculei' is the genitive of 'axa sculei', and 'acelei axe' is an inflection of 'axă'; the checker missed both.
- `site/content` f00a860c7febeef1: 'face' here is the opposite side of the part, correctly 'fața opusă a piesei'; 'suprafață frontală' (end face) and 'strunjire frontală' (lathe facing) have the wrong sense on this milling page. (other sense: face)
- `site/content` b4a062bbf398fc17: 'Drill' here is the name of the CamCraft operation, explained as 'găurire'; 'burghiu' is only the tool and would be wrong. (other sense: drill)
- `site/content` dd1ee5390d786c83: 'fiecărei axe rotative' is the genitive of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 680aa2dfce9b3217: 'Axele rotative' is the definite plural of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` fe79f836fa03ddbc: 'axelor rotative' is the genitive plural of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 413aa0151f1c018f: 'axelor rotative' is the genitive plural of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` f548c46639dcf723: Already uses the glossary word: 'axelor rotative' is the genitive plural of 'axă rotativă'.
- `site/content` 3be43381ac2e08ef: Already uses the glossary word: 'axelor rotative' is the genitive plural of 'axă rotativă'.
- `site/content` 4b68ba432bf73d51: Already uses the glossary word: 'axei rotative' is the genitive singular of 'axă rotativă'.
- `site/content` 6f5facfe4f469e1b: All four terms occur only in the ribbon group label and in operation names (Rotary Contour, Multi-Axis Rough, Multi-Axis Deburr and others), which stay in English. (other sense: multi-axis, rotary, rough, deburr)
- `site/content` c93301a1e0d06c29: The terms occur only in the operation names Rotary Parallel, Rotary Guided and Multi-Axis Deburr, which stay in English. (other sense: rotary, multi-axis, deburr)
- `site/content` 3c04030c683ca53d: 'Passes' is the name of an app tab and 'Multi-Axis Deburr' is an operation name; both stay in English. (other sense: pass, multi-axis, deburr)
- `site/content` 3e5f5b1f87fd2d30: The terms occur only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis, deburr)
- `site/content` cd9e59c734a47e87: The terms occur only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis, deburr)
- `site/content` f8289a2e4920f479: The terms occur only in the operation name Multi-Axis Rough, which stays in English. (other sense: multi-axis, rough)
- `site/content` 646bb1dd6b5c1727: The terms occur only in the operation names Multi-Axis Contour and Multi-Axis Rough, which stay in English. (other sense: multi-axis, rough)
- `site/content` 83a40d10c8769246: 'through that one axis' means 'by means of that axis' (prin acea singură axă), not a hole or cut that goes through the part, so 'străpuns' would be wrong. (other sense: through)
- `site/content` c34d36978a8ee39d: Already uses the glossary word: 'cozii' is the genitive singular of 'coadă'.
- `site/content` 49e61d47723399d8: "suprafeței" is the genitive of "suprafață", missed by the checker; "is cut" is a verb, correctly given as "se așchiază", the verb of "așchiere". (other sense: cut)
- `site/content` 08c3e9acb9433899: "cuts" is a verb here, the glossary row is the noun; "nu așchiază" is the verb of "așchiere". (other sense: cut)
- `site/content` b76171a456eaa2ba: "suprafețe" is the plural of the glossary word "suprafață", missed by the checker.
- `site/content` bae105398be68ae5: "cuts to" is a verb here, the glossary row is the noun; "așchiază" is the verb of "așchiere". (other sense: cut)
- `site/content` 55782e71d240afb1: "Passes" is the name of a tab in the app and stays in English; the other "pass" is inside the token for the Pass count label. (other sense: pass)
- `site/content` 106c18984a5e73ac: "axei" is the genitive of the glossary word "axă", missed by the checker.
- `site/content` 2df73872f5279209: "axei" is the genitive of the glossary word "axă", missed by the checker.
- `site/content` a7fc9215657f2e9a: "axei" is the genitive of the glossary word "axă", missed by the checker.
- `site/content` 6b186a4f7fef14d2: "fits this model" is a verb: the axis matches the model ("se potrivește"); "ajustaj" and "toleranță" mean the fit of mating parts and would be wrong. (other sense: fit)
- `site/content` 7d87df8b8dc4158f: "axei" and "acelei axe" are inflections of the glossary word "axă", missed by the checker.
- `site/content` 4b9ef038ae6199a5: "bare" is the genitive of "bară" and "axei rotative" is the genitive of "axă rotativă", both missed by the checker.
- `site/content` aa344b150a19814d: "axei" is the genitive of the glossary word "axă", missed by the checker.
- `site/content` 71e24c46aabb5f14: "axei barei" already uses the genitive singular of both glossary words, axă and bară; the checker missed the inflections.
- `site/content` b2ff3c0fe30cb573: "fețe selectate ale suprafeței" is the plural of the glossary term "față a suprafeței", split by the adjective; the checker missed it.
- `site/content` c64557b6f04db055: "degroșarea barei" already uses the genitive of bară; the checker missed the inflection.
- `site/content` e82081882628cefc: "axei de rotație" already uses the genitive of axă; the checker missed the inflection.
- `site/content` 8a5d83ac53ff7904: "de-a lungul barei" is the genitive of bară, and "Fețele selectate ale suprafeței" is the definite plural of "față a suprafeței"; the checker missed both.
- `site/content` 38d2d90d68e10b83: "unei bare verticale" and "axei barei" already use the genitive of bară; the checker missed the inflections.
- `site/content` d51fb27163c2827a: "fețe ale suprafeței modelului" is the plural of the glossary term "față a suprafeței"; the checker missed the inflection.
- `site/content` a0ff88bc70fec873: "unei bare" and "în jurul barei" already use the genitive of bară; the checker missed the inflections. Outside the flag: "bare strunjite prin înfășurare" can be read as turned by wrapping, so the word order deserves a review.
- `site/content` 8dd9a5b914592d0e: "de-a lungul axei ajustate" already uses the genitive of axă; the checker missed the inflection.
- `site/content` ab1f143fae8f2445: "de-a lungul axei" already uses the genitive of axă; the checker missed the inflection.
- `site/content` c4dccfa13e7dda68: "în jurul barei" already uses the genitive of bară; the checker missed the inflection.
- `site/content` 4e2d398e11bcc822: "Passes" is only the name of the app tab (Passes tab), which stays in English; the segment does not speak of a tool pass. (other sense: pass)
- `site/content` a6fcc8701b5396a3: "axei" is the correct genitive/dative singular of the glossary word "axă"; the checker missed the inflection.
- `site/content` a995d19a5102be60: "Passes" is only the name of the app tab, which stays in English; "axei de rotație" already uses the correct genitive of the glossary word "axă". (other sense: pass)
- `site/content` af51598d694ffbdf: axis: the text already uses the glossary word; "axei" in "în jurul axei" is the genitive singular of "axă", which the checker missed.
- `site/content` 8ee0d01581ac5da8: travel: here it is the direction the tool moves along the path, not how far an axis can move, so "cursă" would be wrong; "direcția de deplasare" is right. (other sense: travel)
- `site/content` 2bb7187a1bdf740e: control: the text already uses the glossary word for the CNC unit; "comenzii CNC" is the dative of "comandă CNC", which the checker missed. "AI contour control" is a product name and "path control" is the G61/G64 mode, not the unit.
- `site/content` d807fd4767e3158d: surface: the text already has 'de-a lungul suprafeței', the genitive of the glossary word 'suprafață'; the checker missed the inflection.
- `site/content` d4929d34be8fa89a: bar: the text already has 'unei bare strunjite', the genitive of the glossary word 'bară'; the checker missed the inflection.
- `site/content` e75477ffb53b3055: lead: the text already has 'pas al elicei', the glossary term 'pasul elicei' in the form this clause needs; cut: a verb here ('the tool cuts along the flutes'), correctly 'așchiază', the verb of 'așchiere', while the glossary row is the noun. (other sense: cut)
- `site/content` 168fff8671a3b8b1: axis and bar: the text already has 'de-a lungul axei' and 'de-a lungul barei', the genitives of the glossary words 'axă' and 'bară'; the checker missed the inflections.
- `site/content` 740ed85cd7160d98: axis: the text already has 'de-a lungul axei', the genitive of the glossary word 'axă'; the checker missed the inflection.
- `site/content` 80396506b33abb27: axis: the text already has 'de-a lungul axei', the genitive of 'axă'; cut: a verb here ('cuts climb'), correctly 'așchiază', the verb of 'așchiere', while the glossary row is the noun. (other sense: cut)
- `site/content` cc140053f71804bd: clearance: here it is the minimum gap in any direction between the tool and a protected item, so 'distanța de siguranță' is right; 'înălțime de lucru sigură' means a safe height and would be wrong. (other sense: clearance)
- `site/content` d1636c55e8d1231b: axis: the text already has 'de-a lungul axei', the genitive of the glossary word 'axă'; the checker missed the inflection.
- `site/content` 61f35e43254ed8c4: "Passes" is only the name of an app tab here, and app labels stay in English; no cutting pass is meant. (other sense: pass)
- `site/content` 20d7a83c4e9b5baf: The text already uses the glossary word: "axei rotative" is the genitive of "axă rotativă"; the checker missed the inflection.
- `site/content` ca14209dbaf22506: "axelor" is the genitive plural of the glossary word "axă"; the checker missed the inflection.
- `site/content` a7cb07dbcf11c75c: "cozii" is the genitive singular of the glossary word "coadă"; the checker missed the inflection.
- `site/content` 995f327fae6dd752: "evitarea cozii" uses "cozii", the genitive singular of the glossary word "coadă"; the checker missed the inflection.
- `site/content` 70bcc2b32083d5ad: "reach" is a verb here (can reach a pose, cannot reach), correctly "poate ajunge la"; the glossary row is the noun "capacitatea de a ajunge". (other sense: reach)
- `site/content` bc8c1491c7791cb8: "cursa axelor rotative" uses the genitive plural of the glossary word "axă rotativă"; the checker missed the inflection.
- `site/content` 9bcdafae32b08022: "dinamica axelor rotative" uses the genitive plural of the glossary word "axă rotativă"; the checker missed the inflection.
- `site/content` 0c359ef074ba9030: "cut" is a verb here (what to cut), correctly "ce se așchiază", from the verb of the glossary noun "așchiere"; the glossary row means the noun. (other sense: cut)
- `site/content` c7a9ff00ae0db82c: Already uses the glossary word: "două fețe ale suprafeței" is the plural of "față a suprafeței"; the checker missed the inflection.
- `site/content` 4dc454590c70a60f: Already uses the glossary word: "unei fețe a suprafeței" is the genitive of "față a suprafeței"; the checker missed the inflection.
- `site/content` 0b9543c84f9f98c5: "cut" is a verb here (operations cut with a tool); "așchiază" is the verb of the glossary noun "așchiere". (other sense: cut)
- `site/content` 0c59a7610967b946: "fețe ale suprafeței" is the correct plural of the glossary term "față a suprafeței"; the checker missed the inflection.
- `site/content` f4e8602091184984: "axei sculei" is the correct genitive of the glossary term "axa sculei"; the checker missed the inflection.
- `site/content` 8f606668f3cf7d76: "feței suprafeței" is the correct genitive of the glossary term "față a suprafeței"; the checker missed the inflection.
- `site/content` 9b112e2358d46e30: "centerline" is the middle path of a slot, straight or curved, not the chain line style "linie-punct", so "linie mediană" is right; "cut" is a verb, rendered by "așchiază", the verb of "așchiere". (other sense: centerline, cut)
- `site/content` 9a430e3a638d42c3: "allowance" is the margin of a geometric check for curve and grid error, not material left for a later operation; "adaos de prelucrare" would be wrong. (other sense: allowance)
- `site/content` 4ebb8076181e1867: "Floor stock" is the material left on the floor (stock to leave), not the raw block; "adaos de prelucrare" is right and "semifabricat" would be wrong. (other sense: stock)
- `site/content` 9d81b41f816ec6ed: "cuts" is a verb here (a Face operation cuts down in steps); "așchiază" is the verb of the glossary noun "așchiere". (other sense: cut)
- `site/content` ce394afba2626a93: "Cut straight through" means the path goes on without lifting over the islands, not a hole through the part; "străpuns" would be wrong. (other sense: through)
- `site/content` 57757270fec7258c: Model faces already use the glossary term in the plural: 'fețe ale suprafeței modelului' is an inflection of 'față a suprafeței'. The facing operation is correctly 'frezare plană'; 'strunjire frontală' is lathe facing and would be wrong on this milling page.
- `site/content` 48229dbff4bac008: The text already uses the glossary term in the plural: 'fețe ale suprafeței' is an inflection of 'față a suprafeței'.
- `site/content` 65648ca585cf5bbe: 'cuts' is a verb here with a sequence as its object (the operation carries out a finish sequence), so 'execută' is right; the glossary means the noun, one cutting action or the material removed. (other sense: cut)
- `site/content` c65bfb27ff80baa9: 'cuts' is a verb here and is translated with the verb of the glossary root, 'așchiază'. 'stock' is the material left on the wall after the passes (stock to leave, final stock), not the raw block, so 'semifabricat' would be wrong. (other sense: cut, stock)
- `site/content` e30c999bba5ccdc1: 'tool' and 'cutting data' occur only in 'Tool and cutting data', the on-screen name of an app group, which stays in English. (other sense: tool, cutting data)
- `site/content` fc91aa9885e8dd83: 'cut' is a passive verb here ('cannot be cut cleanly') and is translated with the verb of the glossary root, 'nu poate fi așchiată'; the glossary means the noun. (other sense: cut)
- `site/content` 32b08d23b59581bf: "file" is the regular plural of the glossary word "filă"; the checker missed the inflection.
- `site/content` a7a226cffd7bb61a: "is cut" is a passive verb here, not the noun of the glossary; "este așchiată" is the verb of the same family as "așchiere" and says exactly this. (other sense: cut)
- `site/content` deb17648913c7090: The text already uses the glossary term: "fețe ale suprafețelor" is the plural of "față a suprafeței", which the checker missed.
- `site/content` 0cabc366e99e122f: "cut" is only a verb here (the band cuts, a band that cannot be cut); the glossary means the noun. The text uses the matching verb "așchiază" and "prelucrează". (other sense: cut)
- `site/content` d24beb001e6e72f1: "cut" is only a verb here (the band cuts its rings, not cut as a single pass); the glossary means the noun. The text uses the matching verb "așchiază" and "prelucrate". (other sense: cut)
- `site/content` c08514fd58a3c26c: "Pass" occurs only in the app labels "Pass starts at" and "Passes", which stay in English; there is no pass in the running text to translate. (other sense: pass)
- `site/content` 7bd7fed5b17f82fb: face: "fețe ale suprafețelor modelului" is the plural of the glossary term "față a suprafeței"; the checker missed the inflection.
- `site/content` e5da80d9e9f98937: dimension: "cotele" is the definite plural of the glossary word "cotă"; the checker missed the inflection.
- `site/content` 6a1e2882052e2b99: dimension: "cotele" is the definite plural of the glossary word "cotă"; the checker missed the inflection.
- `site/content` d7fb576ccdd97105: cut: only a verb here ("is cut"), correctly given by the verb "a așchia" (se așchiază, este așchiată), while the glossary means the noun; face: "fețelor suprafețelor selectate" is already an inflection of "față a suprafeței". (other sense: cut)
- `site/content` d1a1782b5d4cd6c5: air: here it means empty space without material ("spațiu gol"), not a tool moving at feed in empty space; "așchiere în gol" would be wrong for a hole. (other sense: air)
- `site/content` 934c64a7840ff6c4: cut: only a verb here ("is cut forward", "is cut in reverse"), correctly given by the verb "se așchiază", while the glossary means the noun. (other sense: cut)
- `site/content` 28291ef12c54f905: 'cut' is a verb here; 'este așchiată' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` fdbc9c9a18741ff9: 'cuts' is a verb here; 'așchiază' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` 1ffb98201c62b429: 'cut' is a verb here; 'așchiază' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` f1d4cef1b91cab83: 'cut' and 'cuts' are verbs here; 'este așchiat' and 'așchiază' are forms of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` 5f35df0b44c2ab11: 'cut' is a verb here; 'este așchiată' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` 5e4567248214eff7: 'cut' is a verb here (twice); 'așchiază' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` d7e212cde0615013: 'cuts' is a verb here; 'așchiază' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` 3f5f13e1c21c4c0e: 'cuts' is a verb here; 'așchiază' is a form of 'a așchia', the verb of the glossary word 'așchiere', which the checker missed.
- `site/content` 373eb99b1531d075: Helix and Plunge are here the names of options in the Entry > Type list of the app, next to Ramp and Arc; app labels stay in English, so elice and pătrundere do not belong here. (other sense: helix, plunge)
- `site/content` 2f833d718acf5482: The text already uses the glossary word in the plural: 'fețe ale suprafeței' and 'Fețele suprafeței' are inflections of 'față a suprafeței' that the checker missed.
- `site/content` f2609ec09e5626b3: centerline is the picked chain that the slot follows, not the dash-dot line type of a drawing, so 'linie de centru' is right and 'linie-punct' is wrong; round is an adjective for the shape of the slot floor, not a convex edge fillet, so 'fundul rotunjit' is right and 'racordare' is wrong. (other sense: centerline, round)
- `site/content` a218a15ff2eaa3d6: 'cut' is only a verb here ('cut with a ball end mill', 'each row is cut to the depth'), meaning 'machined'; the glossary row is the noun (one cutting action or the material removed), and 'prelucrat' is the correct Romanian verb. (other sense: cut)
- `site/content` ec3e31df8fcb0f3c: "fețele suprafețelor modelului" is the plural inflection of the glossary word "față a suprafeței"; the checker missed it.
- `site/content` d869eda891d5bf28: "cut" is a verb here ("is cut first/last"), the glossary means the noun; "este așchiată" is the verb of the glossary word "așchiere". (other sense: cut)
- `site/content` 2abc5b80408b0f46: "cuts" is a verb here, the glossary means the noun; "așchiază" is the verb of the glossary word "așchiere". (other sense: cut)
- `site/content` f27c198ba6720b52: "cuts" is a verb here, the glossary means the noun; "așchiază" is the verb of the glossary word "așchiere". (other sense: cut)
- `site/content` ee5d71c7b6170a01: "cuts" is a verb in the quoted program message, the glossary means the noun; the gloss has "așchiază", the verb of "așchiere". (other sense: cut)
- `site/content` 9f09eeedc0a12209: "feței suprafeței teșiturii" is the genitive of the glossary word "față a suprafeței"; the checker missed it.
- `site/content` e1e434c625f50661: "fețele suprafețelor" is the plural inflection of the glossary word "față a suprafeței"; the checker missed it.
- `site/content` 9ceec604effa4ced: "cut" is a verb here ("is cut in a full circuit", "is cut first"), the glossary means the noun; "este așchiată" is the verb of "așchiere". (other sense: cut)
- `site/content` cf0862074cd6beee: "to cut" is a verb, given as "a așchia", the verb of "așchiere"; "clearance" is the safety gap between tool and part that is checked, not a safe height for rapid moves, so "înălțime de lucru sigură" would be wrong and "distanța de siguranță" stands. (other sense: cut, clearance)
- `site/content` 7ac2780302120005: "pe direcția unei axe" already uses "axe", the correct genitive singular of the glossary word "axă"; the checker missed the inflection.
- `site/content` ad4050ea69bd7f3e: "cut" is a verb (past participle) here, not the noun of the glossary; "așchiat" is the participle of "a așchia", the verb behind the glossary word "așchiere". (other sense: cut)
- `site/content` 8b6368cce07d3222: "cut" is a verb in all three places (is cut, cuts, would cut), not the noun of the glossary; "așchiat", "așchiază" and "ar așchia-o" are forms of "a așchia", the verb behind "așchiere". (other sense: cut)
- `site/content` 0e2113782a3d0373: "Drill" is the name of the operation here, not the tool; "burghiu" means only the drill bit, and the operation is "găurire". (other sense: drill)
- `site/content` 696f5ed22f4554a6: "a new Drill" is a new Drill operation, not a tool; "burghiu" means only the drill bit and would be wrong here. (other sense: drill)
- `site/content` bbf42e05fbc80368: 'air' is the empty distance between the R plane and the hole mouth, not a tool cutting air at feed; 'spațiul gol' is correct and 'așchiere în gol' would name a motion that the English does not mention. (other sense: air)
- `site/content` 2ec17b3945effd48: 'holder clearance' is the gap between the tool holder and the part, not a safe height for rapid moves; 'distanța liberă a portsculei' (read 3) is correct and 'înălțime de lucru sigură' would be a wrong height. (other sense: clearance)
- `site/content` fd7933ddaaad1f07: 'cut' is a verb here (and the adjective 'uncut'), the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchiază', 'neașchiat'. (other sense: cut)
- `site/content` 6bec3b4761a539f0: 'cuts one floor circle' is a verb, the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchiază'. (other sense: cut)
- `site/content` 9e149e04038ba048: The glossary words are already there in the plural, which the checker missed: 'suprafețele' (suprafață) and 'fețe ale suprafețelor' (față a suprafeței).
- `site/content` 77db5496b885d214: The glossary word is already there in the plural, which the checker missed: 'fețele suprafețelor' (față a suprafeței).
- `site/content` 197b4188d5adbc2c: 'cuts with' is a verb, the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchiază'. (other sense: cut)
- `site/content` 7c770953acea5ff8: 'it only cuts where' is a verb, the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchiază'. (other sense: cut)
- `site/content` 5b3fbdb4e9eb16f8: 'a path that cuts one' is a verb, the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchiază'. (other sense: cut)
- `site/content` d84df1c2958ef399: 'could not cut it' is a verb, the glossary row is the noun; the text uses the matching verb of 'așchiere': 'așchia'. (other sense: cut)
- `site/content` 72c6b157eb5d8a7c: "axei sculei" is the genitive of the glossary term "axa sculei"; the checker missed the inflection.
- `site/content` 01f5e2c01a9969a2: "Drill" here is the name of the CamCraft drilling operation, kept in English with "găurire" as gloss; "burghiu" means only the tool and would be wrong. (other sense: drill)
- `site/content` d1f84b9197cb0b37: "suprafețe" (unei suprafețe curbe) is the genitive of the glossary term "suprafață"; the checker missed the inflection.
- `site/content` d5acc7155107a00d: "suprafețelor 3D" is the genitive plural of the glossary term "suprafață"; the checker missed the inflection.
- `site/content` be1190f0425486c3: "fețele suprafeței" is the definite plural of the glossary term "față a suprafeței"; the checker missed the inflection.
- `site/content` 503cecd3eb60807a: "cut" is a verb here (would cut the model); "ar așchia" is the verb form of the glossary word "așchiere", which the checker missed.
- `site/content` 78c2a11365af21af: "suprafeței reale" (true surface) is the genitive of the glossary word "suprafață", which the checker missed.
- `site/content` f85df33819f96696: "unei axe" and "ambelor axe" are correct inflections of the glossary word "axă", which the checker missed.
- `site/content` 996c7c864cdad8b5: "suprafeței" is the genitive of the glossary word "suprafață", which the checker missed.
- `site/content` ba615add17ba5c20: "două fețe ale suprafeței" is the plural of the glossary term "față a suprafeței", which the checker missed.
- `site/content` f0143a8858ac6333: "fețele suprafeței" is already the plural inflection of the glossary word "față a suprafeței", in the right sense (surfaces of the solid); the checker missed it.
- `site/content` a4d6bc66f39d9478: "Finish" occurs only in the operation name "3D Finish", which stays in English. (other sense: finish)
- `site/content` 6ee07675cce83566: "Wire" occurs only in the operation name "Wire Contour", which stays in English. Separate unflagged doubt: "regimurile de așchiere" (chip-cutting conditions) looks wrong for EDM "conditions"; "regimurile de prelucrare" would fit better. (other sense: wire)
- `site/content` a9c97ff5db55e0bc: "comenzii CNC" is the genitive of the glossary word "Comandă CNC"; the checker missed the inflection.
- `site/content` f84a38ce5e6514a0: "cannot cut" is a verb, correctly "nu poate tăia"; the glossary nouns mean one cutting action or chip-removal machining, which wire EDM is not. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts ... to size" is a verb, correctly "taie la cotă"; the glossary nouns mean one cutting action or chip-removal machining, which wire EDM is not. (other sense: cut)
- `site/content` fe04e633ce2e499a: "Cotele" is the definite plural of the glossary word "cotă"; the checker missed the inflection.
- `site/content` abf07bdbad8efe40: Already uses 'fețe', the plural of 'față', for the opposite side faces of the stock; 'suprafață frontală' (end face) and 'strunjire frontală' (lathe facing) have the wrong sense here. (other sense: face)
- `site/content` 37e2a3f938d702a5: Already uses 'axei' and 'axe', correct inflections of 'axă' that the checker missed.
- `site/content` beda518acd763069: Already uses 'suprafeței', the genitive of 'suprafață', which the checker missed.
- `site/content` e3ca34331466407d: Already uses 'suprafeței frontale', the genitive of 'suprafață frontală', which the checker missed.
- `site/content` ecfa4b84a9a0ff87: Already uses 'suprafeței frontale', the genitive of 'suprafață frontală', which the checker missed.
- `site/content` c3a1df2f1e437233: Already uses 'cozii', the genitive of 'coadă', which the checker missed.
- `site/content` 5a38407625fd8a12: Already uses 'fața' for the electrode's top face; 'suprafață frontală' names the burning face at the other end on this page and would mislead, and 'strunjire frontală' is a lathe operation. (other sense: face)
- `site/content` 8c1bcfaf3c25142a: Already uses the glossary word: 'suprafeței frontale' is the genitive of 'suprafață frontală', the end face of the electrode; the checker missed the inflection.
- `site/content` 64a7b94fa091bed5: Already uses the glossary word: 'suprafeței frontale a electrodului' is the genitive of 'suprafață frontală'; the checker missed the inflection.
- `site/content` 008a66b421a9421f: Allowance here is the permitted sideways move of the wall (undersize less spark gap), not material left for a later operation; 'adaos de prelucrare' would be wrong. Unflagged, for review: 'regimul de așchiere' (chip cutting) for the EDM condition. (other sense: allowance)
- `site/content` 9759e91e0a774326: Allowance left is the remaining permitted move of the electrode, not stock left on a surface; 'adaos de prelucrare' would state the wrong thing. (other sense: allowance)
- `site/content` dacf657e614d26fb: The allowance refusals concern a move larger than the permitted one (undersize less gap), not stock left for a later operation. Unflagged, for review: 'regim de așchiere' (chip cutting) for the EDM condition. (other sense: allowance)
- `site/content` ef16092c7a5e3778: EDM condition is a stored set of generator settings; 'regim de așchiere' means chip-cutting parameters and EDM makes no chips, so 'regim de erodare' is the correct term. (other sense: condition)
- `site/content` 8a655a17f9896aac: EDM condition in the machine file; 'regim de așchiere' means chip-cutting parameters, wrong for spark erosion, so 'regim de erodare' stands. (other sense: condition)
- `site/content` dec5b9b3f60c9aab: EDM condition named by its id; 'regim de așchiere' means chip-cutting parameters, wrong for spark erosion, so 'regim de erodare' stands. (other sense: condition)
- `site/content` 379cda6aecd8ead4: EDM condition with its spark gap; 'regim de așchiere' means chip-cutting parameters and has no spark gap, so 'regim de erodare' stands. (other sense: condition)
- `site/content` fdaa1ccdb42d71f6: Allowance here is the sideways travel left to the electrode (undersize against spark gap), not material left for a later operation, so 'adaos de prelucrare' would be wrong. (other sense: allowance)
- `site/content` 67dfd5fa49770c9e: EDM condition chosen by its spark gap; 'regim de așchiere' means chip-cutting parameters, wrong for spark erosion, so 'regim de erodare' stands. (other sense: condition)
- `site/content` 5697fe8bb7283602: Plasma table here is the whole plasma cutting machine that the operation needs, not the work table of a machine, so 'masa mașinii' would be wrong and 'mașina de tăiat cu plasmă' stands. (other sense: table)
- `site/content` 4831e0a629b2c417: "cut" occurs only as the verb "cuts" and in "plasma cutting" inside program messages; "tăiere cu plasmă" and "execută" are right, and "așchiere" (chip removal) would be wrong for plasma. (other sense: cut)
- `site/content` e831bc0d3caf817a: "is cut" is a verb for the plasma cutting process; "tăierea" is right (the glossary note also allows tăiere), while așchiere means chip removal and tăietură means the resulting cut. (other sense: cut)
- `site/content` a18b2de888a8e77f: "Lead out" occurs only in the name of the app tab Lead in / Lead out, which stays in English; the sentence itself is about the lead-in. (other sense: lead-out)
- `site/content` 80521adc53e4c5c7: The translation already uses the glossary word: "de-a lungul unei axe" has "axe", the genitive singular of axă, which the checker missed.
- `site/content` ab5b68a430fd8faf: Here clearance is the gap between the probe and the surface before the touch, which can be along X or Y; "înălțime de lucru sigură" means a safe Z height and would be wrong. (other sense: clearance)
- `site/content` 5350a94f7d258ee3: Here probe means the probing move, not the sensor; "palpare" names that action, while "distanță palpator" or "sondă" would read as a distance of the device. (other sense: probe)
- `site/content` cca35acc2f3c0ce4: axis: the text already uses the glossary word; "axe" in "fiecărei axe găsite" is the correct genitive singular of "axă", which the checker missed.
- `site/content` 5b086979f8bbeb99: air: here it is the place of a point clear of the material, not a cutting move in empty space; "așchiere în gol" (air cutting) would be wrong, "în aer, în afara materialului" is right. (other sense: air)
- `site/content` 5b139e02df4f3f47: air: a Z move that travels clear of the material, not air cutting, so "așchiere în gol" would be wrong; insert: "întregii plăcuțe" already uses the correct genitive of "plăcuță", the short form that the glossary note allows. (other sense: air)
- `site/content` ec52cd70f16eb8fa: 'bare' in 'unei bare' is the correct genitive singular of the glossary word 'bară'; the checker missed the inflection.
- `site/content` c91c6ec75f1ffbf2: 'barei' (twice) is the correct definite genitive of the glossary word 'bară'; the checker missed the inflection.
- `site/content` c52e74bf06f6b4ec: 'barei' (twice, in the parenthesised translations) is the correct definite genitive of the glossary word 'bară'; the checker missed the inflection.
- `site/content` 96efb1dfdaf2e827: Already uses the glossary word: "barei" is the genitive singular of "bară" (bar stock), which the checker missed.
- `site/content` cb2f5180fbd4bce0: Already uses the glossary term: "unei bare de alezat" is the genitive of "bară de alezat", which the checker missed.
- `site/content` 8fda0157ed3d514c: "bar" here is short for the boring bar (the tool), not bar stock; "barei" is the genitive of "bară" (de alezat) and is correct. (other sense: bar)
- `site/content` 2fc578a43bdb2dbf: "comenzii CNC" is the genitive of the glossary term "comandă CNC"; the checker missed the inflection.
- `site/content` afffd6258e72640e: "axei sculei" is the genitive of the glossary term "axa sculei"; the checker missed the inflection.
- `site/content` 027d6553c21efb21: "cut" is a verb both times here (the part is cut from the block; Verify and simulation cut into it), correctly translated with the verbs "se taie" and "așchiază"; the glossary row is the noun. (other sense: cut)
- `site/content` c60b0d0ce26fee10: "pocket" is the tool place in the magazine ("locașul din magazia de scule"), not a milled recess, so "buzunar" would be wrong; "comenzii CNC" is already the genitive of the glossary term "comandă CNC". (other sense: pocket)
- `site/content` 47fcd00e97ad364e: "barei" is the genitive of the glossary term "bară"; the checker missed the inflection.
- `site/content` c83661ff63ebda9f: "cozii" is the genitive singular of the glossary word "coadă"; the checker missed the inflection.
- `site/content` 489b0ccd29814a23: "suprafețele" is the definite plural of the glossary word "suprafață", missed by the checker; "pass it from a script" is a verb (hand over a parameter), correctly "transmiteți-l", not a tool pass. (other sense: pass)
- `site/content` 3030189e569228b2: "axele rotative" is the definite plural of the glossary word "axă rotativă"; the checker missed the inflection.
- `site/content` c1febad82fcc1d45: "regim de așchiere" means chip-cutting parameters, which is wrong for wire EDM (no chips are cut); "regimul de electroeroziune (EDM)" is the correct term for the generator settings. (other sense: condition)
- `site/content` 52f9ecc30ef43d3a: boundary here is the start and end of a program section in the post-processor, not a limit curve for a toolpath; 'limitare' (restriction) would be wrong, 'limitele' is right. (other sense: boundary)
- `site/content` 6d3e8c2bae565e78: boundary here is the start and end of a thread cycle in the record stream, not a limit curve for a toolpath; 'limitare' (restriction) would be wrong. (other sense: boundary)
- `site/content` d19402fb9ee4d5e9: The text already uses the glossary term: 'axele rotative' is the definite plural of 'axă rotativă'.
- `site/content` 33714d5247219cb6: boundary here is the start and end of an operation in the record stream, not a limit curve for a toolpath; 'limitare' (restriction) would be wrong. (other sense: boundary)
- `site/content` fe0b3321e596a639: The text already uses the glossary term: 'axele' is the definite plural of 'axă'.
- `site/content` fa8f220929606851: The text already uses the glossary term: 'axele rotative' is the definite plural of 'axă rotativă'.
- `site/content` 9b6864575d50481f: The text already uses the glossary term: 'cotele' is the definite plural of 'cotă'.
- `site/content` 45f342a3558d691b: 'axei' is the genitive singular of the glossary word 'axă'; the checker missed the inflection.
- `site/content` f079d4ac53b73a94: 'regim de așchiere' means a chip-cutting regime, wrong for wire EDM generator settings; 'regimului de prelucrare EDM' is the correct sense. (other sense: condition)
- `site/content` bd4f23ecdc3439e8: 'regim de așchiere' means a chip-cutting regime, wrong for sinker EDM generator settings; 'Regimul de prelucrare' for sinker EDM is the correct sense. (other sense: condition)
- `site/content` fb99e07c77c4ff6b: 'axei rotative' is the genitive singular of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` 63558435973c3763: 'comenzii CNC' is the genitive singular of the glossary word 'comandă CNC'; the checker missed the inflection.
- `site/content` 6bf3b30fd0e06e8d: 'comenzii CNC' is the genitive singular of the glossary word 'comandă CNC'; the checker missed the inflection.
- `site/content` 2bd8c0cfea1db4ca: 'regim de așchiere' means a chip-cutting regime, wrong for EDM generator settings; 'regimurile de prelucrare EDM' is the correct sense. (other sense: condition)
- `site/content` ffd83866da72b7d1: 'regim de așchiere' means a chip-cutting regime, wrong for an EDM condition; 'regimul de prelucrare EDM' is the correct sense. (other sense: condition)
- `site/content` 01fac2f3703a7b34: 'față protejată' is the correct word for any bounded face of the solid; 'suprafață frontală' would limit it to end faces, 'strunjire frontală' is the lathe facing operation, and 'față a suprafeței' (face of the surface) does not fit a face of a part. (other sense: face)
- `site/content` 6cc92139deffca5e: Already uses the glossary word: 'cotele' is the definite plural of 'cotă'; the checker missed the inflection.
- `site/content` c80d636522e2151e: Already uses the glossary word: 'cotele găurii' has the definite plural of 'cotă'; the checker missed the inflection.
- `site/content` 68aaf4d0f831edc6: 'Drill' is the name of the CamCraft operation here, glossed as 'găurire'; 'burghiu' means only the tool and would be wrong for an operation with a cycle. (other sense: drill)
- `site/content` 1b697dcae2d10111: 'Tap (rigid)' is a value of the Cycle field and 'Rigid tap M29 before G84' is an option label; both are app names that stay in English, not the tool. (other sense: tap)
- `site/content` 682c832184b53741: 'Tap (rigid)' is a value of the Cycle field, an app name that stays in English, not the tool. (other sense: tap)
- `site/content` 7462e451efb45ab1: Clearance here is the safety distance kept around a protected item, not a safe working height; 'distanța de siguranță' is right. (other sense: clearance)
- `site/content` f793a2d180fe0fe1: The text already uses 'fețelor suprafeței', the genitive plural of the glossary term 'față a suprafeței'; the checker missed the inflection.
- `site/content` c494ddb96f51b0ae: 'Face' is the name of the milling operation and stays in English; 'strunjire frontală' is lathe facing and would be wrong here, so 'frezare plană' stands. (other sense: face)
- `site/content` b298e6ef245cc08e: 'Rotary Parallel' is the name of an operation and stays in English. (other sense: rotary)
- `site/content` 8f72aa2e0656054f: Clearance here is the minimum distance from a cutting pass to a protected item, not a safe height for rapid moves; 'distanța de siguranță' is right. (other sense: clearance)
- `site/content` 218faa325b566578: 'Rotary Parallel' is the name of an operation and stays in English. (other sense: rotary)
- `site/content` f07cd985ade71965: The text already uses 'barei de alezat', the genitive of the glossary term 'bară de alezat'; the checker missed the inflection.
- `site/content` 4bbc9bf2a18f2876: The text already uses 'axei', the genitive of the glossary word 'axă'; the checker missed the inflection.
- `site/content` 400c6ff9d28f031e: Clearance here is the gap between the tool assembly bodies and other parts, not a safe working height; 'distanța de siguranță' is right. (other sense: clearance)
- `site/content` 5654548c4b9b62f3: The text already uses 'barei' and 'cozii', the genitives of the glossary words 'bară' and 'coadă'; the checker missed the inflections.
- `site/content` 98a87bc4de1d7350: The text already uses 'axei', the genitive of the glossary word 'axă'; the checker missed the inflection.
- `site/content` 8826ff9ee814e6d1: The text already uses 'barei', the genitive of the glossary word 'bară'; the checker missed the inflection.
- `site/content` 60a3c2fa1cd335c8: The text already uses 'barei', the genitive of the glossary word 'bară'; the checker missed the inflection.
- `site/content` df8cf88974eb85c1: Clearance here is the safety gap to entry, holder and part in the collision checks, not a safe working height; 'distanța de siguranță' is right. (other sense: clearance)
- `site/content` a03e42ddff053c11: "condition" is the EDM generator setting set; the glossary word "regim de așchiere" means a chip-cutting regime, and EDM removes no chips, so "regimul de electroeroziune" is the correct term here. (other sense: condition)
- `site/content` c0dfc4d273410842: table: 'mesei mașinii' is the genitive of the glossary word 'masa mașinii', which the checker missed; part: 'any part of the stock' means a portion of the stock, not a finished workpiece, so 'parte' is right and 'piesă' would be wrong. (other sense: part)
- `site/content` 2e56509d1f955622: axis: 'unei axe' is the genitive singular of the glossary word 'axă', which the checker missed.
- `site/content` aa1be15308ff977b: Already uses the glossary term: 'fețele respective ale suprafeței' is the definite plural of 'față a suprafeței', with 'respective' (those) in between.
- `site/content` 5012b61572b18975: Already uses the glossary term: 'fețele suprafeței' is the definite plural of 'față a suprafeței'.
- `site/content` 22cb16835d2addfd: Already uses the glossary term: 'suprafețele lor' is the definite plural of 'suprafață'.
- `site/content` a68e806ff756c0b7: Already uses the glossary term: 'suprafețele grosiere' is the definite plural of 'suprafață'.
- `site/content` b6bd91ccb095d487: Already uses the glossary term: 'suprafețele exacte' is the definite plural of 'suprafață'.
- `site/content` 82d0b3eb465c221b: Already uses 'plăcuță', the short form that the glossary note gives for a turning insert; the full form would add 'carbide', which the English does not say.
- `site/content` e87e573e63218aaf: "plăcuță de strunjire" already uses "plăcuță", the short form the glossary note allows for insert; the full form would add "carbide", which the English does not say.
- `site/content` b4d33fa586de0f4b: 'față a piesei' is the correct word for the side of the part that rests on the table; 'suprafață frontală' means only an end face and 'strunjire frontală' is lathe facing, so both would be wrong here. (other sense: face)
- `site/content` 4761a791a45ae56a: 'comenzii CNC' is the genitive of the glossary word 'comandă CNC'; the checker missed the inflection.
- `site/content` 5b018240e360648e: 'stands square to the setup' means aligned with the setup axes, not tilted; 'perpendicular' would say the stock stands at 90 degrees to the setup, and a cylinder's side is not perpendicular to the axes. (other sense: square)
- `site/content` 911364b45dc1a643: 'Axe rotative' is the plural of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` e46baf2ce6b85c7e: 'axelor rotative' is the genitive plural of the glossary word 'axă rotativă'; the checker missed the inflection.
- `site/content` f6ec5c8b6d1d9737: 'unei axe rotative' is the genitive of 'axă rotativă', and 'axe' and 'axei' are inflections of 'axă'; the checker missed both.
- `site/content` 819b3de316c246da: Stock is only the name of the app page here (the Stock page), not the raw material; page names stay in English. (other sense: stock)
- `site/content` 49d811cde8f46137: Face is any named B-rep face of the CAD model; 'față' is the right word. 'Suprafață frontală' means an end face and 'strunjire frontală' is lathe facing, so both are the wrong sense; 'față a suprafeței' would mean 'face of the surface'. (other sense: face)
- `site/content` 8a577ede2741db68: Faces are any model faces picked for alignment; 'fețe' is the right word. 'Suprafață frontală' would limit it to end faces and 'strunjire frontală' is lathe facing, so both are the wrong sense; 'față a suprafeței' would mean 'face of the surface'. (other sense: face)
- `site/content` 95e45f7665d5e576: face: a surface of the body turned over with the setup, correctly 'față rotită'; 'suprafață frontală' (end face) and 'strunjire frontală' (lathe facing) are the wrong sense. shank: 'cozii' is the genitive of the glossary word 'coadă', missed by the checker. (other sense: face)
- `site/content` 2448520df567962d: cut: 'cuts nothing' is a verb, and 'nu așchiază nimic' already uses the verb of the glossary word 'așchiere', missed by the checker.
- `site/content` 057591e15a74298f: axis: 'axele' is the definite plural of the glossary word 'axă', missed by the checker.
- `site/content` 8813feb612becd0e: axis: 'axelor' is the genitive plural of the glossary word 'axă', missed by the checker.
- `site/content` afae7d95f25a8c21: "numerele sculelor" is the plural of the glossary term "numărul sculei"; the checker missed the inflection.
- `site/content` 942a8c0af54ba201: "part number" is the vendor's catalog number of the tool, not a machined workpiece; "codul de produs" is correct and "piesă" would mislead. (other sense: part)
- `site/content` 72b7288e973487c0: "cotele sculei" already uses the plural of the glossary word "cotă"; the checker missed the inflection.
- `site/content` ea0cd2ec20d501cf: "part number" is the vendor's catalog number of the tool, not a machined workpiece; "codul de produs" is correct both times and "piesă" would mislead. (other sense: part)
- `site/content` 0f9aeae3aab19404: "unei axe" is the genitive of the glossary word "axă"; the checker missed the inflection.
- `site/content` bb9bbf7d415e7c6c: "shank" is already translated with the glossary word: "cozii" is the genitive singular of "coadă", which the checker missed.
- `site/content` 083e1f6d31231a11: "shank" is already translated with the glossary word: "al cozii" is the genitive singular of "coadă", which the checker missed.
- `site/content` a704308877e07fe0: "shank range" is already translated with the glossary word: "domeniul cozilor" has the genitive plural of "coadă", which the checker missed.
- `site/content` a8da0bff25a81a15: "cotele" is the definite plural of the glossary word "cotă"; the checker missed the inflection.
- `site/content` 58c5f9720a7d944f: "plăcuței" is an inflection of "plăcuță", the short form that the glossary note allows.
- `site/content` e68dce76ac0859ff: "automatic assembly" is the process of joining the parts, so "asamblarea automată" is right; "ansamblu" names the finished design, not the process. (other sense: assembly)
- `site/content` 74d21f18a79d6de4: "plăcuță" is the short form that the glossary note allows.
- `site/content` 7ace5f5f293be73e: "plăcuță" is the short form that the glossary note allows.
- `site/content` 090f2e6b6c565f4c: "plăcuței" is an inflection of "plăcuță", the short form that the glossary note allows.
- `site/content` 02e9c0f8f102370b: "plăcuței" and "plăcuțe" are inflections of "plăcuță", the short form that the glossary note allows.
- `site/content` cb56936ecb42a1f2: "plăcuței" is an inflection of the allowed short form "plăcuță", and "axei" is the genitive of the glossary word "axă".
- `site/content` 7b2a393e3c942ce4: "plăcuță", "plăcuțele" and "plăcuței" are the allowed short form and its inflections.
- `site/content` 5394f983c31bb89d: "plăcuțe" is an inflection of "plăcuță", the short form that the glossary note allows.
- `site/content` 8c6f13abb552d84f: Plasma cutting removes no chips, so 'așchiere' (chip-forming machining) is the wrong technical sense; 'date de tăiere' is correct for cut feed, kerf, pierce and height data. (other sense: cutting data)
- `site/content` 9c2251283e5712a8: The text already uses the glossary term in the plural: 'Numerele sculelor' is the plural of 'numărul sculei'.
- `site/content` 82699173835dc179: The text already uses the glossary word: 'cozii' in 'diametrului cozii' is the genitive of 'coadă'.
- `site/content` 07187487b9c526e0: dimension: 'cotele' is already the inflected plural of the glossary word 'cotă'; the checker missed it.
- `site/content` a787015ea5e4fb2a: tool: an MCP tool is a software command, not a cutting tool; 'sculă' would be wrong, 'instrument' is right. (other sense: tool)
- `site/content` 26dc4a4c813ff4c1: jaws: these are vise jaws; the glossary note gives 'fălci' for a vise and 'bacuri' for a chuck. (other sense: jaws)
- `site/content` 12597bc5f3fc4349: dimension: 'cote' is already the inflected plural of the glossary word 'cotă'; the checker missed it.
- `site/content` 1f9a359655ce069d: stock: 'stock presets' means ready-made standard sizes, not the raw block that the part is cut from; 'presetări standard' is right. (other sense: stock)
- `site/content` 8cae5ee0c6593abf: face: 'suprafeței frontale' is already an inflection of 'suprafață frontală', and the lathe word 'strunjire frontală' would be wrong for milling. jaws: vise jaws are 'fălci' by the glossary note; 'bacuri' is for a chuck. (other sense: jaws)
- `site/content` f7635e4d2c9944d3: face: any bounded face of the part or fixture model (floor, jaw, stop), for which 'față' is right; 'suprafață frontală' is only an end face and 'strunjire frontală' is a lathe operation. (other sense: face)
- `site/content` 91d701a2e5ab766d: allowance: the extra depth a through cut may go into the spoilboard, not material left for a later operation; 'adaos de prelucrare' would be wrong. (other sense: allowance)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 894 uses, 742 ok, 123 other sense, 29 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 11897 uses, 10157 ok, 1445 other sense, 295 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 95 | 414 | 3140228 | 3566585 | 1075901 | 23.68 | 98 |
| glossary | 88 | 352 | 556375 | 1193329 | 82700 | 6.35 | 14 |
| read1 | 95 | 380 | 2126535 | 2724210 | 170938 | 20.98 | 25 |
| read2 | 95 | 380 | 2051051 | 2705977 | 120865 | 19.37 | 20 |
| retry | 11 | 44 | 74563 | 161613 | 10547 | 0.42 | 1 |
| read3 | 44 | 88 | 1278937 | 113837 | 299806 | 16.25 | not recorded |

Wall time without read 3: 2026-12-23 08:36 PST to 2026-12-23 09:37 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 203 segments | 0 / 7 / 3 / 6 |
| 3, 42 safety paragraphs | 1 / 1 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class A:

- `fab886fe`: "Where the stock is cut away" read as where cutting takes place; the fixture must stand where stock is already gone.

Class B:

- `27030667`: "spares the part" was "does not touch the part"; the sense is that it does not damage the part.
- `413ecf4c`: "lead" is the lead angle, but read as the lead-in move; "C stamp" is the C value that the program states.
- `60ad8d0c`: In the gloss "lead" is the lead angle, but read as the lead-in move.
- `976b1d14`: "a lead" is the lead angle, but read as a lead-in move.
- `23b285a1`: "a part turned about Y" is a part that rotates about Y; the text said a part that had been turned.
- `0954e768`: "no forward step holds" was "no forward step is respected"; the sense is that no step meets the cusp law.
- `5fe489ae`: "field engine" read as an electric field motor; it is the simulation engine that stores the stock as a height field.
- `54bd2f2c`: "The reader" (the program parser) was "cititorul", which reads as the human reader.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 912 uses, 754 ok, 123 other sense, 35 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 12606 uses, 10616 ok, 1493 other sense, 497 violations.
- Violations in the segments of this run: 19 ("cut" 9, "bar" 3, "face" 3, "axis" 2, "tool axis" 1, "surface" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: Mesh is *caroiaj*, also the word for grid. Drafted is *în stadiu de ciornă* and *redactat*.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/ro.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ro.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: typo "se aplic" -> "se aplică", and "`G03` block-uri" -> "fraze `G03`" matching the rest of the page.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 922 uses, 761 ok, 126 declared another sense, 35 violations.

This is not a native review. Tokens and time were not recorded.
