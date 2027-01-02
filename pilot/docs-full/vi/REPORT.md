<!-- provenance: report of the full docs translation run (xlate-vi-job); made by the driver, our own text. -->
# CamCraft docs in Vietnamese: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/vi` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/vi/user-guide` and `pilot/docs-full/vi/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/vi-wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages with a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3. It was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 14 class A in 5157 warning segments (0.27 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 11 / 12 (21) | 3 / 2 (4) | 0 / 1 (0) | 0 / 4 |
| site/content | 4770 | 4770 | 0 | 62 / 115 (174) | 11 / 18 (25) | 5 / 7 (12) | 13 / 92 |

The first version of this table had 4741 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate, so no segment was open before read 3.

## Read 3

A third meaning read (2026-12-23 and 2026-12-24) by Claude Opus readers (`claude -p`, no tools) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3596 of the
  5271 segments with words (301 of `docs/user-guide`, 3295 of `site/content`), in 45 parts of 79 or 80, one reader for each
  part. Each reader had `rules.md` and a list of 26 returning errors, and had to name the critical words of every segment in
  both languages. A script checked that no segment is missing; one part was read again because one was.
- **Search after the read:** a script looked for the faults that the readers had named in all 5271 segments.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 5 | 8 | 12 |
| Same faults in other segments, and the axis fault, found by the search | 35 | 64 | 99 |
| Read 4 | 0 | 9 | 9 |
| Same faults as in read 4, in other segments | 0 | 2 | 2 |
| The 11 segments changed after read 4, read again by one more reader | 1 | 0 | 1 |

Each correction was compared with the English before it was applied; several got other words than the reader proposed. All
went through `plan` and `apply`; none was refused. In all, 149 segments have a new text; 30 of them only lost a capital
letter in the middle of a sentence (*Cắt*, *Kích thước*) and are not in the table.

- **A, *không* as "zero" or "empty" that reads as "not"** (3 segments named, 7 from the search). "Air is skipped only before a level's
  first cut" read as "not only"; "a nonzero taper is refused" read as "is not refused"; tool number "zero means the position
  in the list" read as "the number does not mean". Now *số không*, *vùng không có phôi*, or another order of the words.
  7 more segments with a weaker form, or with the old word for air, count as B.
- **A, clearance as a height** (5 named, 28 from the search): *khoảng hở* is a gap. The clearance height, plane, radius and
  cylinder are now *chiều cao / mặt phẳng / bán kính / trụ an toàn*, the words that most pages already had. The readers gave
  this fault A twice and B three times, so all repeats count as A here. *Khoảng hở* stays for a real gap.
- **B, axis of rotation** (from the search, not named by the readers): *trục toạ độ* is a coordinate axis. For the axis of a
  bar, a rotary or a spindle the text is now *trục*, *trục quay* or *đường tâm*. X, Y and Z, and most named machine axes, keep
  *trục toạ độ* (since the review below, the rotary axes A, B and C do not).
- **B, boring** as *doa* (reaming): 2 named, 5 from the search. Now *tiện lỗ*, the word of the Drill page. The word list
  has *doa lỗ* for *boring*, so 2 segments declare another sense.
- **B, STEP facet budget** as a budget of steps: 1 named, 2 from the search.
- **B, clamp of a rotary axis** that read as the clamp of the part: 1 segment.
- **Not taken:** one reader wanted to remove the sentence of the notice that says that the shop terms are less certain. It is
  there on purpose.

**Limit of the read:** the readers had read the 7 segments of class A with *không* that only the search found, and had not
named them. So a fault of this kind can still be in a segment that was read.

## Read 4

The readers named 5 of class A. With the same faults in other segments there are 40, more than 10, so new readers read 1725
segments again, in 22 parts: the segments of the read 3 list on the 16 pages with a class A fault, and all segments that read
3 had changed. Their list of errors also had the new faults of read 3. They found 0 of class A and 9 of class B: "larger by
0.10 mm" that read as "larger than 0.10 mm" (`c65bfb27ff80baa9`), two more *không* (one was a new text of read 3), rotary
axes that go to zero as "to the origin", a peck of a tap as peck drilling, an unknown retract height, a sentence about side
wear that the English does not have, and the C axis twice. All 9 were applied, and 2 repeats.

