<!-- provenance: report of the full docs translation run (xlate-bg-job); made by the driver, our own text. -->
# CamCraft docs in Bulgarian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `2a9f5cb0f7`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/bg` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/bg/user-guide` and `pilot/docs-full/bg/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 5 class A in 5138 warning segments, 0.10 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 5 / 5 (10) | 2 / 1 (3) | 1 / 15 (16) | 0 / 6 |
| site/content | 4751 | 4751 | 0 | 34 / 80 (114) | 3 / 17 (20) | 23 / 272 (295) | 3 / 86 |

The read 3 column counts what was applied: the faults that the readers named and the same faults in other segments.

The first version of this table had 4722 accepted and 29 still refused for `site/content`. `status` gives 0 segments to
translate at that commit and `build` leaves 0 in English, so no segment is open. The memory has 4722 records for the 4751
segments.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of the
agent that ran the read, not separate `claude -p` runs.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, `only`, `not`, `never`,
  `must`, an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision. That is 3409
  of the 5252 segments (294 of `docs/user-guide`, 3115 of `site/content`), in 43 parts of about 80, one reader for each
  part. Each reader had `rules.md` and a list of returning errors, and had to name the critical words of every segment; a
  script checked that no segment was left out.
- **Test of the readers:** a script put 172 faults into the copies that the readers got, 4 in each part (a lost "не" or
  "само", under/over, without/with and so on). The readers found 164. The 8 that they missed: a lost "само" (4), "под" as
  "над" (2), a lost "не" (1), "без" as "с" (1). So a few real faults of this kind can still be in the text. The true text of
  the 172 segments was then read in 2 more parts.

| Applied | A | B | Total |
|---|---:|---:|---:|
| Read 3, named by the readers | 6 | 37 | 43 |
| Same faults in other segments, found by a search | 18 | 250 | 268 |
| Read 4, named by the readers | 9 | 7 | 16 |
| Same faults as in read 4 in other segments | 0 | 15 | 15 |

Each correction was compared with the English before it was applied. All went through `plan` and `apply`. A trial `apply`
refused 14 texts for a doubled number or name; they were reworded, and none was refused after that. Read 3 changed 311
segments and read 4 changed 31; 5 are in both, so 337 segments are different.

- **A, "holds the post":** `задържа` reads as a delay. Now `блокира`.
- **A, clearance as a height** was `безопасно разстояние`, a distance. Now `безопасна височина`.
- **A, overrides:** a low feed and rapid override was "a small correction", which can mean nearly full speed. Now the
  override is set to a low percentage.
- **B, gouge** was `врязване`, which is also the word for a plunge. Now `зарязване`, in the segments where the two could be
  confused.
- **B, words with a wrong shop sense:** the components of a tool as `детайл` (the workpiece), now `компонент`; Pattern as a
  model, now `шаблон`; the wire EDM condition as a circumstance, now `режим (condition)`; the EDM wire as a thread, now
  `тел`; "captured" punches, now `прихванат`; facing on a mill as turning.
- **B, names on the screen:** this is most of the 250. CamCraft has no Bulgarian catalogue, so a user sees the English
  names. Settings, tabs and operations that were only in Bulgarian now have the English name first and the Bulgarian after it.
- **The page error of `docs/user-guide`** (a reference to "Group captured punches" that did not give the translated heading)
  is closed.

## Read 4

Read 3 had more than 10 of class A (24), so new readers read 1306 segments in 16 parts: the segments of the read 3 list on
the 12 pages with a class A fault, and all 311 segments that read 3 had changed. They named 9 of class A and 8 of class B.

- **A:** "holds the post" as a delay, in 3 more segments; a gouge as a plunge or as trimming (`подрязване`), in 4; the
  clearance height as a distance, in 1; and an extension of one radius that "goes completely beyond" the stock edge, where
  the English says only that it clears the edge.
- **B:** a gouge as trimming (1 named, 14 from the search); names that were only in Bulgarian; Pattern as a model (1 named,
  1 from the search); the native part of a wire control as "the original workpiece of the machine".
- **Not taken:** 1 of class B, `Режим` for the column name "Condition". The same record is the heading of a table of checks,
  where it means a circumstance, so it stays `Условие (Condition)`.
- The first 5 reads of read 4 had a brief without the error list. They were thrown away, and new readers read those parts.

The 31 texts of read 4 were checked by the agent that ran it, not by another reader.

