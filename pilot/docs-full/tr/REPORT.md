<!-- provenance: report of the full docs translation run (xlate-tr-job); made by the driver, our own text. -->
# CamCraft docs in Turkish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`. The first run (2026-12-23) used `8384d13d6b`; the
  164 segments that were new after it are in [Refresh of 2026-12-25](#refresh-of-2026-12-25). The other sections are about the
  first run.
- Memory: `pilot/docs-full/memory/tr` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/tr/user-guide` and `pilot/docs-full/tr/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages with a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 11 class A in 5113 warning segments, 0.22 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 5 / 5 (10) | 1 / 2 (3) | 0 / 1 (1) | 2 / 3 |
| site/content | 4726 | 4726 | 0 | 42 / 81 (123) | 10 / 21 (30) | 7 / 17 (24) | 8 / 63 |

The first version of this table had 4697 accepted and 29 still refused for `site/content`. These 29 are the segments that the
site shares with the user guide: they were stored from there. `status` gave 0 segments to translate before read 3, so none was open.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs: that command was not permitted in the session. At most 5 ran at a time.

- **What was read:** a script listed each segment whose English has a warning, refusal or failure word; `only`, `not`, `never`,
  `must`, `may`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a limit; or
  `clamp`, `jaw`, `spindle`, `rapid`, `plunge`, `retract`, `clearance`, `collision`, `gouge`, `offset`, `override`, `air` and the
  like. That is 3419 of the 5227 segments with words (287 of `docs/user-guide`, 3132 of `site/content`), in 43 parts of about 80,
  one reader for each part.
- **The readers' log:** each reader had `rules.md` and a list of 24 returning errors (from the reports of the other languages, and
  usual mix-ups), and wrote for each segment the critical English words and the Turkish words that carry them. A script checked
  that no segment is missing in the logs and that the Turkish words are in the text.
- **Test of the reader:** 24 faults (a lost "yalnızca", önce/sonra, üstünde/altında, en az/en fazla, a lost negation and so on) were
  put by a script into copies of 2 parts in which the readers had found nothing. Fresh readers found 24 of 24 and named nothing
  else. These faults are plainer than some real ones.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 7 | 18 | 25 |
| Same faults in other segments, and two references to headings, found by a search | 0 | 7 | 7 |
| Read 4 | 0 | 2 | 2 |

Each correction was compared with the English before it was applied; none was rejected, and two got other words than the
reader proposed. All went through `plan` and `apply`; none was refused by the checks.

- **A, "holds the post" as a delay:** `bekletir` says that the post waits. The English says that it is blocked. Now `engeller`. The
  readers gave the same fault A in 7 segments and B in 7 others. A search after the read found no more. In one of the 7 (stock
  that a ball cannot reach) a condition was also wider than in the English.
- **B, clearance as a height:** a move to clearance, or "clearance 25 above the stock top", was `güvenlik mesafesi`, a distance. Now
  `güvenlik mesafesi yüksekliği` or `düzlemi`, as in most segments. 3 from the readers, 5 from the search, 2 from read 4.
- **B, single ones:** axis travel as axis motion (2), a clamp that an M code works as a hand-set clamp, a revolved part as a
  rotating part, the retained plate as a gripped plate, "unrolls onto a rotary" as wrapping and unwrapping, the machine-part
  collision narrowed to parts of the machine against each other, and an added explanation.
- **The two page errors of `docs/user-guide`** (references to "Group captured punches" and "Post a straight open cutoff" that did
  not give the translated heading) are closed. The heading had captured punches as caught (`yakalanan`); now held (`tutulan`), as in the text.

## Read 4

Counted evenly, the "hold" fault is 14 of class A, more than 10. So new readers read all 1158 segments of the 8 pages that had it,
listed or not (`solidcraft-camcraft-mcp`, `proving-out`, `operations-multiaxis`, `operations-2d`, `operations-3d`,
`operations-probing`, `troubleshooting`, `setups`), and the 11 segments that read 3 changed on other pages: 15 parts, after the
corrections of read 3, with the same log and check. They found 0 of class A and 2 of class B (clearance as a height again).

After read 4, two segments that said "a tool with a ball end" got the glossary word `bilye frezesi`. These 2 and the 2 corrections of
read 4 were checked by the tool and by the agent that ran the read, not by one more reader.

**Not read a third time:** the other 1528 segments. This is not a native review.

## Refresh of 2026-12-25

