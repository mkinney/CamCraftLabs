<!-- provenance: report of the full docs translation run (xlate-gl-job); made by the driver, our own text. -->
# CamCraft docs in Galician: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/gl` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/gl/user-guide` and `pilot/docs-full/gl/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/gl-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/gl-web.md](../../../data/glossary/gl-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

The rule of the run did not ask for read 3. It was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 7 class A in 5157 warning segments (0.14 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 1 / 1 (2) | 1 / 0 (1) | 0 / 2 (1) | 1 / 4 |
| site/content | 4770 | 4770 | 0 | 25 / 56 (81) | 6 / 15 (20) | 2 / 23 (21) | 6 / 45 |

The first version of this table had 4740 accepted and 29 still refused for `site/content`. At that commit `status` gave 1
segment to translate, so only one was open before read 3: `b30797e86b554c70` (3D operations, how a tool that is not
centre-cutting enters a level). It is translated now, by the agent that ran read 3, and one more reader read it.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs, because that command was refused in the session.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3343 of the
  5271 segments with words (284 of the user guide, 3059 of the site), in 42 parts of 71 to 81, one reader for each part.
  Each reader had `rules.md`, the usual Galician shop words and a list of 24 returning errors (from the reports of the other
  languages, and usual mix-ups of shop terms), and logged for each segment the English words that carry the instruction and
  the Galician words that carry the same. A script checked that no segment is missing from the logs and that the Galician
  words are in the text.
- **Limits of the read:** several readers wrote the log after the read and not during it. The reader of part 8 saw lines of the
  reports of three other languages about the segment that it named (`f179920751f54150`), so that finding is not independent.
- **Test of the readers:** a script put 24 faults (a lost "non" or "só", before/after, left/right, must/can and so on) into a
  copy of 3 parts in which the readers had found nothing. New readers found 23 of 24 and named nothing else. Missed: a lost
  "só". These faults are plainer than some real ones.
- **Search after the read:** a script compared all segments, listed or not, for a lost "only", "not", order, side and limit,
  and looked for the faults that the readers had named in other segments.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 2 | 25 | 24 |
| Found by the search after read 3 | 2 | 18 | 20 |
| The 48 changed or new segments, read again by one more reader | 0 | 1 | 1 |

The search also gave 1 reference that did not agree with its heading and 2 spelling errors, all corrected. Each correction was
compared with the English before it was applied; three got other words than the reader proposed. All went through `plan` and
`apply`; none was refused. Class A is not above 10, so there was no read 4.

- **A, slug** (`bfb27a34c196a9ac`): the piece that the setup must hold was *tarugo*, a billet. Now *retallo*.
- **A, "Z offset raised" in a dry run** (`4a054d76f152cba7`) was *corrector*, the offset of one tool. The English does not say
  which offset, so the text is now *desprazamento (offset)*.
- **A, overrides** (`3d05c6325b038b38`, `2fa7aa67b84747a9`, from the search): "a low feed and rapid override" was a "low
  correction", which can mean nearly full speed. Now both overrides are set low.
- **B, setup** as *configuración* (settings). Now *amarre*. 6 segments, and 5 from the search.
- **B, edge break** as *rotura* (breakage). Now *matado da aresta*. 6 segments.
- **B, step budget** (the STEP facet budget) as a limit of *pasos*. Now *facetas STEP*. 3 segments.
- **B, step marks** as *marcas de graos* (degrees, grains). Now *chanzos*. 2 segments.
- **B, open cutoff** (wire EDM) as *corte de separación*, which is another cut on the same pages, or *corte aberto*. Now
  *tronzado aberto*. 5 from the search.
- **B, spindle** as *husillo* or *cabezal*. Now *fuso*, the glossary word. 5 from the search.
- **B, work offset** as *desprazamento de traballo*. Now *cero peza*, as on the other pages. 3 from the search. In
  `610a0f81429c6db1` "the operator's offsets" were tool offsets only.
- **B, single ones:** a radius range that could be read as its opposite; a machine-part collision narrowed to parts of the
  machine against each other; an added clause about angled holes; "a zero part offset" that read as the part zero.
- **Not applied:** the sentence about less certain shop terms in the notice (`e85cc854f8a45345`), which is there on purpose; and
  *material en exceso* for "stock to leave" (`d5a3c854d7cb1ad4`, `bdc18f8436103800`), the word of the word list and of the
  guide's own glossary page.
- **Page errors:** the two references on the Agie page have the words of their headings now.

**For the native reader:** *material en exceso* can read as surplus material; three segments of the 2D page have *material a
deixar*. The stick-out is *voladizo* or a description. More words with two forms are at the end of the next section.

Not read a third time: the 1928 segments that the script did not list. This is not a native review.

## After the review of read 3

Corrections of 2026-12-23, from the [review of read 3](https://github.com/mkinney/CamCraftLabs/pull/1176#issuecomment-8020537354)
and one open point of the [review before it](https://github.com/mkinney/CamCraftLabs/pull/1176#issuecomment-8020213539).
112 segments changed, all through `plan` and `apply`; the agent that wrote them compared them with the English, and no
other reader has read them.

- **Changed meaning** (`fe04e633ce2e499a`): "straight cutoff" with the 20 mm stock was *corte de separación recto*, another
  cut. Now *tronzado aberto recto*. A search of each segment with "cutoff", "separation" or "parting" found no other one.
- **"down Z"** (`2e31c30b8993c825`): "down" was lost. Now *cara abaixo en Z*.
- **"Checks"** (`de07d07209556c79`), a heading on three pages: now *Comprobacións (Checks)*.
- **Radius** is *raio* everywhere, as in the word list. 32 segments had *radio*.
- **Jaw** is *gadoupa* everywhere, and *mordaza* is only the vise. 15 segments had *mordaza* or *mandíbula* for a jaw.
- **Operation names:** the app has no Galician catalogue and shows them in English. The headings of the operation pages and
  the table of the operations page now have the English name with the Galician in parentheses, and the segments that named
  operations only in Galician have the English names. Running text can still have a Galician name (*Roscado*, *Tronzado*) that
  a heading of the same page explains.
- **Form gauge** as *galga de forma*, a measuring tool. Now *ferramenta de forma*, as on the rest of the page. 2 segments.
- The word list is in `pilot/docs-i18n`, because the site build allows no other file in the folder of a language.

**For the native reader, words with more than one form:** *rañura* / *ranura*, *folgura* / *folga*, *furado* / *burato* /
*furo*, *peza en bruto* / *material en bruto*, *mandrinado* / *mandriñado*, and *Deburr* as *desbarbar* / *rebarbar*.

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
- `site/content` b28e777358247b65: "verifique" is the correct imperative of the glossary verb "verificar" (c becomes qu), which the checker missed.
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
- `site/content` 59b618fed81d4535, 6e075a15e660a388 (read 3): "cut" stands only in "open cutoff", which is "tronzado aberto", and in the wire names Berco Cut and Cobra Cut D. (other sense: cut)
- `site/content` dba000fe3837f457 (read 3): the offset here is the work offset, "cero peza". (other sense: offset)
- `site/content` b30797e86b554c70 (read 3): "Offset rings" is the name of a strategy in the app and stays in English. (other sense: offset)
- `site/content` after the review of read 3, 18 segments (`995f327fae6dd752`, `0c359ef074ba9030`, `0b9543c84f9f98c5`, `9b112e2358d46e30`, `9a430e3a638d42c3`, `9ceec604effa4ced`, `f344e896162c195c`, `5b086979f8bbeb99`, `5e0c664ecd958491`, `f5eed098e6576b1d`, `e0adc89de4125fa5`, `e8231c48e2f66858`, `c6a98f012450ccbb`, `f53a6fa6f4efb6de`, `266a2d742d62c20b`, `9b1846462a67d98e`, `0b0303c8a2b03a43`, `819b3de316c246da`): the terms stand only in names of operations, which stay in English, or in "form gauge", which is a cutting tool. (declared as other sense)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 552 uses, 499 ok, 49 other sense, 4 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6698 uses, 6230 ok, 456 other sense, 12 violations.
- The glossary of these counts is a copy of `data/glossary` with `pilot/docs-i18n/gl-wordlist.tsv` as its `gl.tsv`, as in the first run. Without that file the tool finds no enforced Galician word.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 450 | 3462398 | 4033150 | 1030354 | 24.56 | 93 |
| glossary | 40 | 160 | 232085 | 540797 | 18010 | 2.33 | 3 |
| read1 | 103 | 412 | 2446426 | 3114948 | 150690 | 23.21 | 23 |
| read2 | 103 | 412 | 2376307 | 3100013 | 116982 | 21.97 | 19 |
| retry | 19 | 76 | 166607 | 318934 | 15633 | 0.85 | 2 |
| wordlist | 8 | 174 | 850955 | 4367449 | 182877 | 14.04 | 34 |

Read 3 is not in this table: its tokens were not recorded in the same form. Wall time of the first run, without read 3: 2026-12-23 19:16 PST to 2026-12-23 20:02 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 150 segments | 0 / 7 / 2 / 1 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: Z stop / upper stop read as a mechanical stop, not the end of Z travel; "clamp" was a workholding strap clamp.
- `316baf6c`: Probe that feeds "into material" was translated as feeding "towards the material".
- `26bdeb1f`: "G50 S alone before G96" read as "only before G96"; now "in a block of its own".
- `b9025335`: "frame commands" read as any coordinate system commands, not Sinumerik FRAME; false other sense "pass" removed (threading passes are pasadas).
- `23b285a1`: "part turned about Y" read as already turned; the part rotates about Y.
- `5b4707d5`: "bridged hole" was "furado salvado" (saved hole), not a hole the passes cross without lifting.
- `49a91850`: Second "lead" was bare "avance", which is the glossary word for feed; now thread advance per turn.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 423 uses, 373 ok, 50 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 5199 uses, 4670 ok, 498 other sense, 31 violations.
- Violations in the segments of this run: 0.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `809aaedb`: "offset" (needs corrector): the kept wording of the unchanged sentence says "desprazamento", as the earlier runs have it. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/gl.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: Portuguese "lê" -> Galician "le", and "bloques `G03`" word order.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 426 uses, 375 ok, 50 declared another sense, 1 violations.

This is not a native review. Tokens and time were not recorded.
