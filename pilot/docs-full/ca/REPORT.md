<!-- provenance: report of the full docs translation run (xlate-ca-job); made by the driver, our own text. -->
# CamCraft docs in Catalan: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ca` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ca/user-guide` and `pilot/docs-full/ca/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/ca-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/ca-web.md](../../../data/glossary/ca-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3 and read 4: two more meaning reads by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" and "Read 4" below). Then `build` and `check` again.

The rule of the run did not ask for read 3; it was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 7 class A in 5157 warning segments (0.14 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Read 4: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 6 / 4 (10) | 1 / 2 (3) | 1 / 2 (2) | 0 / 0 (0) | 1 / 12 |
| site/content | 4770 | 4770 | 0 | 34 / 73 (106) | 6 / 25 (30) | 11 / 26 (35) | 0 / 5 (2) | 9 / 266 |

**Refused segments:** the first version of this report counted 29 as still refused. `status` gave 0 segments to translate
before read 3 and gives 0 now. A script found no segment left in English apart from names, labels, code and quoted messages.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session with an empty context, not separate `claude -p` runs.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, `only`, `not`, `never`, `must`,
  an order word, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision. That is 3295 of the 5271
  different segments with words (267 in the user guide, 3028 on the site), in 42 parts of about 80, one reader for each part.
- **Proof of reading:** each reader wrote, for each segment, the English and the Catalan words that carry the instruction. A
  script found no segment missing from these lists.
- **Test of the readers:** a script put 3 faults into the readers' copy of each of parts 1 to 24 (a lost "not" or "only",
  before/after, above/below, at least/at most and so on). They found 69 of 72. The 3 that they missed were all *sense*
  (without) turned into *amb* (with). From part 11 on the instructions named that fault. The true text of the 72 segments was
  then read as a part of its own. Parts 25 to 42 had no test faults.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 12 | 28 | 37 |
| Same faults in other segments, found by a search after read 3 | 7 | 27 | 34 |
| Read 4 | 0 | 5 | 2 |

One more segment got its heading reference corrected: it closed the one page error of the user guide. Each correction was
compared with the English before it went through `plan` and `apply`.

**How class A was counted.** The clearance height stood as a distance (*distància de seguretat*) in 13 segments. One reader
gave it class A, the others gave the same fault class B. It is counted evenly as A here, so read 3 has more than 10 of class A
and read 4 followed. Without the evening out it would be 4 of class A.

- **A, clearance height:** a height or a plane, not a distance from the stock. Now *altura de seguretat* or *pla de
  seguretat*. 9 from the readers, 4 from the search.
- **A, dry run as *en sec*,** which can read as cutting without coolant. Now *prova en buit*. 3 from the search.
- **A, low feed override as *correcció reduïda*,** which can read as a small correction. Now the control at a low percentage.
  2 from the readers.
- **A, offsets to confirm before a post** named only the tool offsets. Now work offsets and tool offsets. 1 from the readers.
- **B, most frequent first:** a bore that is a hole named as the boring operation (*mandrinat*, now *forat*); words or
  brackets that the English does not have; the source of a model named as an origin; the flute of a cutter as a groove
  (*canal*); the STEP facet budget as a budget of steps; the stock left after a cut named as the blank; a collision of
  machine parts made narrower; "only" tied to the wrong word.
- **Not taken (3 of B):** the *(més de mil)* after "1,000+", which keeps the number from being read as a decimal;
  *escaló entre passades* for a scallop, the word-list phrase; the sentence on the less certain shop terms in the notice,
  which is there on purpose.