The English pages had 164 new or changed segments at `c39e07785e` (162 of `site/content`, 2 of `docs/user-guide`). They were
translated into the memory that reads 1 to 4 had corrected. No older record of the memory was changed or removed.

- **Draft:** Claude Opus, one `claude -p` call for each of the 8 jobs, with the translator rules, the errors that came back before
  and the current Turkish text of the same pages. The tool refused 2 of 164 answers (`6.7 %` written as `%6.7`; a text that
  starts like a list). Both were corrected by hand, and none is refused now.
- **Reads:** three, each by new Claude Opus readers (`claude -p`, at most 5 at a time), of the English beside the Turkish.
  Reads 1 and 2 had all 164 segments. Read 3 had the 140 segments that a script listed for a warning, a prohibition, `only`,
  `not`, `never`, `must`, an order, an axis, a side, a sign, a limit, a clamp, a spindle, a collision and the like; its
  readers also logged the critical words of each segment in both languages.
- **Test of read 3:** a script put 19 faults (a lost "yalnızca", önce/sonra, en az/en fazla, a turned refusal and so on) into the
  readers' copies, and one more part had the true text of these 19 segments. The readers found 18. The one that they missed is
  a dropped "asla" (never) in a clause that stayed negative.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 1 | 0 | 15 | 15 |
| Read 2 | 0 | 2 | 0 |
| Read 3 | 0 | 0 | 0 |

Each finding was compared with the English before it was applied. Class A is not above 10, so there was no fourth read.

- **B, names on the screen (7):** Cylinder, Move types, Face, Slot, Pocket, Retract, Slot Undercut and Circular were only in Turkish.
  Now the English name is there too. New table rows that name a setting are "English (Turkish)".
- **B, the machining setup as `kurulum` (6):** in the new text of the workholding page it is `bağlama`. The older pages have both
  words, and the title of the setups page is still "Kurulumlar": open for the native reader.
- **B, single ones (2):** "at generate" as "during production"; a list of threading codes that read as one item.
- **Not taken:** the readers asked for `alttan kesme` for the undercut of Slot Undercut (2 segments, in reads 1 and 2). The
  glossary and the rest of the page have `serbest kesme`, so it stays. The first report has `alttan kesme (undercut)` for the cutter
  type on another page: also open for the native reader.

Check after the refresh: `docs/user-guide` 0 page errors, 0 segments missing, 444 glossary uses, 0 violations; `site/content`
0 page errors, 0 segments missing, 6876 glossary uses, 0 violations. The 17 `cep` flags of the first run are gone, because the check
now knows `cebi`, `cebe` and `cebin`.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD |
|---|---:|---:|---:|---:|---:|---:|
| draft | 8 | 16 | 315446 | 11642 | 65612 | 3.84 |
| read 1 | 5 | 10 | 85700 | 13995 | 14411 | 0.98 |
| read 2 | 5 | 10 | 65543 | 34228 | 8226 | 0.70 |
| read 3 | 10 | 20 | 110495 | 27990 | 48120 | 1.85 |

