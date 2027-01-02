<!-- provenance: report of the full docs translation run (xlate-ja-job); made by the driver, our own text. -->
# CamCraft docs in Japanese: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ja`, started from the pilot memory `pilot/docs-i18n/memory/ja`.
- Pages: `pilot/docs-full/ja/user-guide` and `pilot/docs-full/ja/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 0 / 0 (0) | 0 / 0 (0) | 0 / 1 (1) | 0 / 0 |
| site/content | 4707 | 4707 | 0 | 43 / 85 (127) | 6 / 16 (22) | 0 / 34 (34) | 14 / 148 |

The first version of this table had 4697 accepted and 10 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English: the refused ones had been answered later in the run. No segment is open.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning or a prohibition, `only`, `not`, `never`, `must`,
  `no`, `without`, `unless`, `until`, an order word, a step, an axis, a direction, a side, a sign, a limit, a clamp, a
  spindle, a rapid, a plunge, a retract, a collision or a gouge. That is 3416 of the 5227 segments with words (291 of the
  user guide, 3125 of the site), in 43 parts of 44 to 113 segments, one reader for each part. Each reader had the translator
  rules and a list of 20 errors that came back in earlier languages, and logged for each segment the English words that carry
  the instruction and the Japanese words that carry the same. All segments are in the logs.
- **Test of the readers:** each part had 4 planted errors (a side, a limit, an order, a "not" or an "only"), only in the
  reader's copy. The readers found 159 of 172. Of the 13 that they missed, 10 drop *だけ* or *のみ*, and 3 are turned round
  (*外側* to *内側*, and two lost negatives). So a plain error can still be in a segment that was read. The true text of the
  172 segments was read in 2 more parts.
- **Change on the way:** after part 10 the readers' brief got a stronger request to look past the planted errors. Parts 1 to 10
  were read with the first brief.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 0 | 35 | 35 |
| Same faults in other segments, found by a search after read 3 | 0 | 23 | 23 |
| Read again after the correction (the 58 segments above) | 0 | 1 | 1 |

Each correction was compared with the English before it was applied; some got other words than the reader proposed. All went
through `plan` and `apply`. Class A is not above 10, so there was no read 4.

- **Flute as a groove:** *溝部*, *溝長*, *溝数* for the cutting part of a mill read as a slot in the part. Now *刃部*, *刃長*, *刃数*.
  Drills keep *溝長*, and a flute of the part (a twisted bar) stays *溝*.
- **Chord as its length:** *弦長*, *弦長公差*, *弦長誤差*. Now *弦*, *弦公差*, *弦誤差*. *弦長* stays where the English gives the
  size of a chord (`f7917fff48a3dc54`).
- **Ramp as an oscillation:** *揺動切り込み* for a ramp entry. Now *ランプ*, as in the other segments. *揺動* stays for the orbit of
  sinker EDM.
- **The side of a cone** as *歯面* (the tooth face of a gear). Now *側面*.
- **Single ones:** a shadow tied to the wrong object (`ffcc46321f6f9b78`), stick-out of a part as a tool overhang
  (`139d21daccf29ec8`), a roll-over of A as an unwinding (`07f0ae624c14a94b`), a plasma tip-up as something about a tip
  (`a9e1b8ebe996fa19`), a statement that read as an order to the reader (`6e075a15e660a388`), "also" that the English does not
  have (`a7ad96ad8459bb32`), and two additions (`6ee07675cce83566`, `33a3f19557ca7206`).
- **Glossary:** the glossary words for `flute`, `flank` and `chord` are *溝*, *歯面* and *弦長*, so the corrected segments declare
  another sense. The rows need a native reader.

**Bold marks, not part of the read.** 99 bold marks in the memory (the banner is one of them) did not close: after a
punctuation mark, `**` needs a space before a Japanese letter. They have one now, and a script finds none left on the pages.

**Still open, from the review of the first version:** names of operations are English in some segments and Japanese in others,
and some things have two words (*段取り* / *セットアップ*, *素材* / *ストック*). A native reader decides.

Not read a third time: the 1811 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

- `site/content` 09855a24bf4a358b: "body" here is the description text of a pull request, not a solid or surface object; 本文 is the correct word and ボディ would be wrong. (other sense: body)
- `site/content` f179920751f54150: "exit 1" is the process exit code of the command line tool, not the tool leaving the material; 終了コード 1 is correct and 後退 would be wrong. (other sense: exit)
- `site/content` 15c4a1fabf3497d7: "Setups" here is the name of an app page (the Setups page), which stays in English; the segment does not speak of a clamping setup itself. (other sense: setup)
- `site/content` 90e68dba4f8f3b8e: "Section note" is the comment of a program section (one operation in the posted output), not a cut through a part on a drawing; 断面 would be wrong, セクション is correct. (other sense: section)
- `site/content` 80eaf9910edb5da8: 'travels' is a verb here: the amount the rotary axis moves in the program (移動量), not the axis stroke limit; ストローク would be wrong. (other sense: travel)
- `site/content` 85edf25c2216bea5: 'top surface' is the physical top side of the material, for which 上面 is the standard shop word; it is not zero-thickness surface geometry (サーフェス), and 表面 would lose 'top'. (other sense: surface)
- `site/content` 9238f380c699927c: 'Rotary Parallel' is the name of an operation in the app and stays in English; the segment has no other 'parallel'. (other sense: parallel)
- `site/content` df1d5ee2a317cfb9: "cut" occurs only in "air cut", a dry run of the program that removes no material; エアカット is the established Japanese shop term for it, while 切削 or 切り取り would suggest real material removal. (other sense: cut)
- `site/content` 2ffe1b267f7fc371: "three-axis operation" means the machine running in three-axis mode (三軸動作), not one machining step with one tool and strategy, so 加工ステップ would be wrong. (other sense: operation)
- `site/content` e45153e9d581773b: chip load is already translated with the glossary word: 一刃あたりの送り is 1刃あたりの送り with the numeral in kanji, which the checker missed; the digit 1 would break the rule against digits that the English does not have.
- `site/content` b3d7b7a0fe5f2d96: chip load is already translated with the glossary word: 一刃あたりの送り is 1刃あたりの送り with the numeral in kanji, which the checker missed; the digit 1 would break the rule against digits that the English does not have.
- `site/content` d2596246bb695da5: "Tool material" is what the cutter is made of (HSS, carbide), correctly 工具材質; the glossary row 材料 means workpiece material. (other sense: material)
- `site/content` 93b155ec8a7fc892: "Cut into the part" is a verb for gouging past the finished surface, correctly 切り込んだ; the glossary row is the noun for one cutting action, and 切削 would read as normal machining of the part. (other sense: cut)
- `site/content` b88c95f948b78314: 'Flute reach' is how deep the cutting-edge length of the tool reaches, not the groove itself; 刃部 is right for milling cutters, and 溝 would read as a slot in the part. (other sense: flute)
- `site/content` da2ebc93968269fa: 'Zero' is the quantity none (ゼロ), not a reference point; 'Finish' occurs only in the operation name 3D Finish, which stays in English. (other sense: zero, finish)
- `site/content` 70cd58ef387d6b3c: 'Curved surface' is the curved shape being machined, correctly 曲面; it is not zero-thickness surface geometry (サーフェス), and 表面 would mean the outer skin. (other sense: surface)
- `site/content` 4b529f4aa03f2637: 'Chord tolerance' and 'chord error' are the deviation between chord and curve (弦公差, 弦誤差); 弦長 means the length of the chord and would be wrong here. (other sense: chord)
- `site/content` 79219c0b5625672a: The text already uses the glossary term: 一刃あたりの送り is 1刃あたりの送り with the numeral in kanji, because the English has no digit here; the checker missed the spelling variant.
- `site/content` 2feb33fe48ab38be: "Slot" occurs only in "Trochoidal Slot", the name of an operation in the app, which stays in English. (other sense: slot)
- `site/content` 6e3f1fbb2d02eafb: "Walk through" means to follow step by step, not a through feature (貫通); "controls" are the keyboard and mouse controls of the app, not the CNC control (制御装置), so 操作方法 is right. (other sense: through, control)
- `site/content` 2589455e59dd10fd: "Round bar" is the adjective (circular stock), correctly 丸棒; 丸み/丸め mean a convex edge fillet and would be wrong. (other sense: round)
- `site/content` 0000632d7e136712: "From start to finish" means from beginning to end (最初から最後まで), not a finishing pass; "round bar" is circular stock (丸棒), not an edge fillet. (other sense: finish, round)
- `site/content` 3b377fa009d2ea92: "Walked through" means explained step by step (解説), not a feature that goes through the part (貫通). (other sense: through)
- `site/content` 0549d9af614034b6: "Pocket" occurs only as the app menu command in "2D tab > Pocket", which stays in English; the English prose says "recess", correctly translated as 凹部. (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" occurs only as the app menu command in "2D tab > Contour", which stays in English; the prose has no other use of the term. (other sense: contour)
- `site/content` 65567c40bf659fd3: "Toolpath" here is the on-screen name of a ribbon group (like Create, Inspect, Output), which stays in English; it does not mean a computed path. (other sense: toolpath)
- `site/content` d65d0cf4556fcc5d: 'mouse tool' is a software pointer mode, so ツール is right; 工具 would mean a cutting tool. (other sense: tool)
- `site/content` 7a71772b7b45c2cf: 'absolute coordinate' is a position value typed in the app, so 絶対座標 is right; アブソリュート指令 is the G90 programming command. (other sense: absolute)
- `site/content` 5eb146d731a2b8f9: 'orbit' is the sideways orbiting of the sinker EDM electrode, which is 揺動 in Japanese; 回転 fits only the camera view and would read as electrode rotation. (other sense: orbit)
- `site/content` 0f04209110757918: 'allowance' is the extra size of the stock box beyond the part, so 余裕量 is right; 仕上げ代 is material left on a surface for a finishing pass. (other sense: allowance)
- `site/content` f2b4bd1ed5050751: 切り取る is the verb form of the glossary word 切り取り, which the checker missed; it fits cutting a part out of sheet.
- `site/content` b2e86c38ebb88c19: Contour, Parallel and Offset occur only in the operation names Rotary Contour, Rotary Parallel and Rotary Offset, which stay in English as app labels. (other sense: contour, parallel, offset)
- `site/content` e977128f527a86ca: "section end" is the end of a program section in the post output, not a cut through a part on a drawing; セクション is correct and 断面 would be wrong. (other sense: section)
- `site/content` 443466099c73d76d: Parallel occurs only in the operation name Rotary Parallel, which stays in English as an app label. (other sense: parallel)
- `site/content` ac6d23b9b034e7d0: Offset occurs only in the operation name Rotary Offset, which stays in English as an app label. (other sense: offset)
- `site/content` 4a211dffd50d9858: "Rotary" occurs only in the operation name Rotary Flow, a UI label that stays in English; the text names no rotary axis or table, so 回転軸/回転テーブル would add something the English does not say. (other sense: rotary)
- `site/content` 78f168bd4d0d17b9: "path" is the branch of the post's output logic (G43.4 or no-TCP), which refuses words and needs clamp codes; it is not a toolpath, so 工具経路 would be wrong and 処理方式 is right. (other sense: path)
- `site/content` 4b68ba432bf73d51: "no-TCP path" of doosan-dnm.cps is the output branch of the post processor, not the toolpath of an operation; 処理方式 is right. (other sense: path)
- `site/content` 0a56575f69e4f232: flank is the ruled side wall of the part, not the flank of a cutting edge or tooth; 歯面 would be wrong, 側面 is right (other sense: flank)
- `site/content` b76171a456eaa2ba: flanks are ruled part surfaces such as a drafted wall, not tooth or cutting-edge flanks; 側面 is right (other sense: flank)
- `site/content` 05786fb118244a8d: flank is the part wall that the tool assembly must clear, not a tooth or cutting-edge flank; 側面 is right (other sense: flank)
- `site/content` 52c92c4055765852: flanks are the vertical side walls of the model, not tooth or cutting-edge flanks; 側面 is right (other sense: flank)
- `site/content` 1ed1d67018aba439: flank is the ruled side wall of the part, not the flank of a cutting edge or tooth; 側面 is right (other sense: flank)
- `site/content` 7d87df8b8dc4158f: Retract is the name of a height field in the app, listed with Clearance, Top and Bottom; app labels stay in English (other sense: retract)
- `site/content` c42ef6990eaf4884: Retract is the name of the height field that the user sets, next to Clearance; app labels stay in English (other sense: retract)
- `site/content` 69f2a6299f5305d3: "no part of an entry" means no portion of the entry move, not a workpiece; どの部分も is correct and 部品 would be wrong. (other sense: part)
- `site/content` e3b15c30ac57f2d6: 'contour' and 'parallel' occur only in the operation names Rotary Contour and Rotary Parallel, which stay in English; the rotary axis itself is already 回転軸. (other sense: contour, parallel)
- `site/content` a3e6664df819ad86: 'rotary' occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` 72d5fb61f51c4646: 'contour' occurs only in the operation name Rotary Contour, which stays in English; the machine's rotary axis is already 回転軸. (other sense: contour)
- `site/content` 66c9abc3078f4b5b: 'rotary' occurs only in the operation name Rotary Flow (link to its section), which stays in English. (other sense: rotary)
- `site/content` 139bac0cd1d74883: 'rotary' and 'parallel' occur only in the operation names Rotary Flow, Rotary Guided and Rotary Parallel, which stay in English. (other sense: rotary, parallel)
- `site/content` 39f9e1cd9d622818: 'rotary' and 'parallel' occur only in the operation name Rotary Parallel, which stays in English. (other sense: rotary, parallel)
- `site/content` 3b518d9882d91cc9: 'rotary' and 'parallel' occur only in the operation names Rotary Parallel and Rotary Guided, which stay in English. (other sense: rotary, parallel)
- `site/content` 985703dec3f065c0: 'rotary' occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` 813fcc361470c5a0: "through" means "during" (holds its pose through the lead) and "across the whole operation" (end to end through the operation), not a hole or cut through the part; 貫通 would be wrong, and the text says その移動の間ずっと and 加工ステップ全体を通して. (other sense: through)
- `site/content` 168fff8671a3b8b1: "Rotary" occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English; the segment does not mention a rotary axis or table as such. (other sense: rotary)
- `site/content` 55ab82be6e499b77: flank is here one side of the cone of the chamfer tool, seen in section; 歯面 means the tooth surface of a gear and would be wrong, 円錐の側面 is correct. (other sense: flank)
- `site/content` 26086e24b827bf65: flank is here the side of the tool cone that lies on the chamfer plane; 歯面 means the tooth surface of a gear and would be wrong, 円錐の側面 is correct. (other sense: flank)
- `site/content` 0b9543c84f9f98c5: 'round-bottom slot' is a slot with a round floor, correctly 丸底, not an outside-edge fillet; 'operation' occurs only inside the quoted program message, which stays in English. (other sense: round, operation)
- `site/content` 9a430e3a638d42c3: 'curve and grid allowance' is a numeric tolerance of the overlap check, correctly 許容誤差; 仕上げ代 (stock left on a surface) would be wrong. (other sense: allowance)
- `site/content` f889a7577997e5cb: 'zero' is the numeric value of the floor stock, correctly ゼロ, not a reference point. (other sense: zero)
- `site/content` 80eca23d57a9c8dc: The link text is the folder path of an example in the repository, so it stays as it is. (other sense: probe)
- `site/content` 5606b84c06a796c6: 'Cut Z' is the name of an app field and stays in English. (other sense: cut)
- `site/content` c89d2bc3217f145d: 'Stage down to Cut Z', 'Top Z' and 'Stepdown' are app labels and stay in English. (other sense: cut, stepdown)
- `site/content` ce394afba2626a93: 'Cut straight through' means cutting straight on across the gap without lifting, not a through feature; 貫通 would wrongly say that the cut breaks through the part. (other sense: through)
- `site/content` 9c6ffc8dc0b0c80a: 'where it fits' means where there is room for the semicircle, correctly 収まる; はめあい is the fit of mating parts. (other sense: fit)
- `site/content` 41fca171d8c727fe: "material" occurs only inside the quoted program message ("stands in the part material"), which must stay in English; the prose has only "stock", correctly 素材, so 材料 has no place in the Japanese text. (other sense: material)
- `site/content` a0e9b38dc04a958b: The text means the chord segments themselves (弦と弦の間, between the chords); the glossary word 弦長 means chord length, a dimension, and would be wrong here. 弦 is the correct word. (other sense: chord)
- `site/content` bef1c250276844d3: "Round outline" is the adjective (circular), correctly 丸い輪郭; the glossary words 丸み/丸め name a rounded edge or the act of rounding and would suggest an outline with rounded corners. (other sense: round)
- `site/content` e5da80d9e9f98937: "material" occurs only in the printed message "no rest material", where it means stock left uncut (残材), not the workpiece material such as steel (材料); the message stays in English and its gloss 残材 is correct. (other sense: material)
- `site/content` b2688729327d177d: "zero" is the numeric value 0 allowed for the distance, not a reference point; ゼロ is correct, and 原点/ゼロ点 would be wrong. (other sense: zero)
- `site/content` 12514f8ba73a089e: "chord" is a straight feed move across the area, not the length of a segment approximating an arc, so 弦長 (chord length) is wrong; "through" is moving through air or already-cut material, not a through feature, so 貫通 is wrong. (other sense: chord, through)
- `site/content` 591e6811f41c6f24: "fit" means that the radius or entry has enough room (収まる), not the fit of mating parts; はめあい would be wrong. (other sense: fit)
- `site/content` dc5d4acac4df6d1c: "fit" means that the selected entry has enough room at the level (収まる), not the fit of mating parts; はめあい would be wrong. (other sense: fit)
- `site/content` f2609ec09e5626b3: "bend" is a curved stretch of the slot centerline (曲がり部, 曲がる), not a sheet-metal fold; 曲げ would be wrong. (other sense: bend)
- `site/content` 4e65402a7cddf817: Flank here is the inclined side of the dovetail cutter that sets the dovetail angle; 歯面 reads as a gear tooth surface, so 傾斜した側面 is the correct wording. (other sense: flank)
- `site/content` c4927a981ba11f51: "chord error" is the deviation between chord and arc (弦誤差); the glossary word 弦長 means chord length, so 弦長誤差 would wrongly say an error in the length of the chord. (other sense: chord)
- `site/content` b7afacb6ab3b4ed8: "only part of a solid model's edge loop" means a portion of the loop, not a workpiece; 一部 is correct and 部品 would be wrong. (other sense: part)
- `site/content` c05a163c5986f76c: "Boundary" here is the name of the app's settings group, which stays in English as in the user interface; it is not a limit curve in the text. (other sense: boundary)
- `site/content` f7dcbfba8e3cf529: "Chamfer" occurs only in the operation name 2D Chamfer, which stays in English; the segment does not use the word for the cut itself. (other sense: chamfer)
- `site/content` a07c6788fb0fb4eb: "Retract" occurs only in "Retract Z", the name of an app height setting next to "Clearance Z"; such names stay in English. (other sense: retract)
- `site/content` 72c6b157eb5d8a7c: "Finish" occurs only in "3D Finish", the name of an operation, which stays in English like 3D Pocket and 2D Pocket. (other sense: finish)
- `site/content` b30797e86b554c70: "Offset" occurs only in "Offset rings", the name of a clearing pattern option in the app next to Adaptive and Waterline; it stays in English. (other sense: offset)
- `site/content` fd59788b828ab170: "Offset" occurs only in "Offset rings", the name of a clearing pattern option in the app next to Waterline; it stays in English. (other sense: offset)
- `site/content` 48bb1ee53ddf1469: "cut into" is a verb here: boundaries and picked faces clip the raster toolpath, no material is cut, so 切削 would be wrong; the text already has 切り取る, the verb form of the glossary word 切り取り, which the checker missed. (other sense: cut)
- `site/content` a086c4df25175d38: "Chord tolerance" is the allowed deviation between facet and true surface (弦公差); 弦長 means chord length, a different quantity, and would be wrong here. (other sense: chord)
- `site/content` 0d483fce34f3f97f: "Chord promise, 0.005 mm" is the guaranteed chord deviation (弦公差); 弦長 would say that the chord length is 0.005 mm, which is wrong. (other sense: chord)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire's product name Berco Cut, which stays as it is; it is not a cutting action. (other sense: cut)
- `site/content` fe04e633ce2e499a: "Table" is the data table of dimensions on the page (表); テーブル would read as the machine table. (other sense: table)
- `site/content` 0afbae78a38d8c19: "Table" is the data table of stock thicknesses (表); テーブル would read as the machine table, so "outside the table" would be misread. (other sense: table)
- `site/content` b8b443d7da4f53ef: "Entry" is the place on the contour where the wire enters (進入位置), not the way of entering; アプローチ would read as the lead itself, already named リード here, or as its start at the hole. (other sense: entry)
- `site/content` 2e31c30b8993c825: orbit here is the sideways orbiting of the sinker electrode, which Japanese EDM shops call 揺動; 回転 fits only the camera view and would say that the electrode spins about its axis. (other sense: orbit)
- `site/content` 11c4de87240bf35c: EDM orbit is the sideways translation of the electrode, in Japanese 揺動; 回転 means rotation (view orbit) and would say the electrode spins. (other sense: orbit)
- `site/content` 4ee216b655c191de: EDM orbit of the electrode is 揺動; 回転 would mean a spinning electrode, a different motion. (other sense: orbit)
- `site/content` 8c1bcfaf3c25142a: The electrode orbits sideways to open the cavity: 揺動; 回転 would say that it rotates about its axis. (other sense: orbit)
- `site/content` 64a7b94fa091bed5: EDM orbit of the electrode is 揺動; 回転 fits only the view orbit. (other sense: orbit)
- `site/content` d8f0d89b9bdb20b9: Orbit radius of a sinker electrode is 揺動半径; 回転半径 would be a radius of rotation. (other sense: orbit)
- `site/content` abf60c26970470a5: Circular, vector and planetary orbits are 揺動 patterns; a vector orbit is not a rotation at all, so 回転 is wrong. (other sense: orbit)
- `site/content` 31e22f2917174dc3: The pattern, radius and move count belong to the EDM orbit, 揺動; 回転 means rotation. (other sense: orbit)
- `site/content` 7e20ec005ee97d2d: XY orbit radius and vector orbit are EDM 揺動; 回転 means rotation and does not fit a vector orbit. (other sense: orbit)
- `site/content` 121de8cacbc7c6b0: Compensation here is for electrode wear, worked out in the path by the program; 工具径補正 and 工具長補正 are control-side offsets, so 摩耗を補正 is right. (other sense: compensation)
- `site/content` d791476ba5ae901b: The verb orbit here is the EDM motion, 揺動させる; 回転させる would tell the reader to spin the electrode. (other sense: orbit)
- `site/content` a92e49ea2cdc459b: The orbit here is the Sinker Burn's EDM orbit, 揺動; 回転 means rotation. (other sense: orbit)
- `site/content` 008a66b421a9421f: Allowance here is how far the wall may move (undersize less gap), not stock left for a later operation, so 仕上げ代 is wrong. (other sense: allowance)
- `site/content` 9759e91e0a774326: The allowance left is the remaining permitted side move, not finishing stock, so 仕上げ代 is wrong. (other sense: allowance)
- `site/content` dacf657e614d26fb: The allowance refusals concern the permitted side move of the electrode, not finishing stock, so 仕上げ代 is wrong. (other sense: allowance)
- `site/content` 942cb39533afe5ea: EDM orbit is the sideways translation of the electrode, 揺動 in Japanese; 回転 means rotation and would be read as a spinning electrode. (other sense: orbit)
- `site/content` a83a02aa7015d275: EDM orbit is the sideways translation of the electrode, 揺動 in Japanese; 回転 means rotation, the wrong motion. (other sense: orbit)
- `site/content` d8ed83a7cf58b24b: The maximum orbit radius is the EDM 揺動 radius; 回転半径 would mean a radius of rotation. (other sense: orbit)
- `site/content` dc0bfc24658db555: The orbit radius is the EDM 揺動 radius; 回転半径 would mean a radius of rotation. (other sense: orbit)
- `site/content` 71090c0ee681eb6f: Sinker orbit is the sideways translation of the electrode, 揺動; 回転 means rotation, the wrong motion. (other sense: orbit)
- `site/content` fdaa1ccdb42d71f6: The allowance here is the permitted sideways move (the items below it limit the move to undersize minus gap), not material left for a later operation, so 仕上げ代 would be wrong. (other sense: allowance)
- `site/content` 38be9e9b51dd2b43: EDM orbit is the sideways translation of the electrode, 揺動; 回転 means rotation, the wrong motion. (other sense: orbit)
- `site/content` 749bfd7698ee75c2: "profile" occurs only inside the quoted program message ("a plasma profile mounts a plasma torch ..."), which must stay in English; the prose around it has no "profile" to translate. (other sense: profile)
- `site/content` 78567176cf274d26: The segment is a message that the program prints, so it stays in English; 'contour' and 'part' are words of that literal output, not translated prose. (other sense: contour, part)
- `site/content` 257b283658ed7240: 'Profile' occurs only in the operation name Plasma Profile, which stays in English as the app shows it. (other sense: profile)
- `site/content` 5b139e02df4f3f47: "blade flanks" are the two sides of a parting blade; 歯面 means a gear tooth surface and would be wrong here, 刃の両側面 is correct. (other sense: flank)
- `site/content` bcd9137df8421eac: Flank here is the side of a parting blade; 歯面 means a gear tooth surface, so 側面 is correct. (other sense: flank)
- `site/content` 2747db1078ede722: Flank here is the thread flank position of the infeed; the threading term is フランク, while 歯面 means a gear tooth surface. (other sense: flank)
- `site/content` a6b28efeb9f9fccf: Flank here is the thread flank angle and flank infeed of G76; the standard terms are フランク角 and フランク切込み, while 歯面 means a gear tooth surface. (other sense: flank)
- `site/content` 43512c1dc1ec8663: "waterjet section" is a section of the NC program that the post processes (one operation's toolpath), not a cut through a part on a drawing; 断面 would be wrong, セクション（section） is right. (other sense: section)
- `site/content` d01bfe573e4c794b: 'zero' is the 0-degree angle of the rotary axes, not the reference point the program measures from; 原点/ゼロ点 would suggest a move to the datum or machine home, so ゼロの角度 stands. (other sense: zero)
- `site/content` eaa34925800345dc: 'chord' is the straight line itself, correctly 弦; the glossary word 弦長 means the chord length, which is wrong for 'written as straight chords' and for the sagitta (弦の矢高). (other sense: chord)
- `site/content` bd4f23ecdc3439e8: Here orbit is the sideways orbiting of the sinker EDM electrode, for which the Japanese shop term is 揺動; the glossary word 回転 fits only the camera view and would read as electrode rotation. (other sense: orbit)
- `site/content` 5744daf7f968b40f: "One chord" is the straight segment itself, which is 弦 in Japanese; the glossary word 弦長 means chord length, a dimension, and would be wrong here. (other sense: chord)
- `site/content` 1eb88f61b0429bd5: Sinker EDM orbit is the sideways orbiting of the electrode, 揺動 in Japanese; 回転 means rotation (view turning or spindle/electrode spin) and would be wrong here. (other sense: orbit)
- `site/content` 4598e54ba2b21b15: Orbit here is the sideways EDM orbiting of the electrode, 揺動 in Japanese sinker EDM; the glossary word 回転 fits only the view orbit and would read as a spinning electrode. (other sense: orbit)
- `site/content` a03e42ddff053c11: Orbit here is the EDM orbiting of the electrode, 揺動 in Japanese sinker EDM; the glossary word 回転 fits only the view orbit and would read as electrode rotation. (other sense: orbit)
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion or area of the stock, not a finished piece; どの部分 is right and 部品 would be wrong. (other sense: part)
- `site/content` 1c7d38110b0481f6: "Finish" occurs only in the operation name 3D Finish Waterline, which stays in English. (other sense: finish)
- `site/content` 16b775f54dd06156: "Finish" occurs only in the operation name 3D Finish Waterline, which stays in English. (other sense: finish)
- `site/content` 9c9a20070cce2e17: "Setup" occurs only in the app page path Setup > Stock, which stays in English as the reader sees it on screen. (other sense: setup)
- `site/content` 25ccf8f6541149db: "Stock" occurs only in "The Stock page", the name of an app page, which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` 5b018240e360648e: Here allowance is the extra raw stock around the part on each side of the box or cylinder, not material left on a surface for a later finishing operation; 仕上げ代 would be the wrong sense, and 素材の余裕量 is correct. (other sense: allowance)
- `site/content` 819b3de316c246da: "Stock" occurs only as the name of the app page ("Stock page"), which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` 013bf1aa3e52071d: "Round edge" is a circular edge whose centre is picked, correctly 丸いエッジ; 丸み/丸め would mean a convex fillet or rounding, which is the wrong sense here. (other sense: round)
- `site/content` 0005210c1a86bc00: "through a quarter turn" means the walls survive the rotation, and "cut through the part" means a cut that runs into the part, not a through feature; 貫通 would wrongly limit the warning to cuts that go all the way through. (other sense: through)
- `site/content` 9abf686be04563b5: "stock" occurs only in the screen label **Set stock and WCS now** and in the page name Stock, which stay in English; the raw material is not named elsewhere in the segment. (other sense: stock)
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool (切れ刃部), not a workpiece; 部品 would be wrong. (other sense: part)
- `site/content` d5c6b3fa7eededc2: "flank" is the angled side of the dovetail cutter head (側面(フランク)); 歯面 is read as a gear tooth surface and would be wrong here. (other sense: flank)
- `site/content` 20bcfd556dedf075: 一刃あたりの送り is the glossary word 1刃あたりの送り with a kanji numeral, which avoids a digit that the English does not have.
- `site/content` 2430f37edf53a132: 一刃あたりの送り (used twice) is the glossary word 1刃あたりの送り with a kanji numeral, which avoids a digit that the English does not have.
- `site/content` 22b7d1bcd80f58ac: 一刃あたりの送り is the glossary word 1刃あたりの送り with a kanji numeral, which avoids a digit that the English does not have.
- `site/content` 30d749dc47529e25: "MCP tool" is a software command (MCPツール), not a cutting tool; 工具 would be wrong. (other sense: tool)
- `site/content` 9e4692173e8bbc88: "MCP tools" are software commands (MCPツール), not cutting tools; 工具 would be wrong. (other sense: tool)
- `site/content` cb56936ecb42a1f2: 'round bore' means a bore of circular section (丸穴); 丸み/丸め mean an edge fillet or rounding and would be wrong here. (other sense: round)
- `site/content` 1aab8e1872d880ed: "tools of MCP" are software tools that an agent calls, not cutting tools; 工具 would be wrong, ツール is the correct word. (other sense: tool)
- `site/content` b5f96bfcf05c3037: "op 2" is shop talk for the second clamping of the part (the second setup), not a single CAM operation in the program; 加工ステップ would name the wrong thing, 第2工程 is the correct shop term. (other sense: op)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 890 uses, 776 ok, 114 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 11463 uses, 10174 ok, 1282 other sense, 7 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 95 | 418 | 3005109 | 3517519 | 938986 | 21.76 | 87 |
| glossary | 60 | 242 | 312414 | 773668 | 38172 | 3.42 | 8 |
| read1 | 95 | 380 | 2077958 | 2685116 | 144060 | 20.04 | 21 |
| read2 | 95 | 380 | 2000198 | 2672697 | 104043 | 18.62 | 17 |
| retry | 43 | 172 | 370870 | 678451 | 73020 | 2.28 | 8 |

Without read 3: its tokens were not recorded.

Wall time: 2026-12-23 08:36 PST to 2026-12-23 09:36 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 203 segments | 0 / 4 / 5 / 1 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 9 |

Class B:

- `a2b06200`: "Air" (empty space) was translated as air cut; "could not make it" was weakened to "may not be able to".
- `413ecf4c`: "In the air" was translated as "at the air-cut position"; air cut means a test run or cutting nothing.
- `23b285a1`: "Part turned about Y" read as a part once turned; it is a part that rotates about Y (same for X).
- `5b4707d5`: "That takes one row" was attached to the flat of the tool; it belongs to the face being cut.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 964 uses, 836 ok, 114 other sense, 14 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 13248 uses, 11561 ok, 1357 other sense, 330 violations.
- Violations in the segments of this run: 2 ("chip load" 1, "cut" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: "First run" has two translations as a link text; センタカット and センターカット are mixed; スポットドリリング names the operation more than the tool.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/ja.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ja.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: placed "Wire Contourと同様に" before reading arcs from the mesh so it unambiguously modifies the first clause.
- 809aaedb: fixed grammar "十分に長さ" -> "十分な長さ".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 975 uses, 844 ok, 118 declared another sense, 13 violations.

This is not a native review. Tokens and time were not recorded.