One more reader read these 11 new texts and named one, class A: "to the zero position at the start of each section" read as
"to a position that is not at the start". Corrected there and in 2 other segments (*vị trí số không (zero)*). These last 3
texts were checked by the tool and by the agent that ran the reads, not by one more reader.

Not read a third time: 1674 of the 1675 segments that the script did not list. This is not a native review.

**For the native reader:** *số không (zero)* is clear but heavy; a digit would be shorter, but the rules permit no digit that
the English does not have.

## After the reviews of the pull request

138 segments have a new text (2026-12-24), each compared with the English by the agent that wrote it; no other reader has
read them. The tool and the search over all segments found the places that the reviews did not name.

- **Word list:** it moved from this folder to `pilot/docs-i18n/vi-wordlist.tsv`, because `scripts/site/docs_full.py` stops at
  a file that is not a part of the guide.
- **Radial plunge** (7 segments of the multi-axis operations): *ăn dao dọc trục* (axial) together with "radial" is now *ăn dao
  hướng tâm* or *ăn dao theo đường bán kính*. A plunge that the English does not call radial keeps *ăn dao dọc trục*.
- **Rotary axes:** the axes A, B and C, a 4th axis and a tilting axis are *trục quay* or *trục*, not *trục toạ độ*.
- **The Browser panel of the app** is *khung Browser* or *cây Browser*, as the segments that describe the panel already had it.
  *Trình duyệt* is only the web browser now.
- **Stray capitals:** *Vật liệu* in the middle of a sentence, 7 segments. A search found no other.
- **Jaws:** a vise jaw is *hàm* (*hàm tĩnh*, *hàm di động*), a soft jaw *hàm mềm*, and *chấu kẹp* is only a chuck jaw. The word
  list has these words now; *hàm tĩnh* and *hàm mềm* have no source of their own, and its notes say so.
- **Operation names:** the headings and the lists of the operations have the English name of the app in brackets. The milling
  Bore is *phay lỗ*, not *tiện lỗ*. The heading "Bore" is one segment for the milling and the turning page, so it is the
  neutral *Gia công lỗ (Bore)*.
- **"At least 1 rpm"** in a refusal: the gloss has the number again, as a word.

40 of these segments now declare another sense, for these reasons: *axis* is a rotation axis, the axis of the stock or a
tilting machine axis (27 segments); *bore* is the milling operation Bore (8); *plunge* is radial (5).

## Glossary flags kept, with the reason

The remarks below about a stray capital in *Cắt* are closed: see "Read 3".

