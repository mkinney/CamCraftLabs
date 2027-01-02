<!-- provenance: report of the full docs translation run (xlate-eu-job); made by the driver, our own text. -->
# CamCraft docs in Basque: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/eu` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/eu/user-guide` and `pilot/docs-full/eu/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/eu-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/eu-web.md](../../../data/glossary/eu-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 7 class A in 5157 warning segments, 0.14 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 7 / 12 (19) | 0 / 2 (2) | 1 / 1 (1) | 0 / 3 |
| site/content | 4770 | 4770 | 0 (29 after the first round) | 35 / 86 (121) | 7 / 19 (26) | 1 / 31 (32) | 8 / 134 |

**Refused segments.** The first version of this table counted 29 as still refused. `status` gave 0 segments to translate and
`build` left 0 in English before read 3 too: the refused ones had been answered later in the run. No segment is open.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs, at most 5 at a time; their tokens are not in the table below.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3632 of the
  5271 segments (323 of the user guide, 3309 of the site), in 45 parts of about 80, one reader for each part. Each reader had
  `rules.md`, the word list and a list of 22 errors that came back in earlier reads, and logged for each segment the English
  words that carry the instruction and the Basque words that carry the same. A script checked that no segment is missing from
  the logs and that at least 8 in 10 of the logged words of each segment are in its texts.
- **Test of the readers:** 4 of the 45 parts each had 4 planted errors (a "not", an "only", an order, a side or a limit),
  only in the reader's copy. The readers found 15 of 16. The one that they missed drops *soilik* (only) from "read-only".
  So a script then listed, from all 5271 segments, those whose English has "only" or a negation and whose Basque has no
  word for it. Each hit says the same in other words. A "not" lost beside another "not" would not show in this list.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 2 | 32 | 33 |
| The same errors in other segments, found by a search after read 3 | 1 | 12 | 13 |
| Agie page: words that did not agree between a heading and its reference | - | - | 2 |

Each correction was compared with the English before it was applied; seven got other words than the reader proposed. All went
through `plan` and `apply`; none was refused. A fresh reader then read the 48 changed segments and the true text of the
planted ones, and found nothing. Class A is not above 10, so there was no read 4.

- **A, overrides:** `2fa7aa67b84747a9` (first 4-axis part) and, found by the search, `3d05c6325b038b38` (milling machine
  simulator): "a low feed and rapid override" could be read as a low programmed feed. Now both overrides are set low.
- **A, offsets:** `c85144cd74f0b426` (SolidCraft-CamCraft MCP): the list that a person confirms before a post had only the
  tool compensation. Now it has the work zeros and the tool offsets.
- **B, bore:** *mandrinaketa* is the boring operation. A bore that is a hole in a part, a holder or a sleeve is now *zulo*, in
  20 segments (17 named by the readers, 3 by the search).
- **B, edge break:** it was *haustura*, *hausketa* or *haustea*, a fracture. It is now *ertz-kamuste*, in 17 segments (8 named by
  the readers, 9 by the search). No source was found for the word: a native reader must confirm it.
