<!-- provenance: report of the full docs translation run (xlate-ar-job); made by the driver, our own text. -->
# CamCraft docs in Arabic (Modern Standard): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `2a9f5cb0f7`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ar` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ar/user-guide` and `pilot/docs-full/ar/site` (`build --target labs`).
- Right to left. The Markdown pages need nothing (GitHub sets the direction of each paragraph); the Labs site page builder (`scripts/site/docs_lib.py`) must write `dir="rtl"` before it shows them.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

The run made no third meaning read; it came later, see "Read 3". Rule of the run: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 13 class A in 5138 warning segments (0.25 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 3 (6) | 4 / 1 (5) | see "Read 3" | 0 / 21 |
| site/content | 4751 | 4722 | 29 | 48 / 83 (130) | 9 / 29 (37) | see "Read 3" | 10 / 362 |

## Read 3

A third meaning read (2026-12-26) by fresh Claude Opus readers that had no part in the earlier steps: 6 subagents of the agent that ran
the read, in 24 parts.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, an order of steps, an axis, a direction, a
  side, a sign, a unit or a limit. That is 3973 of the 5252 segments with words. A reader had the English beside each one and had to
  name its critical words; a script checked that no segment was left out (2 of 8964 of the named words are not in the text as written).
- **Search:** each fault that came back was searched for in all segments, also those that were not listed.
- **Last read:** other fresh readers read the segments that this work had changed most (331), beside the English.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 2 | 82 | 84 |
| Same faults in other segments, found by the search | 23 | 233 | 256 |
| Last read | 0 | 4 | 4 |

Class A: a person could do something wrong at the machine by it. Class B: other. Two small steps came after the search and are not in the
table: the clamp clearance of a sheet job; and 4 segments after the last read, cells with height fields (Clearance Z, Top Z, Bottom Z), whose names now
stand in English as in the app. All corrections went through `plan` and `apply`; none was refused.

- **A, dry run:** "always air-cut or dry-run first" said a trial run, which can be a test cut in material. Now *تشغيل جاف*.
- **A, remap:** the condition for turning off "Write G43 H after M6" said *إعادة التعيين*, which reads as a reset. A reader could turn
  the length word off with no tool length active. Now it names the remap itself.
- **A, in the search:** clearance as a level (18), stock to leave as the raw stock or a tolerance (3), a pivot point (2).
- **B:** names of the app in Arabic only; the finish allowance mixed with stock to leave; a job as the workpiece; a plunge as flood coolant.

The word decisions are in `tools/docs-i18n/rules.d/ar.md`, and `scripts/site/test_docs_reports.py` has the clearance rule as a test.

**Limits.** The readers were not tested with planted faults. The 1279 segments that the script did not list were searched for the
returning faults, not read. The clearance words were corrected in a step of their own. This is not a native review.

**Open.** The glossary row *stock to leave* gives *سماح التشطيب*, from a book. The app has a separate value Finish allowance, so the pages say *المادة المتروكة* and the check still flags them. The row is not changed: a native reader decides.

## Glossary flags kept, with the reason

- `docs/user-guide` 3573202677212b23: Glossary words already used as broken plurals the checker missed: wall = جدران (plural of جدار), body = الأجسام (plural of جسم).
- `docs/user-guide` 0a6aaadf6b265acc: wall is already جدران (broken plural of جدار); contour occurs only in the operation name Wire Contour, which stays in English. (other sense: contour)
- `docs/user-guide` b4419e565014b6c3: Glossary word already used as a broken plural the checker missed: dimension = الأبعاد (plural of بُعد).
- `docs/user-guide` 134a8cbfbb44e534: The text already uses the glossary word: الشروط is the broken plural of شرط, in the correct sense of rule conditions; the checker missed the plural.
- `docs/user-guide` 5a35deb0e96c5ddc: The text already uses the glossary word: الشروط is the broken plural of شرط, in the correct sense of rule conditions; the checker missed the plural.
- `docs/user-guide` cc6d3d1f6dc0d456: The text already uses the glossary word: الجدران is the broken plural of جدار, in the correct sense of part walls; the checker missed the plural.
- `docs/user-guide` f4d267cb36d74d79: Joint here is the point where two lines or arcs of the chain meet, not a component or weld joint; the text stands, and its الوصلات is in any case the regular plural of the glossary word وصلة, which the checker missed. (other sense: joint)
- `docs/user-guide` 9708b171f12178e0: "ورشتك" is the glossary word ورشة with the possessive suffix (ة becomes ت); the checker missed the inflection.
- `docs/user-guide` a06de4d1b9f053d8: "ميل سحب" and "عمق قطع" are the indefinite forms of the glossary terms ميل السحب and عمق القطع; the checker missed the dropped article.
- `docs/user-guide` eb7c2f71eaea8011: "أداتك" and "مادتك" are the glossary words أداة and مادة with the possessive suffix (ة becomes ت); the checker missed the inflection.
- `docs/user-guide` 469cc6e0b948dd0c: "الأدوات" is the regular broken plural of the glossary word "أداة" (cutting tool), which the checker missed; separate from this flag, "ما أعلى سرعة الدوران" is ungrammatical and should be reviewed (e.g. "ما أعلى سرعة دوران").
- `docs/user-guide` a8737a6147c99a79: Already uses the glossary word: "الأدوات" in "مخططات الأدوات" is the broken plural of أداة (software tool sense); the checker missed the inflection.
- `docs/user-guide` 76c0545b1afaf194: Already uses the glossary word: "الأدوات" (three times) is the broken plural of أداة (software tool sense); the checker missed the inflection.
- `docs/user-guide` 49dfc5949d4f3637: Already uses the glossary word: "أداته" is أداة with the possessive suffix (its tool), where ة becomes ت; the checker missed the inflection.
- `docs/user-guide` ee913ef8fe3e08c9: The text already uses the glossary word: الوجوه is the broken plural of وجه (face of a solid), which the checker missed.
- `docs/user-guide` d1a7359dd421a160: The text already uses the glossary word: الوجوه (twice) is the broken plural of وجه (face of a solid), which the checker missed.
- `docs/user-guide` 0d00903fff2f31bf: The text already uses the glossary word: "الأبعاد" is the broken plural of "بُعد", which the checker missed.
- `docs/user-guide` 1d654797e653283c: "feed" here is a kind of move (feed move, next to rapid and plunge), not the feed rate; "معدل التغذية" would name a speed, so "حركة التغذية" is correct. (other sense: feed)
- `docs/user-guide` 8cbfda86efc476c4: The text already uses the glossary word: "الألواح" in "أحد الألواح" is the broken plural of "لوح", which the checker missed.
- `docs/user-guide` 01c660d77a6e4e2a: axis: the text already uses "محاور", the regular broken plural of the glossary word "محور"; the checker missed the inflection.
- `docs/user-guide` 137640405f465aa3: part: the text already uses "قطعته", the glossary word "قطعة" with a possessive suffix (ة becomes ت); the checker missed the inflection.
- `site/content` ce46454f7de68578: "tool" is already translated with the glossary word: "والأدوات" is the definite plural of "أداة" (cutting tools) with the prefix "و"; the checker missed the inflection.
- `site/content` 87844322f1031985: "features" here means software features requested in the issue list, not a modelling step; the text's الميزات (plural of ميزة) is the normal word for that. (other sense: feature)
- `site/content` 2398dd336b85f1f7: The text already uses the glossary word: قطع and قطعًا are the broken plural of قطعة, which the checker missed.
- `site/content` 574458eb5fb0fcb9: Already uses the glossary word: شبكات (in وشبكات المادة المتبقية) is the regular plural of شبكة; the checker missed the inflection.
- `site/content` 461431e0e036c1fc: Already uses the glossary word: الشبكات (twice) is the definite plural of شبكة; the checker missed the inflection.
- `site/content` 955ab533f202d695: Already uses the glossary word: الأدوات (twice) is the definite broken plural of أداة; the checker missed the inflection.
- `site/content` 1733b26a2dabb47c: tool: 'أدوات القطع' already uses the broken plural of the glossary word 'أداة', which the checker missed. finish: here it is the surface finish as a machining topic (next to chips and rigidity), not the finishing pass, so 'جودة السطح' is right and 'تشطيب' would name the operation. (other sense: finish)
- `site/content` 3a12dc409447d4a8: tool: 'أدوات' (three times) is the broken plural of the glossary word 'أداة', which the checker missed. Not part of this flag: the parenthesis '(الجسم المعياري)' after the modular bodies is not in the English and needs a check.
- `site/content` 30c4b214df1a9301: tool: 'الأدوات البرمجية' (software tools, for the tool cards) and 'مسارات الأدوات' (toolpaths) already use the broken plural of the glossary word 'أداة', which the checker missed; 'البرمجية' keeps the cards from reading as cutting tools.
- `site/content` d9eef3c05c5bc9fb: tool: 'الأدوات البرمجية' (software tools, for the tool cards) already uses the broken plural of the glossary word 'أداة', which the checker missed; 'البرمجية' keeps the cards from reading as cutting tools.
- `site/content` 2f3a32e7eb7f1a61: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools, a sense the glossary covers).
- `site/content` 41d88f53ff2a0afa: Already uses the glossary word: الأدوات is the broken plural of أداة, in both places.
- `site/content` 2beb3054174e03dc: Already uses the glossary word: أدوات is the broken plural of أداة, in all three places.
- `site/content` 5b90db28f82d388b: Already uses the glossary word: استدعاء الأدوات (tool calling) has the broken plural of أداة.
- `site/content` bff33253e53c2d1a: Already uses the glossary word: الأدوات is the broken plural of أداة, for the tool list and for the document's tools.
- `site/content` 7a7896aea8a4232d: Already uses the glossary word: الأدوات / أدوات is the broken plural of أداة, in all three places.
- `site/content` 35e13c1110b66052: Already uses the glossary word: لأدواته is the broken plural of أداة with a preposition and a possessive suffix (its tools).
- `site/content` 6328189a720770e0: Already uses the glossary word: بقطعتك is قطعة with a preposition and a possessive suffix (your part), where ة becomes ت.
- `site/content` 8c0e07eae2c22661: dimension: the text has "أبعاد" (in فأبعاد), the broken plural of the glossary word بُعد; the checker missed the inflection.
- `site/content` 76254081388c36b1: tool: the text has "الأدوات", the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 3e4ff002d6c8408b: feature: the text has "الميزات", the plural of the glossary word ميزة; the checker missed the inflection.
- `site/content` ff5ad28997b968e2: tool: the text has "الأدوات" (cutting tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 15c5a438d02ae5ee: tool: the text has "الأدوات" and "أدواته" (software tools), plurals of the glossary word أداة; the checker missed the inflection.
- `site/content` 075fb0df06338859: tool: the text has "الأدوات" (software tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` b232788c4d8832ef: tool: the text has "أدوات" (software tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 02b8f2c4fdc50d33: tool: the text has "الأدوات" (software tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` a8fbb2ed815d97f0: tool: the text has "أدوات" and "الأدوات" (software tools), plurals of the glossary word أداة; the checker missed the inflection.
- `site/content` 49e126f0ea699ae3: tool: the text has "الأدوات" (software tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 2174ef50d93bd6ae: tool: the text has "أدواته" (software tools), the plural of the glossary word أداة with a suffix; the checker missed the inflection.
- `site/content` 3ddab3db3a62de14: tool: the text has "أدوات" (software tools), the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 991edf7c40fca5fb: Already uses the glossary word: "أدوات" (in "أدوات MCP") is the broken plural of "أداة", here in the software sense that the glossary meaning also covers.
- `site/content` 53e9aff845edf14d: Already uses the glossary word: "للمحاور" is the broken plural of "محور" with the article and the preposition li-.
- `site/content` e4c4891e150cf735: Already uses both glossary words: "مسار أداة" is the indefinite singular of "مسارات الأدوات", and "صفر شغلة" is the indefinite form of "صفر الشغلة", as the English "a toolpath" and "a work offset" need.
- `site/content` bc81e880698636c5: Already uses the glossary word: "والأدوات" is the broken plural of "أداة" with the article and "and", in the cutting tool sense.
- `site/content` cc49d7569c09dbb5: "axis words" is "كلمات المحاور": المحاور is the regular broken plural of the glossary word محور, which the checker missed.
- `site/content` f179920751f54150: "URDF bodies" is "أجسام URDF": أجسام is the broken plural of the glossary word جسم, which the checker missed.
- `site/content` c77ba33fe7af5b6c: "tools" (software tools of the MCP server) is "الأدوات": the plural of the glossary word أداة, which the checker missed.
- `site/content` 69602e7024d88936: "tools" and "toolpaths" are "الأدوات" and "مسارات الأدوات": the plural of the glossary word أداة, which the checker missed.
- `site/content` 0f38be81ec87814d: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` befa9d9748b06f91: Already uses the glossary word: أدوات is the broken plural of أداة (software tools).
- `site/content` 12c96c5863b121d6: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` d0a10f6037cad2cc: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` bf925374b8543b5e: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` b5ef799d7c1f80e2: Already uses the glossary word: أدوات is the broken plural of أداة (software tools).
- `site/content` 28226bd9147ecda9: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` ea93d6a262ecb87a: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` e4758b21cdb704fa: Already uses the glossary word: مقاطع is the broken plural of مقطع.
- `site/content` e3edb178c326c009: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` 2d8054113d65f0fe: Already uses the glossary word: الأنماط is the broken plural of نمط.
- `site/content` 76efec64aa4d824a: Here the sheet is flat stock that parts are nested on, which is لوح; ورقة means a sheet of paper or a drawing page and would be wrong. (other sense: sheet)
- `site/content` f178e846f804b87f: Already uses the glossary word: أدوات is the broken plural of أداة (software tools).
- `site/content` 603ee349f7939bc2: Already uses both glossary words: مقاطع is the broken plural of مقطع, and أداتا is the dual of أداة (the rename and delete tools).
- `site/content` e46f6735036df128: Already uses the glossary word: الأدوات is the broken plural of أداة (cutting tools).
- `site/content` 229c9b1b57abea3c: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` 8a4a686e616cbdd3: Already uses the glossary word: الأدوات is the broken plural of أداة (software tools).
- `site/content` e14cf2cafa4d499e: Already uses the glossary word: "الأداتان" is the dual of "أداة" (software tools, a sense the glossary row covers); the checker missed the inflection.
- `site/content` a94770c81dca6459: "section" here is a section of the NC program, not a cut through a part on a drawing; the text already says "المقاطع", the broken plural of "مقطع", which also fits this sense. (other sense: section)
- `site/content` 61ff7a5d417af68c: Already uses the glossary word: "أبعادها" is the broken plural of "بُعد" with a possessive suffix; the checker missed the inflection.
- `site/content` 9fd86c12979a564c: Already uses the glossary word: "الأدوات" and "أدوات" are the plural of "أداة"; the checker missed the inflection.
- `site/content` 37987df46495070e: Already uses the glossary term: "مسارات أدوات" is the indefinite form of "مسارات الأدوات", required after "أي" (returns no toolpath).
- `site/content` 68dcf3d3ebf380df: Already uses the glossary word: "أدوات MCP" has the regular Arabic plural of "أداة", in the software sense that the glossary meaning includes.
- `site/content` 8af1cbae5b071054: Already uses the glossary word: "قائمة الأدوات" and "سرد الأدوات" have the plural of "أداة", in the software sense that the glossary meaning includes.
- `site/content` 7dec7a8bf52e367e: Already uses the glossary word: "قائمة أدوات" has the plural of "أداة", in the software sense that the glossary meaning includes.
- `site/content` d096dbf6a42088f7: The text already uses the glossary word: "الشروط" (twice) is the broken plural of "شرط", in the EDM condition sense.
- `site/content` 0a44881de2e01792: The text already uses the glossary word: "وأداتها" is "أداة" with a possessive suffix (ة becomes ت), and "أدوات" is its plural.
- `site/content` 5733c83bbaa4728d: The text already uses the glossary word: "الأدوات" and "أدوات" are the plural of "أداة" (tool tables).
- `site/content` 28bfcb38ba7cd931: "tool table" is already "جدول الأدوات": الأدوات is the regular broken plural of the glossary word أداة, which the checker missed.
- `site/content` df2998311c1c52c9: "axis rate" is already "سرعة محاوره": محاور is the broken plural of the glossary word محور (with a possessive suffix), which the checker missed.
- `site/content` 941e86fdad4aa957: Already uses the glossary word: أدوات is the broken plural of أداة (cutting tool), which the checker missed.
- `site/content` a408f3c29ee6522c: Section here is a section of the program (toolpath), not a cut through a part on a drawing; the text says المقاطع, the broken plural of مقطع, which fits this sense too. (other sense: section)
- `site/content` c7a68b3e9a53cfbe: Already uses the glossary word: أوتار is the broken plural of وتر (chord of an arc), which the checker missed.
- `site/content` 205845ad39e6503e: Section here is a turning section of the program, not a cut through a part on a drawing; the text says مقاطع, the broken plural of مقطع, which fits this sense too. (other sense: section)
- `site/content` aba59a8fa5754291: Already uses the glossary word: الشروط is the broken plural of شرط (EDM condition), which the checker missed.
- `site/content` 27a854cb8f7fbf4d: Already uses the glossary word: الشروط is the broken plural of شرط (EDM condition), which the checker missed.
- `site/content` b393bea8b2981a39: wall and rib are already there as the broken plurals الجدران (جدار) and الأضلاع (ضلع); solid is an adjective here (an uncut, not hollow block = مصمتة), not a closed volume body, and صلبة would read as hard. (other sense: solid)
- `site/content` 64471ffcb0b75b0a: pitch is already there as خطوتها, which is خطوة with a possessive suffix (ة becomes ت); the checker missed the inflection.
- `site/content` cb5f166580e9f174: The text already uses الأدوات, the regular dictionary (broken) plural of the glossary word أداة; the checker missed the plural.
- `site/content` 118029bfa78f6895: The text already uses والأدوات, the broken plural of the glossary word أداة, for the cutting tools; the checker missed the plural.
- `site/content` 4b9e69583c095ae9: The text already uses معدل تغذية and زمن توقف, the indefinite forms of the glossary words معدل التغذية and زمن التوقف, as the grammar after كل كلمة needs; the checker missed them.
- `site/content` 3d5d7234bc4d6ef5: "trailing zeros" are digits 0 at the end of a decimal number, not the reference point the program measures from; the text already has the plural of the glossary word (أصفار, in "دون أصفار لاحقة"), which the checker missed. (other sense: zero)
- `site/content` d9bb6b8a02cd2485: Both glossary words are already there in inflected form: work offset is the indefinite 'صفر شغلة واحد' (of صفر الشغلة), and joint is the broken plural 'المفاصل' (of مفصل) in 'مواضع المفاصل'.
- `site/content` 139d21daccf29ec8: The glossary word is already there in the indefinite form: 'كلمة صفر شغلة واحدة' (of صفر الشغلة) for 'one work offset word'.
- `site/content` 27c815ccd2ee916d: Already uses the glossary word: "للنقر" is "النقر" with the preposition li- (the alif of the article drops in writing), which the checker missed.
- `site/content` e047022e0b11e907: Already uses the glossary word: "زمن توقف" is the indefinite form of "زمن التوقف", required after "كل" (each), which the checker missed.
- `site/content` 98032782bc1960e0: "القطوع" is the broken plural of the glossary word "قطع" (cut); the checker missed it because the plural inserts a و inside the word.
- `site/content` c00c2936e9b8d223: Already uses the glossary word: مواد is the broken plural of مادة (مواد الشغلة, مواد الراوتر); the checker missed the inflection.
- `site/content` 6ff121aa9ec95064: Already uses the glossary word: أدوات (in لأدوات المخرطة) is the plural of أداة; the checker missed the inflection.
- `site/content` 7652dbeb17aaeba2: Already uses the glossary word: أداتها is أداة with a possessive suffix (ة becomes ت); the checker missed the inflection.
- `site/content` 7aaf0eb7c6e9f89a: Already uses the glossary word: محاور is the broken plural of محور (also in ثلاثية المحاور); the checker missed the inflection.
- `site/content` dc3e622965f0ecea: Already uses the glossary word: الأدوات in مبدّل الأدوات (tool changer) is the plural of أداة; the checker missed the inflection.
- `site/content` b88c95f948b78314: 'Clicked through' means dismissing a dialog with a click, not going through the part; the text says this correctly. (other sense: through)
- `site/content` da2ebc93968269fa: 'Tool' is already translated with inflections of أداة (dual الأداتين, plural أدوات); 'Finish' occurs only in the operation name 3D Finish, which stays in English. (other sense: finish)
- `site/content` 77b2e5efdd42b2a2: The text already uses أدوات, the broken plural of the glossary word أداة.
- `site/content` bbf2476487c729b7: The text already uses الأدوات and الجدران, the broken plurals of the glossary words أداة and جدار.
- `site/content` 4ec667bb7eccfbb5: The text already uses للتشطيب (the glossary word التشطيب with the preposition li-) and الميزات, the plural of ميزة.
- `site/content` cc942d8b7b79fb31: The text already uses الميزات, the regular plural of the glossary word ميزة.
- `site/content` 4b529f4aa03f2637: 'Patterns' here are toolpath styles of the 3D finish, not copies of a feature; the text already uses أنماط, the broken plural of نمط, which fits this sense too. (other sense: pattern)
- `site/content` c9a66807d9637bc8: reach: the English is the verb 'reaches'; the text has تصل / يصل, the finite verb of وصول, in the glossary sense (how far the tool gets).
- `site/content` 13980a04157a9451: feed: the text already has the glossary term without the article, معدل تغذية أعلى ('a higher feed').
- `site/content` 8fc8cda8f4d4cca3: roughing: the text already has the glossary word without the article, تخشين قشرة سطح صلبة. Not flagged, but worth a review: 'with the feed' is a direction, and اتجاه معدل التغذية says 'direction of the feed rate'; اتجاه التغذية would be more exact.
- `site/content` 158334c20d548829: wall: الجدران is the broken plural of جدار; part: قطع is the plural of قطعة; split: قسّم is the imperative of تقسيم, here dividing the part's surfaces by slope between strategies. (other sense: split)
- `site/content` 6e3f1fbb2d02eafb: part: قطعتك is قطعة with the possessive suffix ('your part'), used in both link texts.
- `site/content` 1c4bc1d750684e86: part: قطعتك is قطعة with the possessive suffix ('your part').
- `site/content` 95e72a5940b45d69: 'round bar' is the adjective (circular section), not a fillet; the adjective مدوَّر is correct and the noun تدوير would be wrong. (other sense: round)
- `site/content` a3903513b4c80d63: 'round ends' are the arc-shaped ends the tool radius leaves on the flat, not a fillet on an edge; the adjective مدوَّر is correct. (other sense: round)
- `site/content` b8f2c2bd656b2808: fit: the text already uses the glossary word without the article (توافق الخامة), which the checker missed. round: 'round bar' is the adjective (circular section), not a fillet, so مدوَّر is correct. (other sense: round)
- `site/content` 1de2d4d5d50d9bd6: The text already uses the glossary word: أداتين is the dual of أداة ('two tools'), which the checker missed.
- `site/content` 795b63ab45293cd3: round: 'round bar' is the adjective (circular bar), correctly 'قضيب دائري'; 'تدوير' means a fillet or rounding and would be wrong here. part: already translated with the glossary word, 'قطعتك' is 'قطعة' with a possessive suffix, which the checker missed. (other sense: round)
- `site/content` 04a33ca30f3f0257: Both glossary words are already there with a possessive suffix: أداتك is أداة + ك and مادتك is مادة + ك (the final ة becomes ت before a suffix), which the checker missed.
- `site/content` e8ea866d679caef3: "cuts through the bar" means that the cut severs the bar; عبر is a preposition (across, via) and would only say that the cut passes across the bar, so the full cut would be lost. قطعًا كاملًا يفصله says it clearly. (other sense: through)
- `site/content` 7bf61a7f7a82594d: The text already uses the glossary word: "الأدوات" in "جدول الأدوات" (tool table) is the regular plural of "أداة", which the checker missed.
- `site/content` b0858ae617c17cd0: "reaches" is a verb here (how deep the cut gets); the text already uses يصل twice, the finite verb of the glossary word وصول, which the checker missed.
- `site/content` b81760f0a98441cd: The text already uses الأدوات, the broken plural of the glossary word أداة, which the checker missed.
- `site/content` dc68fa368f1e4dd1: The link text already uses الأدوات, the broken plural of the glossary word أداة, which the checker missed.
- `site/content` cebc4914d03fcafc: The text already uses شروط, the broken plural of the glossary word شرط, in the right sense (requirements for a manual change); the checker missed it.
- `site/content` 1f714edf0da1517c: The text already uses the broken plural of the glossary word أداة: الأدوات in 'قائمة الأدوات', 'مكتبة الأدوات' and 'حوامل الأدوات'; the checker missed the inflection.
- `site/content` cf64d02b2b642951: The text already uses the broken plural of the glossary word أداة: 'والأدوات ⟦7⟧' for 'tools'; the checker missed the inflection.
- `site/content` 0b1a08f68fdb16bf: Checker missed broken plurals: "المساقط"/"مساقط" is the plural of "مسقط" (front, top, right, isometric views) and "الأدوات"/"أدوات" is the plural of "أداة"; elsewhere "view" is the on-screen viewport ("منطقة العرض"), not a drawing projection. Separate from the flags: "ويبقى ظاهرًا" (the pill) should (other sense: view)
- `site/content` 9338a482bfa99724: "Feed" is a kind of move here (beside Plunge and Rapid), not a speed; "حركة التغذية" is right and "معدل التغذية" (feed rate) would be wrong. (other sense: feed)
- `site/content` c2f8dd6bf154c196: "مسار الأداة" is the singular of the glossary word "مسارات الأدوات"; the English is singular.
- `site/content` b75a18537e476707: "مسار أداة" is the indefinite singular of the glossary word "مسارات الأدوات"; the English is singular (a current toolpath).
- `site/content` 9b90df60c6c2dfeb: "مسار أداة" is the indefinite singular of the glossary word "مسارات الأدوات"; the English is singular.
- `site/content` 19c7ea17194c7234: "جدران" / "الجدران" is the broken plural of the glossary word "جدار"; the English is plural (walls).
- `site/content` d78639771de9d015: "قطع" is the plural and "قطعتك" the possessive form of the glossary word "قطعة"; the checker missed both inflections.
- `site/content` bb0ecadcf952390d: "الأدوات" is the broken plural of the glossary word "أداة"; the English is plural (tools).
- `site/content` bff567e520f59600: Already uses the glossary word: قطعتك is قطعة with the possessive suffix (ة becomes ت), which the checker missed.
- `site/content` dede6a509e4dc2ce: Already uses the glossary word: الميزات is the regular plural of ميزة with the article, which the checker missed.
- `site/content` 41e4dfb9759cb3be: Already uses the glossary word: المحاور is the broken plural of محور with the article (أحد المحاور = one of the axes), which the checker missed.
- `site/content` a0b524b2de97f727: Face is the name of a selection mode in the app and stays in English like Edge; feature is already translated with ميزات, the regular plural of the glossary word ميزة, which the checker missed. (other sense: face)
- `site/content` fec910ffc12dff20: The text already uses الميزات, the regular plural of the glossary word ميزة; the checker missed the inflection.
- `site/content` c4055ad0a9dd0421: The text already uses أدوات, the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 4060b5d511cacbca: The text already uses الأدوات, the plural of the glossary word أداة, next to the app label Tools; the checker missed the inflection.
- `site/content` 1e4918e5f46ff66e: Round is an adjective here (the circular edge of a hole), correctly translated as الدائرية; تدوير means a fillet or a rotation and would be wrong. (other sense: round)
- `site/content` f2b4bd1ed5050751: sheet is flat stock material here; ورقة means a sheet of paper or a drawing page, and لوح is the correct word for sheet stock (other sense: sheet)
- `site/content` 336cbcdfff6b7b99: الأدوات in مغيّر الأدوات is the broken plural of the glossary word أداة; the checker missed it
- `site/content` 5a3962ed91c6d02d: رسوم هندسية is the plural of the glossary term رسم هندسي; the checker missed it
- `site/content` 27181b178486a36c: مقاطع is the broken plural of the glossary word مقطع; the checker missed it
- `site/content` 9dc0cc91a3c16c29: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` 417c5f88217e26c2: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` e446b57df13a491a: Already uses the glossary word: أدوات is the broken plural of أداة.
- `site/content` 477bb91dea5c80a4: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` 294a3a8b73d59046: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` b2fe61fa92c81757: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` a6c1e9f4d8f50a9d: Already uses the glossary word: المقاطع is the broken plural of مقطع.
- `site/content` 232d142876991af1: Already uses the glossary word: أدواته is the broken plural of أداة with a possessive suffix.
- `site/content` c3036bf8778751ea: Already uses the glossary word: الشروط is the broken plural of شرط.
- `site/content` 20967997b2b33c0d: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` 0e20f6b4fe2b3c46: Already uses the glossary word: أدوات is the broken plural of أداة.
- `site/content` 8bb5c9a4cc6aa747: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` d968e65b2412395a: "rotary part" is a component of the machine in the machine file, not a workpiece; "جزء الماكينة الدوّار" is right and "قطعة" would read as the machined piece. (other sense: part)
- `site/content` f7ec273446bd0e96: The text already uses the glossary word: "المفاصل" is the broken plural of "مفصل" (زوايا المفاصل = joint angles); the checker missed the inflection.
- `site/content` fcd20f42aaa343c1: The text already uses the glossary word: "القطعُ" is the broken plural of "قطعة" (stock, parts and workholding); the checker missed the inflection.
- `site/content` b2e86c38ebb88c19: contour and offset occur only in the operation names Rotary Contour and Rotary Offset, which stay in English; chain is already translated with سلاسل, the broken plural of the glossary word سلسلة, which the checker missed. (other sense: contour, offset)
- `site/content` e8de5fbcc4729470: feed is already translated with the glossary term in its indefinite form: معدل تغذية خطي (linear feed) is معدل التغذية without the article, which the checker missed.
- `site/content` 62d13a39f2f37367: The text already uses the glossary word: الميزات is the regular plural of ميزة (final ة becomes ات), which the checker missed.
- `site/content` e3cc94542755f36c: The text already uses "أوتار", the broken plural of the glossary word "وتر"; the checker missed the inflection.
- `site/content` c193838398e7ec2c: The text already uses "مسار الأداة", the singular of the glossary term "مسارات الأدوات"; the English is singular.
- `site/content` dd92410f91d7e322: The text already uses "المحاور", the broken plural of the glossary word "محور"; the checker missed the inflection.
- `site/content` dcfa88055519bf91: "part" here is a component of the machine in the machine file's tree, not a workpiece; "قطعة" would name the machined piece, so "مكوّن" is right. (other sense: part)
- `site/content` 5219e3c6cc9315ce: The text already uses "المفاصل", the broken plural of the glossary word "مفصل"; the checker missed the inflection.
- `site/content` 83a40d10c8769246: "tool" stands only inside the quoted program message "move ... tilts the tool; ...", which must stay in English; the prose of the segment does not use the term.
- `site/content` e38bc66199ca46c2: The text already uses the glossary word: "تشطيب الجدران" is التشطيب without the article, as the Arabic construct state requires; the checker missed this form.
- `site/content` b76171a456eaa2ba: Already uses the glossary words as broken plurals the checker missed: الجوانب (plural of جانب) for flanks, سطوح (plural of سطح) for surfaces.
- `site/content` dcaabc2dc3e9c61d: 'round' is a preposition here (the ball runs once round the part), correctly translated as حول; it is not a fillet on an edge, so تدوير would be wrong. (other sense: round)
- `site/content` 71e24c46aabb5f14: "Contour" occurs only in the operation name "Rotary Contour", which stays in English as an app label. (other sense: contour)
- `site/content` 60fcfeab728527ba: The text already uses the glossary word: "الأداتين" is the dual of "أداة"; the checker missed the inflection.
- `site/content` d51fb27163c2827a: The text already uses the glossary word: "سلاسل" is the broken plural of "سلسلة"; the checker missed the inflection.
- `site/content` 69f2a6299f5305d3: "No part of an entry" means a portion of the entry move, not a workpiece, so "جزء" is right; pitch is already there as "بخطوته" ("خطوة" with a preposition and a possessive suffix). (other sense: part)
- `site/content` 34579d176678f0af: The text already uses both glossary words: "يشطّب" is the verb of "تشطيب", and "جدرانه" / "الجدران" are plurals of "جدار"; the checker missed the inflections.
- `site/content` e3b15c30ac57f2d6: finishing: the text already uses تشطيب, the glossary word التشطيب without the article; contour: only occurs in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` 72d5fb61f51c4646: contour: only occurs in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` f18626c6f9acf9bf: feature: the text already uses ميزات (in بضع ميزات طرفية), the regular plural of the glossary word ميزة.
- `site/content` af51598d694ffbdf: round: here the adjective 'circular' (round bar), correctly المدوَّر; the glossary noun تدوير is a fillet on an edge and would be wrong. chord: الأوتار is the broken plural of the glossary word وتر. blank: لشريحة خام is the indefinite form of the glossary word الشريحة الخام. (other sense: round)
- `site/content` b0164b41178512bd: stepdown: عمق قطع is the indefinite form of the glossary word عمق القطع, which the checker missed.
- `site/content` 0f859b1308eb6589: round: here the adjective 'circular' (round bar, round blank), correctly مدوَّر / مدوَّرة; the glossary noun تدوير is a fillet on an edge and would be wrong. blank: شريحة خام is the indefinite form of the glossary word الشريحة الخام. (other sense: round)
- `site/content` 1b4d8c487a6f837c: stepdown: عمق قطع is the indefinite form of the glossary word عمق القطع. toolpath: مسار الأداة is the singular of the glossary word مسارات الأدوات, and the English is singular.
- `site/content` 813fcc361470c5a0: The quoted message is translated with 'سماح تشطيب', the indefinite form of the glossary word 'سماح التشطيب'; the checker missed it because the article is absent.
- `site/content` 971421962b749439: The text already uses 'السلاسل', the regular broken plural of the glossary word 'سلسلة'; the checker missed the plural.
- `site/content` cc140053f71804bd: The text already uses 'سلاسل الحواف' (edge chains), the broken plural of the glossary word 'سلسلة'; the checker missed the plural.
- `site/content` 0b62cc762c88f4b7: The text already uses the glossary word: الجدران is the broken plural of جدار (wall), which the checker missed.
- `site/content` c557a57a99a3b009: The text already uses the glossary word: القطع is the broken plural of قطعة (part), which the checker missed.
- `site/content` 55ab82be6e499b77: The text already uses the glossary word: جوانبها is the broken plural of جانب (flank) with a suffix; it means the side face of the tool, as in the English.
- `site/content` 26086e24b827bf65: The text already uses the glossary word: جوانب is the broken plural of جانب (flank); it means the side face of the cone, as in the English.
- `site/content` e832227be6ff7c79: "tool" is already translated with the glossary word: الأدوات is the broken plural of أداة, which the checker missed; the label **Tool:** stays in English.
- `site/content` a74cbbfa1fd32e4e: "another setup" is already تثبيت شغلة آخر, the indefinite form of the glossary term تثبيت الشغلة, which the checker missed.
- `site/content` 0d11a70f37a4c3f7: "joint positions" is already مواضع المفاصل; المفاصل is the broken plural of the glossary word مفصل, which the checker missed.
- `site/content` 9bcdafae32b08022: "joint solver" is already خوارزمية حل المفاصل; المفاصل is the broken plural of the glossary word مفصل, which the checker missed.
- `site/content` b58c21d945994fa4: The text already uses the glossary word: الجدران is the broken plural of جدار (wall), which the checker missed.
- `site/content` 81494ea8e8db6df1: The text already uses the glossary word: أداتها is أداة (tool) with a possessive suffix, where ة is written ت.
- `site/content` 46e061c5f07aa109: The text already uses the glossary word: أداتها is أداة (tool) with a possessive suffix, where ة is written ت.
- `site/content` 5424a29bdbc74749: The text already uses the glossary word: مقاطع is the broken plural of مقطع, which the checker missed.
- `site/content` 9b112e2358d46e30: The text already uses the glossary word: مسارات أدوات is the indefinite form of مسارات الأدوات, correct after أي ("no toolpath").
- `site/content` 08c188a8c3426049: "Narrow view" is the on-screen viewport of the app, not a projection on a drawing; مسقط would be wrong and نافذة العرض is correct. (other sense: view)
- `site/content` 57757270fec7258c: Already uses the glossary word: "سلاسل الحواف" has سلاسل, the broken plural of سلسلة, which the checker missed.
- `site/content` 26925375e2142a88: Already uses both glossary words: المقاطع is the broken plural of مقطع (profile) and التجاويف the broken plural of تجويف (bore), which the checker missed.
- `site/content` 9c0b61be518a7a86: Already uses the glossary word: الجدران is the broken plural of جدار, which the checker missed.
- `site/content` 39eb2b908aee7006: Already uses the glossary term: صفر شغلة مائل is the indefinite form of صفر الشغلة, which the checker missed.
- `site/content` a7a226cffd7bb61a: 'Sheet part' here is a surface model with no thickness, not a drawing page or sheet metal stock; ورقة would be the wrong sense. (other sense: sheet)
- `site/content` 41fca171d8c727fe: tool: مسارات الأدوات already uses the plural of أداة, which the checker missed. contour: 'Contour' is the name of the operation in the app and stays in English; the other uses are inside quoted program messages. (other sense: contour)
- `site/content` 952894880c2cf712: Already uses the glossary term: معدل تغذية الغوص is معدل التغذية in the construct state (plunge feed), which the checker missed.
- `site/content` e49a9dd92fd95462: Already uses the glossary term: معدل تغذية الغوص and معدل تغذية القطع are معدل التغذية in the construct state, which the checker missed.
- `site/content` db349a577a7dcb94: Already uses the glossary word: أوتار is the broken plural of وتر, which the checker missed.
- `site/content` 0cabc366e99e122f: stock to leave: here it is the material that remains after the finishing and spring passes, and the separate Finish allowance (token 1) is added to it; the glossary word سماح التشطيب means finishing allowance, so it would name the other value and merge the two. The text keeps المادة المتروكة (Stock  (other sense: stock to leave, part)
- `site/content` a0e9b38dc04a958b: chord: the text already uses the glossary word: أوتار is the broken plural of وتر, which the checker missed.
- `site/content` 47a0c921893cec57: offset: it occurs only in the operation name 2D Offset, which stays in English like 2D Adaptive; it is not a tool length offset or a shift in the sentence. (other sense: offset)
- `site/content` 7bd7fed5b17f82fb: "edge chains" is already "سلاسل الحواف"; سلاسل is the broken plural of the glossary word سلسلة, which the checker missed.
- `site/content` 6a1e2882052e2b99: "dimensions" is already "الأبعاد", the broken plural of بُعد, and "toolpaths" is "مسارات الأدوات", with the broken plural of أداة; the checker missed both. "Entered tool" is an app label and stays in English.
- `site/content` 1e59fc76fcfd2ee6: The text already uses the glossary word: "للمواد" is the preposition li- plus the article and "مواد", the regular broken plural of "مادة", for "hard materials"; the checker missed the inflection.
- `site/content` dc5d4acac4df6d1c: The text already uses the glossary term in a compound: 'بمعدل تغذية الغمر' (at the plunge feed rate); the checker missed it because the article drops in the construct.
- `site/content` 2f833d718acf5482: The text already uses the correct plurals of both glossary words: 'وجوهًا' and 'الوجوه' (plural of وجه), and 'سلاسل حواف' (plural of سلسلة).
- `site/content` 5455083301c61d3e: The text already uses the correct plural of the glossary word: 'الجدران' (plural of جدار).
- `site/content` a218a15ff2eaa3d6: wall: already used as الجدران, the broken plural of جدار, which the checker missed. reach: a plain verb here (the ball tip gets to the lowest point), translated يصل إليها; it is not the usable length of a tool. (other sense: reach)
- `site/content` 6743a787b30e12c6: drill: here it is the Drill operation in the setup, translated عملية ثقب (Drill); مثقاب is only the cutting tool, so it would say that a tool comes before the Slot. (other sense: drill)
- `site/content` 5ba32f13db1fc554: groove: already used as المجاري, the broken plural of مجرى, which the checker missed.
- `site/content` 20ff89e1a2f356e8: chain: already used as سلاسل, the broken plural of سلسلة, which the checker missed.
- `site/content` 66e3298033a17271: chain: already used as سلاسل, the broken plural of سلسلة, which the checker missed. profile: here it is the outline of a picked 2D sketch, translated المخطط الكفافي للرسم (profile); مقطع reads as a cross-section or a segment, which is the wrong sense. (other sense: profile)
- `site/content` 9d3bcef0125c0a5c: chain: already used as سلاسل, the broken plural of سلسلة, which the checker missed.
- `site/content` ec3e31df8fcb0f3c: The text already uses the glossary word: 'سلاسل الحواف' has سلاسل, the broken plural of سلسلة, which the checker missed.
- `site/content` cf0862074cd6beee: The text already uses the glossary word three times: سلاسل / السلاسل is the broken plural of سلسلة, which the checker missed.
- `site/content` b28e777358247b65: chain: the text already uses سلاسل (سلاسله, السلاسل), the broken plural of the glossary word سلسلة; the checker missed the inflection.
- `site/content` c05a163c5986f76c: chain: the text already uses سلاسل (سلاسل الحواف, سلاسل مفتوحة), the broken plural of the glossary word سلسلة; the checker missed the inflection.
- `site/content` ad4050ea69bd7f3e: round: here it is the adjective 'circular' (a round pocket), correctly مدوّر; the glossary noun تدوير means a convex edge fillet and would be wrong. (other sense: round)
- `site/content` d7251f75c616b137: feed: the text already uses معدل تغذية الغوص (plunge feed), the glossary word معدل التغذية in the construct state, where the article must drop; the checker missed the inflection.
- `site/content` dde9900dd903a6b9: material: the text already uses المواد (hard materials), the broken plural of the glossary word مادة; the checker missed the inflection.
- `site/content` cc20125e4a296f79: "reaches into" is a verb here: the thread extends into the step. It is not the reach of a tool or axis; "يصل ... إلى داخل" says this correctly. (other sense: reach)
- `site/content` 385ae123edb933ef: "عمق نقر" already uses the glossary word النقر, without the article; the checker missed the indefinite form.
- `site/content` c0d12a1be36ccd70: "وتشطيبه" is the glossary word التشطيب with a conjunction and a pronoun suffix, and "بتشطيب الجدار" uses it again; the checker missed the inflection.
- `site/content` c593038ff0924f3c: "الثقب العابر (النافذ)" already renders "through hole": عابر is the adjective from the same root as the glossary word عبر, which as a bare preposition cannot qualify a hole.
- `site/content` 9e149e04038ba048: "بسلاسل محددة" already uses سلاسل, the broken plural of the glossary word سلسلة, which the checker missed.
- `site/content` 4ab1b70f1a1dd3ae: "2D Pocket" is only the name of an operation in the app here, so it stays in English; the segment does not speak of a pocket as a shape. (other sense: pocket)
- `site/content` 5b3fbdb4e9eb16f8: "القطع الأخرى" already uses قطع, the broken plural of the glossary word قطعة, which the checker missed.
- `site/content` a670e19cc8f0451e: "قشرات" is the regular plural of the glossary word قشرة, which the checker missed.
- `site/content` 718381da37e1f5ff: "قشرات الإزاحة" already uses قشرات, the regular plural of the glossary word قشرة, which the checker missed.
- `site/content` d5a3c854d7cb1ad4: 'sweep through' is a verb here: the tool corner passes through leftover stock; it is not the sweep modelling feature that makes a solid. (other sense: sweep)
- `site/content` 87ae94944d858cf1: '3D Pocket' is the name of the CamCraft operation and stays in English; no recess is meant. (other sense: pocket)
- `site/content` e177fcb8094cb399: '3D Pocket' is the name of the CamCraft operation and stays in English; no recess is meant. (other sense: pocket)
- `site/content` b30797e86b554c70: '3D Pocket' is the name of the CamCraft operation and stays in English; no recess is meant. (other sense: pocket)
- `site/content` d1f84b9197cb0b37: The text already uses the glossary word: 'لتخشين' is 'التخشين' without the article, with the preposition ل; the checker missed the inflection.
- `site/content` d5acc7155107a00d: '3D Pocket' is the name of the CamCraft operation and stays in English; no recess is meant. (other sense: pocket)
- `site/content` fdfbcab3bb82246a: The text already has الأنماط, the broken plural of the glossary word نمط, which the checker missed; also, pattern here means a toolpath cutting pattern, not copies of a feature in a row or circle. (other sense: pattern)
- `site/content` 66faf41a739b9156: The text already has مسار أداة (in لمسار أداة), the correct singular of the glossary term مسارات الأدوات; the English is singular and the checker missed the inflection.
- `site/content` 6ee07675cce83566: The text already uses the glossary word: والشروط is the broken plural of شرط, which the checker missed.
- `site/content` 91d1d52a52c3e7e6: The text already uses the glossary word: ثلاثة شروط and **الشروط** are the broken plural of شرط, which the checker missed.
- `site/content` 7b1b78cda0bc5cc6: The text already uses the glossary word: ثلاثة شروط is the broken plural of شرط, which the checker missed.
- `site/content` a93f4cb4c86f3325: The text already uses the glossary word: وشروطها is the broken plural of شرط with a possessive suffix, which the checker missed.
- `site/content` a5581d0c7eeff23f: The text already uses the glossary word: ومقاطع (4-axis profiles) is the broken plural of مقطع, which the checker missed.
- `site/content` 234e4f56cf31fe08: profile: the text already uses the glossary word in its broken plural, المقاطع (للمقاطع المغلقة), which the checker missed.
- `site/content` c054d8ce4837a2a2: cut: occurs only in the wire's product name Berco Cut, which stays in Latin script; no cutting action is meant. (other sense: cut)
- `site/content` fe04e633ce2e499a: dimension: the text already uses the glossary word in its broken plural, الأبعاد (plural of بُعد), which the checker missed.
- `site/content` 2a5ebcbd230603e1: "Square corner" is a sharp 90-degree inside corner with no radius, which the wire cannot reach; Arabic says "زاوية قائمة" (here with "حادة"), while "عمودي" would read as a vertical or perpendicular corner. (other sense: square)
- `site/content` 677220c40ffaafac: The text already uses the glossary word: "شروط" is the broken plural of "شرط" ("وشروط EDM"), which the checker missed.
- `site/content` 2e31c30b8993c825: orbit: the electrode makes a sideways orbital move without turning, so "حركة مدارية" is right and "تدوير" (rotating, the view sense) would say that the electrode spins; wall: the text already uses "الجدران", the broken plural of "جدار", which the checker missed. (other sense: orbit)
- `site/content` ca935e864484fdf4: Already uses the glossary term in its indefinite form: نصف قطر زاوية (glossary: نصف قطر الزاوية).
- `site/content` 11c4de87240bf35c: Already uses the glossary word: الأنماط is the broken plural of نمط.
- `site/content` 4ee216b655c191de: Already uses the glossary word: للمحاور is the plural of محور with the preposition and article (axis-aligned = الموازية للمحاور).
- `site/content` 7e20ec005ee97d2d: Already uses the glossary word: الجدران is the broken plural of جدار (all four walls).
- `site/content` 08a39c675b61b7ef: Already uses the glossary word: أحد الجدران (one of the walls) has the broken plural of جدار.
- `site/content` d791476ba5ae901b: Already uses the glossary word: أحد جدران (one of the walls of) has the broken plural of جدار.
- `site/content` d8750ee16c48caab: The text already uses the glossary word: "الأدوات" is the regular broken plural of "أداة", which the checker missed.
- `site/content` e9541d32a1b25af4: The text already uses the glossary word: أدوات (in 'أدوات دوّارة', 'بأدوات مُدارة', 'برج الأدوات') is the regular plural of أداة, which the checker missed.
- `site/content` 5b086979f8bbeb99: 'the feed between the point and the cut' is the feed move (a motion along a path, opposite the rapid), not the feed rate; 'حركة التغذية' is correct and 'معدل التغذية' (a speed) would be wrong. (other sense: feed)
- `site/content` ae7c7221fe0f164d: Already uses the glossary word: "تشطيب" is the indefinite form of "التشطيب" in "شوط تشطيب" (finishing pass).
- `site/content` c3067368cc26d972: Already uses the glossary word: "عمق قطع" is the indefinite form of "عمق القطع", required after "لا يوجد".
- `site/content` f53a6fa6f4efb6de: Already uses the glossary word: "الجدران" is the definite plural of "جدار".
- `site/content` 33cf44bf810836a8: Already uses the glossary word: "عمق قطع موجب" has the indefinite form of "عمق القطع" (a positive stepdown).
- `site/content` bcd9137df8421eac: Already uses the glossary word: "خراطة وجهية" is the indefinite form of "الخراطة الوجهية" in "شوط خراطة وجهية" (facing pass).
- `site/content` c52e74bf06f6b4ec: Already uses the glossary word: "عمق قطع موجب" has the indefinite form of "عمق القطع" (a positive stepdown).
- `site/content` 2747db1078ede722: Already uses the glossary word: "تخشين" (شوط تخشين, عمق تخشين) is التخشين without the article, as the indefinite construct requires.
- `site/content` eef167928871126b: Already uses the glossary word: "معدل تغذية" is معدل التغذية without the article, correct after أي (any feed).
- `site/content` 8a369e2fc0e0922e: Already uses the glossary word: "تخشين المقطع" is التخشين in the construct state, where the article must drop.
- `site/content` 7bd77d0863e0af4b: Already uses the glossary word: "معدل تغذية القطع" (cut feed) is معدل التغذية in the construct state, where the article must drop.
- `site/content` 03f81610f431f62a: toolpath: the text has "مسار الأداة", the singular of the glossary word "مسارات الأدوات"; the English is singular too.
- `site/content` afcd6410304f0510: feature: the text has "الميزات", the regular plural of the glossary word "ميزة", in the right sense (feature history).
- `site/content` 5c27f511f153f941: tool: the text has "الأدوات", the plural of the glossary word "أداة".
- `site/content` da320e8f344edf69: tool: the text has "أدواته", the plural of the glossary word "أداة" with a possessive suffix (its tools).
- `site/content` 739a28d1ceb1acbf: toolpath: the text has "مسار أداتها", the singular of the glossary word "مسارات الأدوات" with a possessive suffix (its toolpath).
- `site/content` a386be1c7c8328cd: All three glossary words are there, inflected: work offset is "صفر شغلة" (indefinite of "صفر الشغلة"), shop is "الورش" (plural of "ورشة"), setup is "تثبيت شغلة" (indefinite of "تثبيت الشغلة").
- `site/content` 0dc0a2ba824b33e5: Already uses the glossary word: أدوات / الأدوات is the broken plural of أداة, which the checker missed.
- `site/content` 83f831b8f7e3bf5c: Already uses the glossary word: الأدوات (حجوزات الأدوات) is the broken plural of أداة, which the checker missed.
- `site/content` d15b74e1a4d5d8f4: Already uses the glossary word: أدوات (جدول أدوات, جداول أدوات الماكينة) is the broken plural of أداة, which the checker missed.
- `site/content` 66edcc72f575ed64: Already uses the glossary word: الأدوات (قائمة الأدوات) is the broken plural of أداة, which the checker missed.
- `site/content` dbc8dd9cbe59ba4c: Already uses the glossary word: الأدوات (الأدوات الثلاث) is the broken plural of أداة, which the checker missed.
- `site/content` 8de9517b5a900c14: Already uses the glossary word: أدوات / الأدوات is the broken plural of أداة, which the checker missed.
- `site/content` 5e75c0c8f84ed54d: Already uses the glossary word: أدوات (أدوات المستند) is the broken plural of أداة, which the checker missed.
- `site/content` 2da9c4bf37c09ea1: Already uses the glossary word: شبكات (شبكات STL وOBJ) is the regular plural of شبكة, which the checker missed.
- `site/content` 502969753fdde416: setup: the text already uses the glossary term in its indefinite form, 'تثبيت شغلة' (from 'تثبيت الشغلة'); the checker missed it because the article is dropped.
- `site/content` 64868ead0ef5bdb9: tool: the text already uses 'أدوات', the regular plural of the glossary word 'أداة', in 'أدواتك' and 'الأدوات'.
- `site/content` c1febad82fcc1d45: section: here a toolpath section handled by the post, not a cut on a drawing, and the text already has 'مقاطع', the plural of 'مقطع'; condition: here the EDM generator settings for the cut, while 'شرط' means a rule or requirement, so 'إعدادات ظروف القطع' is right. (other sense: section, condition)
- `site/content` 6cc189d73e99581e: Already uses the glossary term: 'زمن توقف' is 'زمن التوقف' in the construct state, which drops the article before 'شعلة البلازما'.
- `site/content` fe0b3321e596a639: Already uses the glossary term: 'للمحاور' is the broken plural 'محاور' of 'محور' with the article and the preposition li-.
- `site/content` 0a72c90722845128: Here 'section' is a turning section of the posted program, not a cut through a part on a drawing; the text already has مقاطع, the broken plural of مقطع, which the checker missed. (other sense: section)
- `site/content` bd4f23ecdc3439e8: Here 'orbit' is the sideways EDM orbit of the electrode; تدوير fits only the camera view and would read as spinning the electrode about its axis, so الحركة المدارية is the correct term. (other sense: orbit)
- `site/content` b893edd92d390684: Already uses the glossary term: "تثبيت شغلة" is the indefinite form of "تثبيت الشغلة", as "a new setup" needs; the checker missed it.
- `site/content` 01c1c496cb9c1d10: Already uses the glossary term: "سلاسل" is the regular broken plural of "سلسلة"; the checker missed it.
- `site/content` 780c7db5facb92d4: 'reaches' is a verb here; the text already uses يصل إلى, the finite verb of the glossary noun وصول, which the checker missed.
- `site/content` 23e032b79f19a45d: The text already uses the glossary word: نقر is النقر without the article, as the indefinite 'no Auto peck' needs.
- `site/content` 171dc6929582bbb2: The text already uses the glossary word: جدرانها is the broken plural of جدار with a possessive suffix.
- `site/content` 7b8f33a8b712356c: The text already uses the glossary word: للجدران is the broken plural of جدار with the preposition and article.
- `site/content` 5c79d88f0eb3c8a3: Already uses the glossary word: سلاسل is the broken plural of سلسلة, which the checker missed.
- `site/content` 3bbdeefbcfb3ca27: Already uses the glossary word: مسارات أدوات is the indefinite form of مسارات الأدوات, which the checker missed.
- `site/content` 96851b95f1cc5800: "facing" is already translated with the glossary term "تسوية الوجه": in "تسوية وجه الخامة" the noun loses its article because it is in the construct state with "الخامة" (facing of the stock), which the checker missed.
- `site/content` 2dbe613e215c0af1: Already uses the glossary word: جدرانًا is the broken plural (accusative) of جدار, which the checker missed.
- `site/content` a68e806ff756c0b7: Already uses the glossary word: الجدران is the definite broken plural of جدار, which the checker missed.
- `site/content` 358a8ac2b6ebecf2: Already uses the glossary word: قطعتك is قطعة with the possessive suffix (ة becomes ت), which the checker missed.
- `site/content` fb915bd8b4b8ba32: The text already uses "مقاطع", the broken plural of the glossary word "مقطع"; the checker missed the inflection.
- `site/content` c2e53bb6c77e2fa5: The text already uses "الأدوات", the broken plural of the glossary word "أداة"; the checker missed the inflection.
- `site/content` 48f77b9eec6d3fb5: The text already uses "الأدوات", the broken plural of the glossary word "أداة", for the tool holders and for the tool commands; the checker missed the inflection.
- `site/content` d9d7d849b0a27773: The text already uses "ميزات", the plural of the glossary word "ميزة"; the checker missed the inflection.
- `site/content` 5b018240e360648e: "Stands square to the setup" means aligned with the setup axes, not tilted, and the text says this; "عمودي" would read as vertical or perpendicular to the setup, which is wrong here. (other sense: square)
- `site/content` f09852116a834f60: Already uses the glossary word: الأدوات is the broken plural of أداة (here software tools, which the glossary meaning covers).
- `site/content` a321495f609654b7: Already uses the glossary word: والأدوات is the broken plural of أداة.
- `site/content` ab8947adaa7e20f9: Already uses the glossary word: the link text الأدوات is the broken plural of أداة.
- `site/content` 1bd79ff766a6560c: Already uses the glossary term: أصفار الشغلة is the broken plural of صفر الشغلة.
- `site/content` e70ae5fbfe22235b: Already uses the glossary word: والأدوات is the broken plural of أداة.
- `site/content` 10b7c15d64df0b0e: Already uses the glossary word: الأدوات is the broken plural of أداة; the bold Tool list is an app label and stays in English.
- `site/content` efd17cbea794c2a8: Already uses the glossary word: أدوات MCP has the broken plural of أداة (software tools, which the glossary meaning covers).
- `site/content` ad49b7854b9a0d82: The text already uses the glossary word: "أدوات" in "أدوات MCP" is the broken plural of "أداة", in the software sense that the glossary meaning allows.
- `site/content` 4e1d7c8eeba5fce5: The text already uses the glossary word: "المقاطع" and "مقاطعه" are the broken plural of "مقطع".
- `site/content` 819b3de316c246da: The text already uses the glossary word: "السلاسل" in "السلاسل المغلقة" is the broken plural of "سلسلة".
- `site/content` 999e4afb14756a8a: Already uses the glossary word: "الميزات" is the regular plural of "ميزة" with the article; the checker missed the inflection.
- `site/content` 057591e15a74298f: Already uses the glossary word: "للمحاور" is the broken plural "محاور" of "محور" with preposition and article ("محاذية للمحاور" = axis-aligned); the checker missed the inflection.
- `site/content` e43a951767aa378c: Already uses the glossary words: 'تثبيت للشغلة' is the indefinite form of 'تثبيت الشغلة' (needed after 'كل'), and 'أدوات' is the broken plural of 'أداة'.
- `site/content` b2bb7f6e83f360fa: Already uses the glossary word: 'مسار أداة' and 'مسار الأداة' are the singular of 'مسارات الأدوات', and the English is singular.
- `site/content` 8997d190eaa46dba: Already uses the glossary word: 'الأدوات' and 'أدوات' are the broken plural of 'أداة'.
- `site/content` afae7d95f25a8c21: Already uses the glossary word: 'الأدوات' and 'أدوات' are the broken plural of 'أداة'.
- `site/content` 72b7288e973487c0: Already uses the glossary word: 'أبعاد' is the broken plural of 'بُعد', and the English is plural.
- `site/content` f140d80298473933: Already uses the glossary words in the broken plural: الأجسام (of جسم) and المقاطع (of مقطع); the checker missed the plurals.
- `site/content` 18d582b7c581164c: Already uses الأدوات, the plural of the glossary word أداة.
- `site/content` 535451df061fe9d3: Already uses أدوات, the plural of the glossary word أداة.
- `site/content` 2430f37edf53a132: Already uses المواد, the broken plural of the glossary word مادة, for the material tables.
- `site/content` 07a1c1aacc744bac: Already uses المقاطع, the broken plural of the glossary word مقطع.
- `site/content` 063b7502208ffed3: Already uses توافق (توافق ساق الأداة مع المربط), the glossary word التوافق without the article, as the construct state requires.
- `site/content` bcfb250d3f4cdcbf: Already uses أبعادها, the broken plural of the glossary word بُعد with a possessive suffix.
- `site/content` 438ccd7f680ee75b: Already uses the glossary word: للتجاويف is the plural of تجويف (bore), with the prefix لـ.
- `site/content` a8da0bff25a81a15: Already uses the glossary word: الأبعاد is the plural of بُعد (dimension).
- `site/content` 303112ef9c6fb22d: Already uses both glossary words: أجسام is the plural of جسم (body), الأدوات is the plural of أداة (tool).
- `site/content` 039f2e749d188f91: Already uses the glossary word: الأدوات is the plural of أداة (tool).
- `site/content` 5394f983c31bb89d: "الأدوات" is the regular broken plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 44e732d11c331458: "Mesh" occurs only in the group label **Mesh body** and in the printed message "mesh body not set:", which both stay in English. (other sense: mesh)
- `site/content` 1aab8e1872d880ed: "أدوات" is the plural of the glossary word أداة, here for the software tools of MCP, a sense the glossary row covers.
- `site/content` 9c2251283e5712a8: "أدوات" / "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 4870c2c79664bf77: "أدوات" / "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 6743f81b0817b5b1: "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` cd32ae148da0aae6: "أدوات المستند" uses the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 140f320fce2254f4: "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 617df2961a0dce7c: "جداول أدوات" uses the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` ccd7e78983ff28b8: "أدوات" / "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 37fc7666a748e596: "الأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` ef3472e91ad34608: "مجموعة أدوات" uses the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 480308fcd6ea9a96: "أدوات CamCraft" uses the plural of the glossary word أداة for the cutting tools; the checker missed the inflection.
- `site/content` b2437dc0a686bd92: "الأدوات" / "للأدوات" is the plural of the glossary word أداة; the checker missed the inflection.
- `site/content` 4fcf5f959fd61298: Already uses the glossary word: خطوات (سن اللولب) is the plural of خطوة, for thread pitches.
- `site/content` 19da6ba33ec867a6: Already uses the glossary word: الأدوات is the broken plural of أداة.
- `site/content` f4ff534856740c04: Already uses the glossary word: لأداتين is the dual and الأدوات the plural of أداة.
- `site/content` ba180290173c51b7: Table heading: condition is a state or situation that the program reports, not an EDM generator setting or a rule condition; شرط would be wrong, الحالة is right. (other sense: condition)
- `site/content` 07187487b9c526e0: Already uses the glossary word: أبعاد is the broken plural of بُعد.
- `site/content` 6b38dac5615ac912: Already uses the glossary word: الأداتين is the dual of أداة.
- `site/content` 99d8f46847a41e22: Already uses the glossary word: أدوات (جدول أدوات ماكينة) is the plural of أداة.
- `site/content` e0cc2bc586a22b2d: Already uses the glossary word: الألواح is the broken plural of لوح.
- `site/content` 12597bc5f3fc4349: Already uses the glossary word: أبعاد is the broken plural of بُعد.
- `site/content` 1f9a359655ce069d: Stock presets are ready-made standard jaw sizes, not the raw material that a part is cut from; خامة would be wrong, قياسية جاهزة is right. (other sense: stock)
- `site/content` 91d701a2e5ab766d: "through-cut" is already translated with the glossary word: "القطع العابر" uses the active participle of عبر (inflection with an inserted alef), which the checker missed.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 561 uses, 484 ok, 55 other sense, 22 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7045 uses, 5874 ok, 785 other sense, 386 violations.

These are the numbers after the corrections of 2026-12-26. The list of flags above is from the run. The flags that came with
the corrections were not judged one by one; part of them are names of the app that now stand in English.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 442 | 3430214 | 3811819 | 1142969 | 25.53 | 104 |
| glossary | 99 | 396 | 727195 | 1463354 | 75066 | 7.61 | 14 |
| read1 | 102 | 408 | 2579244 | 3207311 | 197069 | 25.22 | 31 |
| read2 | 102 | 408 | 2495460 | 3184925 | 144479 | 23.49 | 24 |
| retry | 41 | 164 | 350902 | 669130 | 44380 | 1.91 | 7 |

Wall time: 2026-12-23 13:00 PST to 2026-12-23 13:50 PST. List price is what the tokens would cost on the API; the run used a subscription.

## State when these pages came to main (2026-12-26)

Compared with NeoTech/Camcraft `6656284c99`: the English of 25 of the 75 pages has changed since this translation, and
these pages still say what the older English said. The other 50 are up to date. Nothing was translated again. Each page of
the site names the CamCraft commit that it was translated from; the site has no other mark for a page that is behind.

| Page | Segments whose English changed or is new |
|---|---:|
| `site/content/developers/crates.md` | 1 |
| `site/content/guide/automate/cli.md` | 15 |
| `site/content/guide/automate/mcp.md` | 5 |
| `site/content/guide/check-and-post/machines.md` | 5 |
| `site/content/guide/check-and-post/posting.md` | 14 |
| `site/content/guide/fundamentals/post-and-machine.md` | 1 |
| `site/content/guide/getting-started/first-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-continuous-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-run.md` | 23 |
| `site/content/guide/getting-started/keyboard-and-mouse.md` | 2 |
| `site/content/guide/getting-started/workflows.md` | 10 |
| `site/content/guide/multi-axis/operations-multiaxis.md` | 24 |
| `site/content/guide/operations/_index.md` | 3 |
| `site/content/guide/operations/operations-2d.md` | 14 |
| `site/content/guide/operations/operations-3d.md` | 13 |
| `site/content/guide/operations/operations-probing.md` | 1 |
| `site/content/guide/operations/operations-turning.md` | 1 |
| `site/content/guide/reference/glossary.md` | 1 |
| `site/content/guide/reference/units-and-coordinates.md` | 1 |
| `site/content/guide/reference/windows-troubleshooting.md` | 2 |
| `site/content/guide/set-up/setups.md` | 3 |
| `site/content/guide/set-up/tools.md` | 12 |
| `site/content/guide/set-up/workholding.md` | 11 |
| `docs/user-guide/start-options.md` | 1 |
| `docs/user-guide/vendor-fixtures.md` | 1 |

The table "Numbers" says that 29 segments of `site/content` are still refused. None is open: `check` at the source commit
gives 0 segments missing in both parts.

## Second run (2026-12-28)

CamCraft's pages changed between `2a9f5cb0f7` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 183 segments that were
new or changed (181 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 37 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 183 segments | 1 / 7 / 20 / 3 |
| 3, 37 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 1 |

Class A:

- `413ecf4c`: "plunges under it" read as plunging beneath the part; now down to the part in the leaned pose; C stamp was "fixed C value".

Class B:

- `c0cde583`: included point angle was rendered "implied/embedded angle"; now the total angle of the drill point.
- `26bdeb1f`: integer dwells read as "correct dwells"; now "dwells as whole numbers".
- `fa5dcdbb`: a lead that fails a check is "left out", text said "left (as is)"; bull-nose term also corrected.
- `5b4707d5`: face mill lead angle was the tool tilt angle; now angle of the cutting edge; bridged hole explained; bull-nose term.
- `5fe489ae`: field engine was "field motor" and column simulation "vertical simulation"; now height-field engine and simulation of columns.
- `2e94056e`: Revert "ignores" the changes, could read as leaving them; now it cancels them.
- `42780d53`: hand of a cutter was glossed as a human hand; now its cutting direction.
- `6e35c899`: 'not straight' read as not linear, so a steep linear ramp seemed excluded from this case; the English means not straight down (vertical).
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 562 uses, 485 ok, 55 other sense, 22 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7213 uses, 6009 ok, 811 other sense, 393 violations.
- Violations in the segments of this run: 16 ("tool" 5, "work offset" 3, "setup" 2, "toolpath" 1, "wall" 1, "roughing" 1, "stock to leave" 1, "finishing" 1, "through" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `6c595ab1`: "round" (needs تدوير): "الأركان المدورة" is the adjectival sense; تدوير is the verbal noun. Kept.
- `6c595ab1`: "condition" (needs شرط): "شروط" is the broken plural of the glossary word, which the check does not count. Kept.
- `6c595ab1`: "wall" (needs جدار): "جدران" is the broken plural of the glossary word, which the check does not count. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ar.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 809aaedb: "الركن العمودي (بزاوية قائمة)" -> "الركن ذو الزاوية القائمة" per rules.d/ar.md, with `other_sense: ["square"]` (as in earlier site segments).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 571 uses, 489 ok, 57 declared another sense, 25 violations.

This is not a native review. Tokens and time were not recorded.
