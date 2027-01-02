<!-- provenance: report of the full docs translation run (xlate-ko-job); made by the driver, our own text. -->
# CamCraft docs in Korean: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `e2ef5d822b`, `docs/user-guide` and `site/content`. The first run used `8384d13d6b`;
  the second run used `97e7fdadf5`, the third one `e2ef5d822b`. They are at the end of this page.
- Memory: `pilot/docs-full/memory/ko` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ko/user-guide` and `pilot/docs-full/ko/site` (`build --target labs`).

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
| docs/user-guide | 530 | 530 | 0 | 2 / 4 (6) | 0 / 0 (0) | 0 / 0 (0) | 0 / 2 |
| site/content | 4726 | 4726 | 0 | 34 / 68 (102) | 4 / 24 (28) | 4 / 27 (28) | 10 / 97 |

The first version of this table had 4697 accepted and 29 still refused for `site/content`. At that commit `status` already gave
0 segments to translate and `build` left 0 in English: the refused ones had been answered later in the run. No segment is open.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of the
agent that ran the read, not separate `claude -p` runs.

- **What was read:** a script listed each segment whose English has a warning or a prohibition, `only`, `not`, `never`, `must`,
  `no`, `without`, `unless`, `until`, an order word, a step, an axis, a direction, a side, a sign, a limit, a clamp, a
  spindle, a rapid, a plunge, a retract, a collision or a gouge. That is 3720 of the 5227 different segments (337 of the user
  guide, 3383 of the site), in 46 parts of about 80, one reader for each part. Each reader had the translator rules and a list
  of 20 errors that came back in other languages and in the earlier reads, and logged for each segment the English words that
  carry the instruction and the Korean words that carry the same. All 3720 segments are in the logs.
- **Test of the readers:** each part had 2 planted errors (a side, a limit, an order or a lost "not"), only in the reader's
  copy. The readers found 92 of 92. These errors are plainer than most real ones, so this does not prove that nothing is left.
- **Change on the way:** parts 1 to 5 were read twice. The first readers knew the number of planted errors, wrote no log and
  named only those; their answers were not used.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 4 | 27 | 28 |
| Same faults in other segments, found by a search after read 3 | 0 | 15 | 15 |
| Read again after the correction (the 44 changed segments and the true text of the 92 test segments) | 0 | 0 | 0 |

Each correction was compared with the English before it was applied; 17 of the 28 got other words than the reader proposed. All went through `apply`.

- **A, finish allowance:** the material on top of **Stock to leave** read as if the finishing passes cut away the stock to
  leave too (`65648ca585cf5bbe`).
- **A, EDM orbit** as *회전*, a spinning electrode (`bd4f23ecdc3439e8`). Now *요동(orbit)*.
- **Clearance height as a distance:** *안전 거리* alone, for a height setting. Now *안전 거리 높이*, as in the other segments. The
  readers named 11 (1 as A, 10 as B); 8 were changed, and the search found 11 more.
- **Stock to leave** as *정삭 여유* alone, which can be read as the setting **Finish allowance**. Now *정삭 여유(Stock to leave)*.
  7 named (1 as A, 6 as B) and 2 more from the search, on the 2D operations page. *정삭 여유* is the glossary word and stays elsewhere.
- **Feed direction** as *이송 속도 방향*, the direction of a feed rate. Now *이송 방향*. 1 named, 2 more from the search.
- **Flank of a cone** as *이면* (2). Now *옆면*.
- **Single ones:** "more than" as *이상* (`6508e442c8925f0f`), C-axis turning as *선삭* (`e8bb0055a6b00f60`), a wire threading hole
  that read as a screw thread (`b8b443d7da4f53ef`), a lost "up" (`5a38407625fd8a12`), "with material beside it" tied to the part
  and not to the edge run (`a5883648d8468020`), a job as a workpiece (`7727ac5017046be9`), an added "between"
  (`f179920751f54150`), and "as a spindle or a lathe body" as a comparison (`a43bcce1468e054a`).
- **Not taken (3, all B):** *안전 거리 Z* for "Clearance Z" (`a8bc44d8e7734de6`, `896f35fbd46d417b`, `c495255aad64987f`). The Z says that
  it is a height, and *안전 거리* is the glossary word.

**No read 4.** The limit was more than 10 of class A; the readers gave 4. Two of these 4 are faults that the readers gave class B in
all other places (clearance height, stock to leave). Counted as A everywhere, they would make 20. They are not counted so here,
because both texts use the glossary word for the English term and give the same number to type in.

**Page error closed.** One reference in `agie-wire-edm` did not give the translated heading (`85791cf4a8324cc6`). `check` finds no
page error now.

**Open for the native reader and the glossary.** The glossary has *안전 거리* for a clearance and *안전 높이* for a clearance height,
and the check asks for the first in both. The pages say *안전 거리 높이*, which is clear but long.

Not read a third time: the 1507 segments that the script did not list. This is not a native review.

## Corrections after the reviews

2026-12-24, by a Claude Opus agent, after the four reviews on the pull request. The findings that
change a meaning were compared with the English. The changes of words, names and bold marks were made by a script, and each changed place
was read in its context. All changed texts passed the text checks of the tool, and the pages and the check reports were built again. This
was not another meaning read, and not a native review.

- **Stepdown** (`b0164b41178512bd`): the text said not to use a "stepdown operation" behind earlier operations. It is the setting.
- **Ground that the level above already cut** (`174c27548d5eca51`): it read as "already finished" with a finishing pass.
- **Bold marks**: in 112 segments a closing `**` came after a punctuation mark and directly before a Korean particle, and CommonMark
  shows such marks as asterisks. A word now stands between the label and the particle (`**New tool…** 항목을`).
- **Names of operations**: where a segment had the name of an operation only in Korean, the first place now has the English name of the
  app too: *로터리 평행(Rotary Parallel)*. A name with a number is *2D Pocket(포켓)*, because the check does not accept a second `2D`.
  Not changed: one-word names (Face, Slot, Drill, Bore) in running text; the list of all operations on the operations page has them.
- **Feed move**: *절삭 이송 이동*, not *이송 속도 이동* (a "feed rate move"). **Feed hold**: *피드 홀드*. **XY transfer** of a tool
  change: *이동*, not *이송*, which is the feed on these pages.
- **One word for one thing**: the orbit of the electrode is *오비트(요동)*, a setup is *셋업*, a machine is *기계*, an air cut is *에어컷*,
  Swarf is *스와프*. *밀링 머신*, *가상 머신* and *머신 록* (machine lock) stay.

## Glossary flags kept, with the reason

Added after the reviews: `0c4225d8e881e555` and `8ce6b4efa45e67df` ("cut" is only in "air cut", 에어컷), and 13 segments where "feed" is a
feed move or feed hold and not the feed rate (other sense: feed). `813fcc361470c5a0` now has the glossary word for "allowance".

- `docs/user-guide` 0a6aaadf6b265acc: "Contour" occurs only in "Wire Contour", the name of the CamCraft operation, which stays in English; it is not the general shop term for a profile-following cut. (other sense: contour)
- `docs/user-guide` 51cacb1080e91381: 'section' is the 1 mm uncut length of the wire contour whose cut frees the punch or slug, not a drawing cross-section; 단면 would be wrong, 분리 구간 is right. (other sense: section)
- `site/content` 09855a24bf4a358b: "body" is the text of the pull request description, not a solid or surface object; 본문 is the correct word and 바디 would be wrong. (other sense: body)
- `site/content` 603ee349f7939bc2: "The rename and delete tools" are MCP software commands, correctly rendered as 도구; 공구 means a cutting tool and would be wrong here. (other sense: tool)
- `site/content` 6b347c80fb948c44: "at post" is the moment of posting (the action of generating the G-code), not the post-processor program; "포스트 처리 시" says exactly that, while "포스트 프로세서" would name the program. (other sense: post)
- `site/content` f38dd8a3222414d6: "View controls" names the app's on-screen display controls, kept in English as a UI name; no drawing projection is meant. (other sense: view)
- `site/content` 90e68dba4f8f3b8e: "Section note" is the comment the post writes for each program section (one operation's block of NC code), not a cut view on a drawing; 단면 would be the wrong sense, 섹션 메모 is right. (other sense: section)
- `site/content` df1d5ee2a317cfb9: "cut" occurs only in "air cut", a test run clear of material that removes nothing; 에어컷 is the usual Korean shop term, while 절단/절삭 mean real material removal. (other sense: cut)
- `site/content` 8e7dfc6fbaee0390: "section" is a section of the posted program (its first and last probe move), not a cut through a part on a drawing; 단면 would be wrong, 섹션 is right. (other sense: section)
- `site/content` 139d21daccf29ec8: "post" is a verb here (two setups that output one work offset word), not the post-processor; 출력하는 gives that sense. (other sense: post)
- `site/content` 59924df8fb4cc051: "block" is a verb here (warnings stop the post), not an NC line or a solid block; 차단합니다 is correct. (other sense: block)
- `site/content` 2090e70d600f5558: "feature" is a software capability of CamCraft here, not a modelling step; 기능 is correct and 피처 would be wrong. (other sense: feature)
- `site/content` 70cd58ef387d6b3c: "curved surface" is the curved shape of the part being machined, not zero-thickness surface geometry; 곡면 is the standard Korean machining word for it, and 서피스 would wrongly name a CAD surface body. (other sense: surface)
- `site/content` 95e72a5940b45d69: "round bar" means a bar of circular section (둥근 환봉); 둥글기 is the noun for a fillet or edge radius and would be wrong here. (other sense: round)
- `site/content` a3903513b4c80d63: "round ends" is the adjective for the rounded ends that the tool leaves on the flat (둥급니다, 둥근 끝); 둥글기 would name a convex fillet on an outside edge, which is not there. (other sense: round)
- `site/content` b8f2c2bd656b2808: "round bar" means a bar of circular section (둥근 환봉); 둥글기 is the noun for a fillet or edge radius and would be wrong here. (other sense: round)
- `site/content` c2fd7778f261f6b2: "Y set to zero" is the number value 0 typed in a field (영), not a reference point; 원점 or 영점 would be wrong here. (other sense: zero)
- `site/content` e8ea866d679caef3: "reads air there" means CamCraft takes the place past the stock end as empty space without material; 에어컷 is a cutting pass that removes nothing, the wrong sense here, and 소재가 없는 빈 공간 says it correctly. (other sense: air)
- `site/content` 0549d9af614034b6: "Pocket" occurs only as the app's operation label in the bold menu path (2D tab > Pocket), which stays in English; the shape itself is "recess" in the English and is correctly translated as 오목부. (other sense: pocket)
- `site/content` 5eb146d731a2b8f9: Here orbit is the sideways orbiting of the sinker EDM electrode, which is 오빗(요동) in Korean; the glossary word 회전 fits only the camera view and would read as the electrode spinning about its own axis. (other sense: orbit)
- `site/content` 597da8a370efefc9: "air cut" is a fixed term for a proving run clear of the material that removes nothing; the Korean shop word is 에어컷, while 절단/절삭 name real material removal. (other sense: cut)
- `site/content` 3356ff806ff80681: "air cut" here is the proving run of the posted program clear of the material, not a cutting action; the Korean shop word is 에어컷, while 절단/절삭 name real material removal. (other sense: cut)
- `site/content` 8a82a493123c9c51: "Rotary" occurs only in the operation name Rotary Parallel, which stays in English; no rotary axis or table is named in the segment. (other sense: rotary)
- `site/content` 60aa002a65661d07: "Round stock" means stock with a circular section, correctly 둥근 소재; 둥글기 is the noun for a fillet or roundness and would be wrong here. (other sense: round)
- `site/content` f00a860c7febeef1: "control" here is the app's tilted-plane setting, not the CNC control unit; 컨트롤 would read as the machine's CNC control, so 설정 항목 (setting item) is right. (other sense: control)
- `site/content` 646bb1dd6b5c1727: "path" occurs only inside the quoted program message ("of the posed path"), which stays in English by rule; the Korean prose has no "path" to translate.
- `site/content` f89173813920858d: "cut" occurs only inside the quoted program message ("never on a cut"), which stays in English by rule; the Korean prose has no "cut" to translate.
- `site/content` 83a40d10c8769246: "tool" occurs only inside the quoted program message ("tilts the tool"), which stays in English by rule; the Korean prose has no "tool" to translate.
- `site/content` 69f2a6299f5305d3: "no part of an entry" means no portion of the entry move, not a workpiece; the text says 진입의 어느 부분도, which is correct, and 부품/파트 would be wrong. (other sense: part)
- `site/content` ea47b32b2c870cf6: "cuts its seam" is a verb for where the software opens the unwrapped surface, not a machining cut or removed material; 절단/절삭 would read as real cutting of the part, and 심을 내어 says the right thing. (other sense: cut)
- `site/content` af51598d694ffbdf: round: 'round bar' is the adjective (circular cross-section), correctly 둥근 환봉; 둥글기 means a fillet radius on an edge and would be wrong here. (other sense: round)
- `site/content` 0f859b1308eb6589: round: adjective (circular bar and blank), correctly 둥근, while 둥글기 means an edge fillet; feed: verb (the spiral moves at feed around the rest), correctly 이송하며, while 이송 속도 is the feed rate value. (other sense: round, feed)
- `site/content` d807fd4767e3158d: "Rotary" occurs only in the operation name Rotary Flow inside quoted program messages, which stay in English. (other sense: rotary)
- `site/content` 168fff8671a3b8b1: "Rotary" occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English. (other sense: rotary)
- `site/content` e832227be6ff7c79: "cone flank" is the conical side face of the chamfer mill that is laid on the edge break; 원추 측면 says this, while 이면 would name the relief/back face behind a cutting edge, a wrong sense here. (other sense: flank)
- `site/content` f4e8602091184984: "Pocket" occurs only inside "2D Pocket", the name of the app operation, which stays in English; the segment does not speak of a pocket as a feature. (other sense: pocket)
- `site/content` 41fca171d8c727fe: "material" and "tool" occur as words only inside the quoted program message ("part material", "tool containment"), which must stay in English; the only other "tool" is in "toolpath", correctly 툴패스. (other sense: material, tool)
- `site/content` a5883648d8468020: "in air" means the lead reaches into empty space clear of material, not a cutting pass that removes nothing; 에어컷 would be wrong and 재료가 없는 빈 공간 is exact. (other sense: air)
- `site/content` 0cabc366e99e122f: "stock to leave" is here the stock that remains after the finishing and spring passes; 정삭 여유 literally means the separate Finish allowance setting (⟦1⟧) added to it in the same sentence, so it would confuse the two values. "in equal parts" means equal divisions, not a workpiece. (other sense: stock to leave, part)
- `site/content` 34e33eb7c2d21bb5: "Lead in / Lead out" is only the name of an app tab here, and tab names stay in English. (other sense: lead-in, lead-out)
- `site/content` b3a8c37f70b674b2: "in air" / "from the air" is the empty space clear of the stock, not a cutting pass that removes nothing; 에어컷 would be the known air-cut error. (other sense: air)
- `site/content` fdbc9c9a18741ff9: "Round a part" is the preposition "around" (부품 둘레), not a convex fillet or a circular shape; 둥글기 would be wrong. (other sense: round)
- `site/content` 62ed92d0bc28cb04: "in air all round" says the outer edge of the area lies in empty space clear of the stock, a location and not an air cut; 에어컷 would be wrong. (other sense: air)
- `site/content` f2eecee82920be51: "in air outside the stock" is the empty space where the entry goes down, not an air-cut pass; 에어컷 would be wrong. (other sense: air)
- `site/content` b2688729327d177d: "in air" means clear of the material, outside the stock; 에어컷 would read as a cutting pass that removes nothing (known error), so 재료가 없는 빈 공간 is right. (other sense: air)
- `site/content` 591e6811f41c6f24: "in air", "air entry", "air room" and "from the air" mean the space clear of the stock where the tool can go down; 에어컷 would read as a cutting pass that removes nothing (known error), so 빈 공간 is right. (other sense: air)
- `site/content` 373eb99b1531d075: Helix and Plunge are here only names of options in the Entry > Type list of the app, shown beside Ramp and Arc; app labels stay in English. (other sense: helix, plunge)
- `site/content` 3dd0e397fe674574: "set through MCP" means by means of MCP, not a cut going through the part; 관통 would be wrong. (other sense: through)
- `site/content` 9ceec604effa4ced: "through MCP" means by means of MCP (MCP를 통해), not a cut going through the part; 관통 would be wrong. (other sense: through)
- `site/content` 54de1edf3e6f83a4: 'round away' is the verb for numeric rounding (반올림), not a convex fillet; 둥글기 would be wrong here. (other sense: round)
- `site/content` f7dcbfba8e3cf529: '2D Chamfer' is the name of the operation and stays in English; the segment does not use chamfer as a common noun. (other sense: chamfer)
- `site/content` ad4050ea69bd7f3e: 'round pocket' is the adjective circular (원형 포켓); 둥글기 is the noun for a convex fillet and would be wrong here. (other sense: round)
- `site/content` 0b9fe0ce12b7bbc5: minor diameter: the segment is about a tapped hole (internal thread). In Korean KS thread terms the minor diameter of an internal thread is 암나사 안지름 (D1), while 골지름 of an internal thread is its major diameter (D); 골지름 is the minor diameter only on an external thread. The glossary word would tell the  (other sense: minor diameter)
- `site/content` 197b4188d5adbc2c: "operation" occurs only inside the quoted program message, which must stay in English; the prose around it has no "operation" to translate as 작업.
- `site/content` 9edeecf244899036: "curved surface" here is the curved shape of the part that the passes follow, not zero-thickness face geometry (a surface body); 곡면 is the standard Korean CAM word for a curved surface and already contains the sense, so adding 표면 or 서피스 would be redundant or wrong. (other sense: surface)
- `site/content` 7d7e16233551f7b0: "through the clearance plane" means the path travels by way of that plane (거쳐), not a cut or hole going all the way through the part; 관통 would be wrong. (other sense: through)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays in English; no shop term is missing. (other sense: cut)
- `site/content` 59b618fed81d4535: "Cut" occurs only in the wire product name "Berco Cut", which stays in English; it is not a cutting action here. (other sense: cut)
- `site/content` 6e075a15e660a388: "Cut" occurs only in the wire product name "Cobra Cut D", which stays in English; it is not a cutting action here. (other sense: cut)
- `site/content` 2e31c30b8993c825: "Orbit" is the sideways orbiting of the EDM electrode; the glossary word 회전 (rotation) fits only the view sense and would say that the electrode spins, while 오비트(요동) is the correct EDM term. (other sense: orbit)
- `site/content` 11c4de87240bf35c: EDM orbit is a sideways translation of the electrode; 회전 (rotation) would read as the electrode spinning about its axis, and is wrong for the vector pattern listed here; 오비트 is correct. (other sense: orbit)
- `site/content` 4ee216b655c191de: The refused item is the EDM orbit move; 회전 would say that electrode rotation (a C-axis function) is refused; 오비트 is correct. (other sense: orbit)
- `site/content` 8c1bcfaf3c25142a: The electrode shifts sideways to open the cavity without turning; 회전 would read as spinning the electrode at the floor; 오비트 동작 is correct. (other sense: orbit)
- `site/content` 64a7b94fa091bed5: EDM orbit move with typed start and exit points; 회전 would read as electrode rotation, and 오비트 also matches the Orbit start/exit labels. (other sense: orbit)
- `site/content` d8f0d89b9bdb20b9: This is the sideways offset of the EDM orbit; 회전 반경 would read as a turning or swing radius; 오비트 반경 is correct. (other sense: orbit)
- `site/content` abf60c26970470a5: Names the circular, vector and planetary EDM orbits; a vector orbit goes out and back in straight lines, so 회전 (rotation) is false for it; 오비트 fits all three. (other sense: orbit)
- `site/content` 31e22f2917174dc3: Pattern, radius and move count of the EDM orbit; 회전 would read as electrode rotation or a number of revolutions; 오비트 is correct. (other sense: orbit)
- `site/content` 7e20ec005ee97d2d: The sizing uses the sideways EDM orbit offset, including a vector orbit in straight directions; 회전 would read as electrode rotation; 오비트 is correct. (other sense: orbit)
- `site/content` d791476ba5ae901b: The advice is to use the EDM orbit move for an even enlargement; 회전 would tell the reader to rotate the electrode, which does not enlarge every side evenly; 오비트 is correct. (other sense: orbit)
- `site/content` a92e49ea2cdc459b: Refers to the EDM orbit settings of Sinker Burn; 회전 would read as electrode rotation settings; 오비트 is correct. (other sense: orbit)
- `site/content` 942cb39533afe5ea: EDM orbit is the sideways translation of the electrode (오비트, 요동); 회전 means rotation and fits only the camera orbit, here it would read as a spinning electrode. (other sense: orbit)
- `site/content` a83a02aa7015d275: EDM orbit pattern of the electrode; 회전 (rotation) would read as spinning the electrode, 오비트 is the correct sense. (other sense: orbit)
- `site/content` d8ed83a7cf58b24b: Maximum EDM orbit radius is the sideways offset of the electrode; 회전 반경 would read as a turning or swing radius. (other sense: orbit)
- `site/content` dc0bfc24658db555: EDM orbit radius is the sideways offset of the electrode; 회전 반경 would read as a turning or swing radius. (other sense: orbit)
- `site/content` 71090c0ee681eb6f: Sinker EDM orbit is a translation of the electrode, not a rotation; 회전 is the camera-view sense and would be wrong here. (other sense: orbit)
- `site/content` 38be9e9b51dd2b43: EDM orbit (noun and verb) is the sideways orbiting of the electrode; 회전 would say that the Sinker Burn rotates the electrode. (other sense: orbit)
- `site/content` f62c276076233d34: "round" is the adjective (circular wall or rim of a bore or boss), correctly 둥근; 둥글기 is the noun for a convex edge fillet and would be wrong here. (other sense: round)
- `site/content` 80521adc53e4c5c7: "vertical round wall" is the adjective (circular bore or boss wall), correctly 둥근 수직 벽; 둥글기 is the noun for a convex edge fillet, a shape this message rejects. (other sense: round)
- `site/content` 72b7bcdf7eddb2a6: "available through MCP" means by way of MCP, not a hole or cut through the part; "MCP를 통해" is correct and 관통 would be wrong. (other sense: through)
- `site/content` 5b086979f8bbeb99: "the feed between the point and the cut" is the feed move (as opposed to the rapid), not the feed rate; 이송 is correct and 이송 속도 (a speed) would be wrong. (other sense: feed)
- `site/content` 5e0c664ecd958491: "a feed whose band touches the part" and "a feed that does not come along the length of the blade" are feed moves, not a feed rate; 이송 is correct and 이송 속도 (a speed) would be wrong. (other sense: feed)
- `site/content` 5b139e02df4f3f47: "both blade flanks" are the two side faces of the parting blade; 양쪽 측면 is correct, while 이면 reads as the back or underside, or the clearance face behind a cutting edge (known flank error). (other sense: flank)
- `site/content` a7ad0da6d1611d93: "through the work offset" means by means of the offset, not going through the part; "오프셋을 통해" is correct and 관통 would be wrong. (other sense: through)
- `site/content` 2747db1078ede722: Flank here is the side face of the thread form (which flank each repeated pass cuts), not the clearance face of a cutting edge; 이면 would be the wrong sense, 나사산 플랭크 is correct. (other sense: flank)
- `site/content` a6b28efeb9f9fccf: Flank here is the thread flank (the flank angle of the thread form and flank infeed in G76), not the clearance face of a cutting edge; 이면 would be the wrong sense, 나사산 플랭크 and 플랭크 진입 are correct. (other sense: flank)
- `site/content` c66c95d7cfbb422f: "solid metal" is an adjective here: the axis is filled with material (no hole), not a closed volume body; 솔리드 would wrongly name a CAD solid, and 속이 찬 금속 is correct. (other sense: solid)
- `site/content` 68ab599085c902de: peck: here the stepwise motion of a tapping cycle (G84 with Q), so 펙 드릴 (peck drilling) would name the wrong operation and 펙 동작 is right; feed: here the feed motion of the axis locked to the spindle rotation in rigid tapping, for which Korean uses 이송 (스핀들과 이송의 동기), not the feed rate value 이송 속도. (other sense: peck, feed)
- `site/content` 1b697dcae2d10111: "Rigid tap M29 before G84" is a post option label and "Tap (rigid)" is a value of the Cycle field; both are app labels that stay in English, not the tapping tool. (other sense: tap)
- `site/content` 682c832184b53741: "Tap (rigid)" is a value of the Cycle field, an app label that stays in English, not the tapping tool. (other sense: tap)
- `site/content` 1eb88f61b0429bd5: Here orbit is the sideways orbiting of the sinker EDM electrode, which is 요동 in Korean; the glossary word 회전 (rotation) fits only the camera view and would read as a spinning electrode. (other sense: orbit)
- `site/content` 4598e54ba2b21b15: Orbit here is the sideways EDM orbiting of the electrode, which is 요동 in Korean; the glossary word 회전 means rotation (view orbit) and would read as the electrode spinning on its axis. (other sense: orbit)
- `site/content` a03e42ddff053c11: Orbit here is the sideways EDM orbiting of the electrode, which is 요동 in Korean; the glossary word 회전 means rotation (view orbit) and would read as the electrode spinning on its axis. (other sense: orbit)
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion or area of the stock, not a finished piece; "소재의 어느 부분" is right, and 부품/파트 would be wrong. (other sense: part)
- `site/content` 819b3de316c246da: "Stock" occurs only in "Stock page", the name of an app page, which stays in English. (other sense: stock)
- `site/content` 07165c1c6d26d78a: "through a quarter turn" is a preposition (by way of a rotation), not a feature that goes all the way through the part; 관통 would be wrong. (other sense: through)
- `site/content` a7ad96ad8459bb32: "available through MCP" means by way of MCP, not a cut through the part; the text says this correctly with "MCP에서", and 관통 would be wrong. (other sense: through)
- `site/content` 9abf686be04563b5: "stock" occurs only in the app label "Set stock and WCS now" and in the page name "Stock", which stay in English; the raw material is not named elsewhere in the segment. (other sense: stock)
- `site/content` 44e732d11c331458: "mesh" occurs only in the bold app group label **Mesh body** and in the quoted program message "mesh body not set:"; both must stay in English, so there is no running-text "mesh" to translate as 메시. (other sense: mesh)
- `site/content` 1f9a359655ce069d: "stock presets" means standard, off-the-shelf jaw sizes, not the raw block the part is cut from; 표준 규격 프리셋 says this, and 소재 would wrongly make them workpiece presets. (other sense: stock)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 750 uses, 681 ok, 69 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10354 uses, 9427 ok, 923 other sense, 4 violations. The 4 have a reason above.

## Time and tokens

Without read 3: its tokens were not recorded in this form.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 462 | 3427710 | 4144139 | 1150898 | 25.64 | 103 |
| glossary | 53 | 212 | 292980 | 695498 | 31062 | 3.11 | 7 |
| read1 | 102 | 408 | 2415671 | 3085969 | 151012 | 22.96 | 25 |
| read2 | 102 | 408 | 2338876 | 3065880 | 107286 | 21.47 | 20 |
| retry | 34 | 138 | 255694 | 535062 | 33802 | 1.41 | 4 |

Wall time: 2026-12-23 09:49 PST to 2026-12-23 10:48 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-24)

CamCraft's pages changed between `8384d13d6b` and `97e7fdadf5`. The run translated the 107 segments that were new or changed, with steps 1 to 5
above and a third read.
This run wrote its report over the records above, and the third run wrote over this one. They came back on 2026-12-25 (CamCraftLabs#1315),
and the segments of both runs were compared with the decisions in them.

Third meaning read: yes. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 2 class A in 107 warning segments (1.87 in 100).

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 |
| site/content | 106 | 106 | 0 | 3 / 1 (4) | 2 / 0 (2) | 0 / 0 (0) | 0 / 4 |

### Glossary flags kept, with the reason

- `site/content` c359cb21fd25ca01: "post that tool as its own program" is the verb (to output the G-code), not the post-processor itself; "포스트 처리" says this correctly. (other sense: post)
- `site/content` 8aa7afdb01530c2a: "cuts a longer step short" is an idiom for limiting the step length, not a cutting action; 짧게 줄입니다 says this correctly. (other sense: cut)
- `site/content` 345e1c2066069800: "Undercut" occurs only in the operation name Slot Undercut, which stays in English; the text does not use the shop term by itself. (other sense: undercut)
- `site/content` 2aa76d08b931e040: 'round' is the adjective (circular) in 'round bar' and 'round sides'; 환봉 and 둥근 옆면 are correct, while 둥글기 means a convex edge fillet, which the bar does not have. (other sense: round)

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 752 uses, 683 ok, 69 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10593 uses, 9639 ok, 950 other sense, 4 violations.

### Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 180633 | 170867 | 42765 | 1.17 | 4 |
| glossary | 3 | 12 | 17243 | 40790 | 915 | 0.16 | 0 |
| read1 | 6 | 24 | 131457 | 155117 | 7871 | 1.24 | 1 |
| read2 | 6 | 24 | 121718 | 163827 | 6816 | 1.14 | 1 |
| read4 | 6 | 24 | 120745 | 163873 | 5826 | 1.12 | 1 |
| retry | 3 | 12 | 24588 | 48154 | 2954 | 0.13 | 0 |

Wall time: 2026-12-24 12:56 PST to 2026-12-24 12:59 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-25)

CamCraft's pages changed between `97e7fdadf5` and `e2ef5d822b`. The run translated the 65 segments that were new or changed, with steps 1 to 5
above.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 65 warning segments (0.00 in 100).

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 64 | 64 | 0 | 0 / 0 (0) | 0 / 1 (1) | not run | 0 / 1 |

### Compared with the decisions above (2026-12-25)

The comparison was a search for the words of the decisions and a look at each hit beside the English, by one Claude Opus agent; it was not
a new meaning read. It took the segments of the second and the third run.
One decision was lost, in 6 segments (`a3392a63`, `441a90e2`, `09652ea4`, `8e8af70d`, `75ee1dd2`, `afe5d654`): a closing `**` after "…" stood directly
before a Korean particle, so the page showed the asterisks and no bold text. There is a word between them now (`**Import model…** 항목을`).

The corrected segments went through the tool's text checks, then `build` and `check`: 0 page errors, 0 segments missing.

### Glossary flags kept, with the reason

- `site/content` 5b4707d5cef06814: "Cut" occurs only in "Cut Z", the name of an app field that stays in English; the segment has no other "cut" to translate. (other sense: cut)

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 786 uses, 715 ok, 69 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10865 uses, 9845 ok, 941 other sense, 79 violations.

### Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 4 | 16 | 110771 | 104765 | 21229 | 0.67 | 2 |
| glossary | 1 | 4 | 5266 | 13117 | 303 | 0.05 | 0 |
| read1 | 4 | 16 | 74868 | 87186 | 2937 | 0.68 | 1 |
| read2 | 4 | 16 | 66997 | 95883 | 3762 | 0.63 | 1 |
| retry | 1 | 4 | 7936 | 16263 | 513 | 0.04 | 0 |

Wall time: 2026-12-25 07:56 PST to 2026-12-25 07:58 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Fourth run (2026-12-28)

CamCraft's pages changed between `e2ef5d822b` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 47 segments that were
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
| 2, all 47 segments | 0 / 2 / 4 / 0 |
| 3, 13 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `5110f30f`: "Still in solid" means uncut material; 솔리드 reads as a CAD solid body.
- `beba03a2`: Speed was a bare 속도 beside feed rate, unclear that it is spindle speed; flute was 플루트, elsewhere 날.
- `54bd2f2c`: "Z stop", "upper stop" and "stop of the Z slide" read as a physical stopper; now the travel limit of the Z axis.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 786 uses, 715 ok, 69 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10916 uses, 9889 ok, 950 other sense, 77 violations.
- Violations in the segments of this run: 0.

This is not a native review. Tokens and time were not recorded.

## Fifth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `6c595ab1`: "round" (needs 둥글기): "둥근 모서리" is the adjectival sense; 둥글기 is the noun. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ko.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: placed "Wire Contour와 마찬가지로" before reading arcs from the mesh, and aligned "ISO 객체" with the rest of the page.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 796 uses, 722 ok, 71 declared another sense, 3 violations.

This is not a native review. Tokens and time were not recorded.
