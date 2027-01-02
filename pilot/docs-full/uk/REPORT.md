<!-- provenance: report of the full docs translation run (xlate-uk-job); made by the driver, our own text. -->
# CamCraft docs in Ukrainian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`. The first run (2026-12-23) had `8384d13d6b`;
  see "Update to `c39e07785e`". The steps, the numbers and reads 1 to 4 below are of the first run.
- Memory: `pilot/docs-full/memory/uk` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/uk/user-guide` and `pilot/docs-full/uk/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 11 class A in 5113 warning segments, 0.22 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 4 / 5 (8) | 3 / 2 (5) | 1 / 0 (1) | 0 / 11 |
| site/content | 4726 | 4726 | 0 | 37 / 75 (112) | 8 / 20 (28) | 7 / 10 (17) | 1 / 151 |

The first version of this table had 4697 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English, so no segment was open before read 3.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers (`claude -p`) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a prohibition or a refusal; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side (`climb`,
  `conventional`, `left`, `right`, `inside`, `outside`, `above`, `below`); a sign; a limit; a clamp, a jaw, a spindle, a
  rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3419 of the 5227 segments with words
  (284 of `docs/user-guide`, 3135 of `site/content`), in 43 parts of about 80, one reader for each part. Each reader had
  `rules.md` and a list of returning errors (from the reports of the other languages, and usual mix-ups of shop terms), and had to name the critical words of every
  segment; a script checked that no segment was left out.
- **Test of the reader:** 24 faults (a lost "не", before/after, above/below, only/also, never/always, must/can and so on)
  were put by a script into a copy of 3 parts in which the readers had found nothing. The readers found 23 of 24 and named
  nothing else. Missed: "work on one issue" as "work under one issue". These faults are plainer than some real ones.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 8 | 10 | 18 |
| Same faults in other segments, and two more faults found by the search | 16 | 8 | 24 |
| Read 4 | 1 | 2 | 3 |
| Same fault as one of read 4 in another segment | 0 | 1 | 1 |

Each correction was compared with the English before it was applied; three got other words than the reader proposed. All
went through `plan` and `apply`; none was refused by the checks. A repeat has the class that the reader gave to the fault.

- **A, overrides:** "a low feed and rapid override" was "a low correction", which can mean nearly full speed. Now the
  override controls are set to a low percentage. 4 segments, and 1 from the search.
- **A, dry run:** `пробний прогін` is a trial run and can be a test cut. Now `холостий прогін`, as on the install page.
  1 segment, and 10 from the search, with the row of the guide's glossary page.
- **A, clearance as a height:** the setting "25 above the stock top" was `безпечна відстань`, a distance. Now
  `безпечна висота`. The readers gave it A once and B once; 4 more from the search.
- **A, "holds the post":** `затримує` reads as a delay. Now `блокує`. 1 segment, and 1 from the search.
- **A, the work origin** at the top centre of the stock could be read as the top of the part. 1 segment.
- **B:** three additions that the English does not have ("silently", "no axis on it tilts", "at any stepover"); a chuck jaw
  as a vise jaw; a left-hand cutter as a mill only; a stringy material as a fibrous one; the peck of a tap as a threading
  step; STEP facets as faces; a machine-part collision narrowed to parts of the machine against each other. From the
  search: "captured" punches as seized (now held), and the wire condition as a circumstance (now `режим`).
- **The page error of `docs/user-guide`** (a reference to "Group captured punches" that did not give the translated heading)
  is closed by the new heading.

## Read 4

