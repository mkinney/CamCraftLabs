<!-- provenance: report of the full docs translation run (xlate-id-job); made by the driver, our own text. -->
# CamCraft docs in Indonesian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/id` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/id/user-guide` and `pilot/docs-full/id/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/id-wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3 and read 4: a third read of the segments with an instruction, and a fourth of the pages with a class A fault (see below). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Read 4: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 5 / 4 (9) | 0 / 1 (1) | 2 / 7 (9) | 0 / 2 (2) | 0 / 12 |
| site/content | 4770 | 4770 | 0 | 42 / 69 (110) | 7 / 16 (22) | 10 / 85 (95) | 0 / 15 (15) | 4 / 212 |

Reads 3 and 4 are counted after the check of the findings, with the same fault in other segments (see below).

**Refused segments.** The first version of this report counted 29 segments of the site as still refused. They were never open: they are the 29 texts that the site shares with the user guide, and they were stored with it. `status` finds 0 segments to translate in both parts, before and after these reads. 318 texts are equal to the English; a list of the longer ones has only names, labels and quoted program messages.

## Read 3

- **What was read:** a script listed each segment whose English has a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3800 of 5271 segments (348 in the user guide, 3452 in the site). The other 1471 did not get a third read.
- **How:** 48 parts of 78 to 80 segments, one fresh Claude Opus reader for each, with the rules and a list of 25 errors that came back in earlier languages. Each reader logged every segment; no segment is missing from the logs. The readers were subagents of the job, at most 5 at a time, not separate `claude -p` runs, which the job could not start. No planted errors were used, so the share of faults that a reader misses is not measured.
- **A limit of the read:** the glossary words in the parts of reads 3 and 4 came from `data/glossary` without the word list, so the readers did not see the words that only the word list has.
- **What the readers named:** 44 findings, 4 of class A and 40 of class B, most of them marked "unsure". Each was compared with the English before it was applied. None was rejected; 4 got other words than the reader's.
- **The count in the table:** the readers did not class the same fault in the same way, so a clearance height that was called a distance (*jarak aman*) is class A everywhere. That makes 9 of class A and 35 of class B in the segments that a reader named. A search for the same faults over all 5271 segments then found 3 of class A and 57 of class B more. In all, 104 segments changed.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 9 | 35 | 44 |
| Same faults in other segments, found by a search after read 3 | 3 | 57 | 60 |
| Read 4, named by the readers | 0 | 6 | 6 |
| Same faults in other segments, found by a search after read 4 | 0 | 11 | 11 |

- **Class A faults:** the clearance height as a distance (`f7b929f504e2ea36`, `f7917fff48a3dc54`, `ddbc6f5077eab1c9`, `702893b208f2a2ae`, `706c6e4fa5f64fde`, `75e51b9e1799d22e`, and by the search `6a91cebeb570d654`, `ca2e9465dbee2572`); the origin of the stock as the work zero (`3f48fad11162c726`, and by the search `046a547cdd5bca1f`); "low feed and rapid override" as a low feed (`2fa7aa67b84747a9`); the offsets to confirm before a post, without the radius offsets (`c85144cd74f0b426`).
- **Class B, most frequent:** the assembled tool as the act of assembling (*perakitan*, now *rakitan*); a flute as the chip groove (*galur*) where the tooth or the cutting part is meant (now *mata potong*); "generate the operation again" as making a new operation; "A about X" as A on X; "opens with zero erosion steps" as an open job; a joint of the machine as a connection (*sambungan*, now *sendi*); exposed edges as open edges; the real machine or fixture as computer hardware (*perangkat keras*); a boring bar as a drill rod; added words.

## Read 4

- **Why:** read 3 has 12 of class A, more than 10.
- **What was read:** 888 segments (121 in the user guide, 767 in the site): the 827 instruction segments of the 12 pages with a class A fault in read 3, and the 61 segments of other pages that read 3 changed. 11 parts, one fresh Opus reader for each, the same method; no segment is missing from the logs.
- **What the readers named:** 6 findings, 0 of class A and 6 of class B, all marked "unsure" and all applied, one with other words.
- **Class B:** "the program ahead" as another program (now the earlier operations in the program, also in 4 segments that the search found); a clearance plane as a distance plane (also in 7 more); the rim as the edge; *piece*, the data object of the control, as the workpiece; "skip" that could be read as "pass through"; an allowance as leftover material.
- Class A is not above 10, so there was no fifth read. The 17 segments that changed after read 4 were not read again by another reader.

The two reads changed 118 different segments; 3 of them changed in both.

**For the native reader:** *jarak aman* stays for a clearance that is a real distance, and in "clearance radius" and "clearance cylinder" (*radius jarak aman*, *silinder jarak aman*); *benda kerja* is used for the stock and for the workpiece; *galur* stays in "flute length" and "flute count". All four reads were made by a model. None is a native review.

## Glossary flags kept, with the reason

After reads 3 and 4 there is no new flag. Four of the list below are no longer flagged: `0141f505d1b4deea`, `8c64f90aac6d0191`, `ec3e31df8fcb0f3c`, `f9d9a182d225805c`. 21 corrected segments declare another sense: "assembly" in 16 (the assembled tool, not the CAD assembly), "origin" in 2 (the origin of the stock, not the work zero), "stock" in 2 (material left on the part) and "offset" in 1 (all offsets of a tool table).

From the first run:

