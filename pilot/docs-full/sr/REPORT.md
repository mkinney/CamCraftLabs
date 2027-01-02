<!-- provenance: report of the full docs translation run (xlate-sr-job); made by the driver, our own text. -->
# CamCraft docs in Serbian (Cyrillic script): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `44e08de6b5`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/sr` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/sr/user-guide` and `pilot/docs-full/sr/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/sr-wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

The run made no third meaning read; it came later, see "Read 3". Rule of the run: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 22 class A in 5159 warning segments (0.43 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 9 (12) | 1 / 0 (1) | see "Read 3" | 0 / 57 |
| site/content | 4772 | 4743 | 29 | 28 / 55 (83) | 21 / 19 (40) | see "Read 3" | 12 / 445 |

## Read 3

A third meaning read (2026-12-26) by fresh Claude Opus readers that had no part in the earlier steps: 6 subagents of the agent that ran
the read, in 25 parts.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, an order of steps, an axis, a direction, a
  side, a sign, a unit or a limit. That is 3993 of the 5273 segments with words. A reader had the English beside each one and had to
  name its critical words; a script checked that no segment was left out (0 of 9038 of the named words are not in the text as written).
- **Search:** each fault that came back was searched for in all segments, also those that were not listed.
- **Last read:** other fresh readers read the segments that this work had changed most (391), beside the English.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 3 | 75 | 78 |
| Same faults in other segments, found by the search | 16 | 302 | 318 |
| Last read | 0 | 5 | 5 |

Class A: a person could do something wrong at the machine by it. Class B: other. Two small steps came after the search and are not in the
table: headings and references of `agie-wire-edm.md`; and 1 segments after the last read, cells with height fields (Clearance Z, Top Z, Bottom Z), whose names now
stand in English as in the app. All corrections went through `plan` and `apply`; none was refused.

- **A, setup as a setting:** "when the setup holds the released slug" was *подешавање*, so a person could confirm the capture for a
  setting of the program. Now *стезање*.
- **A, preset:** the stored work zero of the control was "a pre-adjusted position", in the check that prevents an overtravel. Now the work zero.
- **A, peck:** Peck (G73, no full retract) was explained with the words of Deep peck.
- **A, clearance as a level** (16, all of the search): "the height of the safety gap" and "safety gap 25". Now *сигурносна висина*,
  *сигурносна раван*, *сигурносни полупречник*. *Сигурносни размак* stays where the English means a gap.
- **B:** names of the app in Serbian only; a face of a solid as a page; a setup as a setting; an EDM condition as a condition of a rule.

The word decisions are in `tools/docs-i18n/rules.d/sr.md`, and `scripts/site/test_docs_reports.py` has the clearance rule as a test.

**Limits.** The readers were not tested with planted faults. The 1280 segments that the script did not list were searched for the
returning faults, not read. The clearance words were corrected in a step of their own. This is not a native review.

**Open.** For a native reader: *режим* for an EDM condition in about 25 segments, and *прегледач* for the browser panel of the app.

## Glossary flags kept, with the reason

- `docs/user-guide` a45a6149cc010c47: wire: the text already uses inflections of жица (жицу Berco Cut, средишта жице); the checker missed them.
- `docs/user-guide` 18ff8b965286932e: wire: the text already uses the genitive of жица (пречником жице); the checker missed it.
- `docs/user-guide` 3573202677212b23: body: the text already uses the plural of тело (Додатна тела); the checker missed it.
- `docs/user-guide` 14caa2c8990a059b: entry: here it is the place where the EDM wire enters the straight face, not the entry of a cutting tool; улаз алата would name a tool that is not there, and места уласка жице is exact. (other sense: entry)
- `docs/user-guide` 0a6aaadf6b265acc: wire: the text already uses the genitive of жица (страну жице); the checker missed it.
- `docs/user-guide` 456c9322df9052c4: entry: here it is the point where the EDM wire enters the wall of the opening, not the entry of a cutting tool; улаз алата would be wrong, and уласка жице / тачка улаза is exact. (other sense: entry)
- `docs/user-guide` 869a79f6b870e5b4: wire: the text already uses inflections of жица (за жицу, увлачење жице, полупречник жице); the checker missed them.
- `docs/user-guide` b4419e565014b6c3: wire and dimension: the text already uses the genitive of жица (средишта жице) and the plural of кота (Све коте); the checker missed them.
- `docs/user-guide` ab9f6b223548c52a: wire: the text already uses the genitive of жица (полупречника жице); the checker missed it.
- `docs/user-guide` 5ae587d257605dcb: Already uses the glossary word: "пречником жице" is the genitive of жица; the checker missed the inflection.
- `docs/user-guide` a464299f676f1561: Already uses the glossary word: "жицу Cobra Cut D" (accusative) and "пречником жице" (genitive) are inflections of жица.
- `docs/user-guide` ae977f0019338907: Already uses the glossary word: "задају жицу" is the accusative of жица.
- `docs/user-guide` b362be68c6ef8432: Already uses the glossary word: "страну жице" and "увлачење жице" are the genitive of жица, and "жичани алат" is its adjective.
- `docs/user-guide` 44f71002b3c6d8d0: Already uses the glossary word: "полупречник жице" and "увлачење жице" are the genitive of жица.
- `docs/user-guide` 2175b17b72b9872a: Already uses the glossary word: "путање жице", "простор жице" and "полупречник жице" are the genitive of жица.
- `docs/user-guide` c578256a19f741f1: Already uses the glossary word: "преко дела" is the genitive of део (across the part).
- `docs/user-guide` 02431646c8990f66: Already uses the glossary word: "тачка изласка алата" is the genitive of излазак алата (exit point).
- `docs/user-guide` eec86cf4b437e507: wire: the text already uses the glossary word жица in the genitive (закони жице, одмак жице); the checker missed the inflection.
- `docs/user-guide` b932145603bfeca5: wire: the text already uses the glossary word жица in the genitive (закони жице, одмак жице); the checker missed the inflection.
- `docs/user-guide` 6a13437b7b360f8d: chain: the text already uses the glossary word ланац in the genitive (ланца, with the fleeting a dropped); the checker missed the inflection.
- `docs/user-guide` 5a35deb0e96c5ddc: part: here it means portions of the plate, not a finished workpiece, and делови плоче says that; wire: the text already uses жица in the genitive (страну жице, увлачење жице). (other sense: part)
- `docs/user-guide` 588ff92303976047: wire: the text already uses the glossary word жица in the accusative (води жицу); the checker missed the inflection.
- `docs/user-guide` cab65056f564a26a: wire: the text already uses the glossary word жица in the accusative (жицу Berco Cut 0.25); the checker missed the inflection.
- `docs/user-guide` dd7da52e744c3cb5: Already uses жица: accusative "жицу" (twice).
- `docs/user-guide` cb966ab62d2d3a45: Already uses жица: genitive "жице" ("одмак жице", "полупречник жице").
- `docs/user-guide` 2e431e81935ac099: Already uses both words: genitive "жице" ("пречник жице") and genitive "дела" of део ("мера дела").
- `docs/user-guide` ab3938705d585464: Already uses жица: genitive "жице" ("без увучене жице").
- `docs/user-guide` e76696f36be046eb: Already uses жица: accusative "жицу".
- `docs/user-guide` c3bcd29299abfa52: Already uses жица: accusative "жицу".
- `docs/user-guide` 3631bbb01b11319b: Already uses жица: accusative "жицу".
- `docs/user-guide` 38878ab5d746d43f: Already uses жица: accusative "жицу".
- `docs/user-guide` 9708b171f12178e0: Already uses жица: genitive "жице" ("одмак жице").
- `docs/user-guide` 22e7eae5993d17e6: Already uses део: genitive "дела" ("изван дела").
- `docs/user-guide` 81d2c6f6d76b5bfb: Already uses део: genitive "дела" ("слободно од дела").
- `docs/user-guide` 5afdb394c1d8057f: Already uses део: genitive "дела" ("материјалу дела", "пресек дела").
- `docs/user-guide` c1c813219c60dc49: "дела" is the genitive singular of the glossary word "део" (part); the checker missed the inflection.
- `docs/user-guide` edb10cff640d94dc: "дела" (used twice) is the genitive singular of the glossary word "део" (part); the checker missed the inflection.
- `docs/user-guide` a1e4c53dbf2fcac3: "оси" is the locative singular of the glossary word "оса" (axis); the checker missed the inflection.
- `docs/user-guide` f003271c7e599d2d: "осе" (used twice) is the genitive singular of the glossary word "оса" (axis); the checker missed the inflection.
- `docs/user-guide` ea95bc3366c1cd12: Already uses the glossary word: "оси" is the locative singular of "оса" (axis).
- `docs/user-guide` ff47272f42c098c4: Already uses the glossary word: "коте" in "неочекиване коте" is the genitive singular of "кота" (dimension).
- `docs/user-guide` 34e54ac5bcaab666: Already uses the glossary word: "дела" is the genitive singular of "део" (part).
- `docs/user-guide` e1a0e09c5eb4929b: Already uses the glossary word: "тела" in "кодирање тела" is the genitive of "тело" (body).
- `docs/user-guide` ffa187ea499c3888: Already uses the glossary word: "друга тела" and "називима тела" are plural forms of "тело" (body).
- `docs/user-guide` fbd5ef4180f00a78: Already uses the glossary word: "коте" in "Потврдите коте" is the accusative plural of "кота" (dimension).
- `docs/user-guide` 6ceb46b9a8ba48f5: The text already uses the glossary word: "коте" is the accusative plural of "кота" (dimension); the checker missed the inflection.
- `docs/user-guide` c9877f05b22cc307: The text already uses the glossary word: "дела" in "обрађеног дела" is the genitive singular of "део" (part); the checker missed the inflection.
- `docs/user-guide` 44f58fb6968c4069: body: already uses the glossary word; "тела" is the genitive singular of "тело".
- `docs/user-guide` 558c682d86922f08: body: already uses the glossary word; "тела" is the genitive singular of "тело".
- `docs/user-guide` 7f7607676944a84f: body: already uses the glossary word; "тела" is the genitive singular of "тело".
- `docs/user-guide` 3671eff2ef666fa2: body: already uses the glossary word; "тела" is the genitive singular of "тело".
- `docs/user-guide` de7b3f9c2d905318: body: already uses the glossary word; "тела" is the genitive singular of "тело".
- `docs/user-guide` 8cbfda86efc476c4: dimension: already uses the glossary word; "коту" is the accusative singular of "кота".
- `docs/user-guide` 30a8b03c0f449bee: body: already uses the glossary word; "тела" in "назив тела" is the genitive singular of "тело".
- `docs/user-guide` 06da20aef5f90b2e: part: already uses the glossary word; "дела" is the genitive singular of "део".
- `docs/user-guide` ef1b136a76bb7cdf: part: already uses the glossary word; "дела" is the genitive singular of "део".
- `docs/user-guide` c7fade81899dc8ed: part: already uses the glossary word; "дела" in "изнад дела" is the genitive singular of "део".
- `site/content` 7dd6874febe72654: "later parts" means the later PRs of a series, not a machined piece; the text already says "делови", the irregular plural of "део", which is the normal word here too. (other sense: part)
- `site/content` 2398dd336b85f1f7: Already uses the glossary word: "делови" and "делове" are the nominative and accusative plural of "део" (stem дел-), which the checker missed.
- `site/content` 17a8cd6c68de28d7: Already uses the glossary word: "дела" in "изнад дела" is the genitive singular of "део" (stem дел-), which the checker missed.
- `site/content` 3a12dc409447d4a8: "body" is already translated with the glossary word: "тела" in "модуларна тела" is the accusative plural of "тело", which the checker missed.
- `site/content` bff33253e53c2d1a: "three parts" means three sections of the system prompt, not a workpiece; "из три дела" is the correct ordinary wording (and happens to be an inflection of "део"). (other sense: part)
- `site/content` 6328189a720770e0: The text already uses the glossary word: "коте" is the accusative plural of "кота", used for both "dimensions"; the checker missed the inflection.
- `site/content` 576f275d26e6988b: The text already uses the glossary word: "на делу" is the locative singular of "део" (part), which the checker missed.
- `site/content` 03dc75ef96c37646: Both glossary words are already used, in inflected forms the checker missed: 'дела' is the genitive of 'део' (part), and 'жицом' in 'сечења жицом' is the instrumental of 'жица' (wire).
- `site/content` be7e701d74710dfd: The glossary word is already used, in an inflected form the checker missed: 'осу' in 'ниједну осу' is the accusative of 'оса' (axis).
- `site/content` f179920751f54150: Both glossary words are already there in inflected form: 'осе' (genitive of 'оса') in 'према слову осе' for 'by axis letter', and 'телима' (locative plural of 'тело') in 'на URDF телима' for 'on the URDF bodies'.
- `site/content` ed26c2339805eb6f: "Тела" is the nominative plural of the glossary word "тело"; the checker missed the inflection.
- `site/content` 603ee349f7939bc2: "моделима делова" (part models) already uses "делова", the genitive plural of the glossary word "део"; the checker missed the inflection.
- `site/content` c8b494c429eb8f8e: Already uses the glossary word: делове, делови, дела, делова are inflections of део (stem дел-).
- `site/content` 914f381d12643817: Already uses the glossary word: осе is the genitive singular of оса.
- `site/content` a94770c81dca6459: Already uses the glossary word: стези is the regular locative singular of стега (г changes to з).
- `site/content` bdbb333ba55148d1: Already uses the glossary word: жицом is the instrumental singular of жица.
- `site/content` 09bb87512244105e: "part" is already translated with the glossary word: "режим са делом у вретену" uses "делом", the instrumental singular of "део", which the checker missed.
- `site/content` d0eb5666772b14b0: "жицом" is the instrumental singular of the glossary word "жица"; the checker missed the inflection.
- `site/content` e8c524b7c1847d0d: "жицом" (twice) is the instrumental singular of the glossary word "жица"; the checker missed the inflection.
- `site/content` 1e29aa6053c18a2b: "оси" in "на свакој оси" is the locative singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` 59b94d04b638a0a0: axis: the text already uses inflections of the glossary word оса (genitive "столом осе A", "са 3 осе", instrumental "ротационом осом").
- `site/content` 79efa7162a8a2d76: axis: the text already uses the glossary word оса in inflected form ("осе машине", "линеарне осе", "ротационе осе").
- `site/content` ab0483f88f0c5313: axis: the text already uses the glossary word оса in inflected form ("за сваку осу", "неке осе", "кретање и осу").
- `site/content` 5fd8069a27540668: body: the text already uses the glossary word тело in the genitive ("величине тела вретена", twice).
- `site/content` df2998311c1c52c9: "axis rate" is already "брзину осе": "осе" is the genitive singular of the glossary word "оса"; the other two uses are inside the names "grblHAL 3-axis" and "TinyG 3-axis".
- `site/content` 432fd8fdc3779530: "spindle axis" is already "дуж осе вретена" and "off the axis" is "ван осе": both are the genitive of the glossary words "оса вретена" and "оса".
- `site/content` 941e86fdad4aa957: "C axis" and "Y axis" are already "C осом" and "Y осом": "осом" is the instrumental singular of the glossary word "оса"; "5-axis" is inside a program name.
- `site/content` aba59a8fa5754291: "wire" is already "вертикалну жицу", "увлачење жице" and "пречника жице": the accusative and genitive of the glossary word "жица".
- `site/content` 27a854cb8f7fbf4d: "wire" is already "пречника жице" and "пречнике жице": "жице" is the genitive singular of the glossary word "жица"; "Sodick Wire EDM (LN2W)" is a post name.
- `site/content` 90e68dba4f8f3b8e: Already uses the glossary words in the genitive: 'изнад дела' (део) for part and 'одмак жице' (жица) for wire; the checker missed the inflections.
- `site/content` 2e0889f5d8230233: Already uses the glossary words inflected: 'одмак жице' and 'контуре жицом' (жица) for wire, 'контуру дела' (део) for part; the checker missed them.
- `site/content` 1763ecda24d5e6b4: Already uses inflections of жица: 'Увуците жицу', 'одмак жице', 'контуре жицом'; the checker missed them.
- `site/content` d650ac96b0e2e4fa: 'жичану ерозију' uses the adjective formed from жица, in the usual Serbian name for wire EDM, which is the sense of 'wire post' here; the checker missed the ц/ч change.
- `site/content` bc05d4983fa71d22: Already uses inflections of део: 'дугачког дела' (genitive) and 'према делу' (dative); the checker missed them.
- `site/content` 85edf25c2216bea5: Already uses the glossary word: "дела" in "испод дела" is the genitive singular of "део" (part).
- `site/content` 5aa079c346253963: Already uses the glossary word: "осом" in "са A осом" is the instrumental singular of "оса" (axis).
- `site/content` 03f764d31099e726: Already uses the glossary word: "жицом" in "машине за ерозију жицом" is the instrumental singular of "жица" (wire).
- `site/content` 29eddee50d1413e3: Already uses the glossary word: "жицом" in "2-осна обрада жицом" is the instrumental singular of "жица" (wire).
- `site/content` 138302e2a5f1be23: Already uses the glossary word: "осом" is the instrumental singular of "оса" (one axis at a time).
- `site/content` cf5958c6bac3794c: Already uses the glossary word: "жицом", "жице" and "жицу" are case forms of "жица", and "жичана" is its adjective.
- `site/content` 409e9a76e01c273d: Already uses the glossary word: "у XY равни" has the locative singular of "раван" (fleeting a).
- `site/content` 75066fa64f7f4842: Already uses the glossary word: "осе своје равни" has the genitive singular of "раван" (fleeting a).
- `site/content` d9bb6b8a02cd2485: "joint positions" here are the positions of the machine axes (kinematics), not a relation between components or a weld joint; "спој" would be the wrong sense, and "положаје оса машине" says it correctly. (other sense: joint)
- `site/content` f480f7354b838788: "R равни" already uses the glossary word: "равни" is the regular genitive singular of "раван" (the a drops out), which the checker missed.
- `site/content` 4c2fadb533901aa2: The text already uses the glossary word: "осу" (in "за сваку осу") is the accusative singular of "оса"; the checker missed the inflection.
- `site/content` 52c916162b276ca2: The text already uses the glossary word: "осе" (in "ход осе") is the genitive singular of "оса"; the checker missed the inflection.
- `site/content` e71a8ef8af910c19: "обратка" is the regular genitive singular of the glossary word "обрадак" (workpiece); the checker missed the stem change д to т.
- `site/content` c00c2936e9b8d223: "обратка" in "група материјала обратка" is the regular genitive singular of the glossary word "обрадак" (workpiece); the checker missed the stem change.
- `site/content` d32c295031486bcc: "са делом у вретену" uses "делом", the instrumental singular of the glossary word "део" (part); the checker missed the inflection.
- `site/content` 4a054d76f152cba7: "изнад дела" already uses the glossary word: "дела" is the regular genitive singular of "део" (part), which the checker missed.
- `site/content` 7c56774cc5a77578: "part flex" is "угибање дела": "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 3815655e1f0cc778: "part tolerance" is "толеранције дела": "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection (the later "на делу те вредности" is "a fraction of it", not the workpiece).
- `site/content` 0da4e07e354ebddf: "in this part" is "у овом делу": "делу" is the locative singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 158334c20d548829: "Most 3D parts" is "Већини 3D делова": "делова" is the genitive plural of the glossary word "део"; the checker missed the inflection.
- `site/content` 496dff56e0899025: The text already uses the glossary word: "дела" is the genitive singular of "део" (fleeting a, о/л alternation), which the checker missed.
- `site/content` e5d16463c530232a: "plane" is already translated with the glossary word: "равни" is the genitive singular of "раван" (the second a drops out in inflection).
- `site/content` c2fd7778f261f6b2: "plane" is already translated with the glossary word: "равни" is the locative and genitive singular of "раван" (the second a drops out in inflection).
- `site/content` da761162ae73c092: "axis" is already translated with the glossary word: "осе" (accusative plural) and "осу" (accusative singular) are inflections of "оса".
- `site/content` 32d8273ac35f35f8: "axis" is already translated with the glossary word: "осу" is the accusative singular of "оса".
- `site/content` d930ee1fd264754d: The text already uses the glossary word: "оси" in "о оси A" is the locative singular of "оса".
- `site/content` 47de7fe1533581f4: The text already uses the glossary word: "осе" in "изнад осе" is the genitive singular of "оса".
- `site/content` c56444039d0aa13f: The text already uses the glossary word: "оси" in "на својој оси" is the locative singular of "оса".
- `site/content` 09253957241b1764: Already uses the glossary word: "преко дела" has "дела", the genitive singular of "део" (part); the checker missed the inflection.
- `site/content` 020c7735c0ccd353: Already uses the glossary word: "4. осу" (accusative) and "4. осе" (genitive) are inflections of "оса" (axis); the checker missed them.
- `site/content` d4a94764a7820726: The text already uses the glossary word: "ланце" is the accusative plural of "ланац" (fleeting a), in the sense of picked edge chains.
- `site/content` 0339f11d7a8a910e: The text already uses the glossary word: "равни" is the genitive singular of "раван" (fleeting a), in the sense of clearance or retract plane.
- `site/content` cebc4914d03fcafc: The text already uses the glossary word: "обратка" is the regular genitive singular of "обрадак" (д becomes т before к), which the checker missed.
- `site/content` 45add00bfc8ea455: "part" is already translated with the glossary word: "дела" in "тачку дела" is the genitive singular of "део", which the checker missed.
- `site/content` 0714c0f7f6d08f02: "axis" is already translated with the glossary word: "осе" in "око осе ротације" is the genitive singular of "оса", which the checker missed.
- `site/content` 6374162b8a74d5a3: The text already uses the glossary term: "осу вретена" is the accusative singular of "оса вретена", which the checker missed.
- `site/content` b87e3bfe779c19ec: The text already uses the glossary word: "равни" in "висинских равни" is the genitive plural of "раван", which the checker missed.
- `site/content` 19c7ea17194c7234: "спољашњост дела" already uses the glossary word: "дела" is the genitive singular of "део" (part), which the checker missed.
- `site/content` 41e4dfb9759cb3be: "осе" is the genitive singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` 7a71772b7b45c2cf: "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 0257e6653c8faf10: "ланца" is the genitive singular of the glossary word "ланац"; the checker missed the inflection.
- `site/content` 5eb146d731a2b8f9: "жицу" is the accusative singular of the glossary word "жица"; the checker missed the inflection.
- `site/content` 1799bfe3087efc80: Already uses the glossary word: "дела" is the genitive singular of "део" (за увоз дела).
- `site/content` 0f04209110757918: Already uses the glossary word: "осу" is the accusative singular of "оса" (осу припремка).
- `site/content` 95b675f58482cecd: Already uses the glossary word: "дела" is the genitive singular of "део" (до врха дела).
- `site/content` c9bac8af64a3370c: Already uses the glossary word: "делу" is the locative singular of "део" (на 2D делу).
- `site/content` 6b0857365a2a50d0: Already uses the glossary word: "дела" is the genitive singular of "део" (једноставног дела).
- `site/content` f2b4bd1ed5050751: Already uses the glossary word: "дела" is the genitive singular of "део" (исецање дела).
- `site/content` cbf561c0cdd9eaae: Already uses the glossary word: "осу" is the accusative singular of "оса" (наводи осу).
- `site/content` 98f9b76806200bea: Already uses the glossary word: "делове" is the accusative plural of "део".
- `site/content` 2916dbb96b7787ec: Already uses the glossary word: "жицом" in "ерозију жицом" is the instrumental of "жица".
- `site/content` 65644cb00d177faa: Already uses the glossary word: "осом" is the instrumental singular of "оса".
- `site/content` c8d1cf084bc68855: Already uses the glossary word: "жице" is the genitive singular of "жица".
- `site/content` 780e2c23a3455e9f: Already uses the glossary word: "жицом" (twice) is the instrumental of "жица"; Wire Contour is an operation name and stays in English.
- `site/content` 5454d1d121c85f09: Already uses the glossary word: "жице" in "осе жице U и V" is the genitive singular of "жица".
- `site/content` baaa60cdf663b41f: Already uses the glossary word: "жицом" and "жици" are the instrumental and locative of "жица".
- `site/content` 3c524ab7c55afead: Already uses the glossary word: "дела" in "Осим дела и машине" is the genitive singular of "део".
- `site/content` ee2e9f16e65a27d4: Already uses the glossary word: "дела" is the genitive singular of "део".
- `site/content` 1e018925a6258004: Already uses the glossary word: "тела" in "модели тела алата" is the genitive of "тело".
- `site/content` 36325035b27ef48d: "part" is already translated with the glossary word: "дела" is the genitive of "део" (нулта тачка дела).
- `site/content` 1a43c6213f1316d0: "part" is already translated with the glossary word: "изнад дела" has the genitive of "део".
- `site/content` a8e884195b29fddd: "part" is already translated with the glossary word: "дела" is the genitive of "део" (нулта тачка дела).
- `site/content` ef9edc408c9582db: "axis" is already translated with the glossary word: "осом" is the instrumental of "оса".
- `site/content` d3f5282af855597f: "axis" is already translated with the glossary word: "осу" is the accusative of "оса", and "3-осна" is the adjective formed from it.
- `site/content` 035ae04bd13eac69: "axis" is already translated with the glossary word: "по оси" has the locative of "оса".
- `site/content` b548ae6077af7f1d: "axis" is already translated with the glossary word: "осу" is the accusative of "оса".
- `site/content` fda4ce7d8fff8c8b: "axis" is already translated with the glossary word: "без осе C" has the genitive of "оса".
- `site/content` 20655e76d8c65486: axis: the text already uses inflections of "оса" ("неке осе", "по тој оси").
- `site/content` 4b181c4b8a913e65: path: "takes the tilted-tool path" means the branch of the check that handles a tilted tool, not a toolpath; "проверава се поступком за нагнути алат" says this, and "путања" would be wrong. (other sense: path)
- `site/content` d0ab420c2ab0b901: axis: the text already uses an inflection of "оса" ("на А оси").
- `site/content` 3a69f72c29ea8b60: axis: the text already uses inflections of "оса" ("линије ротационе осе", "ротационом осом").
- `site/content` fcd20f42aaa343c1: part: the text already uses the plural of "део" ("делови").
- `site/content` 38f5dd5c81be860c: part: the text already uses an inflection of "део" ("у делу").
- `site/content` b2e86c38ebb88c19: part: the text already uses an inflection of "део" ("дуж дела").
- `site/content` 938f6407e8fc1368: axis: the text already uses inflections of "оса" ("правац осе", "задату осу", "одређеном осом").
- `site/content` e8de5fbcc4729470: part: the text already uses an inflection of "део" ("пречник дела").
- `site/content` 7dfbdcf9778363dd: allowance here is the deviation that the gouge check permits, not material left for a later operation; 'додатак за обраду' would be the wrong sense (other sense: allowance)
- `site/content` 443466099c73d76d: axis is already translated with inflections of 'оса' ('до осе', 'на ротационој оси')
- `site/content` 8a82a493123c9c51: part is already translated with 'дела', the genitive of 'део' ('Оријентација дела')
- `site/content` 19f88b14fb9a48c3: axis is already translated with 'осом', the instrumental of 'оса'
- `site/content` e94dd814fe9dd6fb: part is already translated with 'дела', the genitive of 'део' ('завршна обрада дела')
- `site/content` b80d8b611b6182ae: pass occurs only in 'Passes', the name of an app tab, which stays in English (other sense: pass)
- `site/content` 60aa002a65661d07: axis is already translated with 'осу', the accusative of 'оса'
- `site/content` 93dc0a3245e76c29: axis is already translated with 'осе', the genitive of 'оса' ('дуж осе')
- `site/content` 600ebe261ddaf6bf: 'part of the length' means a portion of the length, not a workpiece; 'само дела дужине' says this correctly (other sense: part)
- `site/content` 0f85c6ccae42480b: "axis" is already translated: "дуж осе" is the genitive singular of the glossary word "оса".
- `site/content` ff38692d4ff530d3: "plane" is already translated: "равне равни" has the accusative plural of the glossary word "раван".
- `site/content` fc75b2cada990c0a: "plane" is already translated: "у нагнутој равни" and "те равни" are the locative and genitive of the glossary word "раван".
- `site/content` 71760ffbbecf36f5: "part" is already translated: "поравнањем дела" has the genitive singular of the glossary word "део".
- `site/content` 3cebcf0cc2fee6b9: "workpiece" is already translated: "обратка" is the genitive singular of the glossary word "обрадак".
- `site/content` 3d0eaece08e7ebad: "plane" and "axis" are already translated with inflections of "раван" ("исходишта равни") and "оса" ("осе алата", "дуж те осе"); "any part of the stock" means a portion of the stock, not a finished piece, and "било ког дела" says that. (other sense: part)
- `site/content` d8f791ad203aaffa: "plane" is already translated: "исходиште равни" has the genitive singular of the glossary word "раван", in brackets after the English field name.
- `site/content` f00a860c7febeef1: Both glossary words are already used, inflected: 'дела' is the genitive of 'део' (part) and 'равни' is the genitive of 'раван' (plane).
- `site/content` b4a062bbf398fc17: The glossary word is already used, inflected: 'исходиште равни' has the genitive of 'раван' (plane).
- `site/content` dcfa88055519bf91: The glossary word is already used, inflected: 'сваку осу' is the accusative of 'оса' (axis); the other 'axis' is the code token ⟦2⟧.
- `site/content` f89173813920858d: "сигурносне равни" is the genitive of the glossary word "раван"; the checker missed the inflection.
- `site/content` 789544b2c36968e7: "тачку изласка алата" and "тачки изласка алата" use the genitive of the glossary word "излазак алата"; the checker missed the inflection.
- `site/content` de323bb2ef7269b6: "у једној равни" is the locative of the glossary word "раван"; the checker missed the inflection.
- `site/content` f9f758dbf447cdf9: "Z дела" is the genitive of the glossary word "део"; the checker missed the inflection.
- `site/content` 52c92c4055765852: "flanks" here are the side faces of the model's vertical walls, not the flank of a cutting edge; "бочне површине" is right and "леђна површина" would be wrong. (other sense: flank)
- `site/content` 2fab5da858dfb01e: "при изласку алата" is the locative of the glossary word "излазак алата"; the checker missed the inflection.
- `site/content` 106c18984a5e73ac: "осе ротације" is the genitive of the glossary word "оса"; the checker missed the inflection.
- `site/content` 2df73872f5279209: "дуж уклопљене осе" is the genitive of the glossary word "оса"; the checker missed the inflection.
- `site/content` a7fc9215657f2e9a: Already uses the glossary words: "брзе ходове" (accusative plural of брзи ход) and "осе" (genitive of оса).
- `site/content` dcaabc2dc3e9c61d: Already uses the glossary word: "осе", "оси" and "осу" are inflections of оса.
- `site/content` 7d87df8b8dc4158f: Already uses the glossary word: "око осе ротације" and "око те осе" have the genitive of оса.
- `site/content` 37bd455e4bf148e7: Already uses the glossary word: "до дела" has the genitive of део.
- `site/content` aa344b150a19814d: Already uses the glossary word: "дуж њене уклопљене осе" has the genitive of оса.
- `site/content` 71e24c46aabb5f14: Already uses the glossary word: "око осе шипке" has the genitive of оса.
- `site/content` 19a3cd4206b262a6: Already uses the glossary word: "на делу" has the locative of део.
- `site/content` e82081882628cefc: Already uses the glossary word: "око осе ротације" has the genitive of оса.
- `site/content` 8a5d83ac53ff7904: Already uses the glossary word: "своје дно из дела" has the genitive of део; "Part Z" is an app label and stays in English.
- `site/content` c1756c39ece1e257: The text already uses inflections of the glossary word оса: "на својој оси", "око осе шипке", "око своје осе".
- `site/content` d51fb27163c2827a: The text already uses "ланце", the accusative plural of the glossary word ланац.
- `site/content` 8dd9a5b914592d0e: The text already uses "осе", the genitive of the glossary word оса.
- `site/content` ab1f143fae8f2445: The text already uses "осе", the genitive of the glossary word оса.
- `site/content` e3b15c30ac57f2d6: The text already uses "на струганом делу", the locative of the glossary word део.
- `site/content` a767c26c2875017c: The text already uses "ланца", the form of the glossary word ланац after the number two.
- `site/content` a3e6664df819ad86: The text already uses "водећа ланца", the form of the glossary word ланац after the number two.
- `site/content` e917b2c8a44b122f: "Passes" occurs only as the name of the app tab, which stays in English; no tool pass is meant in this segment. (other sense: pass)
- `site/content` a547bea8ecfb86cf: The text already uses the glossary word оса, inflected: "изнад осе" (genitive) and "оси" (locative).
- `site/content` 413ecf4c7f074361: The text already uses the glossary word део, inflected: "изнад дела" (genitive).
- `site/content` a52f8daf69e44973: The text already uses the glossary word оса, inflected: "око осе" (genitive).
- `site/content` 33d42ced0eb80567: The text already uses the glossary word оса, inflected: "изнад осе" (genitive).
- `site/content` 3fdf9a286596d515: The text already uses the glossary word део, inflected: "по делу" (locative).
- `site/content` 139bac0cd1d74883: The text already uses the glossary word део, inflected: "на делу" (locative) and "од дела" (genitive).
- `site/content` a995d19a5102be60: "Passes" is only the name of the app tab, which stays in English; for axis the text already uses оса, inflected: "око осе ротације" (genitive). (other sense: pass)
- `site/content` 06e6ee81edb95132: The text already uses the glossary word део, inflected: "на делу" (locative).
- `site/content` af51598d694ffbdf: The text already uses the glossary word оса, inflected: "око осе" (genitive).
- `site/content` c4c62f9c58f59895: The text already uses the glossary word оса in correct inflections: accusative "ротациону осу" and genitive "угао осе"; the checker missed them.
- `site/content` 182b906ba9d847b7: "lap-and-ramp pattern" is the repeating scheme of the tool motion (a lap, then a ramp), not copies of a feature in a row or circle, so "образац" is right and "низ" would be wrong. (other sense: pattern)
- `site/content` e75477ffb53b3055: part is already there as "дела", the genitive of "део"
- `site/content` 168fff8671a3b8b1: part is already there as "дела" (genitive of "део") and axis as "осе" (genitive of "оса")
- `site/content` 971421962b749439: chain is already there as "Ланци", the plural of "ланац"
- `site/content` 740ed85cd7160d98: axis is already there as "осе", the genitive of "оса"
- `site/content` 80396506b33abb27: axis is already there as "осе", the genitive of "оса"
- `site/content` 7e98847482455ec9: axis is already there as "осе" and "осу", inflections of "оса"
- `site/content` cc140053f71804bd: chain is already there as "ланце" ("ланце ивица"), the accusative plural of "ланац"
- `site/content` b8b8d28feed02d6b: part is already there as "делу" ("по самом делу"), the locative of "део"
- `site/content` d1636c55e8d1231b: axis is already there as "осе", the genitive of "оса"
- `site/content` 61f35e43254ed8c4: Already uses the glossary word: "осе" is the genitive of "оса" (axis).
- `site/content` 00d8683a8f0bb09f: Already uses the glossary word: "дела" is the genitive of "део" (part).
- `site/content` 369e3483e73cd4f5: Already uses the glossary word: "на самом делу" has the locative of "део" (part).
- `site/content` 16b0cd29df2e089a: Already uses the glossary word: "према делу" has the dative of "део" (part), twice.
- `site/content` 277ca1ed83c88fc8: Already uses the glossary word: "према делу" and "иза краја дела" are inflections of "део" (part).
- `site/content` aabcdda6ae53210c: "section" is the Geometry section of the app panel, not a cut through a part, so "одељак" is right and "пресек" would be wrong; axis and part are already there as "осе/осу" (оса) and "дуж дела" (део). (other sense: section)
- `site/content` c557a57a99a3b009: Already uses the glossary word: "Остали делови" is the nominative plural of "део" (part).
- `site/content` 55ab82be6e499b77: Already uses the glossary word: "у равни скошења" has the locative of "раван" (plane).
- `site/content` 26086e24b827bf65: Already uses the glossary word: "у равни скошења" has the locative of "раван" (plane).
- `site/content` 70bcc2b32083d5ad: "у равни" is the locative of the glossary word "раван"; the checker missed the inflection.
- `site/content` 30534a0ab5163839: "жицом" is the instrumental of the glossary word "жица"; the checker missed the inflection.
- `site/content` 0c359ef074ba9030: "Обрада контуре жицом" uses the instrumental of the glossary word "жица"; the checker missed the inflection.
- `site/content` 2943ffab4197af76: "иза дела" already uses the glossary word: "дела" is the genitive singular of "део" (part).
- `site/content` 36bae3d8ca2fd681: "целог ланца" already uses the glossary word: "ланца" is the genitive singular of "ланац" (chain).
- `site/content` 81494ea8e8db6df1: "материјал обратка" already uses the glossary word: "обратка" is the genitive singular of "обрадак" (workpiece).
- `site/content` ea0d5d193b5a1493: "ЕДМ жицом" already uses the glossary word: "жицом" is the instrumental singular of "жица" (wire); Wire Contour is an operation name and stays in English.
- `site/content` 8f606668f3cf7d76: part: already used as 'дела' (genitive of део) in 'ивице на страни дела'; the checker missed the inflection.
- `site/content` 9b112e2358d46e30: part: already used as 'дела' (genitive of део) in 'отворену ивицу дела'; wire: already used as 'жице' (genitive of жица) in 'провере жице и припремка'.
- `site/content` 9a430e3a638d42c3: part: already used as 'делу' (locative of део) in 'на делу који се задржава'; the checker missed the inflection.
- `site/content` 1545a530931d1f3c: part: already used as 'дела' (genitive of део) in 'провере дела, припремка и прибора за стезање'; the checker missed the inflection.
- `site/content` 9d81b41f816ec6ed: exit: already used as 'изласка алата' (genitive of излазак алата) in 'тачку изласка алата (Exit point)'; the checker missed the inflection.
- `site/content` 57757270fec7258c: chain: already used as 'ланце' (accusative plural of ланац) in 'ланце ивица'; the checker missed the inflection.
- `site/content` 4e756cf52ff053ee: "делом" in "WCS са делом у вретену" is the instrumental singular of the glossary word "део"; the checker missed the inflection.
- `site/content` fc91aa9885e8dd83: "равни" in "до сигурносне равни" is the genitive singular of the glossary word "раван"; the checker missed the inflection.
- `site/content` 71af4ba132b479ac: "ланцем", "ланце" and "ланца" are inflections of the glossary word "ланац"; the checker missed them.
- `site/content` 66da2ca559e9c792: "plane" is already translated with the glossary word: "равни" in "сигурносне равни" is the genitive singular of "раван".
- `site/content` 41fca171d8c727fe: "part" is already translated with the glossary word: "дела" in "унутар дела" and "врх дела" is the genitive singular of "део".
- `site/content` a331496251762211: "part" is already translated with the glossary word: "делу" in "скрећу ка делу" is the dative singular of "део".
- `site/content` a5883648d8468020: "part" is already translated with the glossary word: "делу" in "изабран на делу" and "дела" in "материјала дела" are the locative and genitive singular of "део".
- `site/content` 0cabc366e99e122f: "in equal parts" means equal steps towards the wall, not a workpiece; "у једнаким корацима" is correct. (other sense: part)
- `site/content` fbea8a653e42d4ed: The text already uses the glossary word: "дела" is the genitive singular of "део".
- `site/content` c99fde650c9fa77b: The text already uses the glossary word: "зида дела" has the genitive singular of "део".
- `site/content` a7f2a7cefda3027d: The text already uses the glossary word: "око дела" has the genitive singular of "део".
- `site/content` 7bd7fed5b17f82fb: The text already uses the glossary word: "ланце ивица" has the accusative plural of "ланац".
- `site/content` 26da1fef6bfa1c85: 'part' is already translated with the glossary word: 'око дела' is the genitive of 'део'.
- `site/content` a6371347ce0f2b23: 'part' is already translated with the glossary word: 'ивице дела' has the genitive of 'део'.
- `site/content` d7fb576ccdd97105: 'passes each open edge' is a verb, the cutter goes beyond the edge ('прелази'), not a machining pass; 'part' is already there as 'материјал дела', the genitive of 'део'. (other sense: pass)
- `site/content` ce5d6f8385f957b9: 'plane' is already translated with the glossary word: 'до равни тог нивоа' has the genitive of 'раван'.
- `site/content` 59fc2fb4afc636c6: 'A point that passes' means that the point passes the checks ('прође проверу'), not a machining pass. (other sense: pass)
- `site/content` b3a8c37f70b674b2: Already uses the glossary word: "зиду дела" has "дела", the genitive of "део".
- `site/content` 28291ef12c54f905: Already uses the glossary word: "делом" (instrumental) and "дела" (genitive) of "део".
- `site/content` fdbc9c9a18741ff9: Already uses the glossary word: "Око дела" has "дела", the genitive of "део".
- `site/content` a47340126e21222b: Already uses the glossary word: "Зид дела" and "зиду дела" have "дела", the genitive of "део".
- `site/content` 6d4d58070b8a2efc: Already uses the glossary word: "зиду дела или острва" has "дела", the genitive of "део".
- `site/content` 15069b5d1c6b05ec: Already uses the glossary word: "дуж зида дела" has "дела", the genitive of "део".
- `site/content` f1d4cef1b91cab83: Already uses the glossary word: "прстенастог дела" has "дела", the genitive of "део".
- `site/content` d7e212cde0615013: Already uses the glossary word: "зид дела" has "дела", the genitive of "део".
- `site/content` 3f5f13e1c21c4c0e: Already uses the glossary word: "зид дела" and "зиду дела" have "дела", the genitive of "део".
- `site/content` 991fb4755cefbc39: Already uses the glossary term: "тачки изласка алата" has "изласка алата", the genitive of "излазак алата".
- `site/content` 591e6811f41c6f24: Glossary words are already used in inflected forms the checker missed: "дела" (genitive of "део"), "у равни" (locative of "раван"), "од тела" (genitive of "тело").
- `site/content` 2f833d718acf5482: Glossary word is already used in an inflected form the checker missed: "ланце ивица" (accusative plural of "ланац").
- `site/content` 655ed7ec17bf9cc2: part: the text already uses the glossary word: "делу" is the dative singular of "део".
- `site/content` c66bbe9b21eba010: part: the text already uses the glossary word: "провере дела" has the genitive singular of "део".
- `site/content` 0954e768dd96158f: plane: the text already uses the glossary word: "сигурносне равни" has the genitive singular of "раван".
- `site/content` 846ecb0a3412f4c5: part: the text already uses the glossary word: "унутар дела" has the genitive singular of "део".
- `site/content` 5ba32f13db1fc554: chain: the text already uses the glossary word: "дуж ланца" has the genitive singular of "ланац".
- `site/content` 20ff89e1a2f356e8: chain: the text already uses the glossary word: "ланци ивица" has the nominative plural of "ланац".
- `site/content` 66e3298033a17271: part and chain: the text already uses both glossary words: "без 3D дела" (genitive singular of "део") and "ланце" (accusative plural of "ланац").
- `site/content` 9d3bcef0125c0a5c: chain: the text already uses the glossary word, 'ланце ивица' (accusative plural of 'ланац').
- `site/content` ec3e31df8fcb0f3c: engrave: here it is the name of the Engrave operation, which stays in English; chain: already used as 'ланце ивица' (accusative plural of 'ланац'). (other sense: engrave)
- `site/content` d869eda891d5bf28: engrave: every use here is the name of the Engrave operation, which stays in English, not the verb. (other sense: engrave)
- `site/content` d5d3890bc543098f: part: the text already uses the glossary word, 'број дела' (genitive singular of 'део').
- `site/content` 99e2344c58fa34d3: part: the text already uses the glossary word, 'без модела дела' (genitive singular of 'део').
- `site/content` cf0862074cd6beee: chain: the text already uses the glossary word, 'ланци' (nominative plural of 'ланац').
- `site/content` c4927a981ba11f51: chain: the text already uses the glossary word, 'оба ланца' (inflected form of 'ланац').
- `site/content` 54de1edf3e6f83a4: The text already uses 'ланца' and 'ланце', correct inflections of 'ланац' (fleeting a) that the checker missed.
- `site/content` b28e777358247b65: 'any other part of that same drawing' means a portion of a drawing, not a workpiece; 'другог дела истог цртежа' says this correctly. (other sense: part)
- `site/content` b7afacb6ab3b4ed8: 'only part of a solid model's edge loop' means a portion of the loop, not a workpiece; 'само на делу петље ивица' says this correctly. (other sense: part)
- `site/content` c05a163c5986f76c: The text already uses 'ланце', the correct accusative plural of 'ланац' (fleeting a) that the checker missed.
- `site/content` ad4050ea69bd7f3e: The text already uses 'котом', the correct instrumental of 'кота' that the checker missed.
- `site/content` 6ad45bafcccb0e24: The text already uses 'у равни резања', the correct locative of 'раван' (fleeting a) that the checker missed.
- `site/content` d7251f75c616b137: The text already uses 'у равни', the correct locative of 'раван' (fleeting a) that the checker missed.
- `site/content` bbf42e05fbc80368: plane: the text already uses the glossary word; "равни" ("од равни R", "између равни R") is the genitive of "раван".
- `site/content` addabd4f0399b1e7: drill: "Cross Drill" is the name of an operation and stays in English; "drill it" is a verb in the message, translated as "избушите". (other sense: drill)
- `site/content` 2ec17b3945effd48: part: the text already uses the glossary word; "дела" ("проверу дела") is the genitive of "део".
- `site/content` 0b9fe0ce12b7bbc5: exit: the text already uses the glossary word; "изласка алата" ("тачке изласка алата") is the genitive of "излазак алата".
- `site/content` c0d12a1be36ccd70: drill: "Drill" here is the name of the app operation that holds the boring cycle, so it stays in English ("у операцији Drill"). (other sense: drill)
- `site/content` 2cb0e8bdcfef82f8: blind: the text already uses the glossary word; "слепе рупе" ("Код слепе рупе") is the genitive of "слепа рупа".
- `site/content` fd7933ddaaad1f07: Already uses the glossary word оса: "на својој оси" and "на оси отвора" are its locative singular.
- `site/content` 9e149e04038ba048: Already uses the glossary word ланац: "изабраним ланцима" is its instrumental plural.
- `site/content` 77db5496b885d214: Already uses the glossary word део: "поравнатом према делу" is its dative/locative singular.
- `site/content` 5b3fbdb4e9eb16f8: Already uses the glossary word део: "Остали делови" is its nominative plural.
- `site/content` b87fc6220da13e58: 'Square' names the cutter shape (flat end, sharp corners), not a 90 degree position; 'управан' would read as a perpendicular mill. The text describes the flat end and gives the English term in brackets. (other sense: square)
- `site/content` d84df1c2958ef399: The glossary word is already used: 'на равни' is the locative of 'раван'.
- `site/content` e177fcb8094cb399: The glossary word is already used: 'изласка алата' is the genitive of 'излазак алата'.
- `site/content` b4894a2e1d5c142a: The glossary word is already used: 'од осе поновног почетка' has the genitive of 'оса'.
- `site/content` 72c6b157eb5d8a7c: The glossary word is already used: 'ивици дела' has the genitive of 'део'.
- `site/content` d5acc7155107a00d: The glossary word is already used: 'грубу обраду дела' has the genitive of 'део'.
- `site/content` be1190f0425486c3: Already uses the glossary words: "ланце" is the accusative plural of "ланац", and "равни" is the genitive of "раван".
- `site/content` da0e6835710c7b8f: Already uses the glossary word: "изласка алата" is the genitive of "излазак алата".
- `site/content` 78c2a11365af21af: Already uses the glossary words: "дела" is the genitive of "део", and "изласка алата" is the genitive of "излазак алата".
- `site/content` f85df33819f96696: Already uses the glossary word: "осе" is the genitive singular and accusative plural of "оса".
- `site/content` 5a11a5be565035f9: Already uses the glossary words inflected: 'изласка алата' (genitive of 'излазак алата') and 'у делу' (locative of 'део').
- `site/content` c779be6690e7cd16: 'Равни' is the nominative plural of the glossary word 'раван'.
- `site/content` d724e731bf31146e: 'изласка алата' is the genitive of the glossary term 'излазак алата'.
- `site/content` fd60590143519d3d: 'са жицом' is the instrumental of the glossary word 'жица'.
- `site/content` 91d1d52a52c3e7e6: 'жице' is the genitive of the glossary word 'жица', and 'жичана ерозија' is the adjective form for wire EDM; 'Contour' occurs only in the operation name Wire Contour, which stays in English. (other sense: contour)
- `site/content` e9b35d16b35a82b6: 'сечење жицом' uses the instrumental of the glossary word 'жица'.
- `site/content` 7b1b78cda0bc5cc6: 'за жицу' is the accusative of the glossary word 'жица'.
- `site/content` 657700ca59f7648d: 'његову жицу' is the accusative of the glossary word 'жица'.
- `site/content` a93f4cb4c86f3325: Already uses жица in inflected forms: жице (genitive), жицом (instrumental); the checker missed them.
- `site/content` a5581d0c7eeff23f: Already uses жица in the genitive: центра жице, провлачења жице, погон жице; the checker missed it.
- `site/content` e434cc162e8369c0: Already uses жица in the genitive: кретање жице; the checker missed it.
- `site/content` ba17a5406c9266d5: Already uses жица in the genitive: радијусу жице; the checker missed it.
- `site/content` 58521c51c3b2a74f: Already uses обрадак: обратка is its regular genitive (fleeting a, д becomes т); the checker missed it.
- `site/content` ed518702ab9b147e: Already uses обрадак: обратка is its regular genitive (fleeting a, д becomes т); the checker missed it.
- `site/content` 30249dbd91c26d6d: Already uses жица in the genitive: центар жице, радијус жице; the checker missed it.
- `site/content` 6cbf77c803d14188: Already uses both words inflected: жице and жицу (from жица), and контуру дела (дела is the genitive of део); the checker missed them.
- `site/content` a76562627cef0ca8: Already uses раван in the locative: на доњој равни; the checker missed it.
- `site/content` f84a38ce5e6514a0: Already uses раван inflected: од горње равни, нема равни вођица; the checker missed it.
- `site/content` 22b53564ba514d5d: Already uses раван in the locative: на горњој равни, на доњој равни; the checker missed it.
- `site/content` 521c4176ecb16dea: wire: the text already uses "жице", genitive of the glossary word жица.
- `site/content` c054d8ce4837a2a2: wire: the text already uses "жицу" and "жице", inflections of жица.
- `site/content` fe04e633ce2e499a: dimension: the text already uses "Коте", plural of the glossary word кота.
- `site/content` 0afbae78a38d8c19: wire: the text already uses "жице", genitive of жица.
- `site/content` b8b443d7da4f53ef: plane: the text already uses "равнима", locative plural of the glossary word раван.
- `site/content` bfb27a34c196a9ac: blind: the text already uses "слепе рупе", genitive of the glossary term слепа рупа.
- `site/content` 63e6136e2b3d5308: exit: the text already uses "изласка алата", genitive of излазак алата; wire: it already uses "жице", genitive of жица.
- `site/content` 37e2a3f938d702a5: wire: the text already uses "жицу" and "жице", inflections of жица; axis: it already uses "осе", genitive of оса.
- `site/content` 59b618fed81d4535: wire: the text already uses "жицом", instrumental of жица.
- `site/content` 6e075a15e660a388: wire: the text already uses "жицом" and "Жицу", inflections of жица.
- `site/content` 6c207f7d250b14b8: wire: the text already uses "жицом", instrumental of жица.
- `site/content` 677220c40ffaafac: wire: the text already uses "жицом" and "жице", inflections of жица.
- `site/content` 86e5a84d094fa366: wire: the text already uses "жицом", instrumental of жица.
- `site/content` 0da0b63baa0f2457: wire: the text already uses "жицом", instrumental of жица.
- `site/content` ff0f26bdd66ddcb5: wire: the text already uses "жице", genitive of жица.
- `site/content` be55a1947fd295d4: wire: the text already uses "жицом", instrumental of жица.
- `site/content` 0c9bf4c792aa867d: "дела" is the genitive singular of the glossary word "део" (изван дела = outside the part).
- `site/content` 08ce63707b0ccb82: "обратка" is the genitive singular of the glossary word "обрадак".
- `site/content` 37ef0f753da8d4fe: "жицом" (рада жицом = wire work) is the instrumental singular of the glossary word "жица".
- `site/content` 816d00e94844b902: "жице" (за разлику од жице = unlike the wire) is the genitive singular of the glossary word "жица".
- `site/content` c93af461c728e3aa: "тела" (изведене из тела, пресек тела) is the genitive singular of the glossary word "тело".
- `site/content` d79e16f558b7d9f9: "жицу" is the accusative singular of the glossary word "жица", and "жичану ерозију" (wire EDM) uses its adjective.
- `site/content` 4ee216b655c191de: "осом" (поравнате са осом = axis-aligned) is the instrumental singular of the glossary word "оса".
- `site/content` eb83dd88f21d0d41: "тела" (електрода изведена из тела = body electrode) is the genitive singular of the glossary word "тело".
- `site/content` 8c1bcfaf3c25142a: "равни" (до равни прилаза = to the approach plane) is the genitive singular of the glossary word "раван".
- `site/content` 64a7b94fa091bed5: "изласка алата" (тачке изласка алата = exit points) is the genitive singular of the glossary term "излазак алата".
- `site/content` e607200b916796cb: "равни" (од равни прилаза = from the approach plane) is the genitive singular of the glossary word "раван".
- `site/content` d791476ba5ae901b: "axis" is already translated with the glossary word: "дуж једне осе" has "осе", the genitive singular of "оса".
- `site/content` 38be9e9b51dd2b43: "axis" is already translated with the glossary word: "дуж једне осе" has "осе", the genitive singular of "оса"; the program text stays in English.
- `site/content` 5862e7240ec984d7: "part" is already translated with the glossary word: "удаљен је од дела" has "дела", the genitive singular of "део".
- `site/content` 352772e35cf07f50: Already uses the glossary word: "од дела" and "обрис дела" are the genitive singular of "део" (fleeting a, о/л change), which the checker missed.
- `site/content` c74b921a55b0d3c0: Already uses the glossary word: "припада делу" has the dative singular of "део" (fleeting a, о/л change), which the checker missed.
- `site/content` 78567176cf274d26: The whole segment is the opening of a message the program prints (the quote does not close here), so it stays in English; contour and part are not translated in it, and they have no other meaning.
- `site/content` 0893372640a65315: The translation in parentheses already uses the glossary word: 'ивици дела' has 'дела', the genitive of 'део'; the checker missed the inflection.
- `site/content` 4d265cc6581a1fbf: The text already uses the glossary word twice: 'мерење дела' and 'провера дела' have 'дела', the genitive of 'део'; the checker missed the inflection.
- `site/content` 80521adc53e4c5c7: axis: already uses оса, in the genitive singular (дуж осе)
- `site/content` 393f83b8f8b4d2a5: axis: already uses оса, in the accusative singular (ту осу)
- `site/content` 89549f2872840243: axis: already uses оса, inflected (своју осу, по једној оси, на свакој мереној оси)
- `site/content` cca35acc2f3c0ce4: axis: already uses оса, in the genitive singular (сваке пронађене осе)
- `site/content` a6d7f8459be411b6: axis: already uses оса, inflected (по једној оси, једну пронађену осу)
- `site/content` 08761bd79afb43f8: part: already uses део, in the dative singular (приближи делу)
- `site/content` 0ea00ffd73c80e46: axis: already uses оса, in the accusative singular (прескаче осу)
- `site/content` e9541d32a1b25af4: axis: already uses оса, in the instrumental singular (C осом, Y осом)
- `site/content` 706c6e4fa5f64fde: part: already uses део, in the genitive singular (горња кота дела, доња кота дела)
- `site/content` 92f04de05b7c8275: exit, axis, plane: already uses излазак алата (тачка изласка алата), оса (око осе стругања) and раван (у равни струга), all inflected
- `site/content` 5b086979f8bbeb99: part: already uses део, in the genitive singular (даље од дела)
- `site/content` 4b38ce655ea152b8: "оси вретена" is the locative of the glossary term "оса вретена".
- `site/content` c91c6ec75f1ffbf2: Glossary words are already there, inflected: "осу" (оса), "дела" (део), "равни" (раван).
- `site/content` a8bc44d8e7734de6: "дела" is the genitive of "део" and "равни" the genitive of "раван".
- `site/content` 874b6c88353af466: "дела" ("врха и дела и припремка") is the genitive of "део".
- `site/content` 896f35fbd46d417b: "дела" is the genitive of "део", used for both labels.
- `site/content` e8231c48e2f66858: "осу ротације" and "ван осе" are the accusative and genitive of "оса".
- `site/content` c2105208de00d4d6: "оси вретена" is the dative of the glossary term "оса вретена".
- `site/content` 0052848801b1e5b9: Glossary words are already there, inflected: "дела" (део), "равни" (раван), "осу" (оса).
- `site/content` c495255aad64987f: "равни" is the genitive of "раван".
- `site/content` c83e0986ea649140: "дела" is the genitive of "део".
- `site/content` bb4b3bec4b851110: Already uses the glossary word: 'равни одсецања' is the genitive of 'раван'.
- `site/content` bcd9137df8421eac: The flank here is the side face of the parting blade that lies on the parting plane; 'леђна површина' is the clearance face behind a cutting edge, so 'бочна страна' is right. (other sense: flank)
- `site/content` 28f3ec060be600f3: Already uses the glossary word: 'готовог дела' is the genitive of 'део'.
- `site/content` 2747db1078ede722: The flank here is the side of the thread that the infeed follows, not the clearance face of a tool; 'бок навоја' is right and 'леђна површина' would be wrong. (other sense: flank)
- `site/content` a6b28efeb9f9fccf: The flank here is the thread flank (flank angle, flank infeed), not the clearance face of a tool; 'бок навоја' is right and 'леђна површина' would be wrong. (other sense: flank)
- `site/content` 96efb1dfdaf2e827: Already uses the glossary word: 'на оси' is the locative of 'оса'.
- `site/content` 577cfd081e416190: 'Rough' occurs only in the operation name Profile Rough, which stays in English. (other sense: rough)
- `site/content` 8bdcac1df6d62e71: Already uses the glossary word: 'на оси' is the locative of 'оса'.
- `site/content` fd4ed86e9b255094: Already uses the glossary word: 'на оси' is the locative of 'оса'.
- `site/content` f7fbc1e91b025612: "од дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` df6efd1aa95beb28: "поред дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` ae37eebfd0c63f6a: "са дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` d818f5b115b9e2f9: "на C оси" is the locative singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` 3c59815d79c4d900: "на делу" is the locative singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 56935c7865b81d8d: The glossary word is already used: "таква тела" is the accusative plural of "тело" for "such bodies"; "Body" and "Import body..." are app labels that stay in English.
- `site/content` 2da9c4bf37c09ea1: The glossary word is already used: "једну познату коту" is the accusative singular of "кота" for "one known dimension".
- `site/content` deb53d2706235388: "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` ecf56b7664658000: "на основу дела" uses the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` bf7f88e4715ca25e: "коту" is the accusative singular of the glossary word "кота"; the checker missed the inflection.
- `site/content` 8bdab5749ab563fd: "са делом у вретену" uses the instrumental singular of the glossary word "део"; the checker missed the inflection.
- `site/content` d01bfe573e4c794b: "ротационе осе" and "ротациону осу" are inflections of the glossary word "оса"; the checker missed them.
- `site/content` 9c4a3e6d94edfd71: "ротациону осу" uses the accusative singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` c4ca0036c56756e1: "part" is already there: "одмак дела" uses дела, the genitive of део.
- `site/content` c1febad82fcc1d45: "wire" is already there: "резање жицом" uses жицом, the instrumental of жица.
- `site/content` d838af5baea7c3ef: Both terms are already there: "с делом у вретену" and "положај дела" are inflections of део; "предзнак осе" uses осе, the genitive of оса.
- `site/content` e1d5d4460b87120c: "part" is already there: "Руковање делом" uses делом, the instrumental of део.
- `site/content` 98dd9bbfb57ed41b: "chain" is already there: "сидро ланца" uses ланца, the genitive of ланац.
- `site/content` ea047c6fdb7bcfc5: "part" is already there: "контура дела" uses дела, the genitive of део.
- `site/content` d97fa13ffe2133d7: "part" is already there: "Руковање делом" uses делом, the instrumental of део.
- `site/content` fe0b3321e596a639: "axis" is already there: "за мерене осе" uses осе, the accusative plural of оса.
- `site/content` 12e61efc7a9cc2d8: The offset here is the stored work offset (G54 etc.) picked by index; одмак means a distance or parallel shift, so it would mislead; the text names the stored work zero. (other sense: offset)
- `site/content` 45f342a3558d691b: The text already uses осе, the genitive singular of the glossary word оса.
- `site/content` f079d4ac53b73a94: The text already uses жицом and жице, inflections of the glossary word жица.
- `site/content` d4d66ba660ed2b56: Parts here are text pieces of an output line, not a workpiece; делове (plural of део) is the correct general word for them. (other sense: part)
- `site/content` 02c5fdf7a8c59e26: The integer offset is the number of a stored work offset, not a distance; одмак would read as a shift of 1 to 1000. (other sense: offset)
- `site/content` 9992cab93521892a: The offset is a stored work offset that the control or post supports; одмак means a distance or parallel shift and would mislead. (other sense: offset)
- `site/content` c4d404003232c681: part: the text already uses the glossary word: "на делу" is the locative of "део".
- `site/content` 5959069ec244ce13: part: the text already uses the glossary word: "са дела" is the genitive of "део".
- `site/content` 34158fb33bbf6343: axis: the text already uses the glossary word: "осу" is the accusative of "оса".
- `site/content` 2d31bb98c0a88176: part: the text already uses the glossary word: "место на делу" has the locative of "део".
- `site/content` 6cc92139deffca5e: dimension: the text already uses the glossary word: "коте" is the accusative plural of "кота".
- `site/content` 225b08f9e930fc40: part: the text already uses the glossary word: "на делу" is the locative of "део".
- `site/content` 698e048cf0e68b5c: part: the text already uses the glossary word: "материјала дела" and "између припремка и дела" have the genitive of "део".
- `site/content` 01c1c496cb9c1d10: "ланци" is the nominative plural of the glossary word "ланац"; the checker missed the inflection.
- `site/content` 7c6779ef5b07b93a: "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` c80d636522e2151e: "коте" is the accusative plural of the glossary word "кота"; the checker missed the inflection.
- `site/content` 8ce6b4efa45e67df: "дела" is the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 4bbc9bf2a18f2876: "осе" is the genitive singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` d440b64c08abcd5c: "осе" (genitive) and "осу" (accusative) are inflections of the glossary word "оса"; the checker missed them.
- `site/content` 98a87bc4de1d7350: "осе" is the genitive singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` 525ce54467bac572: "равни" in "равни стругања" is the genitive singular of the glossary word "раван".
- `site/content` cf5f3e602ada74af: "жицом" is the instrumental singular of the glossary word "жица".
- `site/content` 5c79d88f0eb3c8a3: "ланце" is the accusative plural of the glossary word "ланац".
- `site/content` 941f496d21483923: "жицом" is the instrumental singular of the glossary word "жица".
- `site/content` 284d5e064d46982c: "жице" is the genitive singular of the glossary word "жица".
- `site/content` c2deb704cf202243: "равни" in "равни вођица" is the nominative plural of the glossary word "раван".
- `site/content` d4056a429ffdd655: "жице" in "центра жице" is the genitive singular of the glossary word "жица".
- `site/content` 06c0aab253d86d67: "равни" (twice) is the genitive singular of the glossary word "раван".
- `site/content` 3a3e5d22131dde37: "тела" in "постављању тела" is the genitive of the glossary word "тело".
- `site/content` b6e3a2bd09af736e: "parts" here means portions of the message text, not a workpiece; "делови" is the right word for that and is also the plural of "део". (other sense: part)
- `site/content` 6b6dd74a2ee3b31b: "дела" in "са дела" is the genitive singular of the glossary word "део".
- `site/content` fd9cbd2208581373: The text already uses the glossary word: "делу" is the dative singular of "део" (part).
- `site/content` 3a4d9428108fd44c: The text already uses the glossary word: "од дела" has the genitive singular of "део" (part).
- `site/content` c0dfc4d273410842: "any part of the stock" means a portion of the stock, not a finished workpiece, and "било ког дела припремка" says that; for plane, "равни" is the genitive singular of the glossary word "раван". (other sense: part)
- `site/content` 9fc5d1f78383c5f5: The text already uses the glossary word: "тела вретена" has the genitive singular of "тело" (body).
- `site/content` 2e56509d1f955622: The text already uses the glossary word: "крај осе" has the genitive singular of "оса" (axis).
- `site/content` 1ee5a7fcd8a4e861: Already uses the glossary word: "дела" is the genitive singular of "део" (fleeting a), in "материјала дела" and "између припремка и дела".
- `site/content` 9c9a20070cce2e17: Already uses the glossary word: "спољашњост дела" has "дела", the genitive singular of "део".
- `site/content` 0c017001543c67d9: Already uses the glossary word: "STL дела" has "дела", the genitive singular of "део".
- `site/content` 358a8ac2b6ebecf2: Already uses the glossary word: "размеру вашег дела" has "дела", the genitive singular of "део".
- `site/content` a5e3f24e35d80a3b: The text already uses both glossary words in inflected form: "дела" is the genitive of "део" (part), and "осу"/"осом" are the accusative and instrumental of "оса" (axis); the checker missed the inflections.
- `site/content` 25ccf8f6541149db: "коту" is the accusative singular of the glossary word "кота"; the checker missed the inflection.
- `site/content` 4761a791a45ae56a: "поравнање дела" uses "дела", the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` 5b018240e360648e: "окретање дела" uses "дела", the genitive singular of the glossary word "део"; the checker missed the inflection.
- `site/content` f6ec5c8b6d1d9737: "ротационе осе" uses "осе", the genitive singular of the glossary word "оса"; the checker missed the inflection.
- `site/content` 54a8e5854f640dec: "осе вретена" is the genitive of "оса вретена" and "равни" is the locative of "раван"; the checker missed both inflections.
- `site/content` 5ad077cec613fece: The text already uses the glossary word: "делом" is the instrumental singular of "део" (part), required after "са"; the checker missed the inflection.
- `site/content` 0b0303c8a2b03a43: "обрада контуре жицом" already uses the glossary word: жицом is the instrumental singular of жица.
- `site/content` 819b3de316c246da: "затворене ланце" already uses the glossary word: ланце is the accusative plural of ланац (fleeting a).
- `site/content` 013bf1aa3e52071d: "углове дела" and "угао дела" already use the glossary word: дела is the genitive singular of део.
- `site/content` 95e45f7665d5e576: The text already uses the glossary word: "мањи од тела" has "тела", the genitive singular of "тело".
- `site/content` a7ad96ad8459bb32: The text already uses the glossary word: "испод дела" has "дела", the genitive singular of "део".
- `site/content` 6f5246b5753700a5: The text already uses the glossary word: "жицу" (accusative) and "жицом" (instrumental) are inflections of "жица".
- `site/content` 942a8c0af54ba201: "part number" is the catalogue number of the tool, not a finished workpiece; the text "каталошки број дела" is correct and already has "дела", the genitive of "део", which the checker missed. (other sense: part)
- `site/content` ea0cd2ec20d501cf: "part number" is the vendor's catalogue number of the tool, not a machined piece; the text already has "број дела", the genitive of "део". (other sense: part)
- `site/content` f140d80298473933: "Увезена тела" already uses the plural of "тело" for the body imports; the other "Body" is the tab name and stays in English.
- `site/content` 0f9aeae3aab19404: "приказ тела" is the genitive of "тело" and "врха или осе" is the genitive of "оса"; both glossary words are already used.
- `site/content` 083e1f6d31231a11: "без прилагођеног тела" already uses the genitive of "тело" for the custom body.
- `site/content` edc6084822f90412: Already uses the glossary word: "на оси" is the locative singular of "оса".
- `site/content` a8da0bff25a81a15: Already uses the glossary word: "коте" is the accusative plural of "кота".
- `site/content` 303112ef9c6fb22d: Already uses the glossary word: "тела" is the nominative plural of "тело".
- `site/content` e68dce76ac0859ff: "Automatic assembly" is the action of joining the tool components, so "склапање" is right; "склоп" is the finished design of placed parts. (other sense: assembly)
- `site/content` 74d21f18a79d6de4: Already uses both glossary words: "тела" is the genitive singular of "тело", and "делови" is the nominative plural of "део".
- `site/content` 9614796f3ebdbd8a: Already uses the glossary word: "делове" and "делом" are the accusative plural and instrumental singular of "део".
- `site/content` 090f2e6b6c565f4c: Already uses the glossary word: "делом" is the instrumental singular of "део".
- `site/content` cb56936ecb42a1f2: Already uses the glossary word: "дуж осе чауре" has the genitive singular of "оса".
- `site/content` 44e732d11c331458: The text already uses the glossary word оса in the accusative singular: "Z осу и X осу"; the checker missed the inflection.
- `site/content` f97c2a975dd5ad2d: The text already uses the glossary word тело in inflected forms: "тела" (plural, and genitive in "без тела", "измена тела"); the checker missed the inflection.
- `site/content` e4626dfba4014bcb: "тела" is the genitive singular of the glossary word "тело" (required after "нема"); the checker missed the inflection.
- `site/content` ba804eca63f168f2: Already uses the glossary word: "оси" and "осе" are inflections of "оса" (axis).
- `site/content` ddd1a197cbbc5645: Already uses the glossary word: "с делом" is the instrumental of "део" (part).
- `site/content` 2aa76d08b931e040: Already uses the glossary word: "машинској стези" is the locative of "машинска стега" (vise), with the regular г to з change.
- `site/content` e0426eca978ecd5b: Already uses the glossary word: "дела" is the genitive of "део" (part).
- `site/content` 34f8e4167c66afed: Already uses the glossary word: "оси" and "осе" are inflections of "оса" (axis).

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 523 uses, 386 ok, 80 other sense, 57 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6673 uses, 5365 ok, 851 other sense, 457 violations.

These are the numbers after the corrections of 2026-12-26. The list of flags above is from the run. The flags that came with
the corrections were not judged one by one; part of them are names of the app that now stand in English.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 446 | 3447792 | 3910560 | 1026683 | 24.45 | 96 |
| glossary | 101 | 406 | 783620 | 1526522 | 77373 | 8.12 | 14 |
| read1 | 103 | 412 | 2431199 | 3089035 | 161449 | 23.30 | 25 |
| read2 | 103 | 412 | 2372630 | 3072254 | 136749 | 22.33 | 22 |
| retry | 18 | 72 | 152574 | 300285 | 11411 | 0.75 | 2 |
| wordlist | 8 | 182 | 2035209 | 7364275 | 197419 | 28.08 | 39 |

Wall time: 2026-12-23 22:58 PST to 2026-12-24 04:14 PST. List price is what the tokens would cost on the API; the run used a subscription.

## State when these pages came to main (2026-12-26)

Compared with NeoTech/Camcraft `6656284c99`: the English of 20 of the 75 pages has changed since this translation, and
these pages still say what the older English said. The other 55 are up to date. Nothing was translated again. Each page of
the site names the CamCraft commit that it was translated from; the site has no other mark for a page that is behind.

| Page | Segments whose English changed or is new |
|---|---:|
| `site/content/guide/automate/cli.md` | 7 |
| `site/content/guide/automate/mcp.md` | 5 |
| `site/content/guide/check-and-post/machines.md` | 5 |
| `site/content/guide/check-and-post/posting.md` | 11 |
| `site/content/guide/getting-started/first-4axis-part.md` | 4 |
| `site/content/guide/getting-started/first-continuous-4axis-part.md` | 4 |
| `site/content/guide/getting-started/first-run.md` | 23 |
| `site/content/guide/getting-started/keyboard-and-mouse.md` | 2 |
| `site/content/guide/getting-started/workflows.md` | 10 |
| `site/content/guide/multi-axis/operations-multiaxis.md` | 6 |
| `site/content/guide/operations/_index.md` | 3 |
| `site/content/guide/operations/operations-2d.md` | 8 |
| `site/content/guide/operations/operations-3d.md` | 13 |
| `site/content/guide/operations/operations-probing.md` | 1 |
| `site/content/guide/operations/operations-turning.md` | 1 |
| `site/content/guide/reference/glossary.md` | 1 |
| `site/content/guide/set-up/setups.md` | 1 |
| `site/content/guide/set-up/tools.md` | 12 |
| `site/content/guide/set-up/workholding.md` | 11 |
| `docs/user-guide/start-options.md` | 1 |

The table "Numbers" says that 29 segments of `site/content` are still refused. None is open: `check` at the source commit
gives 0 segments missing in both parts.

## Second run (2026-12-28)

CamCraft's pages changed between `44e08de6b5` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 139 segments that were
new or changed (138 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 25 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 139 segments | 0 / 4 / 2 / 0 |
| 3, 25 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `54bd2f2c`: Tapping cycle "speed over zero" is spindle speed; the text said only "брзина", which can read as travel speed.
- `beba03a2`: Tool "speed" was "брзина"; it is the spindle speed, now "број обртаја вретена" as in the recipes text.
- `48cae51c`: "the post is held" was "задржава испис", which can read as keeps the output; now the output is blocked (twice).
- `afe5d654`: "The post is then held" was "задржава испис", which can read as keeps the output; now the output is blocked.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 other sense, 0 violations.
- Violations in the segments of this run: 0.

Open for a native reader: A hole is *рупа* and *отвор*. *Лежиште* for the seat of a fixture.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. The final pass found the ending of the kept last sentence changed ("ивице припремака" for the old "ивице припремка"); the old ending was restored, and the page rebuilt.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/sr.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/sr.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed plural "као луци" -> "као лукови" and word order "исте блокове `G03`".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
