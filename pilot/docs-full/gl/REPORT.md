<!-- provenance: report of the full docs translation run (xlate-gl-job); made by the driver, our own text. -->
# CamCraft docs in Galician: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/gl` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/gl/user-guide` and `pilot/docs-full/gl/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-full/gl/wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 7 class A in 5157 warning segments (0.14 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 1 / 1 (2) | 1 / 0 (1) | not run | 1 / 4 |
| site/content | 4770 | 4740 | 29 | 25 / 56 (81) | 6 / 15 (20) | not run | 6 / 45 |

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: The text already uses the glossary word: "Verifique" is the formal imperative of "verificar" (c becomes qu before e), which the checker missed.
- `docs/user-guide` cab65056f564a26a: The text already uses the glossary word: "Verifique" is the formal imperative of "verificar" (c becomes qu before e), which the checker missed.
- `docs/user-guide` 51cacb1080e91381: The text already uses the glossary word: "Verifique" is the formal imperative of "verificar" (spelling change c to qu), which the checker missed.
- `docs/user-guide` 341a0aa6d0eaccc5: The text already uses the glossary word: "verifique" is the formal imperative of "verificar" (spelling change c > qu), which the checker missed.
- `site/content` 174d09cb6ee30386: "verifíqueo" is already the glossary verb verificar (imperative "verifique" + pronoun "o"); the checker missed the c/qu spelling change and the accent.
- `site/content` db06a443fae43de9: "project work datum" is the work zero (coordinate origin), correctly given as "orixe de traballo (cero peza)"; "referencia" would read as a datum feature or reference surface on the part, a known error. (other sense: datum)
- `site/content` 0a44881de2e01792: "Laser Profile" is the name of the CamCraft operation and its page, so it stays in English; the segment has no other use of "profile". (other sense: profile)
- `site/content` 6925bb120a0e3fa8: "Laser Profile" is the name of an operation in the app and stays in English; the segment has no other "profile". (other sense: profile)
- `site/content` 2ffe1b267f7fc371: "verify the quill is coupled" is already translated with "verifique", the regular subjunctive/imperative form of the glossary word "verificar" (c becomes qu before e); the checker missed the inflection.
- `site/content` da2ebc93968269fa: "Finish" occurs only in the operation name "3D Finish" ("3D Finish Waterline", "3D Finish takes ..."), an app label that stays in English; the segment has no finishing pass or surface finish to translate as "acabado". (other sense: finish)
- `site/content` c193838398e7ec2c: The text already uses "verifique", the correct subjunctive/imperative form of the glossary word "verificar" (c becomes qu); the checker missed the inflection.
- `site/content` f8289a2e4920f479: "Rough" occurs only in the operation name Multi-Axis Rough, which stays in English like the other operation names in the list. (other sense: rough)
- `site/content` 646bb1dd6b5c1727: "Rough" occurs only in the operation name Multi-Axis Rough, which stays in English like the other operation names in the list. (other sense: rough)
- `site/content` b38a02a3cd2370f5: "Offset" occurs only in the operation name Rotary Offset, which stays in English like the other operation names in the list. (other sense: offset)
- `site/content` c1756c39ece1e257: All flagged words stand only inside quoted messages that the program prints, which stay in English by rule; they are literal screen text here, not running text to translate. (other sense: axis, pass, bar, part, operation, cut, tool)
- `site/content` 69f2a6299f5305d3: "no part of an entry" means a portion of the entry move, not a workpiece; "ningunha parte dunha entrada" is right and "peza" would be wrong. (other sense: part)
- `site/content` 30a9eac70e99ceb1: "mesh" and "rough" stand only inside quoted messages that the program prints, which stay in English by rule; they are literal screen text here (and "to rough" is a verb), not running text to translate. (other sense: mesh, rough)
- `site/content` e917b2c8a44b122f: "Passes" is only the name of the app tab (Passes tab), which stays in English; the segment has no other "pass". (other sense: pass)
- `site/content` a995d19a5102be60: "Passes" is only the name of the app tab (Passes tab), which stays in English; the segment has no other "pass". (other sense: pass)
- `site/content` aabcdda6ae53210c: All flagged words stand only inside straight-quoted messages that the program prints, which stay in English by rule; the only text outside the quotes is the bold lead-in, already translated. 'section' is also another sense (the Geometry section of the app, not a section cut). 'tool', 'axis', 'pass'  (other sense: section)
- `site/content` 0b9543c84f9f98c5: taper: 'ferramenta cónica' already uses the adjective of 'cono' for a cone-shaped cutter, while 'ferramenta de cono' would read as a taper-shank tool; operation: the word occurs only inside the quoted program message, which stays in English. (other sense: taper, operation)
- `site/content` e30c999bba5ccdc1: "Tool and cutting data" is the on-screen name of a parameter group in the app, so it stays in English like the other app labels; neither term is used as a shop term here. (other sense: tool, cutting data)
- `site/content` e49a9dd92fd95462: "its steep first part" is the first portion of the arc, not a workpiece; "parte" is right and "peza" would be wrong. (other sense: part)
- `site/content` cdebfa6aa17a9847: "Passes" is the name of the parameter panel in the app, an app label that stays in English; no pass of the tool is meant. (other sense: pass)
- `site/content` 556480b0b82ae924: The text already uses the glossary word: "verifique" is the formal imperative of "verificar"; the checker missed the inflection (c/qu spelling change).
- `site/content` 6a1e2882052e2b99: "tool" occurs only in the app option name "Entered tool" (once as the token, once in plain text), and app labels stay in English; there is no separate cutting-tool noun to translate. (other sense: tool)
- `site/content` 6743a787b30e12c6: "a Slot" is the name of the CamCraft operation, which stays in English; it does not mean the groove. (other sense: slot)
- `site/content` 8aa7afdb01530c2a: "cuts a longer step short" is an idiom for shortening the step (acurta); it is not a cutting action. (other sense: cut)
- `site/content` 59f4c74d03f99873: "the part of a slot" means a portion of the slot (a parte dunha rañura), not a workpiece. (other sense: part)
- `site/content` b28e777358247b65: "verifique" is the correct imperative of the glossary verb "verificar" (c becomes qu), which the checker missed. Separate typo, not changed here: "Rexenéreaa" should be "Rexenérea".
- `site/content` b7afacb6ab3b4ed8: "only part of a solid model's edge loop" means a portion of the loop, not a workpiece, so "nunha parte" is right and "peza" would be wrong; the other "Part" is inside the app label token. (other sense: part)
- `site/content` addabd4f0399b1e7: "Cross Drill" is the name of an operation in the app and stays in English; the other "drill" is inside a quoted program message that stays in English. (other sense: drill)
- `site/content` bbb9beec7a18d97f: "Thread" is the name of the Thread operation (next to Bore), not the helical ridge; "rosca" would name the feature, not the operation. (other sense: thread)
- `site/content` c0d12a1be36ccd70: "Drill" is the name of the Drill operation, whose boring cycle is meant; it is not the drill tool or drilling itself, so the name stays in English like Bore. (other sense: drill)
- `site/content` 197b4188d5adbc2c: "operation" stands only inside the quoted message that the program prints, which stays in English; the sentence itself does not use the term. (other sense: operation)
- `site/content` 78c2a11365af21af: "Verify" is the name of the app's Verify page/function here (subject of "Verify checks these cuts"), not the verb, so it stays in English; the action itself is translated with "comproba". (other sense: verify)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in "Berco Cut", the product name of the wire, which stays as it is; no cutting action is named. (other sense: cut)
- `site/content` 274195dc5a3db251: "Actual datum" is the work zero checked on the control, not a reference feature on the part; "cero de traballo real" says this, and "referencia" would be read as a reference surface. (other sense: datum)
- `site/content` acd14d30a4b16908: "Profile" occurs only in the operation name Laser Profile, which stays in English as an app label. (other sense: profile)
- `site/content` 706c6e4fa5f64fde: "Part" occurs only inside the app field labels Top of Part Z, Bottom of Part Z and Parting Plane Z, which stay in English; the prose never uses the shop term. (other sense: part)
- `site/content` 5e0c664ecd958491: 'pass through a groove wall' is the verb (go through), not a machining pass; 'atravesaría' says it correctly and 'pasada' would be wrong. (other sense: pass)
- `site/content` f5eed098e6576b1d: 'cuts' occurs only as a verb inside the quoted program message, which stays in English; it is not the noun 'corte'. (other sense: cut)
- `site/content` 4b38ce655ea152b8: 'operation' has its glossary sense but occurs only inside the quoted program message, which stays in English; the quote is still open at the segment end, so no translation in parentheses can follow it here.
- `site/content` 0ec526c6a8c6e104: "form gauge" here is a cutting form tool with a ground crown that sinks the groove, not a measuring gauge; calibre/galga would name a measuring tool, so "ferramenta de forma" stands. (other sense: gauge)
- `site/content` 63558435973c3763: The text already uses "verifique", the correct imperative form of the glossary word "verificar" (c changes to qu before e); the checker missed the inflection.
- `site/content` 621fb3269d9d284a: "no part of the shank" means no portion of the shank, not a workpiece; "ningunha parte do mango" is right and "peza" would be wrong. (other sense: part)
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion or area of the stock, not a workpiece; "calquera parte do bruto" is right and "peza" would be wrong. (other sense: part)
- `site/content` fdf5f766864746be: "verifique" is the formal imperative of the glossary word "verificar" (spelling change c to qu), in the right sense; the checker missed the inflection.
- `site/content` b88ddbaec3b11ced: part: 'cutting part' is the cutting portion of the tool ('parte cortante'), not a workpiece, so 'peza' would be wrong; taper: 'taper mill' is a tool name, and 'fresa cónica' is the normal adjective form of 'cono', while the nouns 'conicidade' or 'cono' (spindle/holder cone, wire tilt) do not fit the (other sense: part, taper)

## Check

- `docs/user-guide`: 2 page errors, 0 segments missing; glossary: 552 uses, 499 ok, 49 other sense, 4 violations.
- `site/content`: 0 page errors, 1 segments missing; glossary: 6687 uses, 6265 ok, 410 other sense, 12 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 450 | 3462398 | 4033150 | 1030354 | 24.56 | 93 |
| glossary | 40 | 160 | 232085 | 540797 | 18010 | 2.33 | 3 |
| read1 | 103 | 412 | 2446426 | 3114948 | 150690 | 23.21 | 23 |
| read2 | 103 | 412 | 2376307 | 3100013 | 116982 | 21.97 | 19 |
| retry | 19 | 76 | 166607 | 318934 | 15633 | 0.85 | 2 |
| wordlist | 8 | 174 | 850955 | 4367449 | 182877 | 14.04 | 34 |

Wall time: 2026-12-23 19:16 PST to 2026-12-23 20:02 PST. List price is what the tokens would cost on the API; the run used a subscription.