- **Lost words:** a script looked in all segments for a lost "only", "not" or "without" and found none.
- **Second look:** two fresh readers read the 72 changed segments: 0 of class A, 1 of class B, not taken (it wanted "free
  space" where the English means the clearance height).

## Read 4

Fresh readers read the selected segments of the 12 pages with a class A fault again, in the same way: 1249 segments (35 in
the user guide, 1214 on the site) in 16 parts, without test faults. No segment was missing from their lists.

- **Applied (2 of B):** "ground thinner than the ball" read as a narrower area (*estreta*, now *prima*); "a supported cause"
  read as a permitted cause (*admesa*, now *fonamentada*).
- **Not taken (3 of B):** the *(més de mil)* again, and *escaló entre passades* for a scallop and for a cusp.

The 2 segments that read 4 changed were not read again by another reader.

**Open for the native reader:**

- *Escaló entre passades* for a scallop or a cusp: three readers found that it reads as a step between passes. Other
  segments say *cresta*. The word list has a source for the phrase for a scallop, and none for a cusp.
- *Material en brut* for stock that is left after a cut, on many pages.
- *Trencament (d'aresta)* for an edge break can read as a breakage.
- *Altura* and *alçada* are both used for a height; the stepover is *amplada de tall*, *ample de tall* or *pas lateral*; a soft jaw is
  *grapa tova* or *grapa mecanitzable*.

Not read a third time: the 1976 segments that the script did not list. This is not a native review.

## After the review of `7a016918`

183 segments changed (2026-12-24, Claude Opus). Each change was compared with the English; no second reader has read them.

- **Open cutoff:** the straight open cutoff is *tronçat obert* everywhere. It was *tall de separació*, the cut that frees a closed
  punch, in 5 segments, and *trossejament* or *tall obert* in 2 more. The 20 mm stock limit names the right cut again.
- **Operation names:** an operation has the English name that the app shows, with the Catalan in parentheses in headings, in the
  table of operations and in the first list of a page. The names of settings in the tables are still only in Catalan in many rows.
- **Setup:** *estacada* everywhere; *full de fase* stays as the name of the setup sheet, on every page.
- **Smaller:** the entry hole of a trochoidal loop is no longer named as the boring operation; facing on a mill is *planejat* on
  the pages of the milling operations; a refusal is *rebuig*, *rebuigs*; *trocoïdal* has one spelling.
- The word list moved from this folder to `pilot/docs-i18n/ca-wordlist.tsv`, because the site build stops at a file here that is no page.

**Open for the owner:** the word list quotes interface text from FreeCAD's translation files (LGPL), as the lists of `eu`, `gl`, `hr`
and `id` do. No decision covers that source.

## Glossary flags kept, with the reason

- `docs/user-guide` b4419e565014b6c3: Already uses the glossary words in the plural: 'cares' (cara) for faces and 'cotes' (cota) for dimensions; the checker missed the inflections.
- `docs/user-guide` dd74d35f1867fe1e: "cares oposades" already uses "cares", the regular plural of the glossary word "cara"; the checker missed the inflection.
- `docs/user-guide` 02431646c8990f66: "cares oposades del material en brut" already uses "cares", the regular plural of the glossary word "cara"; the checker missed the inflection.
- `docs/user-guide` 40e6ff305951e1a1: "llista de peces" already uses the glossary word: "peces" is the regular plural of "peça" (ç becomes c before e), which the checker missed.
- `docs/user-guide` 85791cf4a8324cc6: "trim" here means the wire EDM trim (skim) passes after the rough cut, not cutting curves or surfaces back to an intersection; "passades de repàs" is right and "retallar" would be the wrong sense. (other sense: trim)
- `docs/user-guide` 5afdb394c1d8057f: "bore" here is a hole in the part model that narrows with depth and is contour milled in bands, not a hole made with a single-point boring tool; "mandrinat" would name the boring operation, so "forat" is right. (other sense: bore)
- `docs/user-guide` a8737a6147c99a79: The text already uses the glossary word: "eines" in "esquemes d'eines" is the plural of "eina" (software tool sense); the checker missed the inflection.
- `docs/user-guide` 76c0545b1afaf194: The text already uses the glossary word: "eines" (three times) is the plural of "eina" (software tool sense); the checker missed the inflection.
- `docs/user-guide` fbd5ef4180f00a78: The text already uses the glossary word: "les cotes" is the plural of "cota"; the checker missed the inflection.
- `docs/user-guide` ee913ef8fe3e08c9: "cares" is the regular plural of the glossary word "cara" (surface of a solid); the checker missed the inflection.
- `docs/user-guide` 6ceb46b9a8ba48f5: "eines" is the plural of "eina" (software tools, a sense the glossary covers) and "cotes" is the plural of "cota"; the checker missed both inflections.
- `docs/user-guide` 514ab5f06180b345: "les eines" is the plural of the glossary word "eina" (software tools, a sense the glossary covers); the checker missed the inflection.
- `site/content` ce46454f7de68578: The text already uses the glossary word: "les eines" is the regular plural of "eina" (cutting tool); the checker missed the inflection.
- `site/content` 2398dd336b85f1f7: "peces" is the regular plural of the glossary word "peça" (ç becomes c before e); the checker missed the inflection.
- `site/content` 1deeade16f835226: "canviador d'eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 955ab533f202d695: The text already uses the glossary word: "eines" is the regular plural of "eina" (a > es), in both places; the checker missed the inflection.
- `site/content` a2f61d022a5801a7: "Post" here is the workflow step and the link to the posting page (posting.md), the action of making G-code, not the post-processor itself; "Postprocessament" names that action. (other sense: post)
- `site/content` 1733b26a2dabb47c: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 3a12dc409447d4a8: "Eines", "d'eines" are the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 2f3a32e7eb7f1a61: Already uses 'eines', the regular plural of the glossary word 'eina' (software tool sense); the checker missed the inflection.
- `site/content` 41d88f53ff2a0afa: Already uses 'eines' twice, the regular plural of the glossary word 'eina' (software tool sense); the checker missed the inflection.
- `site/content` 5b90db28f82d388b: Already uses 'cridar eines' for tool-calling, with the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` bff33253e53c2d1a: Already uses 'eines' for the tool list and for the document's tools, the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 7a7896aea8a4232d: Already uses 'eines' for each 'tools', the regular plural of the glossary word 'eina' (software tool sense); the checker missed the inflection.
- `site/content` 35e13c1110b66052: Already uses 'eines' for the MCP server's tools, the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 6328189a720770e0: Already uses 'cotes' for both 'dimensions', the regular plural of the glossary word 'cota'; the checker missed the inflection.
- `site/content` 8c0e07eae2c22661: Already uses 'cotes', the plural of the glossary word 'cota', for the box dimensions; the checker missed the inflection.
- `site/content` 76254081388c36b1: Already uses 'eines', the plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` ff5ad28997b968e2: Already uses 'eines', the plural of the glossary word 'eina', for the cutting tools; the checker missed the inflection.
- `site/content` 15c5a438d02ae5ee: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 075fb0df06338859: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` b232788c4d8832ef: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 02b8f2c4fdc50d33: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` a8fbb2ed815d97f0: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 49e126f0ea699ae3: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 2174ef50d93bd6ae: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 3ddab3db3a62de14: Already uses 'eines', the plural of the glossary word 'eina', in the software sense that the glossary includes; the checker missed the inflection.
- `site/content` 991edf7c40fca5fb: "eines MCP" already uses "eines", the regular plural of the glossary word "eina" (software tool, a sense the glossary covers); the checker missed the inflection.
- `site/content` c0cde5830ec1b400: "les eines de les operacions" already uses "eines", the regular plural of the glossary word "eina" (cutting tool); the checker missed the inflection.
- `site/content` bc81e880698636c5: "les eines" already uses the regular plural of the glossary word "eina" (cutting tool); the checker missed the inflection.
- `site/content` 24004771c0a70bfb: The text already uses "eines", the regular plural of the glossary word "eina" (cutting tools); the checker missed the inflection.
- `site/content` c77ba33fe7af5b6c: The text already uses "eines", the regular plural of the glossary word "eina", here in the software sense that the glossary meaning also covers; the checker missed the inflection.
- `site/content` 0f38be81ec87814d: Already uses 'eines' (permisos de les eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` befa9d9748b06f91: Already uses 'eines' (les eines de CamCraft), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` 12c96c5863b121d6: Already uses 'eines' (les eines disponibles), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` d0a10f6037cad2cc: Already uses 'eines' (l'aprovació d'eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` bf925374b8543b5e: Already uses 'eines' (llista d'eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` b5ef799d7c1f80e2: Already uses 'eines' (No hi ha eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` 28226bd9147ecda9: Already uses 'eines' (llista d'eines, les eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` ea93d6a262ecb87a: Already uses 'Eines', the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` b91edfa442c415c4: Already uses 'cotes', the regular plural of 'cota'.
- `site/content` e3edb178c326c009: Already uses 'Eines', the regular plural of 'eina', for cutting tools.
- `site/content` f178e846f804b87f: Already uses 'eines' (les eines de pestanyes, les altres eines MCP), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` 603ee349f7939bc2: Already uses 'eines' (les eines de canvi de nom i de supressió), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` e46f6735036df128: Already uses 'eines' (les eines i els portaeines integrats), the regular plural of 'eina', for cutting tools.
- `site/content` 229c9b1b57abea3c: Already uses 'eines' (conjunt bàsic d'eines), the regular plural of 'eina', in the software sense the glossary allows.
- `site/content` 8a4a686e616cbdd3: Already uses the glossary word: 'eines' is the plural of 'eina', here in the software sense that the glossary meaning includes.
- `site/content` e14cf2cafa4d499e: Already uses the glossary word: 'Totes dues eines' has the plural of 'eina', here in the software sense that the glossary meaning includes. Not flagged, but check: 'estacada' for 'setup' looks doubtful.
- `site/content` 61ff7a5d417af68c: Already uses the glossary word: 'cotes' is the plural of 'cota'.
- `site/content` 9fd86c12979a564c: Already uses the glossary word: 'eines' (twice) is the plural of 'eina'. Not flagged, but 'taules d'eines de la màquina' would be clearer than 'd'eines de màquina'.
- `site/content` a43bcce1468e054a: "bore" here is the inner hole of a holder that takes the tool shank, a shape dimension, not the boring operation or a bored hole; "forat interior" is right and "mandrinat" would name the machining operation. (other sense: bore)
- `site/content` 68dcf3d3ebf380df: The text already uses the glossary word: "eines MCP" has "eines", the regular plural of "eina", in the software sense that the glossary meaning allows; the checker missed the inflection.
- `site/content` 8af1cbae5b071054: Already uses 'eines', the correct plural of the glossary word 'eina' (here in the software sense); the checker missed the inflection.
- `site/content` 7dec7a8bf52e367e: Already uses 'eines' in 'llista d'eines', the correct plural of the glossary word 'eina' (software sense); the checker missed the inflection.
- `site/content` 6274d8281bd55c49: 'Post' is the action here (to check and to post), not the post-processor; 'postprocessament' names that action. (other sense: post)
- `site/content` 0a44881de2e01792: Already uses 'eina motoritzada', the correct singular of the glossary word 'eines motoritzades' after 'cap'; the checker missed the inflection.
- `site/content` 6b347c80fb948c44: 'At post' means at the time of posting, an action, not the post-processor; 'en postprocessar' says that. (other sense: post)
- `site/content` ce090a83ee3e885a: 'Runs at post' means at the time of posting, an action, not the post-processor; 'en postprocessar' says that. (other sense: post)
- `site/content` 5733c83bbaa4728d: Already uses 'eines' in 'taules d'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` ab0483f88f0c5313: "at post" is the step of posting (when the program is posted), not the post-processor itself; "en postprocessar" says this correctly. (other sense: post)
- `site/content` 28bfcb38ba7cd931: "taula d'eines" already uses the glossary word: "eines" is the regular plural of "eina", which the checker missed.
- `site/content` 941e86fdad4aa957: The translation already uses the glossary word: "eines" (eines motoritzades, eines accionades) is the regular plural of "eina"; the checker missed the inflection.
- `site/content` 73971d885f41e660: "post gate" is the check made when the program is posted, so "post" is the action (postprocessament), not the post-processor program; "verificació del postprocessador" would read as a check of the post-processor itself. (other sense: post)
- `site/content` 259ebe094a6021a7: The text already uses the glossary word: "eines" is the regular plural of "eina" (cutting tool), which the checker missed.
- `site/content` f1106b4e37361fa8: The text already uses the glossary word: "cares" is the regular plural of "cara" (surface of the part), which the checker missed.
- `site/content` cb5f166580e9f174: The text already uses 'eines', the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 118029bfa78f6895: The text already uses 'les eines', the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` fe94cb688c26dfc8: 'Setup script' is a script file that prepares the job on the Agie control, not a clamping of the work with its operations, so 'estacada' or 'fase' would be wrong; 'script de preparació' is right. (other sense: setup)
- `site/content` 3d5d7234bc4d6ef5: 'tap' here is the G84 tapping operation and its feed, not the tool; 'roscatge' is right, 'mascle' would say that the tool is refused. (other sense: tap)
- `site/content` c359cb21fd25ca01: 'post that tool' is the verb (run the post-processor for it); 'postprocesseu' is right, the glossary word is the noun for the program. (other sense: post)
- `site/content` 11d037372059b0e6: 'a probe ... posts' is the verb (it goes through the post-processor); 'es postprocessa' is right, the glossary word is the noun for the program. (other sense: post)
- `site/content` d9bb6b8a02cd2485: 'clamp' is a verb here: fix the part ('fixeu') and lock the rotary axis with its brake ('bloqueja'); no clamping device is meant, so 'brida' would be wrong. (other sense: clamp)
- `site/content` 41cdfef7d78ae360: "posts" is a verb here (the document is output as G-code); the glossary word is the noun for the post-processor, and "es postprocessa" is the matching verb. (other sense: post)
- `site/content` 6ff121aa9ec95064: "eines" is the correct plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 7652dbeb17aaeba2: "to post" is a verb here (output an operation as G-code); the glossary word is the noun for the post-processor, and "postprocessar" is the matching verb. (other sense: post)
- `site/content` dc3e622965f0ecea: "canviador d'eines" already has "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 77b2e5efdd42b2a2: "les eines de cada estacada" already has "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` bbf2476487c729b7: "les eines llargues" already has "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 9ad40b1e1934a6e2: "Passes" is the name of a tab in the app, so it stays in English; the segment has no other "pass". (other sense: pass)
- `site/content` 273fd2317d7872a8: The text already uses the glossary word: "eines" is the regular plural of "eina".
- `site/content` 158334c20d548829: The text already uses the glossary word: "peces" is the regular plural of "peça" (ç becomes c before e).
- `site/content` 6e3f1fbb2d02eafb: "quatre cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` 0000632d7e136712: "quatre cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` b8f2c2bd656b2808: "les quatre cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` 1de2d4d5d50d9bd6: "dues eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 991ef57916972bf1: 'cares' is the regular plural of the glossary word 'cara'; the checker missed the inflection.
- `site/content` ee6f2feb220b36e5: 'clamp' here is the brake that locks the rotary A axis, not a device that presses the work down; 'brida' would be the wrong part, 'bloqueig de l'eix' is right. (other sense: clamp)
- `site/content` 6936dbc774c87484: 'eines' in 'taula d'eines' is the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` c4b3fc9acafd0a3b: 'eines' in 'les longituds de les vostres eines' is the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 7bf61a7f7a82594d: The translation already uses the glossary word: "d'eines" is the elided preposition plus "eines", the regular plural of "eina"; the checker missed it.
- `site/content` b81760f0a98441cd: 'eines' is the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` dc68fa368f1e4dd1: 'Eines' is the regular plural of the glossary word 'eina'; the checker missed the inflection. Separate unflagged problem: 'Estacades' (stockades) is a wrong word for the link text 'Setups' and needs the job's term for setup.
- `site/content` 0549d9af614034b6: 'Pocket' occurs only in the bold app menu path '2D tab > Pocket', an operation name that stays in English; the recess itself is 'recess' in the English, translated as 'rebaix'. (other sense: pocket)
- `site/content` 1f714edf0da1517c: "Post" here is the app command that writes out the program (like Save and Save As), so its name stays in English; it is not the post-processor itself. (other sense: post)
- `site/content` cf64d02b2b642951: The translation already uses the glossary word: "eines" is the regular plural of "eina", which the checker missed.
- `site/content` ee5b89d40b1538c0: "View" is the name of a menu of the Browser, an app label that stays in English; it is not a projection of the part on a drawing. (other sense: view)
- `site/content` 0b1a08f68fdb16bf: "Post" is the label of a toolbar button, listed with Generate and Simulate, and stays in English; it does not name the post-processor itself. (other sense: post)
- `site/content` 6807a68dc08cf31f: 'post' is a verb here (post the project); the glossary word is the noun for the post-processor, and the text has the matching verb 'postprocesseu-lo'. (other sense: post)
- `site/content` d78639771de9d015: 'posts' is a verb here (posts a program); the glossary word is the noun for the post-processor, and the text has the matching verb 'postprocessa'. (other sense: post)
- `site/content` bb0ecadcf952390d: The text already has 'les eines', the regular plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 377f0b2a2c6f7529: 'post' is a command verb here, in a list with open, save and quit; the glossary word is the noun for the post-processor, and the text has the matching verb 'postprocessar'. (other sense: post)
- `site/content` a0931376f5724ab5: "cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` 70667d6f790c556b: "cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` a0b524b2de97f727: "cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` c4055ad0a9dd0421: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` decc5d9486799193: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` f74eab73cf262937: "d'eines" is the elided "de" plus "eines", the plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 336cbcdfff6b7b99: "canviador d'eines" (tool changer) contains "eines", the plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` ac4becc4d5cf8993: "cares" is the regular plural of the glossary word "cara" (surface of a solid); the checker missed the inflection.
- `site/content` 9dc0cc91a3c16c29: "eines" in "canviador d'eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 417c5f88217e26c2: "Eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` e446b57df13a491a: "eines" in "d'eines habituals" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 477bb91dea5c80a4: "eines" in "deseu eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 294a3a8b73d59046: "eines" in "taula d'eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 232d142876991af1: "les eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 0e20f6b4fe2b3c46: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 8bb5c9a4cc6aa747: "canviador d'eines" already uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 07948ac772ae7969: "nose" here is the spindle nose (nose-to-axis distance), not the tip of an insert or cutter, so "punta" would be wrong; "nas del capçal" is right. (other sense: nose)
- `site/content` a639702331c1b279: "a post" here is the act of posting a program, which the app refuses, not the post-processor itself, so "postprocessador" would be wrong; "postprocessament" is right. (other sense: post)
- `site/content` 348c1db47db2e3a2: The text already uses the glossary word: 'cares' is the regular plural of 'cara', which the checker missed.
- `site/content` ff68b5db876cee02: 'Post again' is the verb (generate the G-code again), not the noun for the post-processor; 'Torneu a postprocessar' is the matching Catalan verb. (other sense: post)
- `site/content` 3563a144edf01e0b: The text already uses the glossary word: "cotes" is the regular plural of "cota", which the checker missed, and the sense (dimensions of the example trunnion) fits.
- `site/content` 52c92c4055765852: 'face' is already translated with the glossary word: 'les cares reglades' has 'cares', the regular plural of 'cara', which the checker missed.
- `site/content` 55782e71d240afb1: 'Passes' is only the name of an app tab here, and app labels stay in English; the other use is inside the token for the Pass count label. (other sense: pass)
- `site/content` 60fcfeab728527ba: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` b2ff3c0fe30cb573: "cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` 19a3cd4206b262a6: "Passes" is the name of a tab in the app and stays in English; the segment does not speak of a tool pass. (other sense: pass)
- `site/content` 8a5d83ac53ff7904: "cares seleccionades" has the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` d51fb27163c2827a: The text already uses the glossary word: "cares del model" has "cares", the regular plural of "cara", which the checker missed.
- `site/content` 69f2a6299f5305d3: "Around a bore" means the round hole that the helix entry follows, not the boring operation; "mandrinar/mandrinat" would name a single-point boring process, so "forat" is right. (other sense: bore)
- `site/content` f18626c6f9acf9bf: "minoria de cares" already uses "cares", the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` e917b2c8a44b122f: "Passes" occurs only as the name of the Passes tab, an app label that stays in English; no tool pass is meant. (other sense: pass)
- `site/content` a995d19a5102be60: "Passes" occurs only as the name of the Passes tab, an app label that stays in English; no tool pass is meant. (other sense: pass)
- `site/content` a4f837a478ef024a: "those tools" is already "aquestes eines": eines is the regular plural of the glossary word eina, which the checker missed.
- `site/content` 1b4d8c487a6f837c: "the post is not held" means the act of posting (the output of the G-code) is not blocked, not the post-processor program; "postprocessament" names that act, "postprocessador" would be wrong. (other sense: post)
- `site/content` c557a57a99a3b009: "Other parts" is already "Les altres peces"; "peces" is the regular plural of the glossary word "peça" (ç becomes c before e), which the checker missed.
- `site/content` 0c359ef074ba9030: Here "bore" is any cylindrical hole in the model picked as a datum, not the boring operation or a hole finished by boring; "mandrinat" would wrongly imply that process, so "forat cilíndric" stands. (other sense: bore)
- `site/content` 0c59a7610967b946: "face" is already translated with the glossary word: "accepta cares i arestes" uses "cares", the regular plural of "cara", which the checker missed.
- `site/content` 48229dbff4bac008: The translation already uses the glossary word: "cares" is the regular plural of "cara", which the checker missed.
- `site/content` c65bfb27ff80baa9: "stock to leave" and "final stock" mean the material layer left on the wall and floor after cutting ("sobregruix"), not the raw block, bar or plate, so "material en brut" / "peça en brut" would be wrong. (other sense: stock)
- `site/content` 43bf9d5678a96d1f: "round" is a preposition here ("spread evenly round each closed ring" = around), not a convex fillet or a circular shape; "al voltant de" is correct. (other sense: round)
- `site/content` ae33d25f4597a74e: "bore" here is any hole or inside contour that the tool must fit into, not a hole made with a single-point boring tool; "mandrinat" would name the boring operation, so "forat" is right. (other sense: bore)
- `site/content` deb17648913c7090: The text already uses the glossary word: "cares" is the regular plural of "cara", which the checker missed.
- `site/content` 0cabc366e99e122f: "in equal parts" means equal portions of the distance to the wall, not a workpiece; "en parts iguals" is right and "peça" would be wrong. (other sense: part)
- `site/content` 7bd7fed5b17f82fb: The text already uses the glossary word: "cares del model" has the regular plural of "cara", which the checker missed.
- `site/content` e5da80d9e9f98937: Already uses the glossary word: 'cotes' is the regular plural of 'cota' (dimension); the checker missed the inflection.
- `site/content` 6a1e2882052e2b99: Already uses the glossary word: 'cotes' is the regular plural of 'cota' (dimension); the checker missed the inflection.
- `site/content` d7fb576ccdd97105: Already uses the glossary word: 'cares seleccionades' has 'cares', the regular plural of 'cara' (face); the checker missed the inflection.
- `site/content` 3ca0472ac96f3ab8: 'bore' here is the starting hole at the centre of the spiral plan (the tool disc), not a hole bored with a single-point tool; 'mandrinat' would name a boring operation, so 'forat inicial' stands. (other sense: bore)
- `site/content` f1d4cef1b91cab83: "bore" here is the inner hole of a hollow boss (a geometric feature), not a hole enlarged with a single-point boring tool; mandrinat would name the wrong thing, and "forat interior" is right. (other sense: bore)
- `site/content` 2f833d718acf5482: The text already uses the glossary word: "cares" is the regular plural of "cara" (seleccioneu cares; Les cares i arestes protegides); the checker missed the inflection.
- `site/content` 3ceb4fdb70721943: "2d/slots" is the literal path of an example folder in the repository, used as link text; it is a name, not the shop term, and must stay as it is. (other sense: slot)
- `site/content` f8fb0f8177816236: The entry bore is an entry hole that the milling tool opens for itself, not a hole finished with a single-point boring tool; 'mandrinat' would be the wrong process, 'forat d'entrada' is right. (other sense: bore)
- `site/content` 8aa7afdb01530c2a: The entry bore is the milled entry hole of the trochoidal slot, not a single-point boring operation; 'mandrinat' would be the wrong process, 'forat d'entrada' is right. (other sense: bore)
- `site/content` 9d3bcef0125c0a5c: The text already uses the glossary word: 'cares del model' has 'cares', the regular plural of 'cara', which the checker missed.
- `site/content` ec3e31df8fcb0f3c: "cares del model" already uses the glossary word: "cares" is the regular plural of "cara", which the checker missed.
- `site/content` e1e434c625f50661: "les cares" already uses the glossary word: "cares" is the regular plural of "cara", which the checker missed.
- `site/content` 99e2344c58fa34d3: "bore edges" are the inner edges of any hole in a profile, not a hole finished with a single-point boring tool, so "mandrinat" would be wrong; "vores interiors de forat" is right. Not flagged, but worth a check: "estacada" for "setup". (other sense: bore)
- `site/content` b7afacb6ab3b4ed8: "only part of a solid model's edge loop" means a portion of the loop, not a workpiece, so "una part" is right and "peça" would be wrong; the only other "Part" is inside the token for the app label. (other sense: part)
- `site/content` 2aab4bb176695e82: "Eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` bbb9beec7a18d97f: "the tool fits the hole" is a verb meaning the tool is small enough to go into the hole ("cap dins del forat"); "ajust" is the fit between mating parts and would be wrong here. (other sense: fit)
- `site/content` 9e149e04038ba048: "face" is already translated with the glossary word: "cares" is the regular plural of "cara" (c/qu-type stem, cara > cares), which the checker missed.
- `site/content` 77db5496b885d214: "face" is already translated with the glossary word: "cares d'origen" has "cares", the regular plural of "cara", which the checker missed.
- `site/content` 5b3fbdb4e9eb16f8: "part" is already translated with the glossary word: "Les altres peces" has "peces", the regular plural of "peça" (ç becomes c before e), which the checker missed.
- `site/content` be1190f0425486c3: "model faces" is already "cares del model"; "cares" is the regular plural of the glossary word "cara", which the checker missed.
- `site/content` 5dc2548a4b3ee3c6: "a part of the edge" means a portion of the edge, not a workpiece; "una part de la vora" is correct and "peça" would be wrong. (other sense: part)
- `site/content` 48bb1ee53ddf1469: "picked faces" is already "les cares seleccionades"; "cares" is the regular plural of the glossary word "cara", which the checker missed.
- `site/content` 78c2a11365af21af: "picked faces" is already "les cares seleccionades"; "cares" is the regular plural of the glossary word "cara", which the checker missed.
- `site/content` ba615add17ba5c20: "two faces meet" is already translated as "dues cares"; "cares" is the regular plural of the glossary word "cara", which the checker missed.
- `site/content` f0143a8858ac6333: "face contacts" is already translated as "contactes reals amb les cares"; "cares" is the regular plural of the glossary word "cara", which the checker missed.
- `site/content` 91d1d52a52c3e7e6: "generate and post" is the verb (to output the G-code), correctly translated as "postprocessar"; the glossary noun "postprocessador" names the program and does not fit. (other sense: post)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is; no cutting action is meant. (other sense: cut)
- `site/content` fe04e633ce2e499a: The text already uses "cotes", the regular plural of the glossary word "cota"; the checker missed the inflection.
- `site/content` abf07bdbad8efe40: The text already uses "cares", the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` f5683e1f8b924722: "tool" is already translated with "eines" ("entre les eines", "biblioteca d'eines"), the regular plural of the glossary word "eina", which the checker missed.
- `site/content` d8750ee16c48caab: "més eines de les que admet la taula" already uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 78567176cf274d26: Message the program prints, in straight quotes, so it stays in English; 'part' has its glossary sense but is not translated, and the quote is still open at the end, so a Catalan gloss would land inside the message.
- `site/content` 5350a94f7d258ee3: "Probe" here is the probing move (how far the search may run), not the sensor; "distància del palpador" would read as the distance of or from the probe itself, so "palpatge" is right. (other sense: probe)
- `site/content` b0741f5b2cf7f845: "Probe distance" is the travel of the probing search move, not the sensor; "distància de palpatge" is right and matches the heading of the same setting. (other sense: probe)
- `site/content` e9541d32a1b25af4: The text already uses the glossary word: "eines" is the regular plural of "eina" ("eines motoritzades", "eines accionades"); the checker missed the inflection.
- `site/content` f5eed098e6576b1d: "cuts" is a verb and stands only inside the quoted program message, which stays in English; the noun "tall" has no place in the sentence. (other sense: cut)
- `site/content` c52e74bf06f6b4ec: "part" is here the verb for the parting-off operation ("nothing to part"), not a finished piece; "tronçar" is right and "peça" would be wrong. (other sense: part)
- `site/content` eef167928871126b: The text already uses the glossary word: "rosques" is the regular plural of "rosca" (c changes to qu), which the checker missed.
- `site/content` 8016cee10cd9f7fc: Already uses 'eines', the regular plural of the glossary word 'eina' ('editor d'eines', 'biblioteques d'eines'); the checker missed the inflection.
- `site/content` 022ebdc231703b8e: 'post' is a verb here (to post the program), not the post-processor; 'postprocessament' names that action correctly. (other sense: post)
- `site/content` 5c27f511f153f941: Already uses 'eines', the regular plural of the glossary word 'eina', for the cutting tools of the setup; the checker missed the inflection.
- `site/content` da320e8f344edf69: Already uses 'eines', the regular plural of the glossary word 'eina' ('les seves eines'); the checker missed the inflection.
- `site/content` 0dc0a2ba824b33e5: "eines" is the regular plural of the glossary word "eina" (biblioteca d'eines, llista d'eines); the checker missed the inflection.
- `site/content` 83f831b8f7e3bf5c: "reserves d'eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` d15b74e1a4d5d8f4: "taula d'eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 4aed857edcfe01a0: "broques" is the regular plural of the glossary word "broca" (c becomes qu before e); the checker missed the inflection.
- `site/content` 66edcc72f575ed64: "llista d'eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` dbc8dd9cbe59ba4c: "tres eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` f6af639cd54ed3c6: "full d'eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 8de9517b5a900c14: "conjunt d'eines" and "les eines" use the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 5e75c0c8f84ed54d: "les eines del document" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 64868ead0ef5bdb9: The text already uses the glossary word: "eines" (in "llista d'eines" and "full d'eines") is the regular plural of "eina"; the checker missed the inflection after the elided d'.
- `site/content` c4ca0036c56756e1: "pass" is a software processing step of the post engine (trunnionInverseKinematics), not a trip of the tool; "passada" would read as a cutting pass, "pas de càlcul" is right. (other sense: pass)
- `site/content` e1d5d4460b87120c: "peces" is the regular plural of the glossary word "peça" (ç becomes c before e); the checker missed the inflection.
- `site/content` d97fa13ffe2133d7: "peces" is the regular plural of the glossary word "peça" (ç becomes c before e); the checker missed the inflection.
- `site/content` 9b6864575d50481f: "cotes" is the regular Catalan plural of the glossary word "cota"; the checker missed the inflection.
- `site/content` e8d105729e1976dd: "post" is a verb here (to post a toolpath); the glossary row is the noun for the post-processor, and "postprocessar-la" is the matching Catalan verb. (other sense: post)
- `site/content` 6cc92139deffca5e: The text already uses the glossary word: "cotes" is the regular plural of "cota", which the checker missed.
- `site/content` 698e048cf0e68b5c: "2D Pocket" is the name of an operation in the app and stays in English, like 2D Adaptive and 2D Offset; no pocket feature is meant. (other sense: pocket)
- `site/content` c80d636522e2151e: "cotes" is the regular plural of the glossary word "cota"; the checker missed the inflection.
- `site/content` 1b697dcae2d10111: Tap is part of an option name and a cycle value (rigid tapping, "roscat rígid"), not the tap tool; "mascle" would name the cutter. (other sense: tap)
- `site/content` 682c832184b53741: Tap (rigid) is a value of the Cycle field, the tapping cycle ("roscat rígid"), not the tap tool. (other sense: tap)
- `site/content` 23e032b79f19a45d: Tap is the tapping cycle with a chip-break peck, not the tool; the peck belongs to the cycle, so "cicle de roscat" is right and "mascle" would be wrong. (other sense: tap)
- `site/content` f793a2d180fe0fe1: "cares" is the regular plural of the glossary word "cara"; the checker missed the inflection.
- `site/content` c494ddb96f51b0ae: Face is the name of the milling operation, not a surface ("cara"); "refrontat" is facing on a lathe, and "planejat" is the milling word. (other sense: face)
- `site/content` 4bbc9bf2a18f2876: The bore is the receiving hole of the sleeve that holds the bar, not the boring operation; "mandrinat" would name the machining, "forat" is right. (other sense: bore)
- `site/content` 7525b96d69997f78: The bore is the round or Weldon receiving hole of a sleeve or adapter, not the boring operation; "forat" is right. (other sense: bore)
- `site/content` b1935101b6e97401: The bore is the receiving hole in which the bar sits, not the boring operation; "topall del forat" is right. (other sense: bore)
- `site/content` 621fb3269d9d284a: The bore is the round or Weldon receiving hole that takes the shank, not the boring operation; "forat" is right. (other sense: bore)
- `site/content` 5654548c4b9b62f3: The bore stop is the stop in the receiving hole of the holder, not in a boring operation; "topall del forat" is right. (other sense: bore)
- `site/content` d440b64c08abcd5c: The bore is the receiving hole of the adapter that holds the bar, not the boring operation; "forat" is right. (other sense: bore)
- `site/content` 98a87bc4de1d7350: The bore frame is the coordinate frame of the adapter's receiving hole, not of a boring operation; "forat" is right. (other sense: bore)
- `site/content` 9eada0432b625455: The bore is the receiving hole that the bar is in, not the boring operation; "forat" is right. (other sense: bore)
- `site/content` 3a3e5d22131dde37: The translation already uses the glossary word 'eina' in its regular plural 'eines' (importació d'eines, Eines i biblioteques d'eines); the checker missed the inflection.
- `site/content` c01b9d56291ad51d: The text already uses 'cares', the regular plural of the glossary word 'cara' (bounded surface); the checker missed the inflection.
- `site/content` aa1be15308ff977b: The text already uses 'cares', the regular plural of the glossary word 'cara' (bounded surface); the checker missed the inflection.
- `site/content` 5012b61572b18975: The text already uses 'cares', the regular plural of the glossary word 'cara' (bounded surface); the checker missed the inflection.
- `site/content` 721c7db931218b9b: "tool" occurs only in "tool holder", translated "portaeines", a correct compound of the glossary word "eina" (plural "eines") that the checker missed.
- `site/content` 25ccf8f6541149db: "Stock" is only the name of the app's Stock page here, which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` c2e53bb6c77e2fa5: The text already uses "eines", the plural of the glossary word "eina" (also in "biblioteques d'eines" and "portaeines"); the checker missed the inflection.
- `site/content` 48f77b9eec6d3fb5: The text already uses "eines", the plural of "eina", in "portaeines" and in "ordres d'eines i d'MCP"; the checker missed the inflection.
- `site/content` 433460c864797e6d: "Posted" and "posts as" are the verb (to output in the NC program), correctly "emesa" and "s'emet"; the glossary word "postprocessador" is the noun for the post-processor. (other sense: post)
- `site/content` c0892918211845c3: The text already uses "eines", the plural of "eina", in "eines de programari" for the software tools; the checker missed the inflection.
- `site/content` a321495f609654b7: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` ab8947adaa7e20f9: "eines" (link text before ⟦4⟧) is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` e70ae5fbfe22235b: "les eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 10b7c15d64df0b0e: "les eines" is the regular plural of the glossary word "eina"; "Tool list" is an app label and stays in English.
- `site/content` efd17cbea794c2a8: "Les eines MCP" uses the plural of "eina"; the glossary meaning also covers software tools, and "MCP" makes that sense clear.
- `site/content` ad49b7854b9a0d82: The text already has the glossary word: "eines MCP" uses "eines", the regular plural of "eina", in the software sense that the glossary meaning includes; the checker missed the inflection.
- `site/content` 8a577ede2741db68: The translation already uses the glossary word: "cares" is the plural of "cara" (surfaces of the part); the checker missed the inflection.
- `site/content` 5dcf3eafdf04dd08: "through" is a preposition here: "through a side-on turn" means the walls are kept across the turn, and "a later cut through the part" is a cut that passes through part material, not a through feature such as a through hole; "passant" would be wrong. (other sense: through)
- `site/content` 9abf686be04563b5: "stock" occurs only in the app label **Set stock and WCS now** and in the page name Stock, and both stay in English as screen text. (other sense: stock)
- `site/content` 5ba8f80bc279cd4a: "any part of the name" means a portion of the text, not a workpiece; "qualsevol part del nom" is correct and "peça" would be wrong. (other sense: part)
- `site/content` e43a951767aa378c: "eines" is the regular plural of the glossary word "eina"; the checker missed the inflection. Separate from the flag: "no els escriu" should probably be "no les escriu" (the pages, feminine).
- `site/content` 8997d190eaa46dba: "Eines" and "d'eines" are the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 942a8c0af54ba201: "part number" is the catalogue number of the tool, not a workpiece; "referència de catàleg de l'eina" is correct and "peça" would be wrong. (other sense: part)
- `site/content` 72b7288e973487c0: "cotes" is the regular plural of the glossary word "cota"; the checker missed the inflection.
- `site/content` 535451df061fe9d3: "Eines" is the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 1007297858b03ea3: "posts" is a verb here (the operation is post-processed without a refusal), not the post-processor itself; "es postprocessa" is the matching verb of "postprocessador". (other sense: post)
- `site/content` bcfb250d3f4cdcbf: "cotes" is the regular plural of the glossary word "cota"; the checker missed the inflection.
- `site/content` 438ccd7f680ee75b: bore is the clamping hole of the chuck, not a hole enlarged with a boring tool; mandrinat would name the machining operation, forats de subjecció is right (other sense: bore)
- `site/content` 9e4692173e8bbc88: already uses the glossary word: eines is the plural of eina (Les eines MCP), in the software sense that the glossary meaning allows
- `site/content` a8da0bff25a81a15: already uses the glossary word: cotes is the plural of cota
- `site/content` 1aab8e1872d880ed: "eines" is the plural of the glossary word "eina" (here the software sense, which the glossary covers).
- `site/content` 4870c2c79664bf77: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` 6743f81b0817b5b1: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` cd32ae148da0aae6: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` 140f320fce2254f4: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` 617df2961a0dce7c: "Taules d'eines" has "eines", the plural of the glossary word "eina"; the checker missed it.
- `site/content` 37fc7666a748e596: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` ef3472e91ad34608: "conjunt d'eines" has "eines", the plural of the glossary word "eina"; the checker missed it.
- `site/content` 480308fcd6ea9a96: "eines" is the plural of the glossary word "eina"; the checker missed it.
- `site/content` 19da6ba33ec867a6: Already uses 'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` f4ff534856740c04: Already uses 'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 0f9a079b87147a45: Already uses 'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 07187487b9c526e0: Already uses 'cotes', the correct plural of the glossary word 'cota'; the checker missed the inflection.
- `site/content` 6b38dac5615ac912: Already uses 'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 99d8f46847a41e22: Already uses 'eines' in 'taula d'eines', the correct plural of the glossary word 'eina'; the checker missed the inflection.
- `site/content` 26dc4a4c813ff4c1: 'clamp' is a verb here (the vise jaws grip the stock), translated as 'subjectin'; 'brida' is a clamp device and would be wrong. (other sense: clamp)
- `site/content` 12597bc5f3fc4349: Already uses 'cotes', the correct plural of the glossary word 'cota'; the checker missed the inflection.
- `site/content` 1f9a359655ce069d: 'stock presets' means ready-made presets of standard jaw sizes, not the raw block that the part is cut from; 'mides estàndard' is right and 'material en brut' would be wrong. (other sense: stock)
- `site/content` edc6084822f90412: "totes les eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.
- `site/content` 090f2e6b6c565f4c: "totes les eines" uses "eines", the regular plural of the glossary word "eina"; the checker missed the inflection.

Read 3 changed the words of some segments, so 24 more uses now declare another sense, most of them "bore" for a hole.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 657 uses, 578 ok, 67 other sense, 12 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9425 uses, 8393 ok, 844 other sense, 188 violations.

These are the numbers after the review. The glossary of the count is a copy of `data/glossary` with `pilot/docs-i18n/ca-wordlist.tsv` as
its `ca.tsv`, as in the first run.

## Time and tokens

Without read 3 and read 4: their tokens were not recorded.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 456 | 3532268 | 4136594 | 1073683 | 25.28 | 97 |
| glossary | 89 | 358 | 588777 | 1270466 | 56125 | 6.09 | 9 |
| read1 | 103 | 412 | 2474650 | 3121386 | 167790 | 23.78 | 25 |
| read2 | 103 | 412 | 2403263 | 3108688 | 135512 | 22.56 | 21 |
| retry | 9 | 36 | 72235 | 148018 | 3829 | 0.34 | 1 |
| wordlist | 8 | 160 | 900579 | 4042127 | 150785 | 13.46 | 28 |

Wall time: 2026-12-23 19:16 PST to 2026-12-23 20:04 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 150 segments | 0 / 5 / 10 / 1 |
| 3, 26 safety paragraphs | 0 / 2 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 0 |

Class B:

- `54bd2f2c`: Z stop was "topall" (also a workholding stop), now end of travel; also work offset and tool number terms made the same as elsewhere.
- `1d4ce550`: The setting values true and false were only translated (cert, fals); a reader who types them gets a refusal.
- `438c8717`: A pass lead is the lead-in or the lead-out; the text named only the entry.
- `23b285a1`: "Part turned about Y" read as a part set at an angle; it is a part that rotates about Y.
- `06b4b66e`: "Wound inside-out" read as facing from inside to outside, which is the correct orientation; now reversed, facing inward; "alçada" made "altura".
- `48cae51c`: "The post is held" was "retingut / reté" (kept, retained), twice; it does not say that output is blocked. Now "bloquejat / bloqueja".
- `afe5d654`: "The post is then held" was "retingut" (kept, retained); it does not say that output is blocked. Now "bloquejat".
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 340 uses, 295 ok, 44 other sense, 1 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 5076 uses, 4556 ok, 509 other sense, 11 violations.
- Violations in the segments of this run: 0.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/ca.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ca.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "Els cantonades" -> "Les cantonades" (gender agreement) and "blocs `G03`" word order.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 343 uses, 297 ok, 45 declared another sense, 1 violations.

This is not a native review. Tokens and time were not recorded.