- `docs/user-guide` e56744d6c29ea158: "profiles" here are machine profiles (settings records that state X/Y travel limits), not part outlines; "hồ sơ máy" is right and "biên dạng" would be wrong. (other sense: profile)
- `docs/user-guide` 0a6aaadf6b265acc: "Contour" occurs only in "Wire Contour", the name of the app operation, which stays in English. (other sense: contour)
- `docs/user-guide` 5afdb394c1d8057f: "bore" here is a hole in the model that a milling contour cuts in bands, not the boring operation; "tiện lỗ" names single-point boring/turning and would be wrong, "lỗ" is right. (other sense: bore)
- `docs/user-guide` d40cdfbdb2daeeb9: "Bore" is the name of a CamCraft operation here, kept in English with a short gloss; the text does not say it uses a single-point tool, and "tiện lỗ" (literally turning a hole) could suggest a lathe operation on this milled plate, so the general "khoét lỗ" stands. (other sense: bore)
- `site/content` c59d09d2ea3acb10: "Pocket floor" is the name of one operation in the job, quoted in the prompt the user types; it must match the name in the app, so it stays in English. (other sense: pocket)
- `site/content` 914f381d12643817: The axis here is the part's cylinder axis that is being aligned, not a coordinate axis; "trục toạ độ" would say that flip reverses a WCS or machine axis, which the last sentence denies. "trục" is correct. (other sense: axis)
- `site/content` dc0e2395e017ec8a: "exit" here is the end of a hole that opens into empty space (a floor result), not the tool leaving the material; "ra dao" would be a wrong lead-out sense. (other sense: exit)
- `site/content` 15c4a1fabf3497d7: "Setups" occurs only as the name of the app page ("On the Setups page"), so it stays in English; the segment does not speak of a clamping as such. (other sense: setup)
- `site/content` d9bb6b8a02cd2485: "offset" here is the work offset (G54 and similar), translated as "gốc tọa độ phôi" / "điểm gốc phôi"; the only glossary word "bù chiều dài dao" means tool length offset and would be technically wrong. (other sense: offset)
- `site/content` ddbe3116657b9a0b: datum here is the work zero (preset) that control cycle 247 sets, not a reference feature that dimensions are measured from; "điểm gốc tọa độ" says this, while "chuẩn" can read as a datum feature on the part. (other sense: datum)
- `site/content` e5a87a187ae0fa43: "Surface finish" here is the surface quality (roughness) of the part, not the finishing pass; "tinh" would read as finish machining, and "độ hoàn thiện bề mặt" says the right sense. (other sense: finish)
- `site/content` 795b63ab45293cd3: "from start to finish" means from beginning to end ("từ đầu đến cuối"), not a finishing pass, so "tinh" would be wrong. Separate from the flag: "Cắt" has a stray capital in "mỗi lần Cắt". (other sense: finish)
- `site/content` 47de7fe1533581f4: "the axis" is the centre line of the bar that it turns about, correctly "đường tâm của thanh"; "trục toạ độ" means a coordinate axis and would be the wrong sense. Separate from the flag: "Cắt" has a stray capital in "đường Cắt". (other sense: axis)
- `site/content` 7dfbdcf9778363dd: Here 'allowance' is the deviation the gouge check permits, not stock left for a later operation; 'lượng dư' would be the wrong sense, 'mức sai lệch cho phép' is right. (other sense: allowance)
- `site/content` 4a211dffd50d9858: 'Axis controls' are the app's options for the rotary axis of the operation; 'trục toạ độ' means a coordinate axis, so plain 'trục' is right. (other sense: axis)
- `site/content` 71f76d16046ada99: 'Along the axis' is along the axis of rotation of the part; 'trục toạ độ' means a coordinate axis, so 'trục xoay' is right. (other sense: axis)
- `site/content` 93dc0a3245e76c29: 'Along the axis' (twice) is along the axis of rotation of the bar; 'trục toạ độ' means a coordinate axis, so 'trục xoay' is right. (other sense: axis)
- `site/content` 3d0eaece08e7ebad: "any part of the stock" means any portion or area of the stock, not a finished piece; "bất kỳ phần nào của phôi" is right and "chi tiết" would be wrong. (other sense: part)
- `site/content` dcfa88055519bf91: "part" here is a machine component in the machine file's parts tree (a rotary body with an axis and travel), not a workpiece; "chi tiết" would name the machined piece, so "bộ phận máy" is right. (other sense: part)
- `site/content` 106c18984a5e73ac: The axis is the rotation axis fitted to the part, correctly 'trục quay'; 'trục toạ độ' means a coordinate axis and would be wrong. (other sense: axis)
- `site/content` baf8463af3a36f88: The axis is the rotation axis or centre line of the turned part, correctly 'trục quay' and 'trục chi tiết'; 'trục toạ độ' means a coordinate axis and would be wrong. (other sense: axis)
- `site/content` 2df73872f5279209: The fitted axis is the rotation axis fitted to the part, correctly 'trục quay'; 'trục toạ độ' means a coordinate axis and would be wrong. (other sense: axis)
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in "Rotary Contour", the name of an operation in the app, which stays in English; the segment does not use the word as a shop term. (other sense: contour)
- `site/content` c1756c39ece1e257: axis here is the centre line of the bar or part, which the work stands on or turns about; 'trục toạ độ' means a coordinate axis and would be wrong, 'trục' is right. (other sense: axis)
- `site/content` 8dd9a5b914592d0e: the fitted axis is the rotation axis fitted to the part, not a coordinate axis ('trục toạ độ'); 'trục quay' is right. (other sense: axis)
- `site/content` ab1f143fae8f2445: the axis is the rotation axis that Rotary Offset works around, not a coordinate axis ('trục toạ độ'); 'trục quay' is right. (other sense: axis)
- `site/content` 69f2a6299f5305d3: bore is a round hole that the helix goes around, while 'tiện lỗ' names the boring operation, so 'lỗ tròn' is right; 'no part of an entry' means no portion of the entry move, not a workpiece. (other sense: bore, part)
- `site/content` 34579d176678f0af: finishes is a verb here: each level completes its walls with a closing ring; 'tinh' would read as a finishing pass or operation, so 'hoàn tất' is right. (other sense: finish)
- `site/content` 0f859b1308eb6589: "feeds around the rest" is a verb (the tool keeps moving in feed motion around the rest of the turn), not the feed rate value that the glossary nouns name; "vẫn chạy dao quanh" says this correctly. (other sense: feed)
- `site/content` ca14209dbaf22506: Axis mode is about how the tool/machine axes move in a multi-axis operation; 'trục toạ độ' means a coordinate-system axis and would mislead, while 'trục' is the normal word for a machine axis. (other sense: axis)
- `site/content` 30e313325f0bc053: Component here is a physical part of the machine (head, table, cable), not a part placed in a CAD assembly; 'chi tiết' would read as the workpiece, while 'bộ phận' is the right word. (other sense: component)
- `site/content` 26925375e2142a88: "bores" here are round hole features whose wall a 2D milling contour follows; "tiện lỗ" names the single-point boring process, so "lỗ tròn" is right. (other sense: bore)
- `site/content` a7a226cffd7bb61a: "Blind-bore rim" is the edge of an existing blind hole on a milling page; "tiện lỗ" names the boring/turning operation, so "lỗ kín" is the right word. (other sense: bore)
- `site/content` ae33d25f4597a74e: "bore" here is the existing hole that a milling contour runs inside, not the boring process; "tiện lỗ" names the act of boring with a single-point tool, so "lỗ" is correct. (other sense: bore)
- `site/content` f1d4cef1b91cab83: "bore" here is the inner opening of a hollow boss (a shape on the part), not the boring operation; "tiện lỗ" means to bore a hole with a single-point tool, so "lòng lỗ" is right. (other sense: bore)
- `site/content` 591e6811f41c6f24: 'feeds down to cut depth' is a verb (the tool moves down at feed), correctly translated as 'tiến dao xuống'; the glossary words name the feed rate value, which the English does not mention here. (other sense: feed)
- `site/content` 59f4c74d03f99873: "part of a slot" means a portion (phần), not a workpiece; "feeds" is a verb of cutter motion (tiến ngang, đi ngược ra), not the feed rate that the glossary words name. (other sense: part, feed)
- `site/content` 0b9fe0ce12b7bbc5: This is the internal thread of a tapped hole: its minor diameter is at the thread crest, while 'đường kính chân ren' (root diameter) would be the major diameter there and give a wrong drill size; 'đường kính trong của ren' is the correct term. (other sense: minor diameter)
- `site/content` 723ee65a934a9086: The message appears to come from the Bore operation, which mills the hole with an end mill, not a single-point tool; since the review below the text is 'Phay lỗ (Bore)', the name of the operation. (other sense: boring)
- `site/content` b30797e86b554c70: pocket: only in the operation name '3D Pocket', which stays in English; offset: only in the option name 'Offset rings' (parallel rings of the path), while the glossary word means tool length offset, the wrong sense here. Not a glossary matter, for review: 'nơi đĩa dao đã được làm sạch' can read as t (other sense: pocket, offset)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is; the segment names no cutting action. (other sense: cut)
- `site/content` 274195dc5a3db251: "Actual datum" is the work zero set on the control, so "gốc tọa độ phôi" is right; "chuẩn" would read as a reference surface or datum feature on the part. (other sense: datum)
- `site/content` 8c1bcfaf3c25142a: "feeds down" is a verb (the electrode advances to the burn depth), not the feed rate the glossary means; "tiến dao xuống" is the matching verb form, in contrast to "chạy nhanh" for the rapids. (other sense: feed)
- `site/content` 80521adc53e4c5c7: "bore" is the round hole that the probe measures, however it was made; "tiện lỗ" names the boring operation, so "lỗ" is right. (other sense: bore)
- `site/content` e3f3c9d268f9dced: "Bore centre" is the centre of a probed hole; "tiện lỗ" would read as the centre of a boring operation, so "Tâm lỗ" is right. (other sense: bore)
- `site/content` 8be488e20dcda2b5: "bore" is the probed hole as a feature, paired with the boss; "tiện lỗ" names the boring operation. (other sense: bore)
- `site/content` cca35acc2f3c0ce4: "bore" is the probed hole whose centre error is reported; "tiện lỗ" names the boring operation. (other sense: bore)
- `site/content` 136b8d1fd758872d: "Bore centre" is the centre of a probed hole; "tiện lỗ" names the boring operation, so "Tâm lỗ" is right. (other sense: bore)
- `site/content` a6d7f8459be411b6: "bore" is the probed hole whose diameter is measured; "tiện lỗ" names the boring operation. (other sense: bore)
- `site/content` 9afb5f33e2dd5ab6: "bore" is the probed hole whose size error is reported; "tiện lỗ" names the boring operation. (other sense: bore)
- `site/content` 706c6e4fa5f64fde: On this turning page the plunge can be radial (grooving, parting along X); "ăn dao dọc trục" says axial infeed, so the neutral description with "plunge feed" in brackets stands. (other sense: plunge)
- `site/content` 5b139e02df4f3f47: The blade flanks are the two side faces of the parting blade ('mặt bên'); 'mặt sau' is the clearance face behind a cutting edge, a known error. (other sense: flank)
- `site/content` c91c6ec75f1ffbf2: The axis is the lathe's rotation centreline ('đường tâm quay'); 'trục toạ độ' means a coordinate axis. (other sense: axis)
- `site/content` 264041bc7cf76650: On this turning page the tool plunges into the profile at the end of the window; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` e8231c48e2f66858: The axis is the rotation axis of a revolved part ('trục quay'); 'trục toạ độ' means a coordinate axis. (other sense: axis)
- `site/content` 480bc88d36c2a633: The shell is the layer of material that the ball nose clears ('lớp'), not the CAD feature that hollows a solid. (other sense: shell)
- `site/content` d1e3fa1183cb6df1: A grooving blade plunges radially into the bar; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` f53a6fa6f4efb6de: A grooving blade plunges radially into the bar; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` afe13d36f18839a1: This is the feed of a turning plunge, which is radial for a groove; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` 95e6656b0b940292: The blade plunges radially to the groove floor; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` 266a2d742d62c20b: The blade plunges radially to the groove floor; 'ăn dao dọc trục' means an axial infeed and gives the wrong direction. (other sense: plunge)
- `site/content` 0052848801b1e5b9: The axis is the bar's rotation centreline that the blade tip reaches ('đường tâm quay'); 'trục toạ độ' means a coordinate axis. (other sense: axis)
- `site/content` c52e74bf06f6b4ec: "part" is the verb here (to part off, cut off the bar), correctly given as "cắt đứt"; the glossary "chi tiết" is the noun for a workpiece. (other sense: part)
- `site/content` eef167928871126b: "plunge feed" is the feed rate for the tool entering the thread cut on a lathe, which is a radial move in X; the glossary "ăn dao dọc trục" says axial and would be wrong. The text has "ăn dao" without the axial direction. (other sense: plunge)
- `site/content` 8a1e1a5851add092: "does not fit a pitch" means the insert is too wide for the pitch, not a mechanical fit of mating parts ("lắp ghép"); "axis" is the centerline of the bar ("đường tâm"), not a coordinate axis ("trục toạ độ"). (other sense: fit, axis)
- `site/content` 96efb1dfdaf2e827: "axis" is the centerline of the turned part ("đường tâm"), not a coordinate axis ("trục toạ độ"). (other sense: axis)
- `site/content` 8bdcac1df6d62e71: "the crown that fits the valley" means the crown shape matches the valley ("khớp với"), not a mechanical fit of mating parts ("lắp ghép"); "axis" is the centerline of the bar ("đường tâm"), not a coordinate axis ("trục toạ độ"). (other sense: fit, axis)
- `site/content` fd4ed86e9b255094: "solid on the axis" means solid at the centerline of the turned part ("đường tâm"), not on a coordinate axis ("trục toạ độ"). (other sense: axis)
- `site/content` c66c95d7cfbb422f: "axis" is the centerline of the bar and hole ("đường tâm"), not a coordinate axis ("trục toạ độ"). (other sense: axis)
- `site/content` d818f5b115b9e2f9: "entry" here is an entry of the glossary page ("see that entry"), correctly translated as "mục"; it is not the tool entering the material, so "vào dao" would be wrong. (other sense: entry)
- `site/content` 2f7cd5fa839fa260: Bore is the name of a milling operation that cuts in rings; 'tiện lỗ' is boring with a single-point tool, the wrong process here. (other sense: bore)
- `site/content` 0a21e171af4ab2fa: Helical Bore is a milling operation with an end mill on a helix; 'tiện lỗ' (single-point boring) is the wrong process. (other sense: bore)
- `site/content` c12ce37dc5a68818: Helical Bore is a helical milling operation; 'tiện lỗ' (single-point boring) is the wrong process. (other sense: bore)
- `site/content` 2adb86149f35a42d: The pecks are steps of a tapping cycle; both glossary words mean peck drilling, which is the wrong cycle here. (other sense: peck)
- `site/content` 23e032b79f19a45d: The peck is the step of a chip-break tapping cycle; both glossary words mean peck drilling, which is the wrong cycle here. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: This is the fix for the tapping cycle without a peck depth, so the peck is a tapping step; both glossary words mean peck drilling. (other sense: peck)
- `site/content` b1935101b6e97401: The bore is the mounting hole that holds the bar, not a boring operation or a bored hole in the part; 'tiện lỗ' names the operation. (other sense: bore)
- `site/content` 5654548c4b9b62f3: The bore stop is the stop in the mounting hole that holds the bar; 'tiện lỗ' names the boring operation. (other sense: bore)
- `site/content` d440b64c08abcd5c: The axis is the centreline of the root component ('trục tâm'); 'trục toạ độ' is a coordinate axis. The bore is the mounting hole for the bar. (other sense: axis, bore)
- `site/content` 98a87bc4de1d7350: The bore is the mounting hole in the adapter; 'tiện lỗ' names the boring operation. The axis is the centreline of the root, not a coordinate axis. (other sense: bore, axis)
- `site/content` 9eada0432b625455: The axis is the centreline of the bar, bore and root ('trục tâm'); 'trục toạ độ' is a coordinate axis. The bore is the mounting hole for the bar. (other sense: axis, bore)
- `site/content` 8826ff9ee814e6d1: "bore" here is the mounting hole of the holder that the boring bar sits in, not the boring operation or a bored hole in the part; "tiện lỗ" (to bore by turning) would be wrong, "lỗ lắp" is right. (other sense: bore)
- `site/content` 60a3c2fa1cd335c8: "bore" here is the mounting hole of the holder that the boring bar sits in, not the boring operation or a bored hole in the part; "tiện lỗ" (to bore by turning) would be wrong, "lỗ lắp" is right. (other sense: bore)
- `site/content` c0dfc4d273410842: "any part of the stock" means a portion of the stock, not a finished workpiece; "phần nào của phôi" is right and "chi tiết" would be wrong. (other sense: part)
- `site/content` 25ccf8f6541149db: "Stock" occurs only as the name of the app's Stock page, which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` f6ec5c8b6d1d9737: "Rotary axis" is a rotating machine axis, correctly "trục quay"; the glossary word "trục toạ độ" means a coordinate axis (a reference line) and would be the wrong technical sense here. (other sense: axis)
- `site/content` 86d80ab4af3c3068: "declared finish" here is the collective name for the declared chamfers, deburrs and marks of the sentence before, not a finishing pass to size; "tinh" would point to a finishing pass, and the text names the three items correctly. (other sense: finish)
- `site/content` be8c89bd0209162d: "Tool library" here is the on-screen name of the old dock tab (same label as the window in token 2), not the general shop term, so it stays in English like the other app labels. (other sense: tool library)
- `site/content` d8e3214d89768547: "ER collet chuck" is a milling tool holder that clamps the tool with a collet, not a jawed lathe chuck (mâm cặp) or a drill chuck (đầu kẹp mũi khoan); "đầu kẹp dao dùng ống kẹp ER" is the right sense. (other sense: chuck)
- `site/content` 7cc382ca03c8d5aa: An ER collet chuck here is a milling tool holder on a spindle taper; 'mâm cặp' is a jawed lathe chuck and 'đầu kẹp mũi khoan' a drill chuck, so both are the wrong sense. 'đầu kẹp dao dùng ống kẹp' is right. (other sense: chuck)
- `site/content` 5783bbb3ad67bd79: A shrink-fit chuck is a tool holder that grips the shank by heat shrinkage, with no jaws; 'mâm cặp' (lathe chuck) and 'đầu kẹp mũi khoan' (drill chuck) are the wrong sense. 'Đầu kẹp dao co nhiệt' is right. (other sense: chuck)
- `site/content` 438ccd7f680ee75b: A hydraulic expansion chuck on HSK-A63 is a tool holder with an expanding sleeve, not a jawed lathe chuck ('mâm cặp') or a drill chuck ('đầu kẹp mũi khoan'). 'Đầu kẹp dao giãn nở thủy lực' is right. (other sense: chuck)
- `site/content` 92ad4e6f58724899: An ER chuck is a collet tool holder in a tool stack, not a jawed lathe chuck ('mâm cặp') or a drill chuck ('đầu kẹp mũi khoan'). 'đầu kẹp dao ER' is right. (other sense: chuck)
- `site/content` edc6084822f90412: 'The two points on the axis' means the holder's own centre line (radius 0); 'trục toạ độ' is a coordinate axis, the wrong sense. 'đường tâm của bầu kẹp dao' is right. (other sense: axis)
- `site/content` cb56936ecb42a1f2: 'The sleeve's axis' is the centre line of the VDI sleeve; 'trục toạ độ' is a coordinate axis, the wrong sense. 'đường tâm của bạc' is right. (other sense: axis)
- `site/content` 91d701a2e5ab766d: "through-cut allowance" is how far the cut may go into the spoilboard, not stock left on the part; "lượng dư" would be the wrong sense, and "độ sâu cho phép" is right. (other sense: allowance)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 618 uses, 494 ok, 124 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9154 uses, 7841 ok, 1313 other sense, 0 violations.
- These are the numbers after the reviews. The glossary of the count is a copy of `data/glossary` with `pilot/docs-i18n/vi-wordlist.tsv` as its `vi.tsv`, as in the first run. Without that file the tool enforces fewer words and counts 211 and 3197 uses, also with 0 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 438 | 3592598 | 3902495 | 1117367 | 25.94 | 100 |
| glossary | 46 | 184 | 303297 | 646653 | 32806 | 3.21 | 6 |
| read1 | 103 | 412 | 2621836 | 3225768 | 212285 | 25.87 | 29 |
| read2 | 103 | 414 | 2517541 | 3231088 | 139044 | 23.57 | 21 |
| retry | 32 | 130 | 314936 | 575893 | 35724 | 1.67 | 4 |
| read3 | 45 | 90 | 1301582 | 119600 | 320147 | 16.84 | 36 |
| read4 | 22 | 44 | 678077 | 42218 | 170717 | 8.85 | 19 |
| wordlist | 7 | 134 | 825379 | 4058259 | 181940 | 14.88 | 29 |

The rows read3 and read4 count the accepted answers only, without one repeated part and the last reader.

Wall time of the first run, without reads 3 and 4: 2026-12-23 19:14 PST to 2026-12-23 22:56 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 150 segments | 0 / 2 / 4 / 4 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `54bd2f2c`: Spindle-stopped condition read "since the start, after an M5"; now since the start, since an M5 or since a tool change.
- `49a91850`: "How much of the hole has no thread" read "which part"; also false other-sense declaration of "pitch" removed (text says "bước ren").

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 212 uses, 167 ok, 45 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 3247 uses, 2744 ok, 503 other sense, 0 violations.
- Violations in the segments of this run: 0.

Open for a native reader: Bull-nose has two terms on older pages. A flute has three words, by context.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/vi.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/vi.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed word order "các `G03` dòng" -> "các dòng `G03`" and "một từ chối" -> "thông báo từ chối".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 214 uses, 168 ok, 46 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
