<!-- provenance: report of the full docs translation run (xlate-lo-job); made by the driver, our own text. -->
# CamCraft docs in Lao: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/lo` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/lo/user-guide` and `pilot/docs-full/lo/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-full/lo/wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 12 class A in 5157 warning segments (0.23 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 3 (6) | 4 / 5 (9) | not run | 0 / 0 |
| site/content | 4770 | 4741 | 29 | 30 / 74 (104) | 8 / 24 (32) | not run | 7 / 73 |

## Glossary flags kept, with the reason

- `site/content` 1733b26a2dabb47c: "finish" here is surface finish (the quality of the surface), a topic of the fundamentals section, not the finishing pass; the glossary word would name the finishing operation. (other sense: finish)
- `site/content` d9eef3c05c5bc9fb: "tool cards" are the chat cards that show the software tools the AI called, not cutting tools; the glossary word would read as a cutting tool, and the text describes the cards with the English term in brackets. (other sense: tool)
- `site/content` f38dd8a3222414d6: "View controls" are the buttons and options of the app's browser panel, not the CNC control unit; ຕົວຄວບຄຸມ would point to the machine control, so the plain description stands. (other sense: control)
- `site/content` 18e36bc3be1d9328: "Path control" is the path-following mode (G64/G61), the act of controlling the path, not the CNC control unit; ການຄວບຄຸມເສັ້ນທາງ is the right noun for it. (other sense: control)
- `site/content` 27a854cb8f7fbf4d: "before you cut" is the verb, correctly translated with the verb ຕັດ (ກ່ອນທີ່ທ່ານຈະຕັດ); the glossary word ການຕັດ is the noun for one cutting action or the material removed. (other sense: cut)
- `site/content` c359cb21fd25ca01: "cut" is a verb here ("would cut", "cuts deeper"); the text uses the verb ຕັດ, the stem of the glossary noun ການຕັດ, and the noun form would be wrong grammar. (other sense: cut)
- `site/content` 16fc06910268226e: "control" occurs only in "tool centre point control" and "AI contour control", which are control functions (the act of controlling), not the CNC control unit; ການຄວບຄຸມ is right for the first and the second is a function name kept in English, so ຕົວຄວບຄຸມ (the controller device) would be wrong. (other sense: control)
- `site/content` 5e6c058a018fe018: "gets cut again" is a passive verb; the text has the verb form ຖືກຕັດ of the same root, and the glossary noun ການຕັດ (with the nominal prefix ການ) would be ungrammatical after ຖືກ. (other sense: cut)
- `site/content` e5a87a187ae0fa43: "Surface finish" is the quality of the surface (ຜິວສຳເລັດຮູບ), not the finishing pass that the glossary word names. (other sense: finish)
- `site/content` 79219c0b5625672a: "A finer finish" is the surface finish left on the part (ຜິວສຳເລັດຮູບ), not the finishing pass that the glossary word names. (other sense: finish)
- `site/content` 8fc8cda8f4d4cca3: "Feed" here is the feed motion and its direction (ການປ້ອນ), not the feed rate; "a better finish" is the surface finish (ຜິວສຳເລັດຮູບ), not the finishing pass. (other sense: feed, finish)
- `site/content` f113b9e4ec0fc6ed: "cuts no deeper" and "is cut to the centreline" are verbs; the text correctly uses the verb ຕັດ, while the glossary ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` e8ea866d679caef3: "cuts through the bar" is a verb; the text correctly uses the verb ຕັດທະລຸ, while the glossary ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 36c4a04557d96462: "Setup" is only the app menu name in the quoted paths (Setup > Tools, Setup > Stock), which stay in English; "set up stock" is a verb, correctly ຕັ້ງຄ່າ, not the clamping noun. (other sense: setup)
- `site/content` 7150c53c780e32af: The glossary word ການຕັ້ງຄ່າ is the everyday Lao word for software settings/configuration; here setup is the clamping of the work with its operations, so 'the settings' Operations row' would mislead. ການຕັ້ງຊິ້ນວຽກ (setup) says the right sense. (other sense: setup)
- `site/content` c4055ad0a9dd0421: The glossary word ການຕັ້ງຄ່າ means software settings/configuration; next to a Properties pane and buttons, 'setup tool list' would read as a settings tool list. ການຕັ້ງຊິ້ນວຽກ (setup) correctly names the clamping of the work. (other sense: setup)
- `site/content` b2e86c38ebb88c19: "cuts" is a verb here ("while the tool cuts"), correctly translated with the verb ກຳລັງຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 2cf3eb8651d20a38: "cuts" is a verb here (and "centre-cutting" describes the ball); the plain verb ຕັດ is correct, the glossary noun ການຕັດ does not fit. (other sense: cut)
- `site/content` 3fac04d7bf001579: "control" is a settings group in the app, not the CNC control unit; ຕົວຄວບຄຸມ would be read as the CNC control. (other sense: control)
- `site/content` e9fdc5bcb47ccbd0: "Engrave" is the name of a CamCraft operation in a list of operation names and stays in English. (other sense: engrave)
- `site/content` 3d0eaece08e7ebad: "any part of the stock" means a portion, not a workpiece; "finish surface" already uses the glossary stem in the compound ພື້ນຜິວສຳເລັດຮູບ, without the noun prefix ການ. (other sense: part)
- `site/content` 2eb024012ef28356: "finish surface" already uses the glossary stem in the compound ພື້ນຜິວສຳເລັດຮູບ, without the noun prefix ການ; the checker missed it.
- `site/content` f00a860c7febeef1: "control" is the tilted-plane setting in the app, not the CNC control unit; the glossary word would name the machine's controller. (other sense: control)
- `site/content` b4a062bbf398fc17: "is cut" is a passive verb here, translated with the verb ຖືກຕັດ; the glossary word is the noun for one cutting action. (other sense: cut)
- `site/content` 6f5facfe4f469e1b: "Multi-Axis" occurs only in the operation names Multi-Axis Contour, Rough and Deburr, which stay in English. (other sense: multi-axis)
- `site/content` 0edbee42ead1ec94: "Multi-Axis" occurs only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis)
- `site/content` 3c04030c683ca53d: "Multi-Axis" occurs only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis)
- `site/content` 3e5f5b1f87fd2d30: "Multi-Axis" occurs only in the operation name Multi-Axis Deburr and the link to its section, which stay in English. (other sense: multi-axis)
- `site/content` cd9e59c734a47e87: "Multi-Axis" occurs only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis)
- `site/content` 42a350d7ea0a95aa: "feeds through it" is a verb (the tool moves through the stock while cutting), translated as ປ້ອນຕັດຜ່ານ; the glossary words mean the feed rate, a noun for a speed value. (other sense: feed)
- `site/content` 369e3483e73cd4f5: "no level cuts more than one stepdown" is a verb, translated with the verb ຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` c6882ffa0289f6d5: "nothing to cut" is a verb, translated as ບໍ່ເຫຼືອຫຍັງໃຫ້ຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 277ca1ed83c88fc8: "stock that no level has cut" is a verb, translated as ຍັງບໍ່ມີຊັ້ນໃດຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` aabcdda6ae53210c: All five terms occur only inside quoted program messages, which stay in English by rule; the only text outside the quotes is the translated lead-in. (other sense: tool, corner radius, axis, part, setup)
- `site/content` 41d1c84fb8cc3776: 'is cut all the way round' is a passive verb, correctly given as ຖືກຕັດ; the glossary row is the noun (one cutting action), and its nominal prefix ການ does not fit here. (other sense: cut)
- `site/content` a74cbbfa1fd32e4e: The glossary word ການຕັ້ງຄ່າ reads as settings or parameter configuration, so 'in another setup' would become 'in another setting'; ການຕັ້ງຊິ້ນວຽກ (setup) says the clamping of the work that is meant. (other sense: setup)
- `site/content` 0c359ef074ba9030: 'what to cut' is a verb, correctly given as ສິ່ງທີ່ຈະຕັດ; the glossary row is the noun (one cutting action or the material removed). (other sense: cut)
- `site/content` 5159ded5f27de3e2: The glossary word ການຕັ້ງຄ່າ reads as settings, so 'setup alignment' would become 'alignment of the settings'; ການຕັ້ງຊິ້ນວຽກ (setup) says the clamped work setup that is meant. (other sense: setup)
- `site/content` 65648ca585cf5bbe: "cuts" is a verb here (the option cuts a finish sequence), while the glossary row is the noun for one cutting action; the text correctly uses the plain verb ຕັດ, and the nominalizer ການ would be wrong after the subject. (other sense: cut)
- `site/content` a7a226cffd7bb61a: "is cut from inside" is a passive verb; the text has the verb ຕັດ (ຖືກຕັດ), and the glossary noun ການຕັດ does not fit after ຖືກ. (other sense: cut)
- `site/content` ebaae1fef03f6bf4: "cuts on its air side" and "offset cuts the kept part" are verbs; the text has the verb ຕັດ, and the glossary word is the noun ການຕັດ. (other sense: cut)
- `site/content` f74371baaee0f646: "could cut into the finished wall" is a verb; the text has the verb ຕັດເຂົ້າ, and the glossary word is the noun ການຕັດ. (other sense: cut)
- `site/content` ae33d25f4597a74e: "cannot cut the gap" uses cut as a verb, correctly given as the verb ຕັດ; the glossary noun ການຕັດ (one cutting action) does not fit after ບໍ່ສາມາດ. (other sense: cut)
- `site/content` 0cabc366e99e122f: "in equal parts" means equal steps towards the wall, given as ເປັນຂັ້ນເທົ່າໆກັນ; it is not a workpiece, so ຊິ້ນສ່ວນ would be wrong. (other sense: part)
- `site/content` d24beb001e6e72f1: "cuts" and "not cut" are verbs, correctly given as ຕັດ and ຖືກຕັດ; "Control" is the name of a compensation option value in the app, not the CNC control unit, so it stays in English. (other sense: cut, control)
- `site/content` a218a15ff2eaa3d6: "cut" is only a verb here ("cut with a ball end mill", "each row is cut"); the text uses the verb ຕັດ, and the glossary word ການຕັດ is the noun. (other sense: cut)
- `site/content` 0954e768dd96158f: "cut" is only a verb here ("cut it as a plain Slot", "an Adaptive, cuts it"), inside quoted program messages; the Lao gloss uses the verb ຕັດ, and the glossary word ການຕັດ is the noun. (other sense: cut)
- `site/content` 59f4c74d03f99873: "part" means a portion of the slot (ສ່ວນ), not a workpiece, so ຊິ້ນສ່ວນ would be wrong; "cuts every pass" is a verb, translated with the verb ຕັດ, and the glossary word ການຕັດ is the noun. (other sense: part, cut)
- `site/content` 9ceec604effa4ced: "cut" is a passive verb here (each loop is cut, the start loop is cut first); the text correctly uses the verb ຖືກຕັດ, while the glossary ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 8b6368cce07d3222: "cut" is only a verb here (is cut, cuts, would cut it); the text uses the verb ຕັດ, the stem of the glossary noun ການຕັດ, which would be wrong grammar here. (other sense: cut)
- `site/content` e2bd03c71c1fb079: "drill" is part of the example folder name 2d/drill-overfeed, a path that must stay as it is. (other sense: drill)
- `site/content` 385ae123edb933ef: "cut" is only a verb here (the tap cuts one peck depth, cuts on); the text uses the verb ຕັດ, the stem of the glossary noun ການຕັດ. (other sense: cut)
- `site/content` c0d12a1be36ccd70: "cut" is only a verb here (the strategy cuts holes, cuts a counterbore); the text uses the verb ຕັດ, the stem of the glossary noun ການຕັດ. (other sense: cut)
- `site/content` 3b34245f54ac4968: "cut" is only a verb here (Auto cuts from the centre, Outside cuts the wall ring); the text uses the verb ຕັດ, the stem of the glossary noun ການຕັດ. (other sense: cut)
- `site/content` 718381da37e1f5ff: "cut" is only a verb here (is cut with, cannot cut, is cut by, is cut like); the text uses the Lao verb ຕັດ / ຖືກຕັດ, the same root as the glossary noun ການຕັດ, which would be wrong grammar in these places. (other sense: cut)
- `site/content` 1ca927d470d08219: "cut" is only a verb here ("nothing to cut", "nothing left to cut"), correctly translated with the verb ຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 72c6b157eb5d8a7c: "cut" is only a verb here: "cut to the machining region" means trimmed to it, and "is cut past its open edge" is a passive verb; both use the verb ຕັດ, and the glossary word ການຕັດ is the noun. (other sense: cut)
- `site/content` fb82e47e0774c45a: "cuts one pass" and "has already cut" are verbs; the glossary word ການຕັດ is the noun for one cutting action. The text correctly uses the plain verb ຕັດ, the root of the glossary word. (other sense: cut)
- `site/content` 48bb1ee53ddf1469: "cut into the raster" is a verb and means that boundaries, faces or items clip part of the raster area, not a cutting action of the tool; ການຕັດ would suggest machining. (other sense: cut)
- `site/content` f84a38ce5e6514a0: "cut" is a verb here ("cannot cut different upper and lower profiles"); the glossary row is the noun ການຕັດ, and the text correctly uses its verb form ຕັດ after ບໍ່ສາມາດ. (other sense: cut)
- `site/content` d791476ba5ae901b: "feeds sideways" is a verb for the electrode's motion, translated with the verb ປ້ອນ; the glossary words mean the feed rate (a speed), which the English does not mention here. (other sense: feed)
- `site/content` 9d4fba4596d912af: "to cut", "it cuts" and "are cut first" are all verbs, translated with the verb ຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 853c821ca8d15037: "cut" is only a verb inside the quoted program message ("no contour to cut"); the gloss correctly uses the verb ຕັດ, not the noun ການຕັດ. (other sense: cut)
- `site/content` 4831e0a629b2c417: "cutting work" and "cuts only" stand only inside quoted program messages that stay in English; there is no noun "cut" to translate. (other sense: cut)
- `site/content` 339e865a48cf9056: "cut" is a verb every time ("to cut", "it cuts", "is cut"); the text correctly uses the verb ຕັດ, not the noun ການຕັດ. (other sense: cut)
- `site/content` e831bc0d3caf817a: "is cut at Corner feed" is a passive verb, correctly written as the verb ຖືກຕັດ; the glossary word ການຕັດ is the noun for one cutting action. (other sense: cut)
- `site/content` 78567176cf274d26: The whole segment is a fragment of a quoted message that the program prints, so it stays in English; "part" has its glossary sense but is not translated here.
- `site/content` 706c6e4fa5f64fde: "Part" occurs only inside the app field labels "Top of Part Z" and "Bottom of Part Z", which stay in English; the sentence has no other "part" to translate. (other sense: part)
- `site/content` ca98eee57338e26f: "cuts the stock" and "not cut yet" are verb forms; the glossary word is the noun for one cutting action. The text correctly uses the verb ຕັດ. (other sense: cut)
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion of it, not a finished workpiece; ສ່ວນໃດກໍໄດ້ is right and ຊິ້ນສ່ວນ would be wrong. (other sense: part)
- `site/content` 1a328a48485e3ff1: "that an earlier operation already cut" is a verb; the glossary word is the noun for one cutting action. The text correctly uses the verb ຕັດ. (other sense: cut)
- `site/content` 5ba8f80bc279cd4a: "any part of the name" means a portion of the name text, not a workpiece; ສ່ວນໃດກໍໄດ້ຂອງຊື່ is correct and ຊິ້ນສ່ວນ would be wrong here. (other sense: part)
- `site/content` 2aa76d08b931e040: "cut" is a verb both times here ("cut the part free", "was cut in an earlier setup"); the glossary word ການຕັດ is the noun for one cutting action, and the text correctly uses its verb form ຕັດ (ໄດ້ຕັດ, ຖືກຕັດ). (other sense: cut)

## Check

- `docs/user-guide`: 2 page errors, 0 segments missing; glossary: 281 uses, 261 ok, 20 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 3790 uses, 3577 ok, 210 other sense, 3 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 434 | 4203318 | 3861567 | 1696139 | 34.16 | 142 |
| glossary | 35 | 140 | 248793 | 511665 | 22893 | 2.55 | 4 |
| read1 | 103 | 412 | 3174455 | 3768992 | 226562 | 30.68 | 30 |
| read2 | 103 | 412 | 3076288 | 3746164 | 171535 | 28.79 | 24 |
| retry | 28 | 112 | 326432 | 519236 | 49521 | 1.85 | 5 |
| wordlist | 8 | 140 | 539884 | 2318434 | 157327 | 10.51 | 33 |

Wall time: 2026-12-23 20:08 PST to 2026-12-24 04:24 PST. List price is what the tokens would cost on the API; the run used a subscription.