- **B, one segment each:** `f179920751f54150` (the collision check is not only between the machine's own parts),
  `6e3f1fbb2d02eafb` (the rotary table turns, not the machine table), `d869eda891d5bf28` (two additions that the English does
  not have), `a086c4df25175d38` (a correct cut, not a straight one), `df6efd1aa95beb28` (scrap, not allowance),
  `3f9ceee688ce7e6a` (a pose outside the linear travel is a position).
- **Rejected:** `e85cc854f8a45345`, the notice. Its extra sentence, that the shop terms are less certain, is there on purpose.

**Open for the native reader.**

- A setup is *konfigurazio* on most pages and *muntaketa* on some (units and coordinates, posting, indexed), where
  *muntaketa* is also a tool assembly.
- Some names of operations stand only in Basque where the app shows them in English.
- A work offset is *piezaren zero-puntu* and, in a few segments, *lan-desplazamendu*.

Not read a third time: the 1639 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

Read 3 declared another sense in 21 more places, which are not listed one by one: "bore" as a hole, "table" as the rotary
table and "cut" as a verb.

- `docs/user-guide` a06de4d1b9f053d8: "cuts" is a verb here (the band cuts its strip); the text uses the verb "ebakitzen du", same root as the glossary noun "ebaketa", which names one cutting action. (other sense: cut)
- `docs/user-guide` 5afdb394c1d8057f: "bore" is a hole in the part model that narrows below, not a boring operation; "mandrinaketa" names the machining operation, so "zulo" is right. (other sense: bore)
- `docs/user-guide` 8855d943241e38d5: "bore" here is the round hole that the probe measures (paired with "boss"), however it was made; "mandrinaketa" names the boring operation, so "zulo" is the correct word. (other sense: bore)
- `site/content` 8c0e07eae2c22661: "kutxaren kotek" already uses the glossary word: "kotek" is the ergative plural of "kota" (the final -a drops), which the checker missed.
- `site/content` 91c6df1ebf914a10: 'cut' is a verb here ('the moves cut at an A index other than 0'), not the noun for one cutting action; the text correctly uses the verb of the same root, 'ebakitzen duten mugimenduak'. (other sense: cut)
- `site/content` a43bcce1468e054a: clamp: here it is how the holder grips the tool, not a device that presses the work down (brida, sarjenta), and 'erreminta estutzeko sistema' says that; bore: here it is the hole in the holder that takes the tool, not the boring operation (mandrinaketa), and 'erreminta sartzeko zuloa' says that. (other sense: clamp, bore)
- `site/content` 7e7fa6e7eeb4f75c: "will cut" is a verb here (the region that generate will cut), correctly translated with the verb "ebakiko duen"; the glossary word "ebaketa" is the noun for one cutting action. (other sense: cut)
- `site/content` e124d81af214304f: 'Tool table' is the control's data list of tools, correctly 'erreminta-taula'; 'mahai' is the machine table the work is mounted on and would be wrong here. (other sense: table)
- `site/content` 28bfcb38ba7cd931: 'Tool table' is the data list of tools in the machine file, correctly 'erreminta-taula'; 'mahai' is the machine table the work is mounted on and would be wrong here. (other sense: table)
- `site/content` 6925bb120a0e3fa8: "cuts on it" is the verb; the glossary row is the noun (one cutting action or the material removed). "ebakitzen du" is the correct Basque verb of the same root as "ebaketa". (other sense: cut)
- `site/content` 27a854cb8f7fbf4d: "before you cut" is the verb; the glossary row is the noun (one cutting action or the material removed). "ebaki aurretik" is the correct Basque verb form of the same root as "ebaketa". (other sense: cut)
- `site/content` b7791ebebc0736c6: 'condition table' is a data table in the Machine window, correctly 'baldintza-taula'; 'mahai' is the machine table the work is mounted on and would be wrong. (other sense: table)
- `site/content` ba7e7df2c5feb5e0: 'can cut faster' is a verb, correctly 'ebaki'; the glossary noun 'ebaketa' means one cutting action. (other sense: cut)
- `site/content` 4847215f5bc16294: 'cuts a light, constant load' is a verb, correctly 'ebakitzen du'; the glossary noun 'ebaketa' does not apply. (other sense: cut)
- `site/content` 41ee8c2a56878b12: 'cuts the stock forward' is a verb with CamCraft as subject, correctly 'ebakitzen du'; the glossary noun 'ebaketa' does not apply. (other sense: cut)
- `site/content` d44b3158f41eadb8: 'rather than cut a bad program' is a verb, correctly 'ebaki'; the glossary noun 'ebaketa' does not apply. (other sense: cut)
- `site/content` 9238f380c699927c: "cut" occurs only as the verb in the printed header text "NOTHING CUTS", which stays in English; the gloss in parentheses translates it with the matching verb "ebakitzen", while the glossary word "ebaketa" is the noun for one cutting action. (other sense: cut)
- `site/content` 58ee9b459bc4c8b8: "clamp" here is the M10 action that locks the rotary axis brake, not a device that presses the work down; "brida" or "sarjenta" would be wrong, and "blokeatu" / "desblokeatu" is correct. (other sense: clamp)
- `site/content` 2ffe1b267f7fc371: "three-axis operation" means the machine running in three axes, not a machining step; "hiru ardatzetan lan egiteko" says this correctly. (other sense: operation)
- `site/content` da2ebc93968269fa: "pass" is only the verb in "the other required checks pass" (the checks succeed, 'gainditzen'), not a tool pass; "Finish" occurs only in the operation name 3D Finish, which stays in English. (other sense: pass, finish)
- `site/content` 50c16d152fd7da85: "cross bore" is an existing crosswise hole in the part, a place where stock hides, so 'zeharkako zulo' is right; 'mandrinaketa' names the boring operation and would be the wrong sense. (other sense: bore)
- `site/content` ee6f2feb220b36e5: "Clamp" here is the rotary axis lock (clamp code, axis brake), not a device that presses the work down; brida/sarjenta would be the wrong sense, and the text correctly says blocking the rotary axis. (other sense: clamp)
- `site/content` 6936dbc774c87484: "Tool table" is the control's data table of tools and lengths, not the machine table; mahai/lan-mahai would be the wrong sense, and "erreminta-taula" is correct. (other sense: table)
- `site/content` fd994065e9bfcd95: rotary: only occurs in the operation name Rotary Parallel, which stays in English; no rotary axis or table is named. (other sense: rotary)
- `site/content` d1964dc9f038d1f4: rotary: only occurs in the operation name Rotary Parallel, which stays in English; no rotary axis or table is named. (other sense: rotary)
- `site/content` 128f193b9fe863ae: rotary: only in the operation name Rotary Parallel, which stays in English; cut: a verb here (a part that you want to cut), correctly 'ebaki', where the glossary means the noun. (other sense: rotary, cut)
- `site/content` 5f091a5fd41487eb: rotary: only occurs in the operation name Rotary Parallel, which stays in English; no rotary axis or table is named. (other sense: rotary)
- `site/content` c56444039d0aa13f: cut: a verb here (cuts rings), correctly 'ebakitzen ditu', where the glossary means the noun; rotary: only in the operation names Rotary Contour and Rotary Parallel, which stay in English. (other sense: cut, rotary)
- `site/content` e966b5c17b5e4319: cut: a verb here (each level that cuts), correctly 'ebakitzen duen', where the glossary means the noun. (other sense: cut)
- `site/content` 864b53b6116d288a: "cut" is a verb here twice ("does not cut through", "has been cut"); the glossary row is the noun "ebaketa", and the text correctly uses the verb "ebaki" (ebakitzen, ebaki). (other sense: cut)
- `site/content` 4e277e03a8a976b1: "cut" is a verb participle here ("sheet part cut from a 2D drawing"); the glossary row is the noun "ebaketa", and the text correctly uses the verb "ebakitzen den". (other sense: cut)
- `site/content` b5d1dda758b0977c: Origin is the name of a row in the Operations menu, listed with Setups, Stock, Generate, Simulate, Paths and Deviate; app labels stay in English. (other sense: origin)
- `site/content` 457698a9bfe20522: A section tab is a ribbon tab for a group of operations, not a cut through a part on a drawing; 'atal' is the right word and sekzio/ebakidura has the wrong sense. (other sense: section)
- `site/content` ee5b89d40b1538c0: "View" is the name of the Browser's View menu in the app, which stays in English; it is not a projection of the part on a drawing. (other sense: view)
- `site/content` 2a32a39d7ceddbe1: "cut a thread" uses cut as a verb meaning to machine a thread, not the noun for one cutting action or the material it removes; "hariztadura baten mekanizazioa" says this correctly. (other sense: cut)
- `site/content` 7e8bdc0ddb33cd5d: "tool table" is the control's data table of tool lengths, not the machine table; "erreminta-taula" is correct and "mahai" would be wrong. (other sense: table)
- `site/content` 8a82a493123c9c51: "Rotary" occurs only in the operation name Rotary Parallel, which stays in English; the text names no rotary axis or table by that word. (other sense: rotary)
- `site/content` ff68b5db876cee02: "faces the front" is the verb (is turned towards), translated as "begira dagoen"; "this check passes" means the check succeeds, translated as "gainditu"; neither is a surface or a tool pass. (other sense: face, pass)
- `site/content` b80d8b611b6182ae: "Passes" occurs only as the name of the Passes tab in the app, which stays in English; the segment has no other "pass". (other sense: pass)
- `site/content` 19a3cd4206b262a6: "Passes" is only the name of the app tab here ("Passes fitxako"), a screen label that stays in English; the segment does not speak of a tool pass. (other sense: pass)
- `site/content` c1756c39ece1e257: "Rotary" occurs only inside the operation names Rotary Contour and Rotary Parallel in quoted program messages, which stay in English; no rotary axis or table is named. (other sense: rotary)
- `site/content` 69f2a6299f5305d3: "Around a bore" is the round hole that the helix entry follows, not a boring operation with a single-point tool; "mandrinaketa" names that operation, so "zulo" is right. (other sense: bore)
- `site/content` a995d19a5102be60: "Passes" is here only the name of an app tab (the Passes tab), which stays in English; the segment does not use the word for a tool pass. (other sense: pass)
- `site/content` 3cabc4fbf22072bf: "cuts" is a verb here (no level cuts more than one stepdown), correctly translated with the verb "ebakitzen"; the glossary noun "ebaketa" means one cutting action. (other sense: cut)
- `site/content` 1b4d8c487a6f837c: "cut" is a verb participle here ("a 3 mm groove cut with a 2.5 mm ball"), not the noun for one cutting action; "ebakitako", from the verb "ebaki" of the same root as "ebaketa", is the correct form. (other sense: cut)
- `site/content` e75477ffb53b3055: 'cuts' is a verb here (the tool cuts along the flutes), correctly translated with the verb 'ebakitzen du'; the glossary word is the noun. (other sense: cut)
- `site/content` 168fff8671a3b8b1: 'Rotary' occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English. (other sense: rotary)
- `site/content` 740ed85cd7160d98: 'Rotary' occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` 976b1d14ad728596: 'Rotary' occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` cc140053f71804bd: 'Rotary' occurs only in the operation name Rotary Parallel; 'rotation axis' is a separate term, translated as 'biraketa-ardatza'. (other sense: rotary)
- `site/content` b8b8d28feed02d6b: 'Rotary' occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` 74d55b82c956ccfb: 'Rotary' occurs only in the operation name Rotary Guided, which stays in English; separate from this flag, the link text 'Stepdown on' is still untranslated. (other sense: rotary)
- `site/content` 61f35e43254ed8c4: "Passes" is only the name of the app's Passes tab, which stays in English as a screen label; the segment does not speak of a tool pass. (other sense: pass)
- `site/content` e832227be6ff7c79: deburr is already there as "bizarrak kentzeko", an inflection of the glossary verb "bizarrak kendu" that the checker missed.
- `site/content` 995f327fae6dd752: deburr is already there as "bizarrak kentzea", the verbal noun of the glossary verb "bizarrak kendu" that the checker missed.
- `site/content` 11ea814649d84283: deburr is already there as "bizarrak kentzea", the verbal noun of the glossary verb "bizarrak kendu" that the checker missed.
- `site/content` 0c359ef074ba9030: cut is a verb here ("what to cut", "zer moztu"), not the noun "ebaketa"; bore is a cylindrical hole picked as a datum ("zulo zilindriko"), while "mandrinaketa" names the boring operation, which cannot be picked in the viewport. (other sense: cut, bore)
- `site/content` cc23ed77792f2299: "cut into the part" is a verb here (the program gouged the part), correctly translated with the verb "ebaki"; the glossary noun "ebaketa" means one cutting action or the material it removes. (other sense: cut)
- `site/content` 9d81b41f816ec6ed: "cuts" is a verb here (a new Face cuts from the stock top down), while the glossary row is the noun for one cutting action; "ebakitzen du" is the correct Basque verb of the same root as "ebaketa". (other sense: cut)
- `site/content` e30c999bba5ccdc1: "Tool" occurs only in "Tool and cutting data", the on-screen name of a field group in the app, which stays in English like the other app labels; the text does not otherwise mention a tool. (other sense: tool)
- `site/content` ae33d25f4597a74e: bore is here an existing hole that the Contour runs inside, not a boring operation (mandrinaketa), so 'zuloa' is right; cut is the verb 'cannot cut the gap', translated with the verb 'ebaki'. (other sense: bore, cut)
- `site/content` 0cabc366e99e122f: cut is only a verb here (the band cuts, is cut), translated with the verb 'ebaki'; 'in equal parts' means equal portions ('zati berdinetan'), not a workpiece (pieza). (other sense: cut, part)
- `site/content` d24beb001e6e72f1: cut is only a verb here (the band cuts its rings, not cut as a single pass), translated with the verb 'ebaki', not the noun 'ebaketa'. (other sense: cut)
- `site/content` c08514fd58a3c26c: pass occurs only in the app labels 'Pass starts at' and 'Passes', which stay in English; the running text has no pass to translate. (other sense: pass)
- `site/content` a8e839f2453d2fba: 'cut' is a verb here (Generate will cut, containment that cuts from air); the text uses the verb 'ebaki', the glossary row is the noun. (other sense: cut)
- `site/content` 6a1e2882052e2b99: The text already uses the glossary word: 'kotez' is the instrumental of 'kota', which the checker missed.
- `site/content` 4141db0db4230a2e: 'is cut over' is a verb (the tool cuts across the hole); the text uses the verb 'ebaki', the glossary row is the noun. (other sense: cut)
- `site/content` d7fb576ccdd97105: 'cut' is a verb here (verb 'ebaki'), and 'passes' means goes beyond the edge ('gainditzen du'), not a machining pass. (other sense: cut, pass)
- `site/content` d04a94c7745146ca: 'Slot' and 'Drill' are names of CamCraft operations here, so they stay in English like 2D Pocket and 2D Adaptive. (other sense: slot, drill)
- `site/content` 934c64a7840ff6c4: 'is cut forward' and 'is cut in reverse' are verbs; the text uses the verb 'ebaki', the glossary row is the noun. (other sense: cut)
- `site/content` 3ca0472ac96f3ab8: 'Spiral' is the name of a plan of the operation, kept in English like Trochoidal; 'bore' is the starting hole that the plan grows from, not a boring operation, so 'mandrinaketa' would be wrong. (other sense: spiral, bore)
- `site/content` 59fc2fb4afc636c6: 'Drill' is the name of the CamCraft operation, kept in English; 'a point that passes' means a point that is accepted ('onartzen den'), not a machining pass. (other sense: drill, pass)
- `site/content` a218a15ff2eaa3d6: "cut" is a verb here ("cut with a ball end mill", "each row is cut"); the text uses the verb "ebaki" correctly, the glossary row is the noun. (other sense: cut)
- `site/content` f8fb0f8177816236: The "entry bore" is the starting hole that the milling tool opens for itself, not a boring operation with a single-point tool; "mandrinaketa" would be wrong, "sarrerako zulo" is right. (other sense: bore)
- `site/content` 8aa7afdb01530c2a: The "entry bore" is the milled starting hole, not single-point boring, so "mandrinaketa" would be wrong; "cuts a longer step short" means shortens it, not a cutting action. (other sense: bore, cut)
- `site/content` 0954e768dd96158f: "cut" stands only as a verb inside messages that the program prints, which stay in English; the translation in parentheses uses the verb "ebaki". (other sense: cut)
- `site/content` 59f4c74d03f99873: "the part of a slot" means a portion of the slot ("zatia"), not a workpiece; "cuts every pass" is a verb, translated with "ebakitzen ditu". (other sense: part, cut)
- `site/content` e9487a745d0a808b: "that an earlier operation cut" is a verb, translated with "ebakitako"; the glossary row is the noun. (other sense: cut)
- `site/content` efeefdcfecacb0a2: "Cut the slot" is an imperative verb, translated with "Ebaki"; the glossary row is the noun. (other sense: cut)
- `site/content` 99e2344c58fa34d3: "bore edges" are the edges of inner loops (holes) of a 2D profile, as opposed to boss edges; no hole is enlarged with a single-point tool, so "mandrinaketa" (the boring operation) would be wrong and "zulo-ertzak" (hole edges) is right. (other sense: bore)
- `site/content` b28e777358247b65: Chamfer appears only in the operation names Sketch Chamfer and Model Chamfer, which stay in English like Deburr; the text never speaks of the chamfer as a cut edge. (other sense: chamfer)
- `site/content` f7dcbfba8e3cf529: 2D Chamfer is the name of the operation in the app and stays in English; the chamfer as a cut edge is not mentioned. (other sense: chamfer)
- `site/content` c593038ff0924f3c: 'Passes' (tab) and 'Spring pass' (setting) are app labels that stay in English; 'cuts' is a verb, correctly 'ebakitzen du', while the glossary word is the noun. (other sense: pass, cut)
- `site/content` 6827f453031da546: 'cuts holes' is a verb, correctly 'ebakitzen ditu'; the glossary word is the noun for one cutting action. (other sense: cut)
- `site/content` fd7933ddaaad1f07: 'cuts the hole's axis' is a verb, correctly 'ebakitzen du', and 'uncut' is 'ebaki gabeko'; the glossary word is the noun. (other sense: cut)
- `site/content` 6bec3b4761a539f0: 'cuts one floor circle' is a verb, correctly 'ebakitzen du'; the glossary word is the noun. (other sense: cut)
- `site/content` 32cd1f7b8ddecf1f: 'pitch' and 'Pass starts at' occur only inside quoted program messages, which stay in English; 'Pass starts at' is also a setting name. (other sense: pitch, pass)
- `site/content` 197b4188d5adbc2c: 'cuts with' is a verb, correctly 'ebakitzen du', and the second 'cuts' is in a quoted program message; the glossary word is the noun. (other sense: cut)
- `site/content` 7c770953acea5ff8: 'it only cuts where' is a verb, correctly 'ebakitzen du'; the glossary word is the noun. Outside this flag: the bracketed '(arbastu)' repeats the verb and could be removed. (other sense: cut)
- `site/content` 5b3fbdb4e9eb16f8: 'a path that cuts one' is a verb, correctly 'ebakitzen duen'; the glossary word is the noun. (other sense: cut)
- `site/content` 718381da37e1f5ff: 'Spiral' is the name of an option value of the Method setting (also in 'the Spiral plan'), so it stays in English like Trochoidal. (other sense: spiral)
- `site/content` 503cecd3eb60807a: "Finish" occurs only in "3D Finish", the name of a CamCraft operation, which stays in English; the segment has no other use of the word. (other sense: finish)
- `site/content` 937510b5b7d28aeb: 'cuts' is a verb here (cuts only those edges), while the glossary 'ebaketa' is the noun for one cut; the verb 'ebakitzen ditu' is correct. (other sense: cut)
- `site/content` d724e731bf31146e: 'is cut' is a passive verb here (the chain is cut first/last), while the glossary 'ebaketa' is the noun for one cut; the verb 'ebakitzen da' is correct. (other sense: cut)
- `site/content` a4d6bc66f39d9478: 'Finish' occurs only in the operation name '3D Finish', which stays in English; it is not the common noun 'akabera'. (other sense: finish)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the product name "Berco Cut" (a wire brand), which stays as it is; no cutting action is named. (other sense: cut)
- `site/content` 59b618fed81d4535: "Cut" occurs only in the product name "Berco Cut" (a wire brand), which stays as it is; "cutoffs" is a separate term, translated as "mozketa irekiak". (other sense: cut)
- `site/content` 8c1bcfaf3c25142a: "milling" is here only part of the tool name "milling cutter", which is "fresa" in Basque; "fresaketa" names the process, not the cutter, so "fresa batek" is exact. (other sense: milling)
- `site/content` 376cc1b98eefa96e: The whole segment is a quoted program message, which stays in English; 'electrode' stands only inside the quote.
- `site/content` 68a9950992ca2f83: The whole segment is a quoted program message, which stays in English; 'part' and 'electrode' stand only inside the quote.
- `site/content` ef16092c7a5e3778: 'electrode' stands only inside the quoted program message, which stays in English; the text after the quote is translated and does not use the term.
- `site/content` 9d4fba4596d912af: 'cut' is only a verb here (to cut, it cuts, are cut first), correctly translated with the verb 'ebaki'; the glossary word 'ebaketa' is the noun for one cutting action. (other sense: cut)
- `site/content` 28adb0c52fe2992f: "the controller's own table" is the controller's table of cut data, not a machine table; "taula" is the right word for a data table, "mahai" is furniture or a machine table. (other sense: table)
- `site/content` e20baca51da0bcef: "controller table" is the cut-data table stored in the controller, not a machine table; "taula" is right and "mahai" would be wrong. (other sense: table)
- `site/content` bcd67cc3aa0db394: "material table" is the controller's data table of materials, not a machine table; "material-taula" is right and "mahai" would be wrong. (other sense: table)
- `site/content` e831bc0d3caf817a: 'is cut' is a verb here, correctly translated with 'ebakitzen da'; the glossary word is the noun. (other sense: cut)
- `site/content` 78567176cf274d26: The whole segment is a quoted program message, which stays in English; 'part' has its glossary sense but is not translated.
- `site/content` 0893372640a65315: The whole segment is a quoted program message, which stays in English; 'part' and 'slot' have their glossary sense but are not translated, and 'not cut' is a verb form. (other sense: cut)
- `site/content` 2825d8b55ec82fd0: The whole segment is a quoted program message, which stays in English; 'cut' and 'part' are not translated.
- `site/content` 979d03d62c4efa6d: The whole segment is a quoted program message, which stays in English; 'cut' and 'part' are not translated.
- `site/content` 86f0aab75e92f173: The whole segment is a quoted program message, which stays in English; 'cut' has its glossary sense but is not translated.
- `site/content` 15f1585288fb788f: 'cuts nothing' is a verb here, correctly translated with 'ez du ezer ebakitzen'; the glossary word is the noun. (other sense: cut)
- `site/content` 4d265cc6581a1fbf: 'cuts nothing' is a verb here, correctly translated with 'ez du ezer ebakitzen'; the glossary word is the noun. (other sense: cut)
- `site/content` bc71b9116c31edb3: 'operation' occurs only inside the quoted program message, which stays in English.
- `site/content` 80521adc53e4c5c7: face, axis and bore occur only inside the quoted program messages, which must stay in English; the running text has none of them.
- `site/content` 9afb5f33e2dd5ab6: operation occurs only inside the quoted program message, which must stay in English; the running text does not have it.
- `site/content` 0ea00ffd73c80e46: probe, feed, bore, axis and tolerance occur only inside the quoted program messages, which must stay in English; the only running text is 'Common refusals', which is translated.
- `site/content` 5e0c664ecd958491: "pass" is a verb here (a side of the blade would pass through a groove wall), not a machining pass; "igaroko litzateke" says this correctly. (other sense: pass)
- `site/content` f5eed098e6576b1d: "Part" is the name of the parting-off operation here, not a workpiece; "Trontzaketak" is the correct word and "pieza" would be wrong. (other sense: part)
- `site/content` a386be1c7c8328cd: "mill-turn" is here a quoted shop name for turning on a mill and the name of CamCraft's Mill-turn kind (an app label), not a mill-turn centre; the glossary words name that machine and would be wrong for a plain mill used as a lathe. (other sense: mill-turn)
- `site/content` 83f831b8f7e3bf5c: The text already uses the glossary term: "bizarrak kentzeko" is an inflected form of "bizarrak kendu" (kendu, kentze-), which the checker missed.
- `site/content` d15b74e1a4d5d8f4: "table" is here a tool table, a data file that CamCraft imports, so "erreminta-taula" is right; "mahai" is the machine table that holds the work. (other sense: table)
- `site/content` f07cd985ade71965: 'bore' is the receiving hole of the VDI sleeve that holds the bar, not a boring operation; 'mandrinaketa' names the operation, so 'zulo' is right. (other sense: bore)
- `site/content` 4bbc9bf2a18f2876: 'bore frame' is the coordinate frame of the sleeve's receiving hole; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` 7525b96d69997f78: 'round or Weldon bore' is the hole in a sleeve or adapter where the shank sits; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` b1935101b6e97401: 'bore stop' is the stop in the receiving hole where the bar sits; 'mandrinaketa' would read as a stop of the boring operation, 'zulo' is right. (other sense: bore)
- `site/content` 621fb3269d9d284a: 'bore' is the holder's receiving hole, with a nose face and a stop; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` 5654548c4b9b62f3: 'bore stop' is the stop in the receiving hole of the holder; 'mandrinaketa' (the boring operation) would be wrong, 'zuloko topea' is right. (other sense: bore)
- `site/content` d440b64c08abcd5c: 'bore' is the hole of the round-shank adapter that holds the bar; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` 98a87bc4de1d7350: 'bore frame' is the coordinate frame of the adapter's receiving hole; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` 9eada0432b625455: 'bore' is the receiving hole that the bar sits in and can be turned in; 'mandrinaketa' (the boring operation) would be wrong, 'zulo' is right. (other sense: bore)
- `site/content` 5c79d88f0eb3c8a3: "to cut" is a verb here, correctly translated with the verb "ebaki" (ebaki beharreko). (other sense: cut)
- `site/content` 6b16acc0026771e0: "cut" is a verb here ("it would cut a taper"), while the glossary row is the noun for one cutting action; the verb "ebakiko luke", of the same root as "ebaketa", is correct. (other sense: cut)
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool (ebaketa-zatia), not a workpiece or finished piece, so "pieza" would be wrong. (other sense: part)
- `site/content` d8e3214d89768547: "ER collet chucks" are milling tool holders with a collet (pintzadun erreminta-etxeak); "plater" is a jawed lathe chuck and "barauts-etxe" a drill chuck, so both would name the wrong device. (other sense: chuck)
- `site/content` 7939dae14cc04a2f: "hole pitch" is the centre-to-centre spacing of the plate's grid holes, not a thread or tooth pitch; "zuloen arteko tartea (zentrotik zentrora)" says that, while hari-neurri/hortz-neurri would wrongly name a thread or tooth size. (other sense: pitch)
- `site/content` ddd1a197cbbc5645: "turning work" here is the workpiece being rotated about X by an indexing 4th axis, not lathe work; "biratzen ari den pieza" says this correctly and "torneaketa" would be wrong. (other sense: turning)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 484 uses, 431 ok, 53 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7161 uses, 6518 ok, 615 other sense, 28 violations.

## Time and tokens (without read 3)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 436 | 3634716 | 3781895 | 1191446 | 26.83 | 109 |
| glossary | 57 | 228 | 381980 | 813460 | 34791 | 3.92 | 6 |
| read1 | 103 | 412 | 2635808 | 3238252 | 218018 | 26.10 | 31 |
| read2 | 103 | 412 | 2547025 | 3222205 | 167539 | 24.37 | 25 |
| retry | 21 | 84 | 190394 | 348820 | 17486 | 0.97 | 2 |
| wordlist | 8 | 238 | 1602294 | 8597401 | 230715 | 22.82 | 56 |

Wall time: 2026-12-23 19:16 PST to 2026-12-23 23:07 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 150 segments | 1 / 6 / 1 / 1 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 1 |

Class A:

- `afe5d654`: "The lowest fixture" read as the lower one of the gap pair, so a reader could think that pair needs no answer.

Class B:

- `54bd2f2c`: Z stop, upper stop and stop of the Z slide read as a hardware stop; now the travel limit of the Z axis.
- `861924e9`: The instruction "state all required machine properties" had become a noun phrase; nobody was told to state them.
- `26bdeb1f`: "Integer" dwells and words read as "whole/complete"; "alone before G96" could read as "only before G96".
- `b9025335`: Said G96 S LIMS= and G97 both come before threads and tool changes; only G97 does.
- `438c8717`: Pass lead was only the lead-in; it is the lead-in or lead-out move.
- `5110f30f`: "Still in solid" read as a CAD solid; it is uncut material.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 671 uses, 496 ok, 80 other sense, 95 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8741 uses, 6844 ok, 1063 other sense, 834 violations.
- Violations in the segments of this run: 8 ("cut" 4, "fit" 3, "post" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `6c595ab1`: "round" (needs borobiltze): "borobilduak" is the adjectival form, which the check does not count. Kept.
- `809aaedb`: "control" (needs zenbakizko kontrol): the kept wording of the unchanged sentence says "Kontrolak", the established word of the pages. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/eu.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed "Arkak" -> "Arkuak", "saretagatik" ("because of the mesh") -> "saretatik" ("from the mesh"), ergative "-ek" on CamCraft/Wire Contour, "ditu" agreement, and the G03 clause.
- 809aaedb: "Saretagaren alderdiak" -> "Saretaren alderdiek" (correct genitive and ergative plural).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 675 uses, 498 ok, 81 declared another sense, 96 violations.

This is not a native review. Tokens and time were not recorded.