- `docs/user-guide` a45a6149cc010c47: "Cut" stands only in the wire product name Berco Cut, which stays as it is; "cutting steps" is already "langkah pemotongan", an inflection of potong. (other sense: cut)
- `docs/user-guide` 80bbe0b8de544f71: The translation already uses correct inflections of potong that the checker missed: "memotong" (cut) and "gerakan pemotongan" (cutting move).
- `docs/user-guide` ae977f0019338907: "do not cut" is already "jangan memotong": memotong is the meN- inflection of potong (the p drops), which the checker missed; the other "Cut" is in the wire name Cobra Cut D 0.25, which stays as it is.
- `docs/user-guide` 828e1932ff25ac4c: "cut" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops), which the checker missed.
- `docs/user-guide` dd7da52e744c3cb5: "memotong" is the regular me- form of "potong" (the p drops), so the glossary word is already used; the checker missed it.
- `docs/user-guide` 1a69306e02bb8a5b: "cuts other outlines" means that one outline intersects others, not a cutting action; "memotong" (me- form of "potong") is also the normal Indonesian word for this. (other sense: cut)
- `docs/user-guide` b9ea78c90be41e60: "stock" here is the material left uncut between two passes, not the raw block; "benda kerja" (workpiece) would say that the workpiece itself stays behind, so "sisa bahan" is right. (other sense: stock)
- `docs/user-guide` edb10cff640d94dc: "memotong" is the correct me- verb form of "potong" (the p drops after the prefix); the checker missed the inflection.
- `docs/user-guide` 2ecd4e6451e0a9cb: "pemotongan" is the correct pe-an noun form of "potong" (the p drops after the prefix); the checker missed the inflection.
- `docs/user-guide` 49f7d4e0599b987a: "memotong" in "tidak pernah memotong" is the correct me- verb form of "potong" (the p drops after the prefix); the checker missed the inflection.
- `docs/user-guide` acdaeec2ba69569c: The glossary word 'kompensasi panjang' means only the tool length offset; here the text names a work offset and a tool offset in general (not only length), so it would narrow the statement wrongly. 'titik nol benda kerja' and 'offset pahat' are right. (other sense: offset)
- `docs/user-guide` f99626a561f26920: The translation already uses the glossary word: 'pemotongannya' is an inflection of 'potong' (pe-...-an, where the initial p changes to m), which the checker missed.
- `site/content` dfcd55824598ce83: "memotong" is the regular active verb form of the glossary word "potong" (meN- + potong, the initial p drops), so the glossary word is already used in the right sense; the checker missed the inflection.
- `site/content` be7e701d74710dfd: "cut" is already translated with correct inflections of "potong": "memotong" (meN- + potong) and "pemotongan" (peN- + potong + -an); the initial p drops after the prefix, so the checker missed them.
- `site/content` 91c6df1ebf914a10: "cut" is already translated with "memotong", the regular meN- inflection of the glossary word "potong" (the initial p drops), which the checker missed.
- `site/content` d549e6e52684119e: Here 'assemblies' are tool assemblies (cutter, holder and other components put together), not a CAD design of placed parts; 'rakitan' names the assembled object, while 'perakitan' would read as the act of assembling tools. (other sense: assembly)
- `site/content` 709cc12b234df61b: The text already uses 'memotong', the regular active meN- form of the glossary word 'potong' (the initial p drops), both for the air cut ('gerak makan tanpa memotong bahan') and for 'before cutting material' ('sebelum memotong bahan'); the checker missed the inflection.
- `site/content` 59b94d04b638a0a0: "cut" is already translated with "memotong" (twice), the regular meN- verb form of the glossary word "potong" (the p drops), which the checker missed.
- `site/content` 6925bb120a0e3fa8: cut: the text already uses 'pemotongan', the regular peN-...-an form of the glossary word 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` aba59a8fa5754291: cut: 'pemotongan' is the regular peN-...-an form of 'potong' (the p drops), which the checker missed. threading: here it is feeding the EDM wire through the guides, not cutting a screw thread, so 'penguliran' would be wrong. (other sense: threading)
- `site/content` 27a854cb8f7fbf4d: cut: the text already uses 'pemotongan', the regular peN-...-an form of the glossary word 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` ba7e7df2c5feb5e0: "memotong" is the correct meN- verb form of "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 4847215f5bc16294: "memotong" (cuts) is the correct meN- verb form of "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 41ee8c2a56878b12: "memotong" (cuts the stock) is the correct meN- verb form of "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 51a5d2c19e75ad5f: "memotong" (cuts what is left) is the correct meN- verb form of "potong" (the initial p drops); the checker missed the inflection.
- `site/content` d44b3158f41eadb8: "memotong" (rather than cut) is the correct meN- verb form of "potong" (the initial p drops); the checker missed the inflection.
- `site/content` c359cb21fd25ca01: "cut" is already translated with "memotong", the regular meN- form of "potong" (the initial p drops), which the checker missed.
- `site/content` 43a799ea3acadad1: "cuts" is already translated with "memotong", the regular meN- form of "potong" (the initial p drops), which the checker missed.
- `site/content` ba7520cc2cba5c80: "cut" is already translated with "memotong" and "pemotongan", regular forms of "potong" (the initial p drops), which the checker missed.
- `site/content` df1d5ee2a317cfb9: "air cut" is already translated as a test in the air "tanpa memotong bahan"; "memotong" is the regular meN- form of "potong" (the initial p drops), which the checker missed.
- `site/content` 16fc06910268226e: "cut" is already translated with "pemotongan", the regular peN-...-an noun of the glossary word "potong" (the initial p becomes m), which the checker missed.
- `site/content` b547f646a4e31a27: "pemotongan" is the regular pe-...-an inflection of the glossary word "potong" (the p drops after the prefix); the checker missed it.
- `site/content` 98032782bc1960e0: "pemotongan" is the regular pe-...-an inflection of the glossary word "potong" (the p drops after the prefix); the checker missed it.
- `site/content` 829ffc0790facf11: "pemotongan dalam" already uses the glossary word: pemotongan is the regular pe-...-an noun of potong (initial p drops to m), which the checker missed.
- `site/content` c4e32cebe1909cd7: "pemotongan pertama" already uses the glossary word: pemotongan is the regular pe-...-an noun of potong, which the checker missed.
- `site/content` acef52ecddb13835: "suatu pemotongan" already uses the glossary word: pemotongan is the regular pe-...-an noun of potong, which the checker missed.
- `site/content` 8c64f90aac6d0191: "keluar dari pemotongan" and "pemotongan dengan bahu tegak lurus" already use the glossary word: pemotongan is the regular pe-...-an noun of potong, which the checker missed.
- `site/content` 8c5827d8e5ce7e72: "Membaca pemotongan" and "pemotongan pertama" already use the glossary word: pemotongan is the regular pe-...-an noun of potong, which the checker missed.
- `site/content` 02a604544e09bcc3: "pemotongan pertamalah" already uses the glossary word: pemotongan is the regular pe-...-an noun of potong, which the checker missed.
- `site/content` 9ec36dd8534ca5b5: "tanpa memotong bahan" already uses the glossary word: memotong is the regular me- verb of potong (initial p drops to m), and it renders "cut air" correctly as a run that cuts no material.
- `site/content` 4a054d76f152cba7: "Z offset raised" is a raised Z shift of the work offset, not the tool length offset; the only glossary word, "kompensasi panjang", means tool length offset and would name the wrong register, so "offset Z" stands. (other sense: offset)
- `site/content` 7c56774cc5a77578: Already uses 'pemotongan' (peN- + potong + -an, the p drops after the prefix) for both 'cut' and 'first-cut'; the checker missed the inflection.
- `site/content` 70cd58ef387d6b3c: 'cuts the ridge to a quarter' means reduces the height, not a cutting action, so 'memangkas' is right; 'cutting time' already uses 'pemotongan', an inflection of 'potong'. (other sense: cut)
- `site/content` 7bdd59d9544532c9: Already uses 'memotong' (meN- + potong, the p drops after the prefix) for the verb 'cut'; the checker missed the inflection.
- `site/content` 7563b94f2c75ed14: Already uses 'memotong' (meN- + potong, the p drops after the prefix) for 'cuts deeper'; the checker missed the inflection.
- `site/content` 13980a04157a9451: Already uses 'pemotongan aksial' (peN- + potong + -an, the p drops after the prefix) for 'axial cut'; the checker missed the inflection.
- `site/content` 158334c20d548829: Already uses 'memotong' (meN- + potong, the p drops after the prefix) for 'cuts the surfaces'; the checker missed the inflection.
- `site/content` 2dde9b35252e2c96: "memotong" is the active verb form of "potong" (meN- drops the p); the checker missed the inflection.
- `site/content` 6e3f1fbb2d02eafb: "memotong" is the active verb form of "potong" (meN- drops the p), used for "cuts four faces" and in "tanpa memotong bahan" for the air cut.
- `site/content` 0000632d7e136712: "pemotongan" is the noun form of "potong" (peN-...-an drops the p), used for both cuts.
- `site/content` 3b377fa009d2ea92: "selama pemotongan" uses the noun form of "potong" (peN-...-an drops the p) for "during the cut".
- `site/content` 95e72a5940b45d69: "Setiap pemotongan" uses the noun form of "potong" (peN-...-an drops the p) for "each cut".
- `site/content` 1f45f02561f41db9: "Pemotongan" is the noun form of "potong" (peN-...-an drops the p); the checker missed the inflection.
- `site/content` 4d4f470a254250a8: "pemotongan terindeks" uses the noun form of "potong" (peN-...-an drops the p) for "indexed cut".
- `site/content` 55c37f14f3f08104: "memotong" is the active verb form of "potong" (meN- drops the p) and also fits the slot crossing the line.
- `site/content` 689ae768dc4ad473: "Pemotongan" is the noun form of "potong" (peN-...-an drops the p) for "the cut of each operation".
- `site/content` 0c4225d8e881e555: "memotong" is the meN- verb form of "potong" (initial p assimilates to m); "air cut" is correctly given as a run without cutting material.
- `site/content` 03b77aae04dbfdfa: "Pemotongan" is the peN-...-an noun of "potong" (initial p assimilates to m), the correct word for "the cut".
- `site/content` b20a03cb6e885d0c: "pemotongan" is the peN-...-an noun of "potong" (initial p assimilates to m), the correct word for "the cuts".
- `site/content` 2d5e49b5e9f435dd: "memotong" is the meN- verb form of "potong" (initial p assimilates to m), correct for "while it cuts".
- `site/content` 8cf07f0fd409952c: "memotong" is the meN- verb form of "potong" (initial p assimilates to m), used correctly for both "air-cut" (without cutting material) and "cut".
- `site/content` 795b63ab45293cd3: "pemotongan" is the correct noun inflection of "potong" (pe- + potong + -an, the p drops); the checker missed it.
- `site/content` 1e6ec6e7e2e0f668: "memotong" and "pemotongan" are correct inflections of "potong" (the p drops after the prefix); the checker missed them.
- `site/content` fd994065e9bfcd95: "pemotongan" is the correct noun inflection of "potong" (the p drops after the prefix); the checker missed it.
- `site/content` 47de7fe1533581f4: "pemotongan" is the correct noun inflection of "potong" (the p drops after the prefix); the checker missed it.
- `site/content` c56444039d0aa13f: "memotong" is the correct active verb form of "potong" (the p drops after meN-); the checker missed it.
- `site/content` e966b5c17b5e4319: "memotong" is the correct active verb form of "potong" (the p drops after meN-); the checker missed it.
- `site/content` e8ea866d679caef3: The text already uses the glossary word: "memotong" is the regular meN- verb form of "potong" (the initial p drops), which the checker missed; "memotong batang sampai putus" correctly says that the program cuts through the bar.
- `site/content` 9d638fa168a2e7df: 'Feed hold' is the name of a machine control button that pauses the feed motion, not the feed speed; the text keeps the name and explains it with 'gerak pemakanan'. (other sense: feed)
- `site/content` d5d5bb9c54f74423: 'memotong' is the regular meN- verb form of the glossary word 'potong' (the p drops); the checker missed the inflection.
- `site/content` 864b53b6116d288a: 'memotong' is the regular meN- verb form of the glossary word 'potong' (the p drops); the checker missed the inflection.
- `site/content` 39be050325f4c6a1: 'pemotongan' is the regular peN-an noun of the glossary word 'potong' (the p drops), missed by the checker; 'feed hold' is the name of a button that pauses the feed motion, not the feed speed. (other sense: feed)
- `site/content` e27789487fefe1c6: 'pemotongan' is the regular peN-an noun of the glossary word 'potong' (the p drops); the checker missed the inflection.
- `site/content` cd3cb0f0470f79cd: 'pemotongan frais' (milling cuts) uses the regular peN-an noun of the glossary word 'potong' (the p drops); the checker missed the inflection.
- `site/content` 2ff3035587fb0c11: 'pemotongan' is the regular peN-an noun of the glossary word 'potong' (the p drops); the checker missed the inflection.
- `site/content` d4a94764a7820726: 'Contour' here is the name of the operation button in the app menu path '2D tab > Contour', so it stays in English. (other sense: contour)
- `site/content` b5d1dda758b0977c: Setups, Stock and Origin are command names in the Operations menu and stay in English; "panel setups" is a menu entry for saved panel arrangements, not a clamping of the work. (other sense: setup, stock, origin)
- `site/content` b7e723ba237c0b53: Setup and Drill are ribbon tab names, and Setup, Toolpath and Stock are ribbon group names; these app labels stay in English. (other sense: setup, drill, toolpath, stock)
- `site/content` 77d3ce4c9edfbe80: Setup is the name of the ribbon tab and of its group; these app labels stay in English. (other sense: setup)
- `site/content` 65567c40bf659fd3: Toolpath is the name of a ribbon group, next to Create, Inspect and Output; this app label stays in English. (other sense: toolpath)
- `site/content` 9808c8afac8a61e8: "memotong" is the correct active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 95b675f58482cecd: "memotong" is the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 7ca2575eaa070f3a: "stock" here is the material left on the wall for the final pass, not the raw block; "benda kerja" would say to leave the workpiece, so "bahan" is right. (other sense: stock)
- `site/content` f2b4bd1ed5050751: "Memotong" is the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 2a32a39d7ceddbe1: "memotong ulir" already uses the glossary word: memotong is the active verb of potong (meN- drops the p), which the checker missed.
- `site/content` 98f9b76806200bea: "sebelum Anda memotong" already uses the glossary word: memotong is the active verb of potong (meN- drops the p), which the checker missed.
- `site/content` 52c4ea4d75d518c1: "memotongnya", "memotong" and "pemotongan" are already inflections of potong (the prefix drops the p), which the checker missed.
- `site/content` c3036bf8778751ea: "sebelum Anda memotong" already uses the glossary word: memotong is the active verb of potong (meN- drops the p), which the checker missed.
- `site/content` f4a7c5e24ce73c79: "memotong" is the regular active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` b2e86c38ebb88c19: "while the tool cuts" is already "sementara pahat memotong"; "memotong" is the regular active verb of the glossary word "potong" (meN- + potong, the p becomes m), which the checker missed.
- `site/content` d8f791ad203aaffa: 'Plane origin' is the name of an app field that the reader must find on screen, so it stays in English; the segment has no other use of 'plane' outside the token. (other sense: plane)
- `site/content` a4708dca80daee16: 'pemotongan' is the regular noun of 'potong' (peN- + potong + -an, the p drops), so the glossary word is already used; the checker missed the inflection.
- `site/content` cd9e59c734a47e87: 'pemotongan' and 'pemotongannya' are regular inflections of 'potong' (peN- + potong + -an, the p drops), so the glossary word is already used; the checker missed them.
- `site/content` f89173813920858d: "memotong" is the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 789544b2c36968e7: "Pemotongan" is the regular peN-...-an noun form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 08c3e9acb9433899: "memotong" is the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 52c92c4055765852: "Contour" occurs only in the operation name 5-Axis Contour, which stays in English like Parallel and Scallop. (other sense: contour)
- `site/content` bae105398be68ae5: "memotong" is the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 69f2a6299f5305d3: "no part of an entry" means no portion of the entry move, not a workpiece; "bagian" is right and "komponen" would be wrong. (other sense: part)
- `site/content` ea47b32b2c870cf6: The text already has "memotong", the regular meN- verb form of "potong" (the p drops), for "cuts its seam"; the checker missed the inflection.
- `site/content` a547bea8ecfb86cf: "cut" is already translated with "memotong", the regular meN- verb form of "potong" (the initial p drops), which the checker missed.
- `site/content` 8cc602e66ccb8ca5: "cuts" is already translated with "memotong", the regular meN- verb form of "potong" (the initial p drops), which the checker missed.
- `site/content` 3b518d9882d91cc9: "the cut" is already translated with "pemotongan", the regular peN-an noun form of "potong" (the initial p drops), which the checker missed.
- `site/content` 0f859b1308eb6589: "cut" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (initial p becomes m); the checker missed the inflection.
- `site/content` f9d9a182d225805c: "cut" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (initial p becomes m); the checker missed the inflection.
- `site/content` d807fd4767e3158d: All flagged terms (surface, tool, stepdown, setup, stock, axis) occur only inside quoted messages that the program prints, which must stay in English; the only text outside the quotes is translated and has no shop term.
- `site/content` e75477ffb53b3055: The text already uses the glossary word: 'memotong' is the regular active meN- form of 'potong' (the initial p drops), which the checker missed.
- `site/content` 80396506b33abb27: The text already uses the glossary word: 'memotong' is the regular active meN- form of 'potong' (the initial p drops), which the checker missed.
- `site/content` aabcdda6ae53210c: All seven terms occur only inside straight-quoted messages that the program prints, which must stay in English; the only prose, 'Common refusals', is translated and has no glossary term. The terms are listed in other_sense because they are literal program text here, not because their shop sense diff (other sense: tool, stock to leave, axis, part, stepdown, setup, stock)
- `site/content` 7a30fdff3c98d06d: "pemotongan" and "antarpemotongan" are correct inflections of the glossary word "potong" (peN- + potong + -an, where the p drops); the checker missed them.
- `site/content` e9060d78ffeec60e: "the tool that cuts" is already "pahat yang memotong"; "memotong" is the regular meN- inflection of "potong" (the initial p drops), which the checker missed.
- `site/content` cc23ed77792f2299: "the program cut into the part" is already "program memotong ke dalam komponen"; "memotong" is the regular meN- inflection of "potong" (the initial p drops), which the checker missed.
- `site/content` 0b9543c84f9f98c5: cut: the text already uses 'memotong', the regular meN- verb form of 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` f4e8602091184984: cut: the text already uses 'pemotongan', the regular peN-an noun form of 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` 9b112e2358d46e30: offset: here it is only the operation name 2D Offset / Offset, not a tool length offset, so 'kompensasi panjang' would be wrong; cut: the text already uses 'memotong', an inflection of 'potong' that the checker missed. (other sense: offset)
- `site/content` 1545a530931d1f3c: cut: the text already uses 'pemotongan' and 'memotong', regular inflections of 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` 9d81b41f816ec6ed: cut: the text already uses 'memotong', the regular meN- verb form of 'potong' (the p drops after the prefix), which the checker missed.
- `site/content` 65648ca585cf5bbe: 'cut' is already translated with 'memotong', the regular meN- verb form of the glossary word 'potong' (the initial p drops), which the checker missed.
- `site/content` c65bfb27ff80baa9: 'cut' is already translated with 'memotong' in all three places, the regular meN- verb form of the glossary word 'potong' (the initial p drops), which the checker missed.
- `site/content` 41fca171d8c727fe: "material" occurs only inside the quoted program message ("stands in the part material"), which must stay in English; the prose around it does not use the term. (other sense: material)
- `site/content` f74371baaee0f646: "could cut into" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops), which the checker missed.
- `site/content` deb17648913c7090: "pemotongan" (twice) is the regular pe-...-an noun of "potong" (the p drops after the nasal prefix); the checker missed the inflection.
- `site/content` fbea8a653e42d4ed: "pemotongan dimulai" already uses the pe-...-an noun of "potong" (the p drops after the nasal prefix); the checker missed the inflection.
- `site/content` 67aba2644ed838b6: "melaporkan pemotongan" already uses the pe-...-an noun of "potong" (the p drops after the nasal prefix); the checker missed the inflection.
- `site/content` 1e4ec04b17f0c9ef: "pemotongan pertama" already uses the pe-...-an noun of "potong" (the p drops after the nasal prefix); the checker missed the inflection.
- `site/content` 36ebacb713a0b147: "memotong" (verb) and "pemotongan tembus" (through cut) are regular inflections of "potong" (the p drops after the nasal prefix); the checker missed them.
- `site/content` 556480b0b82ae924: "pemotongan yang selesai" already uses the pe-...-an noun of "potong" (the p drops after the nasal prefix); the checker missed the inflection.
- `site/content` d922d01f33d8629f: "pemotongan" is the regular peN-...-an inflection of the glossary word "potong" (the initial p drops after the prefix), so the checker missed it; the sense (the cut can move out from the hole) is right.
- `site/content` 59fc2fb4afc636c6: "Drill" here is the name of the CamCraft operation ("no Drill", "the Drills ahead"), which stays in English; "mata bor" would name the cutting tool and "mengebor" is only the verb. (other sense: drill)
- `site/content` b3a8c37f70b674b2: "memotong" (twice) is the active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 1ffb98201c62b429: "memotong" is the active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 5e4567248214eff7: "memotong" (twice) is the active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` d7e212cde0615013: "memotong" is the active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 3f5f13e1c21c4c0e: "memotong" is the active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 859acb0ac33f1de7: 'pemotongan alur' (slotting cut) is the regular pe-...-an noun of 'potong'; the p drops after the nasal prefix, so the checker missed it.
- `site/content` 0954e768dd96158f: 'lakukan pemotongan' and 'melakukan pemotongannya' (cut it, cuts it) use 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` 59f4c74d03f99873: 'melakukan pemotongan semua lintasan' (cuts every pass) uses 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` efeefdcfecacb0a2: 'Lakukan pemotongan alur' (cut the slot) uses 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` 8855d01216a77174: 'melakukan pemotongan dengan pisau' (cuts with a cutter) uses 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` 66e3298033a17271: 'jika pemotongan tidak aman' (if the cut is unsafe) uses 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` 9d3bcef0125c0a5c: 'pemotongan yang terhalang sepenuhnya' (a completely blocked cut) uses 'pemotongan', the regular noun of 'potong' with the p dropped; the checker missed it.
- `site/content` 3dd0e397fe674574: "cut" is "pemotongannya", the regular peN-...-an noun of "potong" (the initial p drops after the prefix), so the glossary word is already used.
- `site/content` ec3e31df8fcb0f3c: "cut" is "Pemotongan", the regular peN-...-an noun of "potong" (the initial p drops after the prefix), so the glossary word is already used.
- `site/content` 0141f505d1b4deea: "deepest cut" is "pemotongan terdalam"; "pemotongan" is the regular noun of "potong" (the initial p drops after the prefix), so the glossary word is already used.
- `site/content` 2abc5b80408b0f46: "cuts" is "memotong", the regular active verb of "potong" (the initial p drops after meN-), so the glossary word is already used.
- `site/content` f27c198ba6720b52: "cuts" is "memotong", the regular active verb of "potong" (the initial p drops after meN-), so the glossary word is already used.
- `site/content` 13fd60da58761677: "cuts" is "memotong" in the gloss after the quoted message, the regular active verb of "potong" (the initial p drops after meN-), so the glossary word is already used.
- `site/content` cf0862074cd6beee: "to cut" is "memotong", the regular active verb of "potong" (the initial p drops after meN-), so the glossary word is already used.
- `site/content` f39a3b040cf79fd5: Already uses 'potong': 'memotong' (cuts a full turn) and 'pemotongan' (cut direction) are regular inflections (meN-/peN- drop the initial p), which the checker missed.
- `site/content` 385ae123edb933ef: cut: already translated with 'memotong' and 'pemotongan', regular inflections of 'potong' (the p drops after meN-/peN-) that the checker missed. peck: here it is the depth step of a chip-break tapping cycle, not drilling, so 'peck drilling' would be the wrong cycle; the text has 'kedalaman peck' wit (other sense: peck)
- `site/content` c0d12a1be36ccd70: cut: already translated with 'memotong' (twice), the regular active verb of 'potong' (the p drops after meN-) that the checker missed.
- `site/content` 3b34245f54ac4968: cut: already translated with 'memotong' (twice), the regular active verb of 'potong' (the p drops after meN-) that the checker missed.
- `site/content` c593038ff0924f3c: 'cuts' is already 'memotong', the regular meN- form of 'potong' (the p drops); the checker missed the inflection.
- `site/content` 6827f453031da546: 'cuts holes' is already 'memotong lubang', the regular meN- form of 'potong' (the p drops); the checker missed the inflection.
- `site/content` 6bec3b4761a539f0: 'cuts one floor circle' is already 'memotong satu lingkaran dasar', the regular meN- form of 'potong' (the p drops); the checker missed the inflection.
- `site/content` 9e149e04038ba048: 'every cut' is already 'setiap pemotongan', the regular peN-...-an noun of 'potong' (the p drops); the checker missed the inflection.
- `site/content` 197b4188d5adbc2c: 'cuts with' is already 'memotong dengan', the regular meN- form of 'potong' (the p drops); the quoted program message stays in English.
- `site/content` 7c770953acea5ff8: 'only cuts where' is already 'hanya memotong di tempat', the regular meN- form of 'potong' (the p drops); the checker missed the inflection.
- `site/content` 5b3fbdb4e9eb16f8: 'a path that cuts one' is already 'lintasan yang memotong salah satunya', the regular meN- form of 'potong' (the p drops); the checker missed the inflection.
- `site/content` d84df1c2958ef399: "could not cut it" is already "tidak dapat memotongnya": memotong is the regular meN- verb form of the glossary word potong (the p drops), which the checker missed.
- `site/content` 48bb1ee53ddf1469: "cut into the raster" is already "memotong ke dalam raster"; memotong is the regular meN- form of potong (the p drops), which the checker missed.
- `site/content` 503cecd3eb60807a: "would cut the model" is already "akan memotong model"; memotong is the regular meN- form of potong (the p drops), which the checker missed.
- `site/content` 5a11a5be565035f9: "pemotongan" is the correct inflection of "potong" (peN- drops the p); the checker missed it.
- `site/content` 1ed89d8aa3007a0b: "pemotongan" is the correct inflection of "potong" (peN- drops the p); the checker missed it.
- `site/content` 937510b5b7d28aeb: "memotong" is the correct active verb form of "potong" (meN- drops the p); the checker missed it.
- `site/content` 91d1d52a52c3e7e6: "memotong" is the correct active verb form of "potong" (meN- drops the p); the checker missed it. The other "cuts" is in quoted program text that stays in English.
- `site/content` e9b35d16b35a82b6: "pemotongan kawat" uses the correct inflection of "potong" (peN- drops the p); the checker missed it.
- `site/content` a5581d0c7eeff23f: "pemotongan" is the correct inflection of "potong" (peN- + potong + -an, the p drops); the checker missed it.
- `site/content` f388d69509c943af: "Pemotongan" (the cut) and "memotong" (cutting) are correct inflections of "potong" (the p drops); the checker missed them.
- `site/content` 234e4f56cf31fe08: "pemotongan" (the cut) and "memotong" (cuts a slit) are correct inflections of "potong" (the p drops); the checker missed them.
- `site/content` f84a38ce5e6514a0: "memotong" (cannot cut) is the correct verb form of "potong" (meN- + potong, the p drops); the checker missed it.
- `site/content` 041c3e25b9b64c71: "memotong" (cuts every straight stretch) is the correct verb form of "potong" (the p drops); the checker missed it.
- `site/content` a086c4df25175d38: "pemotongan" (4-axis cut, the cut's setting) is the correct inflection of "potong" (the p drops); the checker missed it.
- `site/content` 0d483fce34f3f97f: "Pemotongan" (a cut) is the correct inflection of "potong" (the p drops); the checker missed it.
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is. (other sense: cut)
- `site/content` 274195dc5a3db251: "pemotongan" and "memotong" are correct inflections of "potong" (the p drops after the nasal prefix); the checker missed them.
- `site/content` 63e6136e2b3d5308: "pemotongan" is a correct inflection of "potong" (the p drops after the nasal prefix); the checker missed it.
- `site/content` 399023d665dfd76b: "pemotongan" is a correct inflection of "potong" (the p drops after the nasal prefix); the checker missed it.
- `site/content` 59b618fed81d4535: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is; "cutoffs" is already "pemotongan putus". (other sense: cut)
- `site/content` de1f1fcf5524f3e8: "pemotongan" is a correct inflection of "potong" (the p drops after the nasal prefix); the checker missed it.
- `site/content` f5683e1f8b924722: "cut" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops), which the checker missed.
- `site/content` eb83dd88f21d0d41: "cuts the stock" is already translated with "memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops), which the checker missed.
- `site/content` cd5db6d55d7c9d67: "pemotongan" is the correct peN-...-an noun of the glossary word "potong" (the initial p drops after the prefix), so the checker missed it.
- `site/content` 96b7619012ad56be: "bagian pemotongan" already uses "pemotongan", the correct inflection of "potong" (the initial p drops after the prefix), so the checker missed it.
- `site/content` 15f1585288fb788f: "tidak melakukan pemotongan apa pun" already uses "pemotongan", the correct inflection of "potong" (the initial p drops after the prefix), so the checker missed it.
- `site/content` 257b283658ed7240: Both cuts are already "pemotongan", the correct inflection of "potong" (the initial p drops after the prefix), so the checker missed it.
- `site/content` 4d265cc6581a1fbf: "tidak melakukan pemotongan apa pun" already uses "pemotongan", the correct inflection of "potong" (the initial p drops after the prefix), so the checker missed it.
- `site/content` 5b086979f8bbeb99: cut: 'pemotongan' is the regular inflection of 'potong' (peN- + potong + -an, the p drops), which the checker missed; feed: here it is the feed move between the point and the cut, in contrast to the rapid move, not the feed speed of the glossary, so 'gerakan pemakanan' is right. (other sense: feed)
- `site/content` f5eed098e6576b1d: "Part" and "Bore" are names of operation kinds in the app and stay in English (Part is the parting-off operation, not a workpiece); "cuts" occurs only inside the quoted program message, which stays in English. (other sense: part, bore, cut)
- `site/content` e0adc89de4125fa5: "Threading" is the name of an operation kind in the app, both times, and stays in English like the other kind names on this page. (other sense: threading)
- `site/content` 2747db1078ede722: "memotong" is the correct active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` de860f3aac72b491: "cut data" is "data pemotongan"; pemotongan is the correct pe-...-an form of potong (the p drops after the nasal), which the checker missed.
- `site/content` 8790e08bc8ad6e3a: "without cutting" is "tanpa memotong", the correct meN- form of potong that the checker missed; "air cut" stays as the English term with a plain description.
- `site/content` ae37eebfd0c63f6a: "cuts into the model" is "memotong ke dalam model"; memotong is the correct meN- verb form of potong, which the checker missed.
- `site/content` da320e8f344edf69: "cut lengths" is "panjang pemotongan"; pemotongan is the correct pe-...-an form of potong, which the checker missed.
- `site/content` 32e72649706a9664: "memotong" is the correct active verb form of the glossary word "potong" (meN- + potong, the initial p drops); the checker missed the inflection.
- `site/content` 42586be936636b57: "cuts" is already translated as "memotong", the regular meN- verb form of "potong" (the initial p drops: me- + potong = memotong), so the checker missed a correct inflection.
- `site/content` 933d984cf630f6be: Here 'peck' is a cycle parameter, the depth of one peck in mm, not the drilling method; 'peck drilling' names the operation and would wrongly exclude the peck of a tapping cycle. 'kedalaman per peck dalam mm' says it correctly. (other sense: peck)
- `site/content` 9829c1b4d21071dc: "pemotongan" is the correct inflection of the glossary word "potong" (pe-...-an, initial p drops); the checker missed it.
- `site/content` ccb7d5303b6be154: "pemotongan sebelumnya" already uses the correct inflection of "potong"; the checker missed it.
- `site/content` 8ce6b4efa45e67df: "memotong" is the correct active verb form of "potong" (initial p drops after me-); the checker missed it.
- `site/content` 2adb86149f35a42d: The pecks are the steps of a tapping cycle (G84 with Q), not a drilling cycle; "peck drilling" would be the wrong operation. (other sense: peck)
- `site/content` 23e032b79f19a45d: Auto peck is the peck depth value of a chip-break tapping cycle; "peck drilling" would name a drilling cycle, which is wrong for a tap. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: The peck depth is the depth of one step, not the cycle; "kedalaman peck drilling" would read as the depth of the whole drilling operation. (other sense: peck)
- `site/content` a58b659412b212ae: "memotong dinding" already uses the correct active verb form of "potong"; the checker missed it.
- `site/content` f8fa8f618b5737b3: "memotong" is the regular active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 3bbdeefbcfb3ca27: "memotong" is the regular active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` e10aa8f817bd6bc7: "memotong" is the regular active verb form of the glossary word "potong" (meN- + potong, the p drops); the checker missed the inflection.
- `site/content` 16b775f54dd06156: "cut" is already translated with inflections of "potong": "memotong" (meN- + potong, the p drops) and "pemotongan" (peN-...-an + potong); the checker missed the sound change.
- `site/content` f604ba96eb9d7e91: The kerf here is the cut slot itself, which the plasma checks judge along the toolpath (such as kerf crossing); 'lebar kerf' means only the kerf width and would read as a width measurement check. 'kerf (celah potong)' is right. (other sense: kerf)
- `site/content` 15e98d062d9b4cc5: 'Kerf crossing' is a cut path crossing the slot already cut, not a width; 'persilangan lebar kerf' (crossing of the kerf width) would be wrong. 'persilangan kerf (celah potong)' is right. (other sense: kerf)
- `site/content` fb915bd8b4b8ba32: The translation already uses 'memotong' (twice), the regular meN- inflection of 'potong' in which the initial p drops; the checker missed it.
- `site/content` 5b018240e360648e: 'Stands square to the setup' means aligned with the setup axes, not tilted or skewed; 'tegak lurus' would read as the stock standing perpendicular to the setup, so 'lurus dengan sumbu-sumbu' stands. (other sense: square)
- `site/content` 819b3de316c246da: "cut a kept part" is already "memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 31fa774f61608f69: "milling cuts along machine Z" is already "pengefraisan memotong", the regular meN- verb form of the glossary word "potong" (the initial p drops); the checker missed the inflection.
- `site/content` 5dcf3eafdf04dd08: Already uses 'pemotongan' (peN- + potong + -an, the initial p drops), a correct inflection of 'potong' that the checker missed.
- `site/content` 86d80ab4af3c3068: Already uses 'pemotongan' (peN- + potong + -an, the initial p drops) for both cuts, a correct inflection of 'potong' that the checker missed.
- `site/content` 6f5246b5753700a5: Already uses 'pemotongan kawat' for 'wire cut' (peN- + potong + -an, the initial p drops), a correct inflection of 'potong' that the checker missed.
- `site/content` 2448520df567962d: Already uses 'memotong' for the verb 'cuts' (meN- + potong, the initial p drops), a correct inflection of 'potong' that the checker missed.
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool (bagian pemotong), not a machined piece; komponen would be wrong here. (other sense: part)
- `site/content` d5c6b3fa7eededc2: "memotong" is already the correct meN- verb form of the glossary word potong (the initial p drops), and "pemotong" and "pemotongnya" come from it too; the checker missed the inflection.
- `site/content` edc6084822f90412: "clamps" is a verb here (the holder grips the tool shank), not a device that presses the work down; the verb forms "menjepit", "dijepit" and "dijepitnya" are correct, and the noun "klem" or "penjepit" would suggest a workholding clamp. (other sense: clamp)
- `site/content` 26dc4a4c813ff4c1: "clamp" is a verb here (the vise jaws grip the stock across Y or X), correctly translated as "menjepit"; the glossary words "klem" and "penjepit" name a clamping device, which this text does not mention. (other sense: clamp)
- `site/content` 41fbc3614fac1271: "pemotongan" is already the correct inflection of the glossary word "potong" (peN- + potong + -an, where the initial p becomes m); the checker missed it.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 478 uses, 385 ok, 85 other sense, 8 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6557 uses, 5725 ok, 649 other sense, 183 violations.
- These are the numbers after read 4. The glossary of the count is a copy of `data/glossary` with `pilot/docs-i18n/id-wordlist.tsv` as its `id.tsv`, as in the first run; without it the tool finds fewer enforced Indonesian words.