The readers named 8 of class A. With the same faults in other segments there are more than 10, so new readers read 1440
segments again: the segments of the read 3 list on the 18 pages with a class A fault or a repeat of one, and all segments
that read 3 had changed. They found 1 of class A (an extension of one radius "brings the tool completely beyond" the stock
edge; the English says only that it clears the edge) and 2 of class B (the clearance that limits a microlift; a "step
budget", which is the STEP facet budget, as a number of steps). All 3 were applied, and the last one also in a second segment.

One more reader read these 3 new texts without the page around them and wanted two of them changed: `зазор` (a gap) for the
clearance of the microlift, and "a budget of steps". Not taken: the same page says that a microlift above clearance is
refused, so it is a height, and `migrating` and `troubleshooting` name the limit "STEP facet budget".

Not read a third time: the 1808 segments that the script did not list. This is not a native review.

**For the native reader:** `площина безпечної відстані` (clearance plane) and `висота безпечної відстані` (clearance height)
stay beside `безпечна висота`. The meaning is right, the words are not uniform.

## Update to `c39e07785e`

On 2026-12-25 the pages were brought from `8384d13d6b` to `c39e07785e`. `plan` gave 164 new or changed segments: 2 of
`docs/user-guide` and 162 of `site/content`. All 164 are accepted, none was refused, and no segment is open.

- **Draft:** one Claude Opus agent wrote all 164, with the rules, the glossary rows, the old translation of a changed
  segment and the wording that the memory has after read 4. (The first run had Sonnet drafts.)
- **Meaning read, first try:** three fresh Opus readers read all 164 segments and named nothing. They were fast, and the
  drafter then found two small additions of its own that they had passed (class B, both on `workholding`). So this read
  does not count as evidence. The two were removed, and three wordings were made plainer.
- **Meaning read, repeated:** four fresh Opus readers read all 164 again and had to name, for each segment, the critical
  English words and the Ukrainian words that carry them. A script had put 15 faults (a lost "not", before/after, a
  side, a sign, a limit, only/also) into 14 of the segments; a fourth reader had the unchanged text of those. The
  readers found 15 of 15 and named nothing else: 0 of class A, 0 of class B. These faults are plainer than some real ones.
- **Not run:** reads 3 and 4 were not repeated for the segments that did not change.
- The readers of this update were subagents of one Claude Code session, not `claude -p` calls.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: Already uses the glossary words in inflected form: 'осями' and 'осей' are forms of 'вісь' (axis), 'базу' is a form of 'база' (datum), with 'робочий нуль' making clear that the work zero is meant.
- `docs/user-guide` 0a6aaadf6b265acc: 'Contour' occurs only in 'Wire Contour', the name of a CamCraft operation, which stays in English. (other sense: contour)
- `docs/user-guide` 51cacb1080e91381: "базу XY" is the accusative of the glossary word "база"; the checker missed the inflection.
- `docs/user-guide` e888dd4147b7edc9: "фасці" is the locative of the glossary word "фаска" (к changes to ц); the checker missed the inflection.
- `docs/user-guide` b6b24fd44f7a4da5: "осі B" is the correct locative of the glossary word "вісь"; the checker missed the inflection.
- `docs/user-guide` a1e4c53dbf2fcac3: "по осі B" is a correct inflection of the glossary word "вісь"; the checker missed it.
- `docs/user-guide` a546f03ca0b7cfef: "joint branch" is the branch of the kinematic solution for the machine axes, not an assembly or weld joint; "з'єднання" would be the wrong technical sense. (other sense: joint)
- `docs/user-guide` f003271c7e599d2d: "лінія осі A" has the correct genitive of the glossary word "вісь"; the checker missed the inflection.
- `docs/user-guide` 8855d943241e38d5: "Для отвору" is the correct genitive of the glossary word "отвір"; the checker missed the inflection.
- `docs/user-guide` ea95bc3366c1cd12: The text already uses the glossary word: "осі" (twice) is the correct locative singular of "вісь"; the checker missed the stem change.
- `docs/user-guide` 32bec2cd861f459a: The text already uses the glossary word: "осей" is the genitive plural of "вісь" (axis colours); the checker missed the inflection.
- `site/content` c481c411aa2dc11f: Here "facing" is the milling recipe (listed with squaring, pockets and holes; lathe is a separate item). The glossary word "підрізання торця" is the turning operation, so it has the wrong technical sense; "торцеве фрезерування" is the correct milling term. (other sense: facing)
- `site/content` 53e9aff845edf14d: "осях" is the locative plural of the glossary word "вісь" (stem change вісь/осі/осях), which the checker missed; the sense is correct.
- `site/content` cc49d7569c09dbb5: "слова осей" already uses "осей", the genitive plural of the glossary word "вісь"; the checker missed the inflection.
- `site/content` f179920751f54150: "за літерами осей" already uses "осей", the genitive plural of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 914f381d12643817: The translation already uses the glossary word: "осі" is the genitive singular of "вісь" (stem change і/о), which the checker missed.
- `site/content` db06a443fae43de9: "Project work datum" is the work zero (origin of the work coordinates), not a datum feature on the part; "база" would name a reference surface, so "робочий нуль (початок робочих координат)" stands. (other sense: datum)
- `site/content` 6b347c80fb948c44: Already uses the glossary word вісь: genitive plural "осей" (хід осей, поворотних осей); the checker missed the inflection.
- `site/content` 8923d223095189f3: Already uses the glossary word вісь: "для осі", "у списку осей"; the checker missed the inflections.
- `site/content` 1e29aa6053c18a2b: Already uses the glossary word вісь: "на кожній осі", "хід осей X та Y"; the checker missed the inflections.
- `site/content` 59b94d04b638a0a0: Already uses the glossary word вісь: "хід осей", "3-осьовий", "з поворотною віссю"; the checker missed the inflections and the compound.
- `site/content` 79efa7162a8a2d76: Already uses the glossary word вісь: "осі верстата", "лінійної осі", "поворотної осі"; the checker missed the inflections.
- `site/content` 5fd8069a27540668: The text already uses correct inflections of the glossary word вісь: "осей", "поворотною віссю", "3-осьові"; the checker missed the stem change.
- `site/content` 15c4a1fabf3497d7: "Setups" is only the name of an app page here, so it stays in English; the segment does not speak of a clamping. (other sense: setup)
- `site/content` df2998311c1c52c9: The text already uses correct inflections of the glossary word вісь: "по осях" for "axis rate" and "ходу осей"; the other uses are the product names grblHAL 3-axis and TinyG 3-axis.
- `site/content` 432fd8fdc3779530: Already uses the glossary word вісь in correct inflections: 'уздовж осі шпинделя' (genitive) and 'поза віссю' (instrumental), plus the adjective 'осьовий'; the checker missed the stem change.
- `site/content` 941e86fdad4aa957: Already uses the glossary word вісь in its correct instrumental form: 'з віссю C' and 'з віссю Y'; the checker missed the inflection.
- `site/content` edbd2b01c6add0bf: datum: 'базу' is the accusative of the glossary word 'база', which the checker missed. facing: 'підрізання торця' is the turning term for facing the end of a bar on a lathe; this general order-of-operations text means facing the top of the stock to set Z, so 'торцювання' stands. (other sense: facing)
- `site/content` 6af3e681a9b8eb9f: datum: 'базову грань' (datum face) uses the adjective of the glossary word 'база', the normal Ukrainian form for this compound; the checker missed it.
- `site/content` 69b57a146f0269d5: Facing here is the milling operation that cuts the top of the stock (later depths measure from the cut top); 'підрізання торця' is the turning term for facing an end on a lathe, so 'торцеве фрезерування' is correct. (other sense: facing)
- `site/content` 5aa079c346253963: Already uses the glossary word: 'віссю' is the instrumental singular of 'вісь'; the checker missed the inflection.
- `site/content` 138302e2a5f1be23: Already uses the glossary word: 'осі' in 'по одній осі за раз' is an inflected form of 'вісь'; the checker missed the inflection.
- `site/content` ddbe3116657b9a0b: "datum" is the work zero that Heidenhain cycle 247 sets on the control, so "нульову точку" is right; "база" means a reference feature or surface on the part and would be the wrong sense. (other sense: datum)
- `site/content` 4c2fadb533901aa2: "axis" is already translated with the glossary word: "для кожної осі" has "осі", the genitive singular of "вісь", which the checker missed.
- `site/content` 52c916162b276ca2: The translation already uses the glossary word: "хід осі" has "осі", the genitive singular of "вісь" (і changes to о in the stem), which the checker missed.
- `site/content` dc3e622965f0ecea: "хід кожної осі" already uses the glossary word: "осі" is the genitive singular of "вісь" (stem change і/о), which the checker missed.
- `site/content` cc942d8b7b79fb31: The text already uses the glossary word: "спільної бази" is the genitive singular of "база", in the correct sense of a shared datum; the checker missed the inflection.
- `site/content` 679fda38b2b13ba8: "facing" here is the milling recipe for the top face (listed with squaring, pockets and holes; turning is named separately); "підрізання торця" is the lathe term for facing an end, so it would be the wrong sense. (other sense: facing)
- `site/content` d930ee1fd264754d: The translation already uses the glossary word: "осі" is the genitive singular of "вісь" (і/о stem change), which the checker missed.
- `site/content` 5f091a5fd41487eb: 'від осі прутка' already uses 'осі', the genitive singular of the glossary word 'вісь' (і/о stem change); the checker missed the inflection.
- `site/content` 47de7fe1533581f4: 'вище осі' already uses 'осі', the genitive singular of the glossary word 'вісь' (і/о stem change); the checker missed the inflection.
- `site/content` c56444039d0aa13f: 'на своїй осі' already uses 'осі', the locative singular of the glossary word 'вісь' (і/о stem change); the checker missed the inflection.
- `site/content` 0549d9af614034b6: "Pocket" occurs only in the menu path "2D tab > Pocket", the name of an app command that stays in English; the feature itself is called "recess" in the English and is translated as "заглиблення". (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" occurs only in the menu path "2D tab > Contour", the name of an app command that stays in English; the other mention is hidden in a token. (other sense: contour)
- `site/content` 0714c0f7f6d08f02: The text already uses the glossary word 'вісь' in correct inflections: 'з поворотною віссю' (instrumental) and 'навколо осі обертання' (genitive); the checker missed the stem change.
- `site/content` 12e276d81e244b5d: The text already uses the glossary word 'вісь' in correct inflections: 'шість кінців осей' (genitive plural) and 'вздовж цієї осі' (genitive singular); the checker missed the stem change.
- `site/content` 41e4dfb9759cb3be: The text already uses the glossary word: "осі" is the genitive singular of "вісь" (і/о stem change), which the checker missed.
- `site/content` 1a362ffef5dfdbbf: Here "facing a block" is milling the top face of a block; the glossary word "підрізання торця" is the lathe term for facing the end of a turned part, so it has the wrong technical sense. "фрезерування верхньої грані" is correct. (other sense: facing)
- `site/content` 728abdd66954bb92: "фасок" is the genitive plural of the glossary word "фаска"; the checker missed the inflection.
- `site/content` 2a32a39d7ceddbe1: "cut a thread" is a verb for making a thread, correctly "нарізати різьбу"; the glossary noun "різання" (one cutting action) does not fit. (other sense: cut)
- `site/content` 65644cb00d177faa: "віссю" is the instrumental singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 5454d1d121c85f09: "осей" is the correct genitive plural of the glossary word "вісь"; the checker missed the inflection (і/о stem change).
- `site/content` 035ae04bd13eac69: Already uses the glossary word: "осі" is the locative singular of "вісь" (stem change і/о).
- `site/content` b548ae6077af7f1d: Already uses the glossary word: "осі" is the genitive singular of "вісь" (stem change і/о).
- `site/content` fda4ce7d8fff8c8b: Already uses the glossary word: "без осі C" has the genitive singular of "вісь".
- `site/content` d0ab420c2ab0b901: Already uses the glossary word: "на осі A" has the locative singular of "вісь".
- `site/content` 3a69f72c29ea8b60: Already uses the glossary word: "віссю" (instrumental) and "лінії поворотної осі" (genitive) are inflections of "вісь".
- `site/content` 443466099c73d76d: The translation already uses the glossary word вісь in correct inflections that the checker missed (vowel change і/о): "до осі" (twice) and "на поворотній осі".
- `site/content` 4a211dffd50d9858: "віссю" is the instrumental singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 71f76d16046ada99: "осі" in "уздовж осі" is the genitive singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 93dc0a3245e76c29: "осі" in "вздовж осі" (twice) is the genitive singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 0f85c6ccae42480b: "осі" in "уздовж осі" is the genitive singular of the glossary word "вісь"; the checker missed the inflection. Separate from this flag: "називає причину відмови поіменно" for "refused by name" is awkward and merits a review.
- `site/content` 3cebcf0cc2fee6b9: The glossary word 'підрізання торця' is the lathe term for facing an end; this is a milling page (indexed 3+2 Face operation), where 'фрезерування верхньої площини' is the correct sense. (other sense: facing)
- `site/content` 3d0eaece08e7ebad: The text already uses the glossary word 'вісь' in correct inflection: 'вздовж нахиленої осі інструмента' and 'вздовж цієї осі' (genitive singular); the checker missed it.
- `site/content` dd92410f91d7e322: The text already uses the glossary word 'вісь' in correct inflection: 'межі осей' (genitive plural); the checker missed it.
- `site/content` 106c18984a5e73ac: Already uses the glossary word: "осі" (осі обертання) is the genitive singular of "вісь"; the checker missed the і/о stem change.
- `site/content` 2df73872f5279209: Already uses the glossary word: "осі" (вздовж підібраної осі) is the genitive singular of "вісь".
- `site/content` a7fc9215657f2e9a: Already uses the glossary word: "осі" (позиції вздовж осі) is the genitive singular of "вісь".
- `site/content` dcaabc2dc3e9c61d: Already uses the glossary word: "осі" (власній осі операції або осі верстата) is the locative singular of "вісь".
- `site/content` 7d87df8b8dc4158f: Already uses the glossary word: "осі" (відносно осі обертання, навколо цієї осі) is the genitive singular of "вісь".
- `site/content` aa344b150a19814d: Already uses the glossary word: "осі" (вздовж його підібраної осі) is the genitive singular of "вісь".
- `site/content` 71e24c46aabb5f14: "осі прутка" is the genitive of the glossary word "вісь"; the checker missed the inflection.
- `site/content` e82081882628cefc: "осі обертання" is the genitive of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 38d2d90d68e10b83: "на своїй осі", "осі прутка" and "навколо своєї осі" are inflections of the glossary word "вісь"; the checker missed them.
- `site/content` 8dd9a5b914592d0e: "підібраної осі" is the genitive of the glossary word "вісь"; the checker missed the inflection.
- `site/content` ab1f143fae8f2445: "вздовж осі" is the genitive of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 69f2a6299f5305d3: "навколо отвору" is the genitive of the glossary word "отвір", the right sense of "bore" here; the checker missed the inflection.
- `site/content` ea47b32b2c870cf6: "cuts its seam" is a verb for the software opening the unwrapped surface along a line; no material is machined, so "різання" would be wrong and "проводить свій шов" is right. (other sense: cut)
- `site/content` a52f8daf69e44973: 'осі' is the genitive singular of the glossary word 'вісь' (stem changes і to о); the checker missed the inflection.
- `site/content` a6fcc8701b5396a3: 'віссю' is the instrumental singular of the glossary word 'вісь'; the checker missed the inflection.
- `site/content` a995d19a5102be60: 'осі' in 'навколо осі обертання' is the genitive singular of the glossary word 'вісь'; the checker missed the inflection.
- `site/content` af51598d694ffbdf: "навколо осі" already uses the glossary word: "осі" is the genitive singular of "вісь" (і/о vowel change), which the checker missed.
- `site/content` 168fff8671a3b8b1: "осі" (уздовж осі) is the genitive singular of the glossary word "вісь"; the checker missed the stem change.
- `site/content` 740ed85cd7160d98: "осі" (вздовж осі) is the genitive singular of the glossary word "вісь"; the checker missed the stem change.
- `site/content` 80396506b33abb27: "осі" (уздовж осі) is the genitive singular of the glossary word "вісь"; the checker missed the stem change.
- `site/content` 7e98847482455ec9: "осі" (уздовж осі) is the genitive singular of the glossary word "вісь"; the checker missed the stem change.
- `site/content` cc140053f71804bd: "базову грань" (datum face) uses the adjective of the glossary word "база", the correct Ukrainian form for this term; the checker missed the derived form.
- `site/content` d1636c55e8d1231b: "осі" (уздовж осі) is the genitive singular of the glossary word "вісь"; the checker missed the stem change.
- `site/content` 61f35e43254ed8c4: The translation already uses the glossary word: "від осі" is the genitive singular of "вісь" (stem alternates вісь/осі), which the checker missed.
- `site/content` ca14209dbaf22506: "осей" is the genitive plural of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 0d11a70f37a4c3f7: "joint positions" are the solved positions of the machine's axes (kinematics), not an assembly relation or a weld; "з'єднання" would be the wrong sense, "положення осей верстата" is right. (other sense: joint)
- `site/content` 9bcdafae32b08022: "A/B joint solver" solves the A/B axis positions (kinematics), not an assembly relation or a weld; "з'єднання" would be the wrong sense, "розв'язувач положень осей A/B" is right. (other sense: joint)
- `site/content` 0c359ef074ba9030: "баз" in "вибір баз" is the genitive plural of the glossary word "база"; the checker missed the inflection.
- `site/content` 7d6d5495ea1cf367: Milling page: 'facing' is face milling of the stock top (торцеве фрезерування); the glossary's 'підрізання торця' is the lathe operation of facing a turned end, so it has the wrong technical sense here. (other sense: facing)
- `site/content` 9c6ffc8dc0b0c80a: Milling page: 'facing rows' and 'facing area' belong to face milling (торцеве фрезерування); the glossary's 'підрізання торця' is the lathe operation of facing a turned end, so it has the wrong technical sense here. (other sense: facing)
- `site/content` 57757270fec7258c: facing: 'підрізання торця' is the lathe term for facing an end; this is a 2D milling page, where 'торцеве фрезерування' (face milling) is correct. (other sense: facing)
- `site/content` 6ba8994850fe548f: facing: staged facing here is a milling operation, so 'торцеве фрезерування' is correct; 'підрізання торця' is the lathe term. (other sense: facing)
- `site/content` 26925375e2142a88: bore: the text already uses 'отвори', the plural of the glossary word 'отвір' (stem change і/о), which the checker missed.
- `site/content` a7a226cffd7bb61a: Already uses the glossary word: "глухого отвору" and "дно отвору" are the genitive of "отвір" (і/о vowel change), which the checker missed.
- `site/content` 99e2344c58fa34d3: "bore edges" is already "кромки отворів": "отворів" is the genitive plural of the glossary word "отвір" (і/о vowel change), which the checker missed.
- `site/content` 7ac2780302120005: "axis" is already translated with the glossary word: "по осі" is the locative singular of "вісь" (stem change вісь/осі), which the checker missed.
- `site/content` 385ae123edb933ef: Peck here is the depth step of a chip-break tapping cycle; the glossary word means peck drilling, which is the wrong operation for a tap. The text says 'depth of one threading step', which is correct. (other sense: peck)
- `site/content` b7407ec04bfa7f97: Bore is only the name of the app page here and stays in English; the hole itself is already translated with an inflection of отвір (отвору). (other sense: bore)
- `site/content` 718381da37e1f5ff: "roughing" occurs only in "Rest roughing", the name of an app option (the same label as token 3), which stays in English; the segment has no general use of the term. (other sense: roughing)
- `site/content` b4894a2e1d5c142a: "axis" is already translated with the glossary word: "від осі повторного старту" has "осі", the correct genitive singular of "вісь" (і changes to о in the stem), which the checker missed.
- `site/content` f85df33819f96696: "axis" is already translated with the glossary word: "однієї осі" (genitive singular) and "обох осей" (genitive plural) are correct inflections of "вісь"; the checker missed the і/о stem change.
- `site/content` 274195dc5a3db251: "Actual datum" here is the work zero set on the machine, correctly given as "фактичний нуль заготовки"; "база" would read as a reference surface or datum feature on the part, a known error. (other sense: datum)
- `site/content` 37e2a3f938d702a5: The text already uses the glossary word: "осей" is the regular genitive plural of "вісь" ("вздовж жодної з осей" = along either axis); the checker missed the stem change.
- `site/content` 4ee216b655c191de: "axis-aligned" is already "вздовж осей": genitive plural of the glossary word "вісь" (stem change і/о), which the checker missed.
- `site/content` e607200b916796cb: "datum" is already "бази": genitive singular of the glossary word "база", which the checker missed.
- `site/content` 31e22f2917174dc3: "datum" is already "базу" (twice): accusative singular of the glossary word "база", which the checker missed.
- `site/content` d791476ba5ae901b: "along one axis" is already "уздовж однієї осі": genitive singular of the glossary word "вісь" (stem change і/о), which the checker missed.
- `site/content` c9a1f6b7b1e19ad8: The text already uses the glossary word: "базу" (twice) is the accusative singular of "база"; the checker missed the inflection.
- `site/content` 38be9e9b51dd2b43: The text already uses the glossary word: "осі" in "вздовж однієї осі" is the genitive singular of "вісь" (stem change ві- to о-); the checker missed the inflection.
- `site/content` 78567176cf274d26: The whole segment is a message in straight quotes that the program prints, so it stays in English; "contour C..." is the printed label of the item, not running text. (other sense: contour)
- `site/content` 80521adc53e4c5c7: The glossary words are already there in the genitive: "вздовж осі" is вісь (axis) and "центр отвору" is отвір (bore); the checker missed the vowel change in the stem.
- `site/content` e3f3c9d268f9dced: The glossary word is already there in the genitive: "центр отвору" is отвір (bore); the checker missed the vowel change in the stem.
- `site/content` cca35acc2f3c0ce4: axis: the text already has "осі", the genitive singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 136b8d1fd758872d: bore: the text already has "отвору", the genitive of the glossary word "отвір"; the checker missed the inflection.
- `site/content` 9afb5f33e2dd5ab6: bore: the text already has "отвору", the genitive of the glossary word "отвір"; the checker missed the inflection.
- `site/content` 0ea00ffd73c80e46: bore: the text already has "в отворі", the locative of the glossary word "отвір"; the checker missed the inflection.
- `site/content` e9541d32a1b25af4: axis: the text already has "віссю" (twice), the instrumental of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 92f04de05b7c8275: axis: the text already has "осі" (twice), the genitive singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` c91c6ec75f1ffbf2: "до осі" is the genitive singular of the glossary word "вісь" (і/о stem change); the checker missed the inflection.
- `site/content` e8231c48e2f66858: "спільної осі обертання" is the genitive singular of the glossary word "вісь", and "позаосьовим" is a compound of it; the checker missed both.
- `site/content` 39f5dff1cc8b2433: "фасці" is the correct locative singular of the glossary word "фаска" (к changes to ц); the checker missed the inflection.
- `site/content` 96efb1dfdaf2e827: "осі" is the correct locative singular of the glossary word "вісь" (stem changes to ос-); the checker missed the inflection.
- `site/content` 8bdcac1df6d62e71: "осі" is the correct locative singular of the glossary word "вісь" (stem changes to ос-); the checker missed the inflection.
- `site/content` fd4ed86e9b255094: "осі" is the correct locative singular of the glossary word "вісь" (stem changes to ос-); the checker missed the inflection.
- `site/content` c66c95d7cfbb422f: "розточувати" is the verb of the glossary word "розточування" and fits the English verb "to bore"; "осі" is the correct locative and genitive singular of "вісь"; the checker missed both forms.
- `site/content` d818f5b115b9e2f9: The translation already uses the glossary word: "по осі C" has "осі", the correct locative singular of "вісь" (і/о stem change), which the checker missed.
- `site/content` c4ca0036c56756e1: The text already uses the glossary word "база" for datum, in the inflected forms "нульової бази" (work datum) and "базу" (datum on the C platter centre); the checker missed them.
- `site/content` d838af5baea7c3ef: "axis sign" is already "знак осі": "осі" is the genitive singular of the glossary word "вісь", which the checker missed.
- `site/content` fe0b3321e596a639: "measured axes" is already "вимірюваних осей": "осей" is the genitive plural of the glossary word "вісь", which the checker missed.
- `site/content` c494ddb96f51b0ae: Facing here is the milling operation Face; 'підрізання торця' is the lathe term for facing, so 'торцеве фрезерування' is the correct sense. (other sense: facing)
- `site/content` f07cd985ade71965: Already uses the glossary word: 'отвору' is the genitive of 'отвір'.
- `site/content` 4bbc9bf2a18f2876: Already uses the glossary words: 'отвору' is the genitive of 'отвір', 'осі' is the genitive of 'вісь'.
- `site/content` b1935101b6e97401: Already uses the glossary word: 'отвору' is the genitive of 'отвір'.
- `site/content` 621fb3269d9d284a: Already uses the glossary word: 'отворі' and 'отвору' are inflections of 'отвір'.
- `site/content` 5654548c4b9b62f3: Already uses the glossary word: 'отвору' is the genitive of 'отвір'.
- `site/content` d440b64c08abcd5c: Already uses the glossary words: 'отворі' is the locative of 'отвір', 'осі' is the genitive of 'вісь'.
- `site/content` 98a87bc4de1d7350: Already uses the glossary words: 'отвору' is the genitive of 'отвір', 'осі' is the genitive of 'вісь'.
- `site/content` 9eada0432b625455: Already uses the glossary word: 'отвору' and 'отворі' are inflections of 'отвір'.
- `site/content` 8826ff9ee814e6d1: Already uses the glossary word: 'отворі' is the locative of 'отвір'.
- `site/content` 525ce54467bac572: Already uses the glossary word: 'отворі' is the locative of 'отвір'.
- `site/content` 60a3c2fa1cd335c8: Already uses the glossary word: 'отворі' is the locative of 'отвір'.
- `site/content` 96851b95f1cc5800: "facing": the glossary word "підрізання торця" is the lathe term for facing the end of a turned part; here the top of the stock is milled down in an earlier operation (Heights tab, clearance plane), which is "торцеве фрезерування" in Ukrainian, so the text stands. (other sense: facing)
- `site/content` 2e56509d1f955622: "осі" is the genitive singular of the glossary word "вісь" (vowel change і/о), which the checker missed; the sense is correct.
- `site/content` f6ec5c8b6d1d9737: The text already uses the glossary word: "осі" in "поворотної осі" is the genitive singular of "вісь" (stem change і/о), which the checker missed.
- `site/content` 9abf686be04563b5: "Stock" occurs only as the name of an app page (Stock page) and inside the label **Set stock and WCS now**; both stay in English. (other sense: stock)
- `site/content` 057591e15a74298f: "axis-aligned" is already "вирівняний по осях"; "осях" is the locative plural of the glossary word "вісь", which the checker missed.
- `site/content` 8813feb612becd0e: "axis travel" is already "хід осі"; "осі" is the genitive of the glossary word "вісь", which the checker missed.
- `site/content` 0f9aeae3aab19404: "axis" is already translated with the glossary word: "осі" is the genitive singular of "вісь" (vowel change і/о), which the checker missed.
- `site/content` 438ccd7f680ee75b: "отворів" is the genitive plural of the glossary word "отвір" (vowel change і/о), which the checker missed; it fits the clamping bore of the chuck.
- `site/content` edc6084822f90412: 'на осі' is the locative singular of the glossary word 'вісь' (stem change і/о); the checker missed the inflection.
- `site/content` cb56936ecb42a1f2: 'уздовж осі втулки' has the genitive singular of the glossary word 'вісь' (stem change і/о); the checker missed the inflection.
- `site/content` b5a391a3d6e9a848: 'у круглому отворі чи отворі Weldon' and 'в отворі' are the locative of the glossary word 'отвір' (stem change і/о); the checker missed the inflection.
- `site/content` 7fe68f312a9c0328: "базу" is the accusative singular of the glossary word "база"; the checker missed the inflection.
- `site/content` ba804eca63f168f2: "віссю" (instrumental) and "осі" (genitive) are inflections of the glossary word "вісь"; the checker missed them.
- `site/content` ddd1a197cbbc5645: "4-ї осі" is the genitive singular of the glossary word "вісь"; the checker missed the inflection.
- `site/content` 34f8e4167c66afed: The translation already uses the glossary word: "віссю" is the instrumental singular and "осі" the genitive singular of "вісь"; the checker missed the inflections.
- `site/content` 7aaf0eb7c6e9f89a: "осями" and "осі" are inflections of the glossary word "вісь"; the checker missed them. New after read 3, which removed an added sentence that had "вісь" itself.

## Check

At `c39e07785e`:

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 207 uses, 165 ok, 42 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 3034 uses, 2663 ok, 369 other sense, 2 violations.

The two are `6af3e681a9b8eb9f` and `cc140053f71804bd`, both in the list above. The first run had 140, almost all of them
inflected forms that the check now accepts (#1113).

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 428 | 3161521 | 3425232 | 978634 | 22.78 | 89 |
| glossary | 68 | 272 | 408704 | 933419 | 30562 | 4.07 | 7 |
| read1 | 102 | 408 | 2408240 | 3072782 | 159864 | 23.08 | 26 |
| read2 | 102 | 408 | 2335637 | 3051551 | 117015 | 21.64 | 20 |
| retry | 27 | 110 | 197667 | 425028 | 21291 | 1.05 | 3 |
| read 3 | 43 | 86 | 1062832 | 118627 | 251338 | 13.55 | 30 |
| read 3, test of the reader | 3 | 6 | 61926 | 8427 | 17702 | 0.85 | 2 |
| read 4 | 18 | 36 | 469487 | 50562 | 109234 | 5.95 | 13 |
| read 4, its 3 changes again | 1 | 2 | 5671 | 2809 | 1298 | 0.07 | 0 |

This table is of the first run and its reads 3 and 4; the update was not measured in this way. Wall time without read 3 and read 4: 2026-12-23 09:54 PST to 2026-12-23 10:53 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-28)

CamCraft's pages changed between `c39e07785e` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 47 segments that were
new or changed (46 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 13 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 47 segments | 0 / 4 / 1 / 0 |
| 3, 13 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `e21de92a`: "Removing the stock" read as taking the workpiece off; now removing stock material. Untrue other sense for pocket dropped.
- `ca48b5b6`: "Round face" was translated as a circular face; it means a curved face.
- `25f0abae`: "Can be missed" read as "may be skipped"; it means the engraving can stay undetected.
- `49a91850`: Break-through was called "exit", the same word as the hole's exit; now the distance the mill runs past the exit.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 207 uses, 165 ok, 42 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 3052 uses, 2681 ok, 369 other sense, 2 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Вигладжувальний прохід* for a spring pass can suggest burnishing.

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/uk.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/uk.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed word order "ті самі `G03` блоки" -> "ті самі блоки `G03`".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 209 uses, 166 ok, 43 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