This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` 5ae587d257605dcb: "Contour" occurs only in "Wire Contour", the name of the app operation whose condition field is meant; app names stay in English. (other sense: contour)
- `docs/user-guide` a464299f676f1561: "Contour" occurs only in "Wire Contour", the name of the app operation whose condition field is meant; app names stay in English. (other sense: contour)
- `docs/user-guide` a06de4d1b9f053d8: "cuts" is a verb here (the last band cuts its strip); the text uses the matching verb "keser" (kesmek), while the glossary word "kesim" is the noun for one cutting action. (other sense: cut)
- `site/content` 2af4b4c6a0efa926: "Cebe" is the dative of the glossary word "cep" (p softens to b before a vowel); the checker missed the inflection. "2D Pocket" is an app operation name and stays in English.
- `site/content` 6e3c905c9651ebfc: "Directory entry" is a file system record ("dizin girdisi"), not the way the tool enters the material, so "giriş" would be the wrong sense. (other sense: entry)
- `site/content` 4e053c56da6ba8fa: "feeds into" is a verb here (the shank advances into the stock), not the feed rate; "ilerliyor" is the matching verb, from the same root as the glossary word "ilerleme". (other sense: feed)
- `site/content` 38377212c241e4bf: "cebi" is the correct inflection of the glossary word "cep" (p softens to b before the possessive vowel); the checker missed it.
- `site/content` 1312fa8e8ae0e10b: "cebi" and "cebini" are correct inflections of the glossary word "cep" (p softens to b before a vowel); the checker missed them.
- `site/content` 03ab6d898f53ec60: AI contour control is a Fanuc look-ahead function (G05.1 Q1) that controls the contour; 'control' is the act of controlling, not the CNC control unit, so 'kontrolü' is right and 'kumanda' would name a unit. (other sense: control)
- `site/content` 93b155ec8a7fc892: 'cut into the part' is a verb meaning that the program gouged the part, not the noun for one cut or pass; 'parçanın içine kestiği' already says this with the verb kesmek, and the noun 'kesim' would read as a normal cutting pass. (other sense: cut)
- `site/content` 50c16d152fd7da85: "cut" is only a verb here ("without cutting the part", "must cut it"), correctly given as kesmeden / kesmesi; the noun kesim does not fit. Outside this flag: "olsa bile" (even if) in the last clause is looser than the English, which limits it to a roof the neck could pass under. (other sense: cut)
- `site/content` f9c3af57dd5c604c: Already uses the glossary word: 'cebin' is the genitive of 'cep' (p softens to b before a vowel); the checker missed the inflection.
- `site/content` 0b2b385154762855: Already uses the glossary word: 'cebi' is the accusative of 'cep' (p softens to b before a vowel); the checker missed the inflection.
- `site/content` 0549d9af614034b6: "Pocket" here is the app label in the menu path (2D tab > Pocket) and stays in English; the recess itself is already "cebin", the softened genitive of the glossary word "cep", which the checker missed. (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" here is only the app label in the menu path (2D tab > Contour), the name of the operation button, so it stays in English; the sentence has no other use of the term. (other sense: contour)
- `site/content` 6339ad1dab6691ea: "cebin" is the genitive of the glossary word "cep" (p softens to b before a vowel suffix); the checker missed the inflection.
- `site/content` 7dfbdcf9778363dd: Here 'allowance' is the tolerance the gouge check permits, not material left on a surface for a later operation; 'ek ölçü' would read as stock to leave, so 'denetimin izin verdiği pay' stands. (other sense: allowance)
- `site/content` f00a860c7febeef1: "control" here is the tilted-plane setting in the CamCraft app, not the CNC control unit; "kumanda" would wrongly point to the machine's control, and "ayarı" is correct. (other sense: control)
- `site/content` 34579d176678f0af: "cut" is a verb here ("does not cut the same seam line twice"); the text has the matching verb "kesmez" (kesmek), while the glossary noun "kesim" names one cutting action. (other sense: cut)
- `site/content` c65bfb27ff80baa9: 'cut' is only a verb here (cuts at / cuts to = keser); 'stock to leave' S is the material that remains after all finishing passes, so 'finiş payı' would name the finishing allowance A, which the segment contrasts with S; 'stock' is the material left on the part, not the raw block (ham parça). (other sense: cut, stock to leave, stock)
- `site/content` 24788dc0ea6bdcd9: "cebin" is the genitive of the glossary word "cep" (p softens to b); the checker missed the inflection.
- `site/content` a8e839f2453d2fba: "cut" is a verb both times here ("will cut", "cuts from air"), correctly translated with the verb kesmek (keseceği, kesen); the glossary noun kesim means one cutting action or the material removed. (other sense: cut)
- `site/content` 1e59fc76fcfd2ee6: pocket: 'cebe' is the dative of 'cep' (p softens to b); the checker missed the inflection.
- `site/content` 4c057bd5e62ba774: pocket: 'cebin' is the genitive of 'cep' (p softens to b); the checker missed the inflection. Not flagged, but worth a look: 'kumanda öğeleri' for app controls uses the CNC-control word 'kumanda'.
- `site/content` b3a8c37f70b674b2: air: here the empty space clear of the stock, not an air-cutting pass, so 'boş kesim' would be wrong; cut: a verb here ('cuts the band', 'cut the area'), correctly 'keser', not the noun 'kesim'. (other sense: air, cut)
- `site/content` 28291ef12c54f905: pocket: 'cebin' is the genitive of 'cep' (p softens to b); the checker missed the inflection.
- `site/content` 4b54d3d981d84838: pocket: 'cebin' is the genitive of 'cep' (p softens to b); the checker missed the inflection.
- `site/content` acb04c06249aceb4: pocket: 'cebe' is the dative of 'cep'; the checker missed the inflection. boundary: here the outline of the pocket itself, where the rings start, not a limit curve that restricts a toolpath; 'sınırlama' would read as 'restriction', 'sınır' is right. (other sense: boundary)
- `site/content` fdbc9c9a18741ff9: pocket: 'cebin' is the genitive of 'cep' (p softens to b); the checker missed the inflection.
- `site/content` 5e4567248214eff7: cut: a verb in both places ('cut the same rings', 'cut the band'), correctly 'keser'; the glossary word is the noun 'kesim'. (other sense: cut)
- `site/content` 62ed92d0bc28cb04: air: 'in air' means the edge lies in empty space clear of the stock, not an air-cutting pass; 'boş kesim' would be wrong, 'malzemesiz boşluk' is right. (other sense: air)
- `site/content` f2eecee82920be51: air: 'in air outside the stock' is the empty space where the entry goes down, not an air-cutting pass; 'boş kesim' would be wrong, 'malzemesiz boşluk' is right. (other sense: air)
- `site/content` 373eb99b1531d075: "Plunge" here is the app's option value under Entry > Type, named beside Helix, Ramp and Arc; app labels stay in English, so "Plunge girişi" is correct and "dalma" would not match the screen. (other sense: plunge)
- `site/content` 59f4c74d03f99873: 'the part of a slot' means a portion of the slot, not a workpiece; 'kısmı' is correct and 'parça' would be wrong. (other sense: part)
- `site/content` e9487a745d0a808b: 'cebin' is the genitive of the glossary word 'cep' (p softens to b); the checker missed the inflection.
- `site/content` 846ecb0a3412f4c5: 'undercut' occurs only inside the quoted program message, which must stay in English; the sentence itself does not use the term. (other sense: undercut)
- `site/content` f27c198ba6720b52: "cuts that floor flat" is a verb here; the text uses the verb of the same root ("keserek"), while the glossary word "kesim" is the noun for one cut or pass. (other sense: cut)
- `site/content` cf0862074cd6beee: "sampled boundaries" are the sampled outlines of the selected sketch chains, not a limit curve that restricts the toolpath; "sınırlama" (restriction) would be wrong, "sınır çizgileri" is right. (other sense: boundary)
- `site/content` a6a9316ba159c8dd: "connected boundary" is the geometric outline of a region in the overlap check, not a toolpath limit curve; "sınırlama" (restriction) would be wrong, "sınır çizgisi" is right. (other sense: boundary)
- `site/content` 7ce805042845b311: "grid boundaries" are region outlines rounded to the grid, not toolpath limit curves; "sınırlama" (restriction) would be wrong, "sınır çizgileri" is right. (other sense: boundary)
- `site/content` 5bc06a827934606e: "cebi" is the accusative of the glossary word "cep" (p softens to b before a vowel); the checker missed the inflection.
- `site/content` 9a914c516a415a2b: Peck here is one single step, and the field also serves the chip-break tap; 'gagalamalı delik delme derinliği' would read as the total depth of a peck-drilled hole. (other sense: peck)
- `site/content` bbf42e05fbc80368: Air here is the empty distance between the R plane and the hole mouth, not a cutting pass in air; 'boş kesim' would be wrong and 'boşluk' is right. (other sense: air)
- `site/content` 385ae123edb933ef: Peck depth here is the depth of one step of a tapping cycle; 'gagalamalı delik delme' names a drilling cycle and would be wrong for a tap. (other sense: peck)
- `site/content` a18356b442f1c8ce: Peck here is the depth value of one step and the pecks are the single steps, not the peck drilling cycle; 'gaga derinliği' and 'gagalamalar' say this. (other sense: peck)
- `site/content` bbb9beec7a18d97f: Thread here is the name of the CamCraft operation, listed with Drill and Bore, and stays in English; it is not the thread on a part. (other sense: thread)
- `site/content` 269a052f6509fb27: Bore here is the name of the CamCraft operation whose Ramp entry is described, and stays in English; it is not a hole or the act of boring. (other sense: bore)
- `site/content` 1ca927d470d08219: "cebi" is the accusative of the glossary word "cep" (p softens to b before a vowel); the checker missed the inflection.
- `site/content` 87ae94944d858cf1: "Part" occurs only inside the app field label "Bottom of Part Z", which stays in English; the sentence has no other "part" to translate. (other sense: part)
- `site/content` 48bb1ee53ddf1469: "cut into the raster" is a verb: the boundaries, faces and Do not touch items clip away part of the raster area; no tool cuts material, so "kesim" (a cutting action) would be wrong, and "içine girip bir bölümünü kırparsa" says the real meaning. (other sense: cut)
- `site/content` f84a38ce5e6514a0: "cannot cut different profiles" is the verb, correctly translated as "kesemez" (kesmek); the glossary row "kesim" is the noun for one cutting action. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts every straight stretch to size" is the verb, correctly translated as "keser" (kesmek); the glossary row "kesim" is the noun for one cutting action. (other sense: cut)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire's product name "Berco Cut", which stays as it is; no cutting action is named. (other sense: cut)
- `site/content` 6b3f339d8605929c: "dwell" is a verb here (the torch lingers at the corner as it slows), not a programmed G4 pause; "beklemez" says this, and the noun "bekleme süresi" (dwell time) would wrongly suggest a set dwell. (other sense: dwell)
- `site/content` 78567176cf274d26: The whole segment is a quoted message that the program prints, so it stays in English; contour and part are words of that message, not text to translate. (other sense: contour, part)
- `site/content` 5350a94f7d258ee3: Probe means the probing move here (how far it searches past the expected contact), not the sensor; 'tarama sistemi mesafesi' would read as a distance of the device. (other sense: probe)
- `site/content` 89549f2872840243: Already uses the glossary word: 'cebe' is the dative of 'cep' (p softens to b), which the checker missed.
- `site/content` 98dd9bbfb57ed41b: Here peck is the Q value, the depth increment of each peck, not the peck drilling operation that the glossary word names; 'gagalama adımı' is the correct term for the increment. (other sense: peck)
- `site/content` 933d984cf630f6be: Here peck is a cycle parameter in mm, the depth increment of each peck, not the peck drilling operation that the glossary word names; 'gagalama adımı' is the correct term for the increment. (other sense: peck)
- `site/content` 819b3de316c246da: "Stock" occurs only as the name of the app's Stock page, which stays in English; the raw block itself is not mentioned. (other sense: stock)
- `site/content` b2596de7044638da: Here 'undercut cutter' is a mill that cuts below an overhang (T-slot, lollipop, dovetail type); 'serbest kesme' is the turned relief groove, the wrong sense, so 'alttan kesme (undercut)' stands. (other sense: undercut)
- `site/content` 7ace5f5f293be73e: "fits" is a verb here (the insert goes into the seat, the shank into the coupling), not the noun for a fit class; the text already uses the finite verb of the same root, "geçtiğini" (geçmek), which the checker missed. (other sense: fit)
- `site/content` 9614796f3ebdbd8a: "fit" is a verb here (parts that are compatible with the selected part), not the noun for how tight a fit is; the text already uses the participle of the same root, "geçen" (geçmek), which the checker missed. (other sense: fit)
- `site/content` 7b2a393e3c942ce4: "fit" is a verb here (inserts that go into the lathe holders), not the noun for how tight a fit is; the text already uses the participle of the same root, "geçen" (geçmek), which the checker missed. (other sense: fit)
- `site/content` 1aab8e1872d880ed: "tools" here are MCP software tools that agents call, not cutting tools; "araçları" is the correct Turkish software word, and "alet" would read as a cutting tool (known error). (other sense: tool)
- `site/content` a787015ea5e4fb2a: "MCP tool" is a software command that an MCP client calls, not a cutting tool; "alet" is the cutting tool word, so "MCP aracı" is correct. (other sense: tool)

## Check (first run)

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 443 uses, 336 ok, 107 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6713 uses, 5795 ok, 901 other sense, 17 violations. All 17 are `cep` with its regular softening to `ceb-`, which the check does not see (listed above).

## Time and tokens of the first run (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 430 | 3450435 | 3627388 | 1123083 | 25.40 | 101 |
| glossary | 41 | 164 | 247629 | 558178 | 23768 | 2.57 | 5 |
| read1 | 102 | 408 | 2512275 | 3134915 | 174963 | 24.23 | 27 |
| read2 | 102 | 408 | 2428176 | 3125834 | 135011 | 22.75 | 23 |
| retry | 12 | 48 | 99856 | 195017 | 10919 | 0.53 | 1 |

Wall time: 2026-12-23 09:54 PST to 2026-12-23 10:54 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 47 segments | 0 / 1 / 2 / 0 |
| 3, 13 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: Position sentence was garbled: "the zero of the spindle nose's zero point"; now the nose's machine place when it is at the work offset zero.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 444 uses, 337 ok, 107 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6908 uses, 5989 ok, 919 other sense, 0 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Üretici* (generator) can also be the manufacturer.

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/tr.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/tr.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "(STEP bir model)" -> "(bir STEP modeli)" and natural Turkish clause order.
- 809aaedb: disambiguated "örneğin" ("for example" vs "of the example") -> "örnekteki".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 448 uses, 340 ok, 108 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