Not read a third time: the 1843 segments that the script did not list. The words are not fully uniform: `врязване в детайла`
is still used for a gouge where the meaning is clear. This is not a native review.

## Corrections after the reviews

On 2026-12-24 the open points of the reviews of `9c52bd1b` were corrected in 66 segments. Each text was compared with the
English by the agent that wrote it, not by another reader.

- **Operation names only in Bulgarian:** a search for the names of the operation headings found them; now the English name
  comes first, with the Bulgarian after it or, in a list of names or a second mention, alone. The same search finds none now.
- **Clearance plane and clearance height as a distance** (`безопасно разстояние`) or as a safety plane (`равнина на
  безопасност`): now `равнина на безопасната височина` and `безопасна височина` everywhere.
- **Left for the native reader:** "roughing" is mostly `грубо престъргване`, also for milling, because that is the word of the
  glossary (a book source); and "setup" has more than one word.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: "work datum" is the work zero set on the control, correctly "работна нулева точка"; "базисна равнина" would mean a reference plane on the part, a known error. (other sense: datum)
- `docs/user-guide` 51cacb1080e91381: The installed XY datum is the work zero point set in X and Y on the wire EDM, not a reference plane on the part; 'базисна равнина' would be the wrong sense, 'нулева точка' is right. (other sense: datum)
- `docs/user-guide` 3d05c6325b038b38: "бързия ход" is the definite form of the glossary term "бърз ход" (rapid); the checker missed the inflection.
- `docs/user-guide` cbd0dea34ac7b3a7: "бързия ход" is the definite form of the glossary term "бърз ход" (rapid); the checker missed the inflection.
- `docs/user-guide` f92855f84ac8181f: component is here the CAD container in the design tree that holds bodies, can be a subassembly and has its own placement; the glossary word "детайл" means a single part or the workpiece, so "преместен детайл" would read as a moved workpiece; "компонент" is the correct CAD term. (other sense: component)
- `docs/user-guide` 1d654797e653283c: The text already uses the glossary term for rapid: "бърз ход" is the glossary entry "бърз [ускорен] ход" without its optional bracketed variant, which the checker missed.
- `site/content` c481c411aa2dc11f: Facing here is the milling recipe (listed with squaring, pockets and holes, apart from lathe); the glossary verb 'струговам челно' means facing by turning, so 'челно фрезоване' is right. (other sense: facing)
- `site/content` d549e6e52684119e: component here is an element of a cutting-tool assembly (holder, extension, cutter), not a part placed in a CAD assembly; "детайл" would read as a workpiece, so "компоненти" stands (other sense: component)
- `site/content` f25bda2179b5f154: "бързият ход" is the definite form of the glossary term "бърз ход"; the checker missed the inflection (the glossary entry has a bracketed variant)
- `site/content` db06a443fae43de9: 'Project work datum' is the work zero of the program, correctly 'работната нулева точка'; 'базисна равнина' is a reference plane on the part and would be the wrong sense (known error). (other sense: datum)
- `site/content` a43bcce1468e054a: 'Component' here is an element of a cutting tool stack (holder, adapter, cutter body, insert), correctly 'компонент'; 'детайл' reads as the workpiece or a part in an assembly and would be wrong here. (other sense: component)
- `site/content` 1e29aa6053c18a2b: "rapid" is already translated with the glossary term: "бързия ход" is the definite form of "бърз ход"; the checker missed the inflection.
- `site/content` 59b94d04b638a0a0: "rapid" is already translated with the glossary term, twice: "бързият ход" is the definite form of "бърз ход"; the checker missed the inflection.
- `site/content` 834278b6a930cc66: Already uses the glossary term: "бърз ход" stands for both "rapid" (X and Y) and "Z rapid"; the checker missed it because the glossary entry "бърз [ускорен] ход" has a bracketed variant inside.
- `site/content` edbd2b01c6add0bf: The glossary word "струговам челно" means face turning on a lathe; this general order-of-operations text is about facing the top of the stock, not only turning, so the neutral "челна обработка" is correct. (other sense: facing)
- `site/content` 24cc337a4c0f49a2: The text already uses the glossary term: "бързите ходове" and "бърз ход" are correct forms of "бърз [ускорен] ход"; the checker missed them because of the bracketed variant.
- `site/content` 9238f380c699927c: "rapid" is already translated with the glossary term: "Бърз ход, който завърта A"; the checker missed it because the glossary entry "бърз [ускорен] ход" has a bracketed variant word.
- `site/content` d9bb6b8a02cd2485: The text already uses the glossary term: 'бърз ход' (twice, plus 'Бърз ход' at a sentence start) is 'бърз [ускорен] ход' without the optional bracketed synonym; the checker matched the brackets literally.
- `site/content` 604604e065dcc015: Datum here is the A pivot position and the point the work offset is set on, not a plane; 'базисна равнина' (reference plane) would be the wrong technical sense, and 'базова точка' / 'базови данни' is right. (other sense: datum)
- `site/content` ddbe3116657b9a0b: datum: cycle 247 sets the work zero (preset) on the Heidenhain control, so "нулева точка" is right; the glossary "базисна равнина" is a reference plane on the part and would be the wrong sense. (other sense: datum)
- `site/content` 4c2fadb533901aa2: rapid: the text already uses the glossary term as "бърз ход" ("скоростите на бърз ход"); the checker missed it because the glossary entry has the bracketed variant "[ускорен]".
- `site/content` d3c6b09c59159f0f: "бързия ход" is the definite form of the glossary term "бърз ход" (the bracket in "бърз [ускорен] ход" marks a variant word), so the checker missed a correct inflection.
- `site/content` 3d85669d51e6d426: "никой бърз ход" already uses the glossary term "бърз ход" (the bracket in "бърз [ускорен] ход" marks a variant word), so the checker missed a correct use.
- `site/content` 31735ad502e81d7f: Already uses the glossary term: "бърз ход" is "бърз [ускорен] ход" without the optional bracketed word; the checker missed it.
- `site/content` cc942d8b7b79fb31: "базисна равнина" means a datum plane, but the datum here can be a bored hole, which is not a plane; "обща база" is the correct general term for a shared datum. (other sense: datum)
- `site/content` bd79bdf1de140bca: "бързите ходове" is the definite plural of the glossary term "бърз ход" (rapid, G0); the checker missed the inflection.
- `site/content` 89951e0b827a12a1: "Stock" here is only the name of the app page (the Stock page), which stays in English; the raw block itself is not mentioned in the segment. (other sense: stock)
- `site/content` 2fa7aa67b84747a9: The text already uses the glossary term: "бърз ход" in "намален бърз ход (override)"; the checker missed it because the glossary entry "бърз [ускорен] ход" has a bracketed variant.
- `site/content` f3c01d4e86fd8c94: Already uses the glossary term: "бърз ход" is "бърз [ускорен] ход" without the optional bracketed word; the checker matched the brackets literally.
- `site/content` bb14104363ecec88: Already uses the glossary term: "бързия ход" (definite form) and "бърз ход" are "бърз [ускорен] ход" without the optional bracketed word; the checker matched the brackets literally.
- `site/content` d4a94764a7820726: "Contour" occurs only in the menu path "2D tab > Contour", where it is the name of the app command and stays in English. (other sense: contour)
- `site/content` 9338a482bfa99724: The text already uses the glossary term for rapid: "бърз ход"; the checker missed it because the glossary entry "бърз [ускорен] ход" has a bracketed variant word.
- `site/content` 1a362ffef5dfdbbf: Facing a block is a milling job here; the glossary word "струговам челно" means facing on a lathe (turning), which is the wrong process. "челна обработка" is correct and process-neutral. (other sense: facing)
- `site/content` e8de5fbcc4729470: The text already uses the glossary term: 'Бърз ход' and 'при бърз ход' are 'бърз [ускорен] ход', where the brackets only mark an alternative word.
- `site/content` cba8d54340cce746: The text already uses the glossary term: 'бърз ход по ос C' is 'бърз [ускорен] ход', where the brackets only mark an alternative word.
- `site/content` 05786fb118244a8d: Already uses the glossary term: "бърз ход" / "бързи ходове" / "бързите ходове" are inflections of "бърз [ускорен] ход" (bracketed word optional); the checker missed them.
- `site/content` 2fab5da858dfb01e: Already uses the glossary term: "Бърз ход за отдръпване" is "бърз [ускорен] ход" without the optional bracketed word; the checker missed it.
- `site/content` 056d9637b3e5d0ab: Already uses the glossary term: "бързите ходове" is the definite plural of "бърз [ускорен] ход" without the optional bracketed word; the checker missed it.
- `site/content` 9233efdb27bb5a26: Already uses the glossary term: "бързите ходове" / "бързите си ходове" are definite plurals of "бърз [ускорен] ход" without the optional bracketed word; the checker missed them.
- `site/content` 71e24c46aabb5f14: "Contour" occurs only inside the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` 6edbbe6998da50ea: Glossary word has the wrong technical sense: "престъргване" is lathe turning, but Rotary Offset is a rotary milling operation; "грубо обработване" is the correct general word for roughing. (other sense: roughing)
- `site/content` a0ff88bc70fec873: Glossary word has the wrong technical sense: "грубо престъргване" of a turned bar would read as rough turning on a lathe, but this is rotary milling; "грубо обработване" is correct. (other sense: roughing)
- `site/content` 39f9e1cd9d622818: "бързите ходове" is the definite plural of the glossary term "бърз ход" (G0 move); the checker missed the inflection.
- `site/content` 30e313325f0bc053: Here 'component' is a physical part of the machine (head, table, cable), not a part placed in an assembly; 'детайл' would read as the workpiece, so 'компонент' is right. (other sense: component)
- `site/content` 0c359ef074ba9030: The datum picks here are a flat face, a straight edge chain and a vertex or bore; 'базисна равнина' means a datum plane only and would exclude the edge and the point, so 'базови елементи' is right. (other sense: datum)
- `site/content` e9060d78ffeec60e: "rapid" is already translated with the glossary term, as "бързият ход" (definite form) and "бърз ход"; the checker missed it, probably because of the bracketed variant in "бърз [ускорен] ход".
- `site/content` 7d6d5495ea1cf367: Milling page: the glossary word 'струговам челно' means to face on a lathe; 'челно фрезоване' is the correct term for facing the stock top with a mill. (other sense: facing)
- `site/content` 9c6ffc8dc0b0c80a: Milling page: the rows and area belong to a face milling operation; the glossary word 'струговам челно' means to face on a lathe, so 'челно фрезоване' stays. (other sense: facing)
- `site/content` 57757270fec7258c: "facing" here is a milling operation (2D Face); the glossary word "струговам челно" means facing on a lathe, so "челно фрезоване" is the correct term. (other sense: facing)
- `site/content` 6ba8994850fe548f: "staged facing" here is face milling with a stepover and stepdown; the glossary word "струговам челно" means facing on a lathe, so "челно фрезоване" is the correct term. (other sense: facing)
- `site/content` e49a9dd92fd95462: "Бързият ход" is the definite form of the glossary term "бърз ход" (rapid, G0); the checker missed the inflection and the bracketed variant.
- `site/content` 34e33eb7c2d21bb5: "rapid" is already translated with the glossary term "бърз ход" ("от бърз ход към скорост на подаване"); the bracketed "[ускорен]" in the glossary entry is an optional word, so the checker missed the match.
- `site/content` 7bd7fed5b17f82fb: "rapid links" is already "връзки с бърз ход", the glossary word "бърз ход"; the checker missed it because the glossary entry has the bracketed variant "[ускорен]" inside.
- `site/content` 2f833d718acf5482: The text already uses the glossary term for rapid: "преход с бърз ход"; the checker missed it because the glossary entry "бърз [ускорен] ход" has the variant in brackets.
- `site/content` 9d3bcef0125c0a5c: The text already uses the glossary term: "връзките на бърз ход" (rapid links) contains "бърз ход"; the checker missed it because the glossary entry "бърз [ускорен] ход" has a bracketed variant inside.
- `site/content` ec3e31df8fcb0f3c: "rapid links" is already "връзките на бърз ход": this is the glossary term "бърз [ускорен] ход" without its bracketed variant, which the checker did not match.
- `site/content` c05a163c5986f76c: "Rapid links" is already translated with the glossary word: "свързващите движения с бърз ход"; the checker missed it because the glossary entry has the bracketed variant "бърз [ускорен] ход".
- `site/content` e30b908c66294be9: Already uses the glossary term: "бързият ход" is the definite form of "бърз ход"; the checker missed it because of the optional [ускорен].
- `site/content` a18356b442f1c8ce: Already uses the glossary term "бърз ход" (twice); the checker missed it because of the optional [ускорен].
- `site/content` 2ec17b3945effd48: Already uses the glossary term: "бързите ходове" is the definite plural of "бърз ход"; the checker missed the inflection.
- `site/content` a6e2df2831990038: Already uses the glossary term: "излизане с бърз ход" for "rapid out"; the other "rapid" is in the quoted program message, which stays in English.
- `site/content` 9e149e04038ba048: "rapid link" is already translated as "свързващ бърз ход", which uses the glossary term "бърз ход"; the checker missed it because the glossary entry has the bracketed variant [ускорен] inside it.
- `site/content` d5a3c854d7cb1ad4: Already uses the glossary term as "бърз ход"; the checker missed it because the glossary entry has the optional synonym in brackets, "бърз [ускорен] ход".
- `site/content` be1190f0425486c3: Already uses the glossary term: "преходите с бърз ход" for "rapid links"; the checker missed it because the glossary entry has the optional synonym in brackets, "бърз [ускорен] ход".
- `site/content` 5a11a5be565035f9: The text already uses the glossary term: "бърз ход" is the glossary's "бърз [ускорен] ход" without the bracketed alternative, and it means the G0 rapid move here; the checker missed it because of the brackets.
- `site/content` 32bfe6410ea3dc53: The text already uses the glossary term for "rapid" twice as "бърз ход"; the checker missed it because the glossary entry "бърз [ускорен] ход" has the variant word in brackets.
- `site/content` 5b086979f8bbeb99: The text already uses the glossary term: "бързият ход" is the definite form of "бърз ход"; the checker missed it because of the bracketed variant "[ускорен]".
- `site/content` 5e0c664ecd958491: The text already uses the glossary term "бърз ход"; the checker missed it because of the bracketed variant "[ускорен]".
- `site/content` da320e8f344edf69: The text already uses the glossary term "бърз ход" for rapid (G0) moves; the checker missed it because the glossary entry has the bracketed variant "[ускорен]" inside it.
- `site/content` 3f9ceee688ce7e6a: rapid: the text already has the glossary term as "бърз ход"; the checker missed it because the glossary entry carries the bracketed variant "бърз [ускорен] ход".
- `site/content` c4ca0036c56756e1: datum: here it is the work datum, the work zero point (X Y Z) placed on the C platter centre, so "нулева точка" is right; "базисна равнина" is a reference plane on the part and would be wrong. (other sense: datum)
- `site/content` d356c24d96262b60: Already uses the glossary term 'бърз ход' (rapid, G0); the checker missed it because '[ускорен]' in the glossary entry is an optional word.
- `site/content` d267b54852055c7b: Already uses the glossary term 'бърз ход' (rapid, G0); the checker missed it because '[ускорен]' in the glossary entry is an optional word.
- `site/content` 481847bdfcbe02c3: Already uses the glossary term in 'с бърз ход' for the rapid infeed; the checker missed it because '[ускорен]' in the glossary entry is an optional word.
- `site/content` fb99e07c77c4ff6b: Already uses the glossary term: 'бърз ход' is 'бърз [ускорен] ход' without the bracketed optional word; the checker matched the brackets literally.
- `site/content` 67db7e8495228a70: Already uses the glossary term: 'бърз ход' is 'бърз [ускорен] ход' without the bracketed optional word; the checker matched the brackets literally.
- `site/content` c494ddb96f51b0ae: Face is the milling operation here; the glossary word "струговам челно" means facing on a lathe, so "челно фрезоване" is the correct term. (other sense: facing)
- `site/content` 400c6ff9d28f031e: The component is an element of a turning tool assembly (holder, sleeve, adapter); "детайл" would read as the workpiece, so "компонент" is correct. (other sense: component)
- `site/content` 2f3ea8f896fb452e: The component is an element of the tool stack that gets a lathe body; "детайл" would read as the workpiece, so "компонент" is correct. (other sense: component)
- `site/content` 7525b96d69997f78: The component with the bore is a sleeve or adapter of the tool assembly; "детайл" would read as a workpiece with a bore, so "компонент" is correct. (other sense: component)
- `site/content` ca98eee57338e26f: "rapid" is already translated with the glossary term as "бърз ход" (three times); the checker missed it because the glossary entry has the optional word "[ускорен]" in brackets.
- `site/content` 1c0bf4e02d1f8bd9: "a rapid" is already translated with the glossary term as "бърз ход"; the checker missed it because the glossary entry has the optional word "[ускорен]" in brackets.
- `site/content` 9abf686be04563b5: "stock" occurs only in app names that stay in English: the option **Set stock and WCS now** and the Stock page; the sentence does not use it as a running shop term. (other sense: stock)
- `site/content` e43a951767aa378c: Already uses the glossary term: 'бързия ход' is the definite form of 'бърз ход'; the checker missed the inflection and the bracketed variant.
- `site/content` bf3e9511b3cfe5cb: Already uses the glossary term: 'за бърз ход' is 'бърз [ускорен] ход' without the optional bracketed variant.
- `site/content` be8c89bd0209162d: 'Tool components' are the elements of a tool stack (cutter, holder, extension), not parts of an assembly model; 'детайл' would read as the workpiece, so 'компоненти' stands. (other sense: component)
- `site/content` 1938cbafe4cbe163: 'Component stack' is the stack of tool elements (cutter, holder, extension), not parts of an assembly model; 'детайл' would read as a stack of workpieces, so 'компоненти' stands. (other sense: component)
- `site/content` 6ccbcf6b133708be: 'Component stack' is the stack of tool elements (cutter, holder, extension), not parts of an assembly model; 'детайл' would read as a stack of workpieces, so 'компоненти' stands. (other sense: component)
- `site/content` ee27781212f10bd6: "component stack" is a tool holder built from stacked holder elements, not a part placed in an assembly; "детайл" would read as the workpiece, so "компонента" stands. (other sense: component)
- `site/content` 2034ee52a497e652: "component stack" is a tool holder built from stacked holder elements, not a part placed in an assembly; "детайл" would read as the workpiece, so "компонента" stands. (other sense: component)
- `site/content` 4670dddd059e7d4b: "Contour" occurs only in the operation names 5-Axis Contour and 2D Contour, which stay in English.
- `site/content` 7fe68f312a9c0328: The datum here is a placement position (X, Y, Z and three turns) where the fixture goes in the setup, not a reference plane on a part; 'базисна равнина' (datum plane) would be the wrong sense, and 'базовата точка' is right. (other sense: datum)

Read 3 also declared another sense for the components of a tool stack in more segments (14 uses in `site/content`): `компонент`, not `детайл`.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 106 uses, 90 ok, 13 other sense, 3 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 1644 uses, 1427 ok, 163 other sense, 54 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 438 | 3181327 | 3574419 | 1008338 | 23.17 | 94 |
| glossary | 56 | 224 | 326529 | 757532 | 26787 | 3.30 | 6 |
| read1 | 102 | 408 | 2401828 | 3066499 | 155283 | 22.94 | 28 |
| read2 | 102 | 408 | 2330647 | 3047457 | 116233 | 21.58 | 20 |
| retry | 23 | 92 | 171530 | 354440 | 20504 | 0.93 | 3 |

Wall time: 2026-12-23 13:00 PST to 2026-12-23 13:44 PST. List price is what the tokens would cost on the API; the run used a subscription. Read 3 and read 4 are not in this table.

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
| 2, all 183 segments | 0 / 11 / 4 / 3 |
| 3, 37 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `03dc75ef`: "pointed drill" was "sharp drill"; "pattern" was not the decided word; end mill and bull mill named differently from other segments.
- `54bd2f2c`: "Z stop" and "upper stop" read as a physical limiter; they mean the end of Z travel.
- `900ff88b`: "speed" was the general word, readable as feed; it is spindle speed. "no ... no ... no" made clear.
- `7d46d595`: "before any motion" read as "before each motion".
- `fa5dcdbb`: "runs onto the part" said that the lead goes into the part.
- `413ecf4c`: "plunges under it" lost that the pose is kept down to the part; "C stamp" read as a fixed C.
- `8cc602e6`: "The heights stay the radial part" was a literal calque without sense; heights mean only the radial distance.
- `23b285a1`: "part turned about Y" read as already rotated, not as a part that rotates about Y.
- `5b4707d5`: Face mill lead angle was the tool tilt term; "bridged hole" read as hopped over, the opposite of no lift.
- `ca48b5b6`: "round face" read as circular; it means a curved face.
- `5fe489ae`: "field engine" was a meaningless "field module"; it stores the stock as a field of heights.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 106 uses, 90 ok, 13 other sense, 3 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 1679 uses, 1458 ok, 166 other sense, 55 violations.
- Violations in the segments of this run: 2 ("rapid" 2). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. The final pass found the aorist "прочете" where the present "чете" belongs; it was corrected, and the page rebuilt.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/bg.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/bg.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "колкото" ("as many as") -> "както" ("as"), and "блокове `G03`" word order.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 108 uses, 91 ok, 14 declared another sense, 3 violations.

This is not a native review. Tokens and time were not recorded.