## Time and tokens

Without read 3 and read 4: their tokens were not recorded in this form.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 442 | 3525746 | 3909741 | 1078569 | 25.28 | 97 |
| glossary | 78 | 312 | 519637 | 1110323 | 47326 | 5.33 | 8 |
| read1 | 103 | 412 | 2510480 | 3168064 | 165595 | 24.03 | 26 |
| read2 | 103 | 412 | 2441004 | 3142216 | 122415 | 22.61 | 19 |
| retry | 13 | 52 | 115574 | 220084 | 10436 | 0.59 | 2 |
| wordlist | 7 | 142 | 1099569 | 5189451 | 152002 | 15.84 | 28 |

Wall time: 2026-12-23 19:14 PST to 2026-12-23 22:56 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 150 segments | 1 / 3 / 2 / 2 |
| 3, 26 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 0 |

Class A:

- `54bd2f2c`: "without a cut the grid can show" read as belonging to the material, not the move; "speed over zero" did not say spindle speed.

Class B:

- `f9d7e3f0`: "the page's more menu" read as "the other menus".
- `5b4707d5`: "that takes one row" was attached to the flat of the tool instead of the face.
- `c9244071`: "its more menu" read as "the other menus".
- `48cae51c`: Part hangs here: read as "nothing supports the part and the jaws that hold it"; now: nothing carries the part, and the jaws hold it.
- `6e35c899`: 'neither word' could read as 'lacks one of the two'.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 204 uses, 157 ok, 39 other sense, 8 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 3195 uses, 2720 ok, 294 other sense, 181 violations.
- Violations in the segments of this run: 11 ("cut" 11). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: "First run" has two translations as a link text; "file" and *berkas* are mixed.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/id.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/id.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: typo "Sudut-sudat" -> "Sudut-sudut", and "blok `G03`" word order.
- 809aaedb: "sudut-sudut kasarnya" -> "sudut-sudut pengkasarannya" (matching "offset pengkasaran").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 206 uses, 158 ok, 40 declared another sense, 8 violations.

This is not a native review. Tokens and time were not recorded.
