<!-- provenance: report of the full docs translation run (xlate-ru-job); made by the driver, our own text. -->
# CamCraft docs in Russian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `41717ed7a4`, `docs/user-guide` and `site/content`. The first run was at `8384d13d6b`; the second run,
  at the end of this page, translated what changed since.
- Memory: `pilot/docs-full/memory/ru` (no pilot memory: the first run started empty, the second one with the 5227 segments of the first).
- Pages: `pilot/docs-full/ru/user-guide` and `pilot/docs-full/ru/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third read of the segments with a warning, a limit, a direction and the like, and a fourth read of the pages where class A errors were found: see "Read 3" and "Read 4". Then `build` and `check` again.

Read 2 had 14 class A in 5113 warning segments (0.27 in 100). Read 3 and read 4 followed all the same.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 11 / 7 (18) | 3 / 2 (5) | 0 / 2 (2) | 1 / 13 |
| site/content | 4726 | 4726 | 0 | 37 / 77 (112) | 11 / 23 (34) | 13 / 41 (54) | 7 / 224 |

The first version of this table had 29 segments of `site/content` as still refused. At that commit `status` already gave 0
segments to translate and `build` left 0 in English, so no segment was open before read 3.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs: that command was not permitted in the session.

- **What was read:** a script listed each segment whose English has a warning, refusal or failure word, `only`, `not`, `never`,
  `must`, `may`, `no`, `without`, `unless`, `until`, an order word, an axis letter, a direction or side, a sign, a limit, or
  `clamp`, `spindle`, `rapid`, `plunge`, `retract`, `clearance`, `collision`, `gouge`, `offset` and the like. That is 3865 of
  the 5227 segments with words (349 of the user guide, 3516 of the site), in 48 parts of about 80, one reader for each part.
- **The readers' log:** each reader had the translator rules and a list of 17 errors that came back in earlier languages, and
  wrote for each segment the critical English words and the Russian words that carry them. A script checked that no segment is
  missing in the logs and that the Russian words are in the text.
- **Test of the readers:** 23 faults (a lost "not" or "only", before/after, above/below, at least/at most, must/can and so on)
  were put into copies of 2 parts. The readers found all 23 and named nothing else. These faults are plainer than some real ones.

| Read 3 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 4 | 7 | 11 |
| Same faults in other segments, and clearance heights, found by a search | 9 | 36 | 45 |

Each correction was compared with the English before it was applied; none of the 11 was rejected. All went through `plan` and
`apply`. The readers were told to leave the clearance heights (below) to the search. With the search, class A is above 10, so
there was a fourth read.

- **A, a blocked post as a delay:** "holds the post" was *задерживает вывод*, which reads as a delay. Now *блокирует вывод*, as on
  the other pages (7 segments in read 3, 1 more in read 4).
- **A, clearance height as a distance:** the tool "retracts to clearance" went to *безопасное расстояние*. Now *безопасная высота*
  (3 segments; as B in 21 more, mostly setting names, defaults and quoted messages). *Высота* and *плоскость безопасного
  расстояния* name a height and stay.
- **A, single ones:** the clamp of a rotary axis as a clamp for the part (`ee6f2feb220b36e5`), a pattern folder as a template
  folder (`92c3d6baeb10dbe3`), and a kerf offset "by the kerf width", which is twice the right amount (`4e49f787bf1ee3a1`).
- **B:** axis travel as moves (7), an axis that tilts as an inclined axis (6), the flutes of a tool as grooves (4), a condition of
  the mounted machine as an "installed condition" (2), and 3 single ones.

Two page errors of `check` are corrected too: in `agie-wire-edm.md` two references did not have the words of their heading.

## Read 4

New readers read the selected segments of the 8 pages with a class A in read 3 (proving out, first 4-axis part, multi-axis
operations, 2D, 3D, plasma, turning, troubleshooting), and the 22 segments that read 3 changed on other pages. That is 1043
segments in 13 parts, after the corrections of read 3, with the same log and check.

| Read 4 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 2 | 0 | 2 |

One was "the post is not held" as a delay again (`dc5d4acac4df6d1c`): the search after read 3 did not have this form. A wider
search then found no more. The other was the reach of the flutes as the reach of grooves (`b88c95f948b78314`). These 2
corrections were checked by the tool and by the agent that ran the read, not by one more reader.

**Not read a third time:** the 1362 segments that the script did not list. For the native reader: `flute` is *канавка*,
*режущая часть* or *зуб*, and `gauge length` is *базовая длина* or *измерительная длина*; the words are not uniform.

## Corrections after the reviews (2026-12-24)

The reviews of `9ddd6786` and `09267050` left 7 SHOULD-FIX and some NIT. Each was compared with the English first. 223 segments
changed; no more readers read them. The tool's text checks were run on each of them, then `build` and `check`.

- **Lead-in and plunge** were both *врезание*. A lead is now *подвод* and *отвод* on the 2D, multi-axis, wire EDM, laser and plasma
  pages; *врезание* stays for the plunge, the ramp and the infeed. In `agie-wire-edm.md` a lead stays *заход*, which is clear there.
- **Names of operations** are the English ones that the app shows, with the Russian in parentheses in headings, links and lists.
  The Drill operation is no longer *сверло*, the cutting tool.
- **The Z fields in the tables of the turning page** have their English names. The other field names in tables are still in Russian
  only, on all pages.
- **Clearance height and plane** are *безопасная высота* and *безопасная плоскость*. In the Haas paragraph (`9238f380`) the safe Z of
  the machine and the clearance height of the operation have different words.
- **Peck depth** is the step (*шаг*), not the depth of the whole peck drilling.
- **One word for one thing:** a kerf is *рез*, the viewport *окно просмотра*, a ball-nose mill *сферическая фреза*, a number of flutes
  *число зубьев*, a tool pocket *гнездо*, an air cut *холостой рез*. Links to the page Posting have its title.
- **Already corrected in read 3:** the pattern folder (`92c3d6ba`), the slot pattern (`b9215ba5`) and the two references in
  `agie-wire-edm.md`.
- **Left as it is:** `7795478c` has "1,000 (тысячи)", because the tool keeps each number with its digits; the word makes it clear.

## Glossary flags kept, with the reason

Flags after the corrections of 2026-12-24. The reasons further down are from the first run; many of those flags are gone.

- **lead-in**, 15 segments of `site/content` (2e0889f5, 301408b4, 3b027cfe, 3c90b77e, 5980ac23, 5dbc48cc, 8e26839c, 95c3bd9d, a0e9b38d,
  a18b2de8, a9c97ff5, c05bf9b9, c2aa10aa, d3808ee8, f84a38ce): the glossary word with a high grade is *врезание*, which is also its word
  for plunge. The pages explain the difference, so they have *подвод*, from the glossary's other row (*подвод инструмента*, low grade).
  The sense is the same, so it is not declared as another sense. For the native reader, and perhaps for the glossary.
- **turning**, `f5eed098`: "turning insert" is *токарная пластина*, the adjective of *токарная обработка*.
- **contour**, **part** (`78567176`) and **datum** (`6af3e681`, `cc140053`): see below.
- The clearance heights and planes are declared as another sense: the glossary word *безопасное расстояние* is a gap.

- `docs/user-guide` e56744d6c29ea158: axis: the text already uses inflections of the glossary word ось ('по осям', 'ход осей'); datum: 'work datum' is the work zero set on the control ('ноль детали'), not a reference feature on the part, so 'база' would be wrong. (other sense: datum)
- `docs/user-guide` 0a6aaadf6b265acc: contour: it occurs only in 'Wire Contour', the name of an app operation, which stays in English. (other sense: contour)
- `docs/user-guide` 20ecf5527eb643b6: "cut" here is the wire cut (kerf) along the punch outline, which is "рез" in Russian wire EDM usage; "проход" means one pass (rough or skim) and would wrongly limit the clearance to a single pass. (other sense: cut)
- `docs/user-guide` 51cacb1080e91381: "installed XY datum" is the work zero set on the machine, not a reference feature of the part; "база" would read as a locating surface, so "нулевая точка XY" is correct. (other sense: datum)
- `docs/user-guide` 81d2c6f6d76b5bfb: The text already uses the glossary word: "уровня дна" has "дна", the genitive of "дно", which the checker missed.
- `docs/user-guide` a1e4c53dbf2fcac3: Already uses the glossary word: "оси B" is the genitive of "ось"; the checker missed the inflection.
- `docs/user-guide` a546f03ca0b7cfef: Already uses both glossary words in the genitive plural: "вращательных пар" (вращательная пара) for joint and "осей вращения" (ось вращения) for rotary; the checker missed the inflections.
- `docs/user-guide` f003271c7e599d2d: Already uses the glossary word: "линия оси A" has the genitive of "ось"; the checker missed the inflection.
- `docs/user-guide` acdaeec2ba69569c: The glossary word means only the tool length offset; here it is a work offset (смещение нуля) and a tool offset in general (коррекция инструмента), which for a diameter error can be a radius or diameter offset, so 'на длину' would narrow the sense. (other sense: offset)
- `docs/user-guide` ea95bc3366c1cd12: The text already uses the glossary word: 'по одной оси' is the dative singular of 'ось', which the checker missed.
- `docs/user-guide` 514ab5f06180b345: "control" is a verb here (the app settings do not govern an external client), correctly translated as "не управляют"; it is not the CNC control unit or a UI widget. (other sense: control)
- `docs/user-guide` 32bec2cd861f459a: The text already uses the glossary word: "осей" is the genitive plural of "ось" ("цвета ... осей"); the checker missed the inflection.
- `docs/user-guide` 01c660d77a6e4e2a: The text already uses the glossary word: "осей" is the genitive plural of "ось" ("тройки осей" = axis triad); the checker missed the inflection.
- `site/content` c481c411aa2dc11f: Here 'facing' is the milling recipe (listed with squaring and pockets, apart from 'lathe'); 'подрезка торца' is the turning term for facing an end on a lathe, so 'фрезерование плоскости' is correct. (other sense: facing)
- `site/content` 53e9aff845edf14d: The text already uses the glossary word: "осям" in "выровненный по осям" is the dative plural of "ось"; the checker missed the inflection.
- `site/content` e4c4891e150cf735: "pattern" here is a set of repeated copies output by the post; "шаблон" means a template in Russian and would be the wrong technical sense, while "массив" is the usual CAD/CAM word for such copies. (other sense: pattern)
- `site/content` cc49d7569c09dbb5: "слова осей" already uses the glossary word: "осей" is the genitive plural of "ось", which the checker missed.
- `site/content` f179920751f54150: "по буквам осей" already uses the glossary word: "осей" is the genitive plural of "ось", which the checker missed.
- `site/content` 2d8054113d65f0fe: Glossary word has the wrong sense: "шаблон" is a template or gauge; copies in a row or circle are "массив" in Russian CAD/CAM, so "Папки массивов" stands. (other sense: pattern)
- `site/content` 12d3577d7bb64132: Glossary word has the wrong sense: "шаблон отверстий" reads as a hole template; holes repeated in a row or circle are "массив отверстий" in Russian CAD/CAM, so the text stands. (other sense: pattern)
- `site/content` 914f381d12643817: The text already uses the glossary word: "оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` f7e1e3069483f867: "path" is the file path of a .cps script here, not a toolpath; "путь к файлу" is correct and "траектория" would be wrong. (other sense: path)
- `site/content` db06a443fae43de9: The text already uses the glossary word: "базу" is the accusative of "база", and "(нулевую точку детали)" makes clear that the work zero is meant, not a reference surface.
- `site/content` 1fc876dddbe85cb4: The text already uses the glossary term for rotary: "оси вращения" is the genitive singular of "ось вращения".
- `site/content` 6b347c80fb948c44: The text already uses both glossary terms: "по осям" is the dative plural of "ось", and "осей вращения" is the genitive plural of "ось вращения".
- `site/content` 8923d223095189f3: The text already uses the glossary term for axis: "для оси" (genitive singular) and "в списке осей" (genitive plural) are inflections of "ось".
- `site/content` ce090a83ee3e885a: "шаблон" means a template or a gauge plate, not repeated copies of a feature in a row or circle; the Russian CAD/CAM term for that is "массив", which the text uses ("на копиях, созданных массивом"). (other sense: pattern)
- `site/content` 1e29aa6053c18a2b: The text already uses the glossary term for axis: "на каждой оси" is the prepositional singular of "ось".
- `site/content` 79efa7162a8a2d76: The text already uses both glossary terms: "оси станка" and "линейной оси" are inflections of "ось", and "оси вращения" is the genitive singular of "ось вращения".
- `site/content` 15c4a1fabf3497d7: "Setups" is the name of an app page here, not one clamping of the work; page names stay in English. (other sense: setup)
- `site/content` df2998311c1c52c9: The text already uses the glossary word: "осей" is the genitive plural of "ось" ("скорость перемещения осей" for "axis rate"); the checker missed the inflection.
- `site/content` 432fd8fdc3779530: The translation already uses the glossary word: "вдоль оси шпинделя" and "вне оси" are inflections of "ось" that the checker missed.
- `site/content` 25bd01a5bd9d1b2a: "Drill" is the name of the CamCraft operation here ("осевая операция Drill"), not the cutting tool; "сверло" means only the tool and would be wrong. (other sense: drill)
- `site/content` 205845ad39e6503e: "Drill refusal" is the refusal of the Drill operation ("для операции Drill вне оси"), not of a tool; "сверло" means only the tool and would be wrong. (other sense: drill)
- `site/content` edbd2b01c6add0bf: facing: here it is face milling of the top face to set Z, and 'подрезка торца' is the lathe term for facing an end, so 'торцевое фрезерование' is right; datum: the text already uses the glossary word, 'базу' is the accusative of 'база' (other sense: facing)
- `site/content` 6af3e681a9b8eb9f: datum: 'базовую грань' already uses the glossary word as its adjective (база -> базовый), the standard Russian form for 'datum face'; the checker missed it
- `site/content` 69b57a146f0269d5: Facing here is the milling operation that cuts the top of the stock (depths measure from the cut top); 'подрезка торца' is the lathe term for facing an end, so 'торцевое фрезерование' is correct. (other sense: facing)
- `site/content` 138302e2a5f1be23: The text already uses the glossary word: 'по одной оси' is the dative singular of 'ось'; the checker missed the inflection.
- `site/content` 47a6b68b3737ad54: The text already uses the glossary term for "rotary": "по оси вращения" is the dative singular of "ось вращения"; the checker missed the inflection.
- `site/content` d9bb6b8a02cd2485: "joint positions" are the positions of the machine axes in the kinematic solution, not a joint between components or a weld joint; "положения осей станка" is correct and "соединение" would be wrong. (other sense: joint)
- `site/content` 5e73f6da4e9a7fba: The text already uses the glossary term in inflected forms: "осей вращения" and "оси вращения" (from "ось вращения"); the checker missed the inflection.
- `site/content` 139d21daccf29ec8: "post" is a verb here (two setups output one work offset word), not the post-processor; "выводят" is correct. (other sense: post)
- `site/content` ddbe3116657b9a0b: datum: here it is the work zero that cycle 247 sets in the control, not a reference feature on the part (база); 'начало координат детали' is the correct sense. (other sense: datum)
- `site/content` 4c2fadb533901aa2: axis: the text already uses the glossary word ось, inflected as 'оси' in 'по каждой оси'; the checker missed the inflection.
- `site/content` 52c916162b276ca2: The text already uses the glossary word: "ход оси" (axis travel) has "оси", the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 7aaf0eb7c6e9f89a: The text already uses inflections of the glossary word "ось" (осями, оси, осей) for axis; the checker missed them.
- `site/content` dc3e622965f0ecea: The text already uses the glossary word "ось" in the genitive plural ("ход осей" = axis travel); the checker missed it.
- `site/content` 70cd58ef387d6b3c: Already uses the glossary word: "На плоском дне" is the prepositional case of "дно"; the checker missed the inflection.
- `site/content` cc942d8b7b79fb31: Already uses the glossary word: "от общей базы" is the genitive case of "база"; the checker missed the inflection.
- `site/content` 158334c20d548829: The text already uses the glossary word: "Для дна" is the genitive singular of "дно"; the checker missed the inflection.
- `site/content` 679fda38b2b13ba8: Facing here is the milling recipe, listed with squaring, pockets and holes and apart from turning; "подрезка торца" is the lathe term for facing the end of a turned part, so "торцевое фрезерование плоскости" is correct. (other sense: facing)
- `site/content` e5d16463c530232a: The text already uses the glossary word: "вдоль оси инструмента" is the genitive of "ось инструмента"; the checker missed the inflection.
- `site/content` 32d8273ac35f35f8: Already uses the glossary word: "оси" in "4-й оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` d930ee1fd264754d: Already uses the glossary word: "оси" in "оси A" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 5f091a5fd41487eb: Already uses the glossary word: "от оси прутка" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 47de7fe1533581f4: Already uses the glossary word: "выше оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` c56444039d0aa13f: Already uses the glossary word: "вдоль своей оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 0549d9af614034b6: "Pocket" occurs only as the app label in "2D tab > Pocket", which stays in English (the English text calls the feature a "recess", translated as "углубление"); "floor" is already translated with the glossary word: "дна" is the genitive of "дно". (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" occurs only as the app label in "2D tab > Contour", the name of the operation button, which stays in English. (other sense: contour)
- `site/content` 12e276d81e244b5d: The text already uses the glossary word "ось" for both uses of "axis": "наконечников осей" (genitive plural) and "вдоль этой оси" (genitive singular); the checker missed the inflections.
- `site/content` 41e4dfb9759cb3be: The text already uses the glossary word: "оси" in "по концу оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 1a362ffef5dfdbbf: Facing a block here is a milling operation; 'подрезка торца' is the lathe term for facing the end of a turned part, so 'торцевое фрезерование' is correct. (other sense: facing)
- `site/content` 6339ad1dab6691ea: The text already uses the glossary word: 'дна' is the genitive of 'дно' ('грань дна кармана').
- `site/content` 6b8ec50286e733e1: The text already uses the glossary word: 'дна' is the genitive of 'дно' ('на уровне дна кармана').
- `site/content` 26eea78a84834cc9: A hole pattern is a set of holes to machine; 'шаблон' means a template or gauge in Russian and would be wrong, while 'группа отверстий' gives the right sense. (other sense: pattern)
- `site/content` 5454d1d121c85f09: Already uses the glossary words in correct inflections: axis = "осей" (genitive plural of "ось") and "оси", rotary = "оси вращения" (plural of "ось вращения"); the checker missed the inflected forms.
- `site/content` 8bb5c9a4cc6aa747: Already uses the glossary word in a correct inflection: rotary = "осей вращения" (genitive plural of "ось вращения"); the checker missed the inflected form.
- `site/content` 55d0e29ae40b5485: "оси вращения" is the plural of the glossary word "ось вращения"; the checker missed the inflection.
- `site/content` fe72c392f3a966e6: "Оси вращения" is the plural of the glossary word "ось вращения".
- `site/content` 395e907ea04d626e: "Две оси вращения" is an inflection of the glossary word "ось вращения".
- `site/content` 0a8dd4679ada05b7: "Оси вращения" is the plural of the glossary word "ось вращения".
- `site/content` 035ae04bd13eac69: "по каждой оси" is the dative of the glossary word "ось".
- `site/content` d1a9635b310bc524: "перемещений осей вращения" uses the genitive plural of the glossary word "ось вращения".
- `site/content` 7738f2fb9e8c6eaf: "этой оси вращения" is the genitive of the glossary word "ось вращения".
- `site/content` fda4ce7d8fff8c8b: "без оси C" is the genitive of the glossary word "ось".
- `site/content` d0ab420c2ab0b901: "на поворачивающейся оси A" is the prepositional case of the glossary word "ось".
- `site/content` b1aca6401410874a: "при оси вращения" is the prepositional case of the glossary word "ось вращения".
- `site/content` f7ec273446bd0e96: "углы вращательных пар" uses the genitive plural of the glossary word "вращательная пара", the correct revolute joint sense.
- `site/content` 0fbfb73e1d8b398b: "параметр ⟦1⟧ оси вращения" uses the genitive of the glossary word "ось вращения".
- `site/content` 7bea6a60999a5114: "линии оси вращения" and "двух осей вращения" are inflections of the glossary word "ось вращения".
- `site/content` 3ba37109c5c19716: Already uses the glossary term, inflected: 'осевой линии оси вращения' (genitive of 'ось вращения').
- `site/content` 0ea6b84be867bef9: Already uses the glossary term, inflected: 'линию оси вращения' (genitive of 'ось вращения').
- `site/content` 2c33576908627e14: Already uses the glossary term, inflected: 'к оси вращения' (dative of 'ось вращения').
- `site/content` 1832bfbded076f14: Already uses the glossary term, inflected: 'монтажной поверхности оси вращения' (genitive of 'ось вращения').
- `site/content` dc59ff3b26603fb8: Already uses the glossary term, inflected and with an adjective: 'без наклонной оси вращения' (genitive of 'ось вращения').
- `site/content` 84852c1c36e7be81: Already uses the glossary term, inflected: 'Угол оси вращения' (genitive of 'ось вращения').
- `site/content` 774b08c85a47d757: Already uses the glossary term, inflected: 'на оси вращения' (prepositional of 'ось вращения'); the other uses are operation names that stay in English.
- `site/content` cba8d54340cce746: Already uses the glossary term, inflected: 'скорость оси вращения' (genitive of 'ось вращения').
- `site/content` 7dfbdcf9778363dd: 'allowance' here is the deviation that the gouge check permits, reduced by the excess mesh error, not material left on a surface; 'припуск' would be wrong, 'допустимое отклонение' is right. (other sense: allowance)
- `site/content` 443466099c73d76d: Already uses both glossary terms, inflected: 'на оси вращения' for rotary, and 'вплоть до оси' and 'до оси' for axis.
- `site/content` ac6d23b9b034e7d0: Already uses the glossary term, inflected: 'два оборота оси вращения' (genitive of 'ось вращения').
- `site/content` 3a7e4e6ed4261a7a: Already uses the glossary term, inflected: 'вектора ⟦1⟧ оси вращения' (genitive of 'ось вращения').
- `site/content` 71f76d16046ada99: The text already uses the glossary word: "вдоль оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` 93dc0a3245e76c29: The text already uses the glossary word twice: "по длине оси" and "вдоль оси" are the genitive of "ось"; the checker missed the inflection.
- `site/content` 0f85c6ccae42480b: The text already uses the glossary word: "вдоль оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` ff38692d4ff530d3: "pattern" here is a decorative design engraved on a cylinder ("узор"), not copies of a feature in a row or circle; "шаблон" would be wrong. (other sense: pattern)
- `site/content` 62d13a39f2f37367: The text already uses the glossary word: "оси вращения" is the plural of "ось вращения"; the checker missed the inflection.
- `site/content` 3563a144edf01e0b: Already uses the glossary word: "осей вращения" is the genitive plural of "ось вращения".
- `site/content` 3cebcf0cc2fee6b9: This is face milling of a block on a milling page; "подрезка торца" is the turning operation, so "торцевое фрезерование" is the correct term. (other sense: facing)
- `site/content` 3d0eaece08e7ebad: Already uses both glossary words: "оси инструмента" and "оси" are inflections of "ось инструмента" and "ось".
- `site/content` 403ddce7fb09f10e: Here "rotary" is the physical device that the block is clamped on; "ось вращения" names an axis, which cannot hold a block, so "поворотный стол" is correct. (other sense: rotary)
- `site/content` dd92410f91d7e322: Already uses the glossary word: "осей" is the genitive plural of "ось".
- `site/content` dd1ee5390d786c83: Already uses the glossary word: "оси вращения" is the genitive singular of "ось вращения".
- `site/content` fe79f836fa03ddbc: Already uses the glossary word: "осей вращения" is the genitive plural of "ось вращения".
- `site/content` 5219e3c6cc9315ce: Already uses the glossary word: "вращательных пар" is the genitive plural of "вращательная пара", the right sense for the A and B revolute joints.
- `site/content` 413aa0151f1c018f: Already uses both glossary words: "вращательных пар" and "осей вращения" are genitive plurals of "вращательная пара" and "ось вращения".
- `site/content` 6d279a86c6c5e5e4: Already uses the glossary word: "оси вращения" and "осей вращения" are inflections of "ось вращения".
- `site/content` 8e3704920edbd0d0: Already uses the glossary word: "оси вращения" is the genitive singular of "ось вращения"; the checker missed the inflection.
- `site/content` 78f168bd4d0d17b9: Already uses the glossary word: "зажима и разжима оси вращения" has the genitive singular of "ось вращения"; the checker missed the inflection.
- `site/content` f548c46639dcf723: Already uses the glossary word: "движение осей вращения" has the genitive plural of "ось вращения"; the checker missed the inflection.
- `site/content` 4b68ba432bf73d51: Already uses the glossary word: "зажима и разжима оси вращения" has the genitive singular of "ось вращения"; the checker missed the inflection.
- `site/content` 106c18984a5e73ac: Already uses the glossary word: "оси" is the genitive singular of "ось" (вокруг оси вращения); the checker missed the inflection.
- `site/content` 2df73872f5279209: Already uses the glossary word: "оси" is the genitive singular of "ось" (вдоль подобранной оси); the checker missed the inflection.
- `site/content` a7fc9215657f2e9a: Already uses the glossary word: "оси" is the genitive singular of "ось" (вдоль оси); the checker missed the inflection.
- `site/content` 7d87df8b8dc4158f: Already uses the glossary word twice: "оси" is the genitive singular of "ось" (вокруг оси вращения, вокруг этой оси); the checker missed the inflection.
- `site/content` 4b9ef038ae6199a5: Already uses the glossary term: "оси вращения" is the genitive singular of "ось вращения" (в положениях оси вращения); the checker missed the inflection.
- `site/content` aa344b150a19814d: Already uses the glossary word: "оси" is the genitive singular of "ось" (вдоль его подобранной оси); the checker missed the inflection.
- `site/content` 71e24c46aabb5f14: "вокруг оси прутка" already uses the glossary word: "оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` e82081882628cefc: "вокруг оси вращения" already uses the glossary word: "оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` 38d2d90d68e10b83: "на своей оси", "вокруг оси прутка" and "вокруг своей оси" already use the glossary word: "оси" is an inflection of "ось"; the checker missed it.
- `site/content` 8dd9a5b914592d0e: "вдоль подобранной оси" already uses the glossary word: "оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` ab1f143fae8f2445: "вдоль оси" already uses the glossary word: "оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` 30a9eac70e99ceb1: "rotary" is already translated with the glossary word in the genitive/prepositional: "по оси вращения", "шов развёртки по оси вращения" (inflection of "ось вращения"); the checker missed it.
- `site/content` a52f8daf69e44973: "axis" is already translated with the glossary word in the genitive: "относительно оси" (inflection of "ось"); the checker missed it.
- `site/content` a995d19a5102be60: "axis" is already translated with the glossary word in the genitive: "вокруг оси вращения" (inflection of "ось"); the checker missed it.
- `site/content` af51598d694ffbdf: "axis" is already translated with the glossary word: "вокруг оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` 182b906ba9d847b7: 'ramps across the band surface' is a gradual sideways shift of one stepover per lap, not a sloped entry to depth; 'врезание под углом' would wrongly say that the tool plunges into the material. (other sense: ramp)
- `site/content` e75477ffb53b3055: The text already uses the glossary term, inflected: 'на непрерывной оси вращения' (prepositional of 'ось вращения').
- `site/content` 168fff8671a3b8b1: 'axis' is already 'по оси' (dative of 'ось'), twice; 'rotary' occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English. (other sense: rotary)
- `site/content` 740ed85cd7160d98: The text already uses the glossary word, inflected: 'вдоль оси' (genitive of 'ось').
- `site/content` 80396506b33abb27: The text already uses the glossary word, inflected: 'вдоль оси' (genitive of 'ось').
- `site/content` 7e98847482455ec9: The text already uses the glossary word, inflected: 'по оси' and 'вдоль оси' (forms of 'ось').
- `site/content` cc140053f71804bd: 'datum face' is already 'базовую грань': 'базовый' is the adjective of the glossary word 'база' and the normal shop term for a datum face.
- `site/content` d1636c55e8d1231b: The text already uses the glossary word, inflected: 'вдоль оси' (genitive of 'ось'), twice.
- `site/content` 5fd1154a7d56a22e: Already uses the glossary term for "rotary": "при неподвижной оси вращения" is the genitive of "ось вращения"; the checker missed the inflection.
- `site/content` 61f35e43254ed8c4: Already uses the glossary term for "axis": "от оси" is the genitive of "ось"; the checker missed the inflection.
- `site/content` 20d7a83c4e9b5baf: Already uses the glossary term for "rotary": "ходом оси вращения" is the genitive of "ось вращения"; the checker missed the inflection.
- `site/content` ca14209dbaf22506: Already uses the glossary word: "осей" is the genitive plural of "ось".
- `site/content` 70bcc2b32083d5ad: Already uses the glossary word: "осями вращения" is the instrumental plural of "ось вращения".
- `site/content` 0d11a70f37a4c3f7: "Joint positions" are the machine axis positions that the post solves and writes in G93, not an assembly or weld joint; "соединение" would be wrong, and "положения осей станка" says it correctly. (other sense: joint)
- `site/content` bc8c1491c7791cb8: Already uses the glossary word: "осей вращения" is the genitive plural of "ось вращения".
- `site/content` 9bcdafae32b08022: Already uses both glossary words: "вращательных пар" is the genitive plural of "вращательная пара", and "осей вращения" is the genitive plural of "ось вращения".
- `site/content` e199c01b4cdd3eec: "Probe" names the probing operation next to Drill and Bore, not the sensor; "Измерение щупом" names that action, and "измерительный щуп" would name the device. (other sense: probe)
- `site/content` 0c359ef074ba9030: Already uses the glossary word: "базы" and "баз" are plural forms of "база".
- `site/content` f4e8602091184984: The text already uses the glossary term in the genitive: 'вдоль оси инструмента' is an inflection of 'ось инструмента' that the checker missed.
- `site/content` 4ebb8076181e1867: The text already uses the glossary word: 'на дне' is the prepositional case of 'дно', which the checker missed.
- `site/content` 1545a530931d1f3c: 'Zero' is the numeric value 0 of the Floor stock field, not a reference point; 'нулевая точка' would wrongly mean a work zero. (other sense: zero)
- `site/content` f889a7577997e5cb: 'Zero' is the numeric value 0 of the allowance, not a reference point; 'нулевая точка' would wrongly mean a work zero. (other sense: zero)
- `site/content` 7d6d5495ea1cf367: This is face milling across the stock top; 'подрезка торца' is the turning term for facing on a lathe, so 'торцевое фрезерование' is correct. (other sense: facing)
- `site/content` 9c6ffc8dc0b0c80a: This is face milling in parallel rows; 'подрезка торца' is the turning term for facing on a lathe, so 'торцевое фрезерование' is correct. (other sense: facing)
- `site/content` 57757270fec7258c: This is a 2D milling page: facing here is face milling (торцевое фрезерование); the glossary's 'подрезка торца' is the lathe operation of facing an end with a turning tool, so it would be wrong here. (other sense: facing)
- `site/content` 6ba8994850fe548f: The refusals belong to the 2D milling face operation (stepover, stepdown, Cut Z): facing is face milling (торцевое фрезерование); the glossary's 'подрезка торца' is the lathe operation, so it would be wrong here. (other sense: facing)
- `site/content` c65bfb27ff80baa9: The text already uses the glossary word: 'на стенке и дне' has 'дне', the prepositional case of 'дно'; the checker missed the inflection.
- `site/content` 66da2ca559e9c792: "the cut" and "cut depth" here mean the full depth from Top Z to Bottom Z, which may take several depth passes; "проход" is one pass and would give a wrong, smaller limit for the tab height. (other sense: cut)
- `site/content` a7a226cffd7bb61a: "is cut from inside" is the verb (to machine), not the noun for one pass; "обрабатывается изнутри" says it correctly. (other sense: cut)
- `site/content` 0cabc366e99e122f: Already uses the glossary word: "На дне" is the prepositional case of "дно"; the checker missed the inflection.
- `site/content` 6d2ee1ad4f22751d: Already uses the glossary word: "грань дна" has the genitive case of "дно"; the checker missed the inflection.
- `site/content` 9a5f48341df5dbda: Already uses the glossary word: "по дну" (twice) is the dative case of "дно"; the checker missed the inflection.
- `site/content` 7bd7fed5b17f82fb: 'Pocket' occurs only in the operation name 2D Pocket, which stays in English. (other sense: pocket)
- `site/content` a8e839f2453d2fba: 'cut' is only a verb here (the region Generate will cut, containment that cuts from air), translated as обрабатывать and резать; the noun проход does not fit. (other sense: cut)
- `site/content` 6a1e2882052e2b99: 'tool' occurs only in the app option name Entered tool, which stays in English. (other sense: tool)
- `site/content` d7fb576ccdd97105: 'cut' is only a verb here (a pocket is cut past its edge, a notch is cut), translated as обрабатывается; the noun проход does not fit. (other sense: cut)
- `site/content` acde5e0476a46f08: "floor" is already translated with the glossary word: "от дна" is the genitive singular of "дно"; the checker missed the inflection.
- `site/content` 17407a5cdc3dcf4c: "дна" is the genitive singular of the glossary word "дно"; the checker missed the inflection.
- `site/content` 655ed7ec17bf9cc2: "floor" is already translated with the glossary word: "конец дна" has "дна", the genitive singular of "дно"; the checker missed the inflection.
- `site/content` 65d53ace7fb240f6: "floor" is already translated with the glossary word each time: "дне" (prepositional) and "дна" (genitive) are inflections of "дно"; the checker missed them.
- `site/content` f4d45a364f2af54d: The text already uses the glossary word: "дну" is the dative singular of "дно", in the correct sense (flat bottom of a pocket); the checker missed the inflection.
- `site/content` 7ac2780302120005: The text already uses the glossary word: "на оси" is the prepositional singular of "ось" (axis-touch); the checker missed the inflection.
- `site/content` c593038ff0924f3c: The text already uses the glossary word дно for floor in inflected forms (до дна, на дне, по дну, ниже дна); the checker missed them.
- `site/content` af17fdcf1866cf0c: The text already uses the glossary word: 'по дну' is the dative of 'дно' (first floor circle); the checker missed the inflection.
- `site/content` fd7933ddaaad1f07: The text already uses the glossary word: 'на оси' and 'от оси' are inflections of 'ось'; the checker missed them.
- `site/content` f16e317af7bcbf3c: Clearance Z is the name of a Z height setting that the link climbs to, so 'безопасная высота' is right; 'безопасное расстояние' means a gap or distance and would be the wrong sense here. (other sense: clearance)
- `site/content` b4894a2e1d5c142a: The text already uses the glossary word: "от оси повторного начала" has "оси", the genitive of "ось", for "of the restart axis"; the checker missed the inflection.
- `site/content` 72c6b157eb5d8a7c: The text already uses the glossary term: "вдоль оси инструмента" is the genitive of "ось инструмента" for "along the tool axis"; the checker missed the inflection.
- `site/content` b30797e86b554c70: "Pocket" occurs only in the operation name "3D Pocket", which stays in English as an app name; the segment does not mention a pocket as a recess. (other sense: pocket)
- `site/content` f85df33819f96696: The text already uses the glossary word ось in correct inflections: "вдоль одной оси, обеих осей"; the checker missed them.
- `site/content` 615710fcae0dfe08: The text already uses the glossary word дно in the correct genitive: "не нашла ... дна, плоского в пределах допуска"; the checker missed it.
- `site/content` f84a38ce5e6514a0: "cut" is a verb here (the control cannot cut different upper and lower profiles), correctly translated as "вырезать"; the glossary noun "проход" (one pass) does not fit. (other sense: cut)
- `site/content` 274195dc5a3db251: The text already uses the glossary word: "фактическую базу (рабочий ноль)" has "базу", the accusative of "база", which the checker missed; the parenthesis makes clear that the work zero is meant.
- `site/content` 37e2a3f938d702a5: The text already uses the glossary word: "осей" in "ни по одной из этих осей" is the genitive plural of "ось"; the checker missed the inflection.
- `site/content` a3c48a342442abc3: floor is already translated with the glossary word: "дне" is the prepositional case of "дно"; the checker missed the inflection.
- `site/content` e607200b916796cb: datum is already translated with the glossary word: "базы" and "базу" are inflections of "база"; the checker missed them.
- `site/content` abf60c26970470a5: floor is already translated with the glossary word: "на дне прожига" has the prepositional case of "дно"; the checker missed the inflection.
- `site/content` 7e20ec005ee97d2d: floor is already translated with the glossary word: "от дна" has the genitive of "дно"; the checker missed the inflection.
- `site/content` 121de8cacbc7c6b0: floor is already translated with the glossary word: "проверкам дна" has the genitive of "дно"; the checker missed the inflection.
- `site/content` d791476ba5ae901b: axis is already translated with the glossary word: "по одной оси" has the dative of "ось"; the checker missed the inflection.
- `site/content` d344f7cab09d5c8c: Already uses the glossary word: "дна" is the genitive singular of "дно" (floor).
- `site/content` c9a1f6b7b1e19ad8: Already uses both glossary words: "дна" is the genitive of "дно" (floor), "базу" is the accusative of "база" (datum).
- `site/content` 38be9e9b51dd2b43: Already uses the glossary word: "оси" in "вдоль одной оси" is the genitive singular of "ось" (axis).
- `site/content` 78567176cf274d26: The whole segment is a quoted message that the program prints, so it stays in English; the quote is not closed in this segment, so a Russian gloss would land inside the message. The terms have their normal sense.
- `site/content` 80521adc53e4c5c7: The text already uses the glossary word: "щуп касается вдоль оси" has "оси", the genitive singular of "ось", which the checker missed.
- `site/content` cca35acc2f3c0ce4: Already uses the glossary word: "по каждой найденной оси" has "оси", the dative singular of "ось"; the checker missed the inflection.
- `site/content` 92f04de05b7c8275: Already uses the glossary word twice: "вокруг своей оси" and "от оси токарной обработки" have "оси", the genitive singular of "ось"; the checker missed the inflection.
- `site/content` c91c6ec75f1ffbf2: Already uses the glossary word: "оси" (dative of "ось") in "перпендикулярно оси"; the checker missed the inflection.
- `site/content` e8231c48e2f66858: Already uses the glossary word: "оси" (genitive of "ось") in "общей оси вращения", and the compound "внеосевым" for off-axis; the checker missed the inflection.
- `site/content` f53a6fa6f4efb6de: Already uses the glossary word: "дне" (prepositional of "дно") in "на стенках и дне"; the checker missed the inflection.
- `site/content` 95e6656b0b940292: Already uses the glossary word: "дна" (genitive of "дно") in "до готового дна канавки"; the checker missed the inflection.
- `site/content` 96efb1dfdaf2e827: axis: the text already uses the glossary word ось, inflected as 'на оси' (twice); the checker missed the inflection.
- `site/content` 8bdcac1df6d62e71: axis: the text already uses the glossary word ось, inflected as 'до оси'; the checker missed the inflection.
- `site/content` fd4ed86e9b255094: axis: the text already uses the glossary word ось, inflected as 'на оси'; the checker missed the inflection.
- `site/content` c66c95d7cfbb422f: axis and floor: the text already uses both glossary words, ось as 'на оси' and 'от оси', дно as 'до дна отверстия'; the checker missed the inflections.
- `site/content` d818f5b115b9e2f9: The text already uses the glossary word: "по оси C" has "оси", an inflected form of "ось", for "on a C axis"; "Multitasking 5-axis" is a machine name and stays in English.
- `site/content` afffd6258e72640e: The text already uses the glossary term: "вдоль оси инструмента" is the genitive of "ось инструмента" for "along the tool axis".
- `site/content` 3030189e569228b2: The text already uses the glossary term: "оси вращения" is the accusative plural of "ось вращения"; the checker missed the inflection.
- `site/content` 36168f0b2f3cf2c8: The text already uses the glossary term: "по оси инструмента" is the dative of "ось инструмента"; the checker missed the inflection.
- `site/content` c4ca0036c56756e1: datum: here it is the work datum, the work zero that the blocks are written from, so "нуль детали" is right and "база" would read as a reference surface on the part. post: here it is the verb "posts" (the pass outputs the section), not the post-processor, so "выводит" is right. (other sense: datum, post)
- `site/content` d19402fb9ee4d5e9: The text already uses the glossary term: "осей вращения" is the genitive plural of "ось вращения"; the checker missed the inflection.
- `site/content` fe0b3321e596a639: The text already uses the glossary term: "оси" in "для каждой измеряемой оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` fa8f220929606851: The text already uses the glossary term: "осей вращения" is the genitive plural of "ось вращения"; the checker missed the inflection.
- `site/content` 45f342a3558d691b: Already uses the glossary word: "оси" in "буква оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` fb99e07c77c4ff6b: Already uses the glossary word: "оси вращения" in "по оси вращения станка" is the dative singular of "ось вращения"; the checker missed the inflection.
- `site/content` 27e9479d90413f4d: Already uses the glossary word twice: "осей" (genitive plural) and "оси" (genitive singular) of "ось"; the checker missed the inflections.
- `site/content` 2786b537ee1d88f6: "path" here is a file system path ("fresh paths for each run", "a program that was already at that path"), not a toolpath; "путь" is correct and "траектория" would be wrong. (other sense: path)
- `site/content` 0a21e171af4ab2fa: "на дне" is the prepositional case of the glossary word "дно"; the checker missed the inflection.
- `site/content` 2adb86149f35a42d: peck: here it is the depth step of a chip-break tapping cycle; the glossary word 'прерывистое сверление' means peck drilling, which is a wrong cycle for a tap. 'шаг по глубине' is correct. (other sense: peck)
- `site/content` 23e032b79f19a45d: peck: here it is the depth step of a tap in a chip-break tapping cycle; the glossary word 'прерывистое сверление' means peck drilling and would be wrong for a tap. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: peck: the peck depth here is the depth of one tapping step (fix for the chip-break tap refusal); the glossary word 'прерывистое сверление' means peck drilling and would name the wrong cycle. (other sense: peck)
- `site/content` c494ddb96f51b0ae: facing: this is the milling operation Face; the glossary word 'подрезка торца' is the turning term for facing on a lathe. 'торцевое фрезерование' is the correct milling term. (other sense: facing)
- `site/content` 4bbc9bf2a18f2876: axis: the text already uses the glossary word 'ось' in the genitive ('вдоль оси втулки'); the checker missed the inflection.
- `site/content` d440b64c08abcd5c: axis: the text already uses the glossary word 'ось' in the genitive ('вдоль оси', 'поперёк оси'); the checker missed the inflection.
- `site/content` 98a87bc4de1d7350: axis: the text already uses the glossary word 'ось' in the genitive ('вдоль оси корневой составной части'); the checker missed the inflection.
- `site/content` 96851b95f1cc5800: facing: here it is milling the top of the stock down (Heights tab, clearance plane); "подрезка торца" is the turning term for facing the end of a part on a lathe, so "фрезерование верхней плоскости" is the correct sense (other sense: facing)
- `site/content` 2e56509d1f955622: The text already uses the glossary word: "оси" is the genitive singular of "ось" ("за конец оси"); the checker missed the inflection.
- `site/content` 911364b45dc1a643: Already uses the glossary term: "Оси вращения" is the nominative plural of "ось вращения"; the checker missed the inflection.
- `site/content` e46baf2ce6b85c7e: Already uses the glossary term: "осей вращения" is the genitive plural of "ось вращения"; the checker missed the inflection.
- `site/content` f6ec5c8b6d1d9737: Already uses both glossary terms: "оси вращения" is the genitive singular of "ось вращения" and contains "оси", the genitive of "ось"; the checker missed the inflection.
- `site/content` 4a988766ca1a88d1: The text already uses the glossary term for "rotary" in correct inflection: "на оси вращения" and "центра поворота оси вращения" (ось вращения); the checker missed the inflected forms.
- `site/content` ad49b7854b9a0d82: "Stock" occurs only in "the Stock page", the name of an app page, which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` 819b3de316c246da: "Stock" occurs only as the name of the app page ("on the Stock page"); page names stay in English, and the segment does not mention the raw block itself. (other sense: stock)
- `site/content` 057591e15a74298f: "выровненный по осям" already uses "осям", the dative plural of the glossary word "ось"; the checker missed the inflection.
- `site/content` 8813feb612becd0e: "ход осей" already uses "осей", the genitive plural of the glossary word "ось"; the checker missed the inflection.
- `site/content` 0f9aeae3aab19404: The text already uses the glossary word: "оси" in "для выбора вершины или оси" is the genitive singular of "ось"; the checker missed the inflection.
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool (режущая часть), not a workpiece; "деталь" would be the wrong sense. (other sense: part)
- `site/content` cb56936ecb42a1f2: The text already uses the glossary word: "вдоль оси втулки" (along the sleeve's axis) has "оси", the genitive singular of "ось", which the checker missed.
- `site/content` 7fe68f312a9c0328: The text already uses the glossary word: "базу" is the accusative singular of "база" (datum); the checker missed the inflection.
- `site/content` ba804eca63f168f2: The text already uses the glossary word: "оси" (twice) is an inflected singular form of "ось" (axis); the checker missed the inflection.
- `site/content` 34f8e4167c66afed: The text already uses the glossary word: "по оси C" and "скорость оси C" are inflections (оси) of "ось" that the checker missed.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 579 uses, 459 ok, 120 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8310 uses, 7005 ok, 1285 other sense, 20 violations.

Before the merge of main on 2026-12-24 the check counted 9 and 188 violations. Main's list of Russian inflections
(`tools/docs-i18n/inflect.py`) now accepts the forms that it had missed.

## Time and tokens (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 430 | 3368366 | 3627766 | 1050538 | 24.34 | 97 |
| glossary | 85 | 340 | 540399 | 1189506 | 45720 | 5.48 | 10 |
| read1 | 102 | 408 | 2412692 | 3071478 | 166051 | 23.24 | 27 |
| read2 | 102 | 410 | 2338396 | 3077145 | 122133 | 21.77 | 23 |
| retry | 13 | 52 | 119057 | 216773 | 17386 | 0.67 | 2 |

Wall time: 2026-12-23 09:54 PST to 2026-12-23 10:53 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-24)

CamCraft's pages changed between `8384d13d6b` and `41717ed7a4`. The run translated the 107 segments that were new or changed, with
steps 1 to 5 above. No older segment was changed or removed, so the reads and corrections above still hold for them. The
third read came a day later: see "Read 3 of the second run".

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | see below | 0 / 0 |
| site/content | 106 | 106 | 0 | 0 / 4 (4) | 0 / 1 (1) | see below | 2 / 6 |

### Corrections after the reviews (2026-12-25)

The two reviews of `3bedc13c` found that the run had lost some of the decisions above, because its translator did not get them. 21 of
the 107 segments changed. No more readers read them; the tool's text checks were run on each, then `build` and `check`.
`scripts/site/test_docs_ru_words.py` now looks for the first six points in the whole memory.

- **A, a blocked post as a delay**, in the seat check of a vise (`63a840fc`, `2aa76d08`): *задерживается*, now *блокируется* and
  *блокирует вывод*.
- **Lead and plunge** (`c80328a3`): a lead is *подвод* and *отвод* again.
- **Clearance height and plane** (`0954e768`, `23b285a1`): *безопасная высота*, *безопасная плоскость*, declared as another sense.
- **Flat clearing** (`a428e6e7`) has its name, so the reader can tell which option refuses.
- **Flute length** (`a2b06200`): a plunge deeper than the flute is deeper than the *режущая часть*, not than grooves. Found while
  the new segments were compared with the decisions above.
- **Drafted** (`da8d25cb`) is *предварительная версия*, as in the other new segments.
- **One name for a tool, in the new segments:** a bull-nose tool is *фреза с радиусом при вершине* (`03dc75ef`, `c2c8f0eb`,
  `fa5dcdbb`, `c1756c39`, `0a710215`, `438c8717`, `23b285a1`, `d9cfbf6b`, `dc47ec08`), a ball-nose tool *сферическая фреза*
  (`d9cfbf6b`, `f9e704d4`, `aabcdda6`, `f7b81659`). Older segments varied: see
  "Uneven words in older segments".
- **Wording:** an addition that is not in the English (`20c8bb39`), a number in words (`23b285a1`), an awkward refusal (`9a69fea1`).

### Read 3 of the second run (2026-12-25)

The same script and the same words as in Read 3 above, at `41717ed7a4`. It lists 3917 of the 5296 segments with words. 3649 of
them still have the exact text that Read 3 and Read 4 above left, so they were **not read again**. The other 268 had no fresh
reader after their last change: 87 segments of the second run, and 181 that the corrections of 2026-12-24 changed.

Five Claude Opus readers with no part in the earlier steps read these 268, in parts of about 54, with the rules and a list of 20
returning errors. They were subagents of one session: `claude -p` was not permitted in it. The script found no segment missing
in their logs, and each Russian word that they quoted is in the text. No faults were planted this time.

| Read 3 of the second run (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 0 | 2 | 2 |
| Two words for one thing, open from the reviews | 0 | 3 | 3 |

- **B:** "It has no tab bar" (`67f40105`) had a pronoun that does not fit *окно просмотра*, left from the word before it. A search
  for the same fault in the other viewport segments found none.
- **B:** a finished wall (`5dcf3eaf`) was *чистовая*, the word for a finishing pass; now *готовая*. A review had named it too.
- **From the reviews:** Lateral shift is *боковое смещение* in `3d7de395` too, and a tangential lead is *касательный* in `aabcdda6`
  and `4a8f1ab4`.

There is no class A, so there was no fourth read. No segment is refused or open. **Not read a third time:** 61 changed or new
segments, and 1318 older ones, that the script did not list.

### Uneven words in older segments (2026-12-25)

CamCraftLabs#1315 named older segments whose words differ from the decisions above. 18 segments changed, by one Claude Opus agent; no
more readers read them. The tool's text checks were run on each, then `build` and `check`.

- **Bull-nose tool**, 14 segments: *фреза с радиусом при вершине*, now in the whole guide. It was also *тороидальная* (`78c2a113`,
  `a4f837a4`, `e4c4891e`), *со скруглёнными углами* or *кромками* (`197b4188`, `c93301a1`, `da2ebc93`, `6ee6e052`), *с угловым радиусом*
  (`0e766251`, `a307acfc`, `0b9543c8`, `1c7d3811`, `16b775f5`) and *с радиусом на торце* (`d5a3c854`, `15ba5c84`).
- **Drafted**, 3 segments (`414e63b7`, `5733c83b`, `b0be3e9a`): *предварительная версия*.
- **Flute length**, 1 segment (`7563b94f`): a contour deeper than the flute length is deeper than the *режущая часть*, not than grooves.

**For the native reader**, as cards in `data/glossary/questions/ru.md`: gauge length, flute length and ball-nose still have two or three
words each, and no source that we read settles them. Bull-nose is a card too, because a model chose its word.

### Glossary flags kept, with the reason

- `site/content` 03dc75ef96c37646: "pattern" here is an operation repeated in a row or circle; the Russian CAD/CAM term is "массив", while the glossary word "шаблон" means a template and would read as a posted template file, so it has the wrong technical sense. (other sense: pattern)
- `site/content` 0260eb3d1051be87: "path" here is the file path whose extension selects the format ("расширению в пути"), not the toolpath of an operation, so "траектория" would be wrong. (other sense: path)
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` c1756c39ece1e257: "Contour" occurs only in the operation name Rotary Contour inside a printed message, which stays in English. (other sense: contour)
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name Rotary Flow inside a printed message, which stays in English. (other sense: rotary)
- `site/content` 976b1d14ad728596: "Rotary" occurs only in the operation name Rotary Flow (link text), which stays in English. (other sense: rotary)
- `site/content` c80328a3ffa4bcc4: **lead-in**, for the same reason as the 15 segments above.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 581 uses, 461 ok, 120 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8514 uses, 7185 ok, 1308 other sense, 21 violations.

### Time and tokens (without the corrections)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 175195 | 168554 | 39544 | 1.11 | 4 |
| glossary | 2 | 8 | 21740 | 33990 | 4058 | 0.26 | 1 |
| read1 | 6 | 24 | 126741 | 150283 | 8144 | 1.21 | 1 |
| read2 | 6 | 24 | 115955 | 158999 | 5881 | 1.08 | 1 |
| retry | 1 | 4 | 9622 | 16978 | 1484 | 0.06 | 0 |

Wall time: 2026-12-24 13:14 PST to 2026-12-24 13:18 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-28)

CamCraft's pages changed between `41717ed7a4` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 106 segments that were
new or changed (105 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 16 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 106 segments | 0 / 1 / 5 / 0 |
| 3, 16 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `8da6dce8`: The choice was remembered "until the next start"; English says it is kept for the next start.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 581 uses, 461 ok, 120 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8564 uses, 7227 ok, 1318 other sense, 19 violations.
- Violations in the segments of this run: 0.

Open for a native reader: Facets are *грани* and *треугольники*; the stock block is *брусок* and *блок*.

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/ru.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ru.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed word order "те же `G03` кадры" -> "те же кадры `G03`".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 586 uses, 465 ok, 121 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
