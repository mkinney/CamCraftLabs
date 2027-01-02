<!-- provenance: report of the full docs translation run (xlate-he-job); made by the driver, our own text. -->
# CamCraft docs in Hebrew: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/he` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/he/user-guide` and `pilot/docs-full/he/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/he-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- Right to left. The Labs site (`scripts/site/docs_full.py`) writes `dir="rtl"` and keeps code left to right. A signed value
  or a row `a x b x c` in the text has a left-to-right mark (U+200E) next to it, see "Round 2 after the review".

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

The rule of the run did not ask for read 3; it was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 8 class A in 5157 warning segments (0.16 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 5 (7) | 0 / 2 (2) | 0 / 1 (1) | 0 / 21 |
| site/content | 4770 | 4770 | 0 (29 after the first round) | 31 / 75 (104) | 8 / 26 (32) | 4 / 55 (59) | 12 / 279 |

The first version of this table had 4741 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate, so no segment was open before read 3, and none is open now.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, at most 5 at a time, not separate `claude -p` runs: that command was not permitted in the session.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3812 of the
  5271 segments with words (346 of the user guide, 3466 of the site), in 48 parts of at most 80, one reader for each part.
  Each reader had `rules.md` and a list of errors that came back in earlier languages and reads.
- **The method changed on the way.** A first try with parts 1 to 5 came back in 17 to 39 seconds with one finding, too
  fast for a careful read. These parts were read again, and from then on each reader wrote a log line for each segment: the
  English words that carry the instruction and the Hebrew words that carry the same. A script checked that no segment is
  missing from the logs. Most readers wrote the log after reading the whole part, not in small steps as the brief asked.
- **Test of the readers:** parts 1 to 10 had 3 planted errors each, only in the reader's copy. One of the 30 was no error:
  it took away an "only" that the English does not have. Of the other 29 the readers found 28; the one that they missed drops
  *רק* (only). The errors were plain ones, and the name of the folder could tell a reader that there was a test.
- **Quiet errors:** in parts 1 to 10 the readers named 1 real error next to the planted ones. So parts 11 to 48 had no planted
  errors and a second look at the longest segments, and 160 segments of parts 1 to 10 (the planted ones in their true text
  and the longest others) were read once more in 2 extra parts. The shorter segments of parts 1 to 10 had no such extra read.
- **Search after the read:** a script compared all segments, listed or not, for a lost or added "only", "never", "must", order,
  side and limit, and shop terms (13 patterns) for the wrong Hebrew word. It found no lost instruction word. The terms gave
  the corrections of the second row.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 4 | 28 | 32 |
| Found by the search after read 3 | 0 | 28 | 28 |
| Headings that did not agree with the references to them | - | - | 3 |

Each correction was compared with the English before it was applied, and some got other words than the reader proposed. All
went through `apply`; none was refused. The readers called all their findings B; 4 were raised to A in this check. Class A
is not above 10, so there was no read 4. The changed segments were not read again by another reader.

Class A:

- `42a350d7ea0a95aa` (multi-axis operations): a lead is used "off the last pass"; the Hebrew said in the descent from it.
- `aabcdda6ae53210c` (multi-axis operations): pick an edge, not an end loop or rim; the Hebrew words for edge and rim were turned round.
- `d9bb6b8a02cd2485` (posting): the post unclamps the rotary before the first G93 block "and clamps after"; the Hebrew said
  that it clamps after that first block. The new text is as open as the English; the post itself was not looked at.
- `4598e54ba2b21b15` (refusals): the spark gap of a sinker EDM condition was called by the word for clearance.

Class B, in groups:

- *setup* as דפינה (clamping) where the setup of the app is meant, now העמדה: 21 segments. Where it means the clamping itself, דפינה stays.
- The wrong thing named: *punch* as a hammer; *spindle* as an axis; the turning operation *Bore* as a hole; *ream* by a word that is
  not reaming; the *clamp* of a tool holder (its clamping type) as a work clamp; *nose centre*; *frames*; the project *format*
  as a template; the *STEP budget* as a budget of steps; *the program* (CamCraft) as the NC program.
- *never generated* as "never created"; *proving out* as "proof"; *climb milling* by a second term on one page.
- A sentence tied to the wrong part: "not universally accepted" could be read as "never accepted"; which transforms are applied
  before the hooks; what comes "first"; a question to the user in place of a condition; an added "only".

**For the native reader:** *punch* is written in four ways (פונץ', פאנץ', פואנסון, פטריצה), and the lead angle of a tool is mostly
זווית הקדמה. The meaning is not wrong, so they were left; one word for each would be better.

Not read a third time: the 1459 segments that the script did not list. This is not a native review.

## Round 2 after the review

The reviews of PR #1186 at `adf46578` and `02b63554` found no changed meaning in their samples. This round (2026-12-23)
corrects what they name. 105 segments changed, all through `apply`; some are in two rows of the table. No new reader read
them: the sign order was checked by a script, and the other changes were compared with the English by the agent that made them.

| What | Segments |
|---|---:|
| Left-to-right mark (U+200E) at a signed value (`-Y`, `-120`, `Turn Y+`) or a row (`6 x 2 x 0.75`) that right-to-left text drew in another order; 96 marks | 66 |
| Wording: see the list | 8 |
| The reader addressed in the plural, as in the rest of the guide; a prompt to an agent, in quotes, stays singular | 33 |

- `11a64880d399ab75`, `489b0ccd29814a23`, `699ead4154afa96f`: בערך (at the value) could be read as "approximately".
- `2d928e32b8f35c09`: "from -90" was written with a prefix hyphen and a minus, `--90`.
- `3f48fad11162c726`: a file path was מסלול (toolpath), now נתיב. `da320e8f344edf69`: *setup sheet* now has the word of the other pages.
- `12597bc5f3fc4349`, `1f9a359655ce069d`: *soft jaw* is now לסת רכה, the word of the word list and of the other segments.

The sign order was computed from the main rules of the Unicode bidirectional algorithm, not looked at in a browser. After
the change the script finds no signed value and no such row in another order outside code marks. Settings with a slash
(`0 / 0 / 90`) keep the order of right-to-left text. Two limits:

- Inside code marks nothing was changed. The Labs site isolates code; in the Markdown preview on GitHub a code mark that
  starts with a sign can still be drawn in another order.
- `feedback` refuses a text with a mark that a reader does not see. A correction of one of these segments has to be given
  without the marks, and they are put back after it.

The word list moved from this folder to `pilot/docs-i18n/he-wordlist.tsv`, because `scripts/site/docs_full.py` stops at a
file that is not a part of the guide. With the move it writes all pages, and `docs_full_check.py` passes.

## Glossary flags kept, with the reason

- `site/content` acb04c06249aceb4: stepover: the text has 'רוחב עיבוד קבוע', the indefinite form of the glossary word 'רוחב העיבוד'. (read 3)
- `site/content` a43bcce1468e054a, a704308877e07fe0: clamp: how a tool holder clamps the tool (its clamping type), not the work clamp מהדק. (other sense: clamp; read 3)
- `site/content` e5a8b2971b04e0b8, f5eed098e6576b1d: bore: the turning operation Bore, חריטה פנימית, not the hole קדח. (other sense: bore; read 3)
- `site/content` 1f9a359655ce069d: jaws: the segment is about soft jaws, לסתות רכות in the word list, not the jaws of a vise or chuck, לחיים. (round 2)
- `docs/user-guide` 3573202677212b23: wall: the text already has "דפנות אנכיות"; דפנות is the regular plural of the glossary word דופן, which the checker missed.
- `docs/user-guide` 0a6aaadf6b265acc: wall: the text already has "דפנות אנכיות", the plural of the glossary word דופן. contour: it occurs only in "Wire Contour", the name of an operation in the app, which stays in English. (other sense: contour)
- `docs/user-guide` b4419e565014b6c3: face: the text already has "הפאות", the plural of the glossary word פאה. dimension: the text already has "המידות", the plural of the glossary word מידה. The checker missed both plurals.
- `docs/user-guide` e263c60921781f3c: Already uses the glossary word: "פאת המתאר" has פאת, the construct form of פאה, for the contour face.
- `docs/user-guide` 0e95d0d32a9a2801: Already uses the glossary word: "פאת כניסה" has פאת, the construct form of פאה, for the entry face.
- `docs/user-guide` dd74d35f1867fe1e: Already uses the glossary word: "פאות נגדיות" has פאות, the plural of פאה, for the opposite stock faces.
- `docs/user-guide` 02431646c8990f66: Already uses the glossary word: "לפאות נגדיות" has פאות, the plural of פאה with the prefix ל, for the opposite stock faces.
- `docs/user-guide` e1c2bcf4a9734251: threading hole here is the start hole for threading the EDM wire (השחלת החוט), not cutting a screw thread, so הברגה would be wrong (other sense: threading)
- `docs/user-guide` efafb797a77a8adc: already uses the glossary word: דפנות is the plural of דופן, which the checker missed
- `docs/user-guide` cc6d3d1f6dc0d456: already uses the glossary word: דפנות is the plural of דופן, which the checker missed
- `docs/user-guide` dc95eb1fb4128c34: The translation already uses the glossary word: "פאות" is the regular plural of "פאה" (a bounded surface of the solid), which the checker missed.
- `docs/user-guide` 7ac364d711f0909c: The noun 'table face' is already 'פאת השולחן': 'פאת' is the construct form of the glossary word 'פאה', which the checker missed; 'faces up' is a verb, correctly 'פונה למעלה'.
- `docs/user-guide` c34b671e8f098525: 'מפאת השולחן' already uses the glossary word: 'פאת' is the construct form of 'פאה' with the prefix 'מ' (out of), which the checker missed.
- `docs/user-guide` 0ecfffbf0a256114: 'פאת השולחן' already uses the glossary word: 'פאת' is the construct form of 'פאה', which the checker missed.
- `docs/user-guide` 9ac7972612c87e0c: 'פאת השולחן' already uses the glossary word: 'פאת' is the construct form of 'פאה', which the checker missed.
- `docs/user-guide` fbd5ef4180f00a78: The text already has "המידות", the definite plural of the glossary word מידה, in the right sense; the checker missed the inflection.
- `docs/user-guide` a2b31a736f72dc2b: The text already has "והחריצים", the definite plural of the glossary word חריץ, in the right sense; the checker missed the inflection.
- `docs/user-guide` d1a7359dd421a160: The text already uses the glossary word: 'הפאות' and 'פאות המקור' are plural forms of 'פאה' (face of a solid); the checker missed the inflection.
- `docs/user-guide` 6ceb46b9a8ba48f5: The text already uses the glossary word: 'מידות' is the plural of 'מידה' (measured size); the checker missed the inflection.
- `docs/user-guide` dbf35f4ca42f0430: The text already uses the glossary word: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה'; the checker missed the inflection.
- `docs/user-guide` 7be11b928849a88e: "face" is already translated with the glossary word: "שפאת" is the prefix ש plus "פאת", the construct form of "פאה", which the checker missed.
- `site/content` 6e690c8d05bc0a7e: Already uses the glossary word: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה' (fixture); the checker missed the inflection.
- `site/content` 1733b26a2dabb47c: "finish" in this list of principles is surface finish (surface quality), correctly given as טיב פני השטח; גימור / עיבוד גמר would read as the finishing pass, a known error. (other sense: finish)
- `site/content` c481c411aa2dc11f: "facing" here is the milling recipe, listed with squaring and pockets and apart from the lathe; the glossary word חריטת מצח means facing by turning, so כרסום מצח (face milling) is right. (other sense: facing)
- `site/content` 6328189a720770e0: The translation already uses the glossary word מידה in its regular plural, המידות / והמידות, for both occurrences of 'dimensions'; the checker missed the inflection.
- `site/content` 8c0e07eae2c22661: The text already uses the glossary word: 'מידות התיבה' is the plural construct of 'מידה' (box dimensions); the checker missed the inflection.
- `site/content` ff5ad28997b968e2: The text already uses the glossary term: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה' (fixtures); the checker missed the inflection.
- `site/content` a4d1a277831d43a0: "מתקני הדפינה" is the definite plural construct of the glossary word "מתקן דפינה"; the checker missed the inflection.
- `site/content` bc81e880698636c5: "ומתקני הדפינה" is the definite plural construct (with the prefix "and") of the glossary word "מתקן דפינה"; the checker missed the inflection.
- `site/content` 24004771c0a70bfb: fixture: the text already has the glossary word as the definite plural construct "מתקני הדפינה" (from "מתקן דפינה"); the checker missed the inflection.
- `site/content` c2c8f0ebf34e30a2: cut: a verb here (how the simulated drill removes material), correctly translated with the verb "חותך" of the same root; the glossary word "חיתוך" is the noun for one cutting action. (other sense: cut)
- `site/content` 91c6df1ebf914a10: section: a section of the NC program that a new A index starts, so "מקטע" is right and "חתך" (sectional view on a drawing) would be wrong. fixture: the text already has the glossary word as the definite plural construct "מתקני הדפינה"; the checker missed the inflection. (other sense: section)
- `site/content` b91edfa442c415c4: The text already uses the glossary word: מידות is the regular plural of מידה, which the checker missed.
- `site/content` c5618df9986404f8: The text already uses the glossary word: מתקני דפינה is the plural construct of מתקן דפינה, which the checker missed.
- `site/content` 76efec64aa4d824a: Sheet here is flat stock of any material that parts are nested on, not a drawing page (גיליון) and not only sheet metal (פח); לוח is the right word. (other sense: sheet)
- `site/content` 61ff7a5d417af68c: The translation already uses the glossary word: 'שהמידות' is the plural of 'מידה' (מידות) with the prefixes ש+ה; the checker missed the inflection.
- `site/content` 37987df46495070e: "3D Pocket" is the name of a CamCraft operation, kept in English like Parallel, Scallop, Morph and Pencil in the same sentence; the segment does not mention a pocket as a shape. (other sense: pocket)
- `site/content` d096dbf6a42088f7: "Wire EDM" occurs only inside the names of the posts and the machine template (Agie Wire EDM (AgieVision), G-EDM Wire EDM), which stay in English. (other sense: wire EDM)
- `site/content` e124d81af214304f: "tool table" is the control's data table of tools, correctly טבלת הכלים; שולחן is the machine table that holds the work. (other sense: table)
- `site/content` 28bfcb38ba7cd931: "tool table" is the data table of tools, correctly טבלת הכלים; שולחן is the machine table that holds the work. (other sense: table)
- `site/content` aba59a8fa5754291: 'automatic threading' is feeding the EDM wire through the guides (השחלת חוט), not cutting a screw thread, so הברגה would be wrong. (other sense: threading)
- `site/content` b393bea8b2981a39: Already uses the glossary word: דפנות is the regular plural of דופן (wall).
- `site/content` f1106b4e37361fa8: Already uses the glossary word: הפאות is the definite plural of פאה (face of a solid).
- `site/content` 6af3e681a9b8eb9f: Already uses the glossary word: פאת (in פאת ייחוס, datum face) is the construct form of פאה.
- `site/content` f994835bf89076b3: 'face mill' is the cutter, and כרסם מצח is the correct Hebrew name for it; the glossary words mean a surface of a solid (פאה) or the facing operation (כרסום מצח), not the tool. (other sense: face)
- `site/content` 1f659abb4569059d: Already uses the glossary term: "למתקני הדפינה" is the definite plural of "מתקן דפינה" with a prefix; the checker missed the inflection.
- `site/content` 9e9bec1e7d409ded: Already uses the glossary term: "ומתקני דפינה" is the plural of "מתקן דפינה" with the prefix for "and"; the checker missed the inflection.
- `site/content` dfd02a7d435df612: The text already uses the glossary word: בחריצים is the plural of חריץ with the prefix ב (in the slots); the checker missed the inflection.
- `site/content` 5c9f400a21574d1d: "air entry" is a record in the machine file (רשומה), not the way the tool enters the material, so כניסה would be wrong. (other sense: entry)
- `site/content` 8c64f90aac6d0191: The text already uses the glossary term: רוחב עיבוד is the indefinite form of רוחב העיבוד, used twice (ברוחב עיבוד קטן, ברוחב עיבוד קטן מאוד); the checker missed it.
- `site/content` 3d85669d51e6d426: 'the whole program passes' is a verb: the program passes the check; the glossary noun means a tool pass, so it does not fit. (other sense: pass)
- `site/content` da2ebc93968269fa: 'the other required checks pass' is a verb: the checks succeed; the glossary noun means a tool pass, so it does not fit. (other sense: pass)
- `site/content` bbf2476487c729b7: The text already uses the glossary word: 'דפנות' is the regular plural of 'דופן', which the checker missed.
- `site/content` 1c7cfade5d7c2534: The text already uses the glossary term: מתקני הדפינה is the definite plural of מתקן דפינה; the checker missed the inflection.
- `site/content` be0260b4f1719c51: "cut it" is a verb (imperative) here, the glossary means the noun; חתכו is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` cc942d8b7b79fb31: "are best cut" is a verb here, the glossary means the noun; לחתוך is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` 7bdd59d9544532c9: "cannot cut" is a verb here, the glossary means the noun; לחתוך is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` 79219c0b5625672a: The text already uses the glossary term: חריצים is the plural of חריץ; the checker missed the inflection.
- `site/content` 158334c20d548829: wall: דפנות is the plural of דופן, so the glossary term is already used; cut: "cuts the surfaces" is a verb here, the glossary means the noun, and תחתוך is the verb of the same root. (other sense: cut)
- `site/content` 6e3f1fbb2d02eafb: face: 'פאות' is the plural of the glossary word פאה, missed by the checker; control: keyboard and mouse controls of the app, not the CNC control unit, so בקר would be wrong. (other sense: control)
- `site/content` 679fda38b2b13ba8: facing: the milling recipe that flattens the top of the stock, listed apart from turning; חריטת מצח is a lathe term and would be wrong here. (other sense: facing)
- `site/content` 0000632d7e136712: finish: 'from start to finish' means to the end, not a finishing pass; face: 'פאות' is the plural of the glossary word פאה, missed by the checker. (other sense: finish)
- `site/content` b8f2c2bd656b2808: fit: a verb here (size the stock to the model, the bar fits in the box), not the fit of mating parts; face: 'הפאות' is the plural of the glossary word פאה, missed by the checker. (other sense: fit)
- `site/content` ffbbd380bb50da56: face: 'בפאת' is the construct form of the glossary word פאה with a prefix, missed by the checker.
- `site/content` 55c37f14f3f08104: cut: a verb here (the slot must cut the line), correctly the verb לחתוך; the glossary word חיתוך is the noun. (other sense: cut)
- `site/content` c30b537f2f585d18: slot is already translated with the glossary word: חריצים is the plural of חריץ (final ץ becomes צ), which the checker missed
- `site/content` 2d5e49b5e9f435dd: rotary occurs only in the operation name Rotary Parallel, which stays in English; it does not name a rotary axis or table here (other sense: rotary)
- `site/content` 795b63ab45293cd3: "from start to finish" is an idiom for the whole job, not a finishing pass or finishing to size; "מתחילתה ועד סופה" is right. (other sense: finish)
- `site/content` 33b53fe400c58f3b: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` c63041e94924408a: "מתקני הדפינה" is the definite plural of the glossary term "מתקן דפינה"; the checker missed the inflection.
- `site/content` 55bad7b069cc31ee: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` b9215ba549e3dfb6: "חריצים" in "מערך חריצים" is the plural of the glossary word "חריץ"; the checker missed the inflection.
- `site/content` cd8735bf68a4ebe6: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` 3906cc83fe79d254: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` c39cab9d39277395: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` be603b6b56987ebd: "פאת" in "פאת הקצה" is the construct form of the glossary word "פאה"; the checker missed the inflection.
- `site/content` fd747726829d254c: The text already uses the glossary word: 'פאת הקצה' is the construct form of 'פאה' (end face); the checker missed the inflection.
- `site/content` f113b9e4ec0fc6ed: 'פאת הקצה' is the construct form of 'פאה', so face is already right; 'cuts' and 'is cut' are verbs, correctly given as 'חותך' and 'נחתכת', while the glossary row is the noun. (other sense: cut)
- `site/content` e8ea866d679caef3: 'cuts through the bar' is a verb, correctly given as 'חותכת'; the glossary row is the noun for one cutting action. (other sense: cut)
- `site/content` 8873b7b1c56e3e8f: 'Hub' is a product name (the PathPilot simulator) in the label 'Hub reading', not the boss of a wheel or gear; 'טבור' would be wrong. (other sense: hub)
- `site/content` 6cd1aec368577491: The text already uses the glossary word: 'פאת הקצה החופשי' has the construct form of 'פאה' (free end face); the checker missed the inflection.
- `site/content` 699ead4154afa96f: 'Hub' is a product name (the PathPilot simulator) in the label 'Hub reading', not the boss of a wheel or gear; 'טבור' would be wrong. (other sense: hub)
- `site/content` 864b53b6116d288a: Already uses the glossary word: 'פאת הקצה' is the construct form of 'פאה' (end face).
- `site/content` f54ac4b24925749d: Already uses the glossary word: 'ולמידות' is the plural of 'מידה' with the prefixes ו and ל.
- `site/content` e27789487fefe1c6: Already uses the glossary word: 'כמתקני דפינה' is the plural construct of 'מתקן דפינה' with the prefix כ.
- `site/content` 0549d9af614034b6: Already uses the glossary word: 'פאת התחתית' is the construct form of 'פאה' (floor face).
- `site/content` 1f714edf0da1517c: Already uses the glossary word in the plural construct: מתקני דפינה, מתקני הדפינה (plural of מתקן דפינה); the checker missed the inflection.
- `site/content` b5d1dda758b0977c: Stock and Origin are names of entries in the Operations menu, listed with Setups, Generate and Simulate; app labels stay in English. (other sense: stock, origin)
- `site/content` 77d3ce4c9edfbe80: View is the name of a ribbon group in the app, like File, Setup and Edit, not a projection on a drawing; app labels stay in English. (other sense: view)
- `site/content` cf64d02b2b642951: Already uses the glossary word in the plural: מתקני דפינה (plural of מתקן דפינה); the checker missed the inflection.
- `site/content` 19c7ea17194c7234: "wall" is already translated with the glossary word: "דפנות" (twice) is the regular plural of "דופן", which the checker missed.
- `site/content` 70667d6f790c556b: The translation already uses the glossary word: "פאות" is the regular plural of "פאה" (bounded surface of a solid), which the checker missed.
- `site/content` c007ea94d61ec7c6: The text already uses the glossary word: פאזות is the regular plural of פאזה; the checker missed the inflection.
- `site/content` f2b4bd1ed5050751: Sheet here is flat stock of any material; פח would limit it to sheet metal, which the English does not say, and גיליון is a drawing page. לוח is the right word. (other sense: sheet)
- `site/content` ac4becc4d5cf8993: The text already uses the glossary word: 'פאות' is the regular plural of 'פאה' (a face of a solid); the checker missed the inflection.
- `site/content` e93da90b5cbd1f16: The text already uses the glossary word: 'מתקני דפינה' is the plural construct of 'מתקן דפינה'; the checker missed the inflection.
- `site/content` 4b181c4b8a913e65: "takes the tilted-tool path" means the branch of the check logic for tilted tools, not a toolpath; the text correctly says the tilt is checked by the tilted-tool rules. (other sense: path)
- `site/content` 91630aa308008ae2: Already uses the glossary words: פאת ההרכבה is the construct form of פאה, and מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` 1832bfbded076f14: Already uses the glossary words: פאת ההרכבה / פאת הרכבה is the construct form of פאה, and מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` e3103732629501a8: Already uses the glossary word: פאת הרכבה is the construct form of פאה.
- `site/content` 7dfbdcf9778363dd: 'allowance' here is the deviation the gouge check permits, not stock left for a later operation; תוספת עיבוד would be the wrong sense, and הסטייה המותרת is right. (other sense: allowance)
- `site/content` 348c1db47db2e3a2: The text already uses the glossary word: פאות is the plural of פאה.
- `site/content` 443466099c73d76d: The text already uses the glossary word: פאות and the construct form פאת are inflections of פאה.
- `site/content` ac6d23b9b034e7d0: The text already uses the glossary word: מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` 90f52f13bc9d6ed4: The text already uses the glossary word: פאת הקצה has the construct form of פאה.
- `site/content` 8a82a493123c9c51: The text already uses the glossary word: פאת הקצה has the construct form of פאה.
- `site/content` b80d8b611b6182ae: 'Passes' occurs only as the name of the Passes tab in the app, which stays in English. (other sense: pass)
- `site/content` 2cf3eb8651d20a38: "cuts" is a verb here ("It cuts the passes in levels"), translated with the verb חותכת of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` ff38692d4ff530d3: "cut" is a verb here ("Engrave and Trace cut flat planes"), translated with the verb חותכים of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` 0687dc7c8f03da11: The text already uses the glossary word: פאת קצה is the construct form of פאה.
- `site/content` e9fdc5bcb47ccbd0: Face, 2D Contour, 2D Pocket, Slot, Trochoidal Slot and 2D Chamfer are operation names of the app and stay in English. (other sense: face, contour, pocket, slot, chamfer)
- `site/content` 6fc08dd84c99b500: "section" is a part of the posted program (מקטע), not a cut through a part on a drawing; חתך would be wrong. (other sense: section)
- `site/content` 3563a144edf01e0b: The text already uses the glossary word: המידות is the definite plural of מידה.
- `site/content` d23aee13c7a30faa: The text already uses the glossary word: מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` 3cebcf0cc2fee6b9: This is face milling on an indexed mill, so כרסום מצח is right; the glossary word חריטת מצח means facing on a lathe. (other sense: facing)
- `site/content` c193838398e7ec2c: The text already uses the glossary word: מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` b4a062bbf398fc17: 'is cut as a circle' is a passive verb, correctly translated with the verb נחתך of the same root; the glossary row is the noun for a cutting action. (other sense: cut)
- `site/content` 0edbee42ead1ec94: Rotary and Deburr occur only in the operation names Rotary Parallel, Rotary Guided and Multi-Axis Deburr, which stay in English. (other sense: rotary, deburr)
- `site/content` 3c04030c683ca53d: Both terms occur only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis, deburr)
- `site/content` cd9e59c734a47e87: Both terms occur only in the operation name Multi-Axis Deburr, which stays in English. (other sense: multi-axis, deburr)
- `site/content` dd4721791b522635: Already uses the glossary term: "רוחב עיבוד" is the indefinite form of "רוחב העיבוד", correct for "a stated stepover".
- `site/content` 49e61d47723399d8: "is cut" is a verb here, translated by the verb "נחתך" (same root as the glossary noun "חיתוך"); the glossary means the noun. (other sense: cut)
- `site/content` 05786fb118244a8d: Already uses the glossary term: "וממתקני הדפינה" is the definite plural of "מתקן דפינה" with prefixes.
- `site/content` 52c92c4055765852: Already uses both glossary terms: "הדפנות" is the plural of "דופן" (wall) and "הפאות" is the plural of "פאה" (face).
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` 6b186a4f7fef14d2: "Contour" occurs only in the operation name 5-Axis Contour, in the quoted program message and its gloss; the name stays in English. (other sense: contour)
- `site/content` b2ff3c0fe30cb573: The translation already uses the glossary word: פאות is the regular plural of פאה, which the checker missed.
- `site/content` 8a5d83ac53ff7904: The translation already uses the glossary word: פאות (כשנבחרו פאות) is the regular plural of פאה, which the checker missed.
- `site/content` 182896ef30a082c9: "never cut" is a passive verb; the text has the verb of the same root (נחתך), while the glossary word חיתוך is the noun for a cutting action. (other sense: cut)
- `site/content` c1756c39ece1e257: All flagged terms stand only inside quoted messages that the program prints, which must stay in English; the text outside the quotes has none of them. (other sense: axis, pass, bar, rotary, contour, stepdown, stock, part, operation, cut, radial, revolve, end mill, tool)
- `site/content` d51fb27163c2827a: The text already uses the glossary word: פאות is the regular plural of פאה (model faces); the checker missed the inflection.
- `site/content` 34579d176678f0af: wall: the text already uses דפנות, the plural of the glossary word דופן, which the checker missed. cut: "does not cut the same seam line" is a verb, translated with the verb חותכת of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` ea47b32b2c870cf6: "the wrap cuts its seam" is a verb for the software opening the model along a seam, not a machining cut or removed material; the verb חותך is right. (other sense: cut)
- `site/content` 30a9eac70e99ceb1: All flagged terms stand only inside quoted messages that the program prints, which must stay in English. (other sense: rotary, mesh, radial, rough)
- `site/content` 202227ead0f330e2: "is cut once" is a passive verb; the text has the verb of the same root (נחתכת), while the glossary word חיתוך is the noun for a cutting action. (other sense: cut)
- `site/content` f18626c6f9acf9bf: "face" is already translated with the glossary word: "הפאות" is the definite plural of "פאה", which the checker missed.
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name "Rotary Flow" inside the quoted program message, which stays in English; no rotary axis or table is mentioned. (other sense: rotary)
- `site/content` e0f286b947cd8bf4: 'cut' is a passive verb here (stock is never cut in fewer levels); the text has the verb of the same root, נחתך, while the glossary word is the noun. (other sense: cut)
- `site/content` 0f859b1308eb6589: 'cut' is a verb here (the deep levels cut only part of each turn); the text has the verb of the same root, חותכים, while the glossary word is the noun. (other sense: cut)
- `site/content` 1b4d8c487a6f837c: 'cut' is a participle here (a groove cut with a ball); the text has the verb of the same root, שנחתך, while the glossary word is the noun. (other sense: cut)
- `site/content` 7b46686230faf148: 'passes' occurs only in the app field name Max passes, which stays in English; no pass is named outside the label. (other sense: pass)
- `site/content` f9d9a182d225805c: 'cut' is a verb here (the levels cut only the band); the text has the verb of the same root, חותכים, while the glossary word is the noun. (other sense: cut)
- `site/content` 813fcc361470c5a0: 'stepdown' occurs only as the app label behind token 1 and inside the quoted program message, which stays in English; there is no running-text use to translate. (other sense: stepdown)
- `site/content` e75477ffb53b3055: 'cuts' is a verb here (the tool cuts along the flutes), correctly translated with the verb חותך of the same root; the glossary word is the noun for one cutting action. (other sense: cut)
- `site/content` 976b1d14ad728596: 'Rotary' occurs only in the operation name Rotary Flow, which stays in English; no rotary axis or table is named. (other sense: rotary)
- `site/content` 0b62cc762c88f4b7: The text already uses the glossary word: "דפנות" is the regular plural of "דופן" (wall), which the checker missed because the vav drops in the plural.
- `site/content` bc8c1491c7791cb8: "מתקני הדפינה" is the definite plural of the glossary term "מתקן דפינה"; the checker missed the inflection.
- `site/content` b58c21d945994fa4: "הדפנות" is the definite plural of the glossary term "דופן"; the checker missed the inflection.
- `site/content` 0b9543c84f9f98c5: 'cut' is a verb here (the operations cut with a tool); the text uses the verb of the same root, חותכים / חותך, not the noun חיתוך. (other sense: cut)
- `site/content` 0c59a7610967b946: The text already uses the glossary word: פאות is the plural of פאה (model faces); the checker missed the inflection.
- `site/content` 7d6d5495ea1cf367: חריטת מצח is facing on a lathe (turning); this is the milling Face operation, so כרסום מצח is correct. (other sense: facing)
- `site/content` 9d81b41f816ec6ed: 'cuts' is a verb here (a new Face cuts from the stock top down); the text uses the verb of the same root, חותכת, not the noun חיתוך. (other sense: cut)
- `site/content` 9c6ffc8dc0b0c80a: חריטת מצח is facing on a lathe (turning); the rows and the area belong to the milling Face operation, so כרסום מצח is correct. (other sense: facing)
- `site/content` 57757270fec7258c: חריטת מצח is facing on a lathe (turning); the rows, levels and room belong to the milling Face operation, so כרסום מצח is correct. (other sense: facing)
- `site/content` 6ba8994850fe548f: "facing" is a milling operation on this 2D milling page; the glossary word חריטת מצח means facing on a lathe, so the text correctly uses כרסום מצח (face milling). (other sense: facing)
- `site/content` 48229dbff4bac008: The translation already uses פאות, the plural of the glossary word פאה; the checker missed the inflection.
- `site/content` 4e756cf52ff053ee: "Contour" occurs only as the name of the app page and of the 2D Contour operation, which stay in English. (other sense: contour)
- `site/content` a7a226cffd7bb61a: "is cut from inside" is a verb; the glossary row is the noun. The text uses the verb of the same root, נחתכת, which is correct. (other sense: cut)
- `site/content` ebaae1fef03f6bf4: "cuts on its air side" and "offset cuts the kept part" are verbs; the glossary row is the noun. The text uses the verbs of the same root, נחתך and חותך, which are correct. (other sense: cut)
- `site/content` f74371baaee0f646: "could cut into the finished wall" is a verb; the glossary row is the noun. The text uses the verb of the same root, לחתוך, which is correct. (other sense: cut)
- `site/content` deb17648913c7090: Already uses the glossary word: פאות is the plural of פאה (model faces). Side note: the existing text has a Unicode direction mark before the second token.
- `site/content` 0cabc366e99e122f: 'cut' is only a verb here (the Contour cuts, the band cuts, is cut, cannot be cut); the text uses the verb of the same root (חותכת, נחתכת, לחתוך), while the glossary word is the noun חיתוך. (other sense: cut)
- `site/content` d24beb001e6e72f1: 'cut' is only a verb here (band cuts its rings, not cut as a single pass); the text uses the verb forms חותכת and נחתכים, while the glossary word is the noun חיתוך. (other sense: cut)
- `site/content` 6d2ee1ad4f22751d: Already uses the glossary word: פאת is the construct state of פאה (פאת תחתית = floor face).
- `site/content` cdebfa6aa17a9847: 'Passes' is the name of the parameter panel in the app, so it stays in English; no tool pass is meant. (other sense: pass)
- `site/content` 04297d8451366c77: Already uses the glossary term: רוחב עיבוד is the indefinite form of רוחב העיבוד, correct for 'wide stepover' and 'wider stepover'.
- `site/content` 9a5f48341df5dbda: Already uses the glossary term: רוחב עיבוד is the indefinite form of רוחב העיבוד, correct for 'fine stepover' and 'smaller stepover'.
- `site/content` 7bd7fed5b17f82fb: Already uses the glossary word: פאות is the plural of פאה (פאות מודל = model faces). Side note: the existing text has a Unicode direction mark before the fourth token.
- `site/content` a6371347ce0f2b23: wall: the text already uses the plural of דופן (דפנות, הדפנות); the checker missed the inflection.
- `site/content` b05da172a6276fad: face: 'floor face' is already פאת התחתית, the construct form of פאה; the checker missed the inflection.
- `site/content` e5da80d9e9f98937: dimension: the text already uses המידות, the plural of מידה; the checker missed the inflection.
- `site/content` 6a1e2882052e2b99: dimension: the text already uses המידות, the plural of מידה; the checker missed the inflection. Separate from the flag: there is a Unicode direction mark before 'Auto'.
- `site/content` 4141db0db4230a2e: cut: a verb here ('is cut over'), translated with the verb נחתך; the glossary חיתוך is the noun for a cutting action. Separate from the flag: there is a Unicode direction mark after 'MCP'. (other sense: cut)
- `site/content` d7fb576ccdd97105: cut: only a verb here ('is cut past', 'is cut'), translated with נחתך/נחתכת, while the glossary חיתוך is the noun. face: the text already uses הפאות, the plural of פאה; the checker missed the inflection. (other sense: cut)
- `site/content` 934c64a7840ff6c4: cut: only a verb here ('the tail is cut forward', 'the head is cut in reverse'), translated with the verb נחתך; the glossary חיתוך is the noun for a cutting action. (other sense: cut)
- `site/content` 1e59fc76fcfd2ee6: stepover: the text already uses רוחב עיבוד קבוע, the indefinite form of רוחב העיבוד, as 'a fixed stepover' needs; the checker missed it.
- `site/content` 449344402cc52cb3: Pocket here is the name of the CamCraft operation whose refusals apply, not the recess, so the app name stays in English. (other sense: pocket)
- `site/content` 007beef5fdfbf0cb: Pocket here is the name of the CamCraft operation whose picks apply, not the recess, so the app name stays in English. (other sense: pocket)
- `site/content` a47340126e21222b: Already uses the glossary words: 'רוחב עיבוד אחד' is the indefinite form of 'רוחב העיבוד' (one stepover), and 'חריצים' is the plural of 'חריץ'.
- `site/content` 5d49150da22a9664: Already uses the glossary word: 'רוחב עיבוד אחד' is the indefinite form of 'רוחב העיבוד', required by 'one stepover'.
- `site/content` 2f833d718acf5482: Already uses the glossary word for face: פאות / ופאות is the regular plural of פאה, in the sense of a model surface.
- `site/content` 5455083301c61d3e: Already uses the glossary word for wall: הדפנות is the regular plural of דופן with the article.
- `site/content` a218a15ff2eaa3d6: 'cut' is only a verb here (cut with a ball end mill, each row is cut), correctly נחתך/נחתכת, while the glossary means the noun; stepover is already there as 'רוחב עיבוד' (indefinite form of רוחב העיבוד) and wall as 'הדפנות' (plural of דופן). (other sense: cut)
- `site/content` 5ba32f13db1fc554: groove is already there as 'חריצים', the plural of חריץ; the checker missed the inflection.
- `site/content` 9d3bcef0125c0a5c: face is already there as 'פאות המודל', the plural of פאה; the checker missed the inflection.
- `site/content` ec3e31df8fcb0f3c: The text already uses the glossary word: פאות is the plural of פאה (model faces); the checker missed the inflection.
- `site/content` d869eda891d5bf28: 'cut' is a verb here (the loop is cut first / last), not the noun of the glossary; נחתכת is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` 3971c10a5cd02d79: The text already uses the glossary word: הדפנות is the plural of דופן (the two walls); the checker missed the inflection.
- `site/content` 9f09eeedc0a12209: The text already uses the glossary word: פאת is the construct form of פאה (chamfer face); the checker missed the inflection.
- `site/content` 72b105b8c1e9eb6e: The text already uses the glossary word: פאת is the construct form of פאה (chamfer face); the checker missed the inflection.
- `site/content` e1e434c625f50661: The text already uses the glossary word: הפאות is the plural of פאה (the picked faces); the checker missed the inflection.
- `site/content` 9ceec604effa4ced: 'Chamfer' occurs only in the operation name 2D Chamfer, which stays in English; the chamfer itself is not mentioned. (other sense: chamfer)
- `site/content` a6a9316ba159c8dd: 'pair allowance' is a permitted distance between two outlines, not material left on a surface; המרחק המותר לזוג is right and תוספת would be wrong. (other sense: allowance)
- `site/content` addabd4f0399b1e7: "Cross Drill" is an operation name that stays in English, and "drill it in a setup" is a verb, correctly translated as the imperative קדחו; the glossary words are nouns for the tool or operation. (other sense: drill)
- `site/content` 87fc6b39835235a6: "Thread core" is the core of a tapped thread, not a mould half; the text already has ליבת תבריג, the construct form of ליבה, which is right for the thread. (other sense: core)
- `site/content` 9e149e04038ba048: 'protected faces' is already 'פאות ... מוגנות', with the prefixed plural 'בפאות' of the glossary word פאה; the checker missed the inflection.
- `site/content` 77db5496b885d214: 'source faces' is already 'פאות מקור', the plural of the glossary word פאה; the checker missed the inflection.
- `site/content` 197b4188d5adbc2c: 'operation' occurs only inside the quoted message that the program prints, which stays in English. (other sense: operation)
- `site/content` 718381da37e1f5ff: 'Entry' is the name of a setting and 'Rest roughing' the name of an app option, so both stay in English; the verb 'enter' is already 'נכנסות'. (other sense: entry, roughing)
- `site/content` a07c6788fb0fb4eb: "Retract Z" is the name of an app height field, like "Clearance Z" next to it, and stays in English; the segment has no other "retract" that means the tool motion. (other sense: retract)
- `site/content` be1190f0425486c3: face: the text already uses 'פאות', the plural of the glossary word 'פאה'; the checker missed the inflection.
- `site/content` fb82e47e0774c45a: cut: a verb here ('cuts one pass', 'has already cut'), correctly given as the verb 'חותך' / 'חתך'; the glossary word is the noun. (other sense: cut)
- `site/content` 48bb1ee53ddf1469: face: the text already uses 'פאות', the plural of the glossary word 'פאה'; the checker missed the inflection.
- `site/content` 02c6cf4aba73c5e0: wall: the text already uses 'הדפנות', the plural of the glossary word 'דופן'; the checker missed the inflection.
- `site/content` 78c2a11365af21af: face: 'פאות' is already the plural of 'פאה'. fit: a verb here (the tool radius suits the corner), not a fit between mating parts. control: 'area controls' are settings in the app, not the CNC control unit, so 'בקר' would be wrong. (other sense: fit, control)
- `site/content` 45a8e7a8e0b88515: wall: the text already uses 'הדפנות', the plural of the glossary word 'דופן'; the checker missed the inflection.
- `site/content` f85df33819f96696: wall: the text already uses 'הדפנות', the plural of the glossary word 'דופן'; the checker missed the inflection.
- `site/content` f36eac5c86dd7c67: wall: the text already uses 'והדפנות', the plural of the glossary word 'דופן'; the checker missed the inflection.
- `site/content` 615710fcae0dfe08: cut: a verb here, inside a quoted program message ('cuts with a ball-nose'), correctly given as the verb 'חותכת' in the parentheses; the glossary word is the noun. (other sense: cut)
- `site/content` ba615add17ba5c20: face: the text already uses the glossary word; "פאות" in "שתי פאות נפגשות" is the regular plural of "פאה", which the checker missed.
- `site/content` f0143a8858ac6333: face: the text already uses the glossary word; "הפאות" in "מגעי הפאות" is the definite plural of "פאה", which the checker missed.
- `site/content` a5581d0c7eeff23f: "threading" here is feeding the EDM wire through the start hole (T84/T85 are written after it), not cutting a screw thread; השחלה is the right word and הברגה would be wrong. (other sense: threading)
- `site/content` f84a38ce5e6514a0: "cut" is a verb here ("cannot cut different upper and lower profiles"), while the glossary means the noun; לחתוך is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts" is a verb here ("cuts every straight stretch to size"), while the glossary means the noun; חותך is the verb of the same root as חיתוך. (other sense: cut)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays in Latin letters; it is not a cutting action. (other sense: cut)
- `site/content` fe04e633ce2e499a: The text already uses the glossary word: "המידות" is the definite plural of "מידה"; the checker missed the inflection.
- `site/content` abf07bdbad8efe40: The text already uses the glossary word: "לפאות" is the plural of "פאה" with a prefix; the checker missed the inflection.
- `site/content` 2e31c30b8993c825: Already uses the glossary word: פאת האלקטרודה is the construct form of פאה (face); the checker missed the inflection.
- `site/content` 816d00e94844b902: Already uses the glossary word: הדפנות is the plural of דופן (wall); the checker missed the inflection. Separate note: the text seems to have a Unicode direction mark before token 2, which should be stripped.
- `site/content` eb83dd88f21d0d41: Already uses the glossary word: פאת האלקטרודה is the construct form of פאה (face); the checker missed the inflection.
- `site/content` 8c1bcfaf3c25142a: Already uses the glossary word: פאת האלקטרודה is the construct form of פאה (face); the checker missed the inflection.
- `site/content` 64a7b94fa091bed5: Already uses the glossary word: מרכז פאת האלקטרודה has the construct form of פאה (face); the checker missed the inflection.
- `site/content` 7e20ec005ee97d2d: Already uses the glossary word: ארבע הדפנות has the plural of דופן (wall); the checker missed the inflection.
- `site/content` e831bc0d3caf817a: "is cut" is a passive verb here, not the noun of the glossary; the text has the verb of the same root (נחתכת), which is correct and natural. (other sense: cut)
- `site/content` 89549f2872840243: The translation already uses the glossary word: בדפנות is the plural of דופן with a prefix, which the checker missed.
- `site/content` f344e896162c195c: Bore is the name of a turning operation (internal turning on a lathe), not a hole; קדח is the noun for a hole and would be wrong in this list of operations, so חריטה פנימית (Bore) stands. (other sense: bore)
- `site/content` 706c6e4fa5f64fde: Part and Plane occur only inside the app field labels Top of Part Z, Bottom of Part Z and Parting Plane Z, which stay in English. (other sense: part, plane)
- `site/content` 5e0c664ecd958491: 'pass through a groove wall' is a verb (the blade side would go through the wall), not a machining pass; the verb עובר is right and the noun מעבר does not fit. (other sense: pass)
- `site/content` f5eed098e6576b1d: 'form gauge' is here the name of a cutting tool kind (a form tool that cuts the Form operation), not a measuring tool; מדיד or מד would name a measuring device. (other sense: gauge)
- `site/content` e0adc89de4125fa5: 'form gauge' is here a cutting tool kind with turning data (surface speed, feed per rev), not a measuring tool; מדיד or מד would name a measuring device. (other sense: gauge)
- `site/content` 4b38ce655ea152b8: 'operation' stands only inside the quoted program message, which stays in English; the sense is the glossary one, but the prose has no place for פעולה.
- `site/content` f53a6fa6f4efb6de: The translation already uses the glossary word: הדפנות is the regular plural of דופן, which the checker missed.
- `site/content` bb4b3bec4b851110: 'cut' is a verb here (piece cut off, cuts a stub off), translated with the verb forms נחתכה / חותך; the glossary noun חיתוך does not fit. (other sense: cut)
- `site/content` bcd9137df8421eac: The text already uses the glossary word: פאת הקצה ('end face') has פאת, the construct form of פאה, which the checker missed.
- `site/content` 2747db1078ede722: 'cut' is a verb here (cycles cut each roughing depth once), translated with the verb חותכים; the glossary noun חיתוך does not fit. (other sense: cut)
- `site/content` 8a1e1a5851add092: 'cuts' and 'to cut' are verbs, translated חותכת / לחתוך; 'does not fit a pitch' is a verb meaning 'does not suit' (אינו מתאים), not the tightness of mating parts (אפיצות). (other sense: cut, fit)
- `site/content` 8bdcac1df6d62e71: 'will program' is a verb, translated מתכנתת, not the NC program (תוכנית); 'the crown that fits the valley' is a verb meaning 'matches' (מתאים), not the tightness of mating parts (אפיצות). (other sense: program, fit)
- `site/content` 76d507d7c3fe1cdc: Passes and Feeds are names of app tabs here, which stay in English; the text has no shop term pass or feed to translate. (other sense: pass, feed)
- `site/content` 5c27f511f153f941: The translation already uses the glossary word: מתקני הדפינה is the definite plural of מתקן דפינה.
- `site/content` d4b15daa5c421ce2: The translation already uses the glossary word: פאת (in פאת הקצה) is the construct form of פאה.
- `site/content` 3c59815d79c4d900: Passes is the name of an app tab here, which stays in English; the text has no shop term pass to translate. (other sense: pass)
- `site/content` cfc94b7611c11a67: The text already uses the glossary word: 'מתקני דפינה' is the regular plural of 'מתקן דפינה'; the checker missed the inflection.
- `site/content` a208d61076bb34dd: 'Tool sheet' is the shop's list of tool data (a CSV table), not a drawing page or sheet metal; 'דף הכלים' says this. (other sense: sheet)
- `site/content` 56935c7865b81d8d: The text already uses the glossary word: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה'; the checker missed the inflection.
- `site/content` 79ac95791b859afb: The text already uses the glossary term: "למתקני הדפינה" is the definite plural construct of "מתקן דפינה" with the prefix ל; the checker missed the inflection.
- `site/content` 3030189e569228b2: "section" here is a part of the program or toolpath with its own rotary pose, not a cut through a part on a drawing; "מקטע" is right and "חתך" would be wrong. (other sense: section)
- `site/content` 68ab599085c902de: "tap" here is the tapping cycle (a tap cycle with Q above zero), not the tool; the text correctly says מחזור הברזה, and מברז would read as a type of tap tool, a known error. (other sense: tap)
- `site/content` 9b6864575d50481f: The text already uses the glossary word: 'והמידות' is the plural of 'מידה' with the prefixes 'and' + 'the'; the checker missed the inflection.
- `site/content` 6cc92139deffca5e: The text already uses the glossary word: "המידות" is the definite plural of "מידה", which the checker missed.
- `site/content` c80d636522e2151e: The text already uses the glossary word: מידות is the plural of מידה.
- `site/content` 23e032b79f19a45d: Here 'tap' is the tapping cycle of the Drill operation, which has the peck setting, not the tap tool (מברז); הברזה is the right word. (other sense: tap)
- `site/content` 171dc6929582bbb2: The text already uses the glossary word: הדפנות is the definite plural of דופן.
- `site/content` 7b8f33a8b712356c: The text already uses the glossary word: דפנות (in לדפנות) is the plural of דופן.
- `site/content` f793a2d180fe0fe1: The text already uses the glossary word: פאות is the plural of פאה.
- `site/content` c494ddb96f51b0ae: This is the milling operation Face; חריטת מצח is facing on a lathe, so כרסום מצח is the right term. (other sense: facing)
- `site/content` 621fb3269d9d284a: The text already uses the glossary word: פאת (in מפאת הקצה) is the construct form of פאה with the prefix מ.
- `site/content` 5c79d88f0eb3c8a3: The text already uses the glossary word: "פאת" in "פאת המטריצה" is the construct form of "פאה" (die face, a surface of the solid); the checker missed the inflection.
- `site/content` 0b6f928930cd407c: "Centre path" is the path of the wire centre in wire EDM; "מסלול מרכז החוט" says this exactly, while "מסלול כלי" (tool path) would lose that it is the wire centre line, the point of the warning about offsets. (other sense: path)
- `site/content` 96851b95f1cc5800: The glossary word 'חריטת מצח' means facing on a lathe (turning); here a milling operation with a Heights tab and clearance plane faces the stock down, so 'כרסום מצח' (face milling) is right. (other sense: facing)
- `site/content` f701fdd361106dee: The text already uses the glossary word: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה'; the checker missed the inflection.
- `site/content` b2924cb003c284d5: The text already uses the glossary word: 'מתקני הדפינה' is the definite plural of 'מתקן דפינה'; the checker missed the inflection.
- `site/content` 7b70baeeaa967d6e: Already uses the glossary term: מתקני דפינה is the construct plural of מתקן דפינה.
- `site/content` fc415e8e6a7f8f4c: Already uses the glossary term: פאת (in פאת הסריקה) is the construct singular of פאה.
- `site/content` c01b9d56291ad51d: Already uses the glossary term: פאות is the plural of פאה; the other 'faces' is in a program message that stays in English.
- `site/content` aa1be15308ff977b: Already uses the glossary term: הפאות is the definite plural of פאה.
- `site/content` 5012b61572b18975: Already uses the glossary term: הפאות is the definite plural of פאה.
- `site/content` 2dbe613e215c0af1: Already uses the glossary term: דפנות is the plural of דופן.
- `site/content` a68e806ff756c0b7: Already uses the glossary term: בדפנות is the plural of דופן with a prefix.
- `site/content` ac53fc3b538fe0d6: The text already uses the glossary word פאה for 'face' in its plural, פאות (also ובפאות, בפאות); the checker missed the inflection.
- `site/content` 48f77b9eec6d3fb5: Already uses the glossary word: "מתקני דפינה" is the regular plural of "מתקן דפינה"; the checker missed the inflection. Separate from this flag: "פקודות הכלים" (tool commands, software sense) may read as cutting tools.
- `site/content` b4d33fa586de0f4b: Already uses the glossary word: "מתקני הדפינה" is the definite plural of "מתקן דפינה"; the checker missed the inflection.
- `site/content` 1bd79ff766a6560c: Already uses the glossary word: מתקני דפינה is the construct plural of מתקן דפינה, which the checker missed.
- `site/content` e70ae5fbfe22235b: Already uses the glossary word: מתקני הדפינה is the definite construct plural of מתקן דפינה, which the checker missed.
- `site/content` 7e0cd98968cfcff2: Already uses the glossary word: מתקני הדפינה and מתקני דפינה are plurals of מתקן דפינה, which the checker missed; the bold Fixtures is an app label and stays in English.
- `site/content` ad49b7854b9a0d82: 'Stock' is only the name of the app page (Stock page), which stays in English; the raw material is not meant. (other sense: stock)
- `site/content` 1822e07a57963fa2: 'section' is a section of the DXF file structure, not a cut through a part on a drawing; חתך would be wrong. (other sense: section)
- `site/content` 0b0303c8a2b03a43: All five words occur only in operation names (2D Contour, 2D Chamfer, 2D Pocket, Slot, Trochoidal slot, Wire Contour), which stay in English. (other sense: contour, chamfer, pocket, slot, wire)
- `site/content` 819b3de316c246da: 'Stock' is the name of the app page and 'Pocket' occurs only in the operation name 2D Pocket; both names stay in English. (other sense: stock, pocket)
- `site/content` 8a577ede2741db68: Already uses the glossary word: פאות is the plural of פאה (surface of a solid); the checker missed the inflection.
- `site/content` 999e4afb14756a8a: "Area controls" are settings in the app, not the CNC control unit; בקר would be wrong, פקדי אזור is right. (other sense: control)
- `site/content` 86d80ab4af3c3068: Already uses the glossary term: הסרות הגרדים is the definite plural of הסרת גרדים; the checker missed the inflection.
- `site/content` 72b7288e973487c0: The text already uses the glossary word for "dimension": "ממידות הכלי" is מ + מידות, the plural construct of מידה, which the checker missed.
- `site/content` d5c6b3fa7eededc2: slot is already translated with the glossary word: 'לחריצי T' and 'לחריצי שגם' use the plural construct of חריץ, which the checker missed; 'Slot Undercut' is an operation name and stays in English.
- `site/content` bcfb250d3f4cdcbf: dimension is already translated with the glossary word: 'המידות שלו' is the definite plural of מידה, which the checker missed.
- `site/content` edc6084822f90412: "nose face" is already "פאת הקצה" (in "מפאת הקצה"): פאת is the construct form of the glossary word פאה, with the prefix מ; the checker missed the inflection.
- `site/content` a8da0bff25a81a15: "dimensions" is already "המידות": the definite plural of the glossary word מידה; the checker missed the inflection.
- `site/content` cb56936ecb42a1f2: "nose face of the bore" is already "פאת הקצה של הקדח" (in "מפאת הקצה"): פאת is the construct form of the glossary word פאה, with the prefix מ; the checker missed the inflection.
- `site/content` 07187487b9c526e0: The text already uses the glossary word: 'המידות' is the definite plural of 'מידה'.
- `site/content` ff7915b8b4501b4d: The text already uses the glossary term: 'מתקני דפינה' is the plural construct of 'מתקן דפינה'.
- `site/content` e0cc2bc586a22b2d: The text already uses the glossary term: 'מתקני דפינה' is the plural construct of 'מתקן דפינה'.
- `site/content` 26dc4a4c813ff4c1: 'clamp' is a verb here (the vise jaws clamp across Y or X), not the clamp device that 'מהדק' and 'כליבה' name; 'הלחיים נסגרות על חומר הגלם' says the action. (other sense: clamp)
- `site/content` 12597bc5f3fc4349: The text already uses the glossary word: 'מידות' is the plural of 'מידה'.
- `site/content` 1f9a359655ce069d: 'stock presets' means ready-made presets of common off-the-shelf jaw sizes, not the raw material that the part is cut from; 'חומר גלם' would be wrong. (other sense: stock)
- `site/content` 7a22e36c370e3a0d: The text already uses the glossary word: 'פאת התפסנית' has the singular construct form of 'פאה'.
- `site/content` c2b76c270fc61d96: The text already uses the glossary term: 'מתקני דפינה' is the plural construct of 'מתקן דפינה'.
- `site/content` ddd1a197cbbc5645: turning: here the work rotates about X on a 4th axis, it is not lathe cutting, so 'חריטה' would be wrong and 'מסתובב' is right; fixture: 'מתקני הדפינה' is already the definite plural of 'מתקן דפינה'. (other sense: turning)
- `site/content` 63a840fc4dc1c5a5: fixture: 'מתקני הדפינה' is already the definite plural of the glossary word 'מתקן דפינה'; the checker missed the inflection.
- `site/content` 2a42cfaaaad54f5a: fixture: 'מתקני הדפינה' is already the definite plural of the glossary word 'מתקן דפינה'; the checker missed the inflection.
- `site/content` 2aa76d08b931e040: cut: a verb here ('cut the part free', 'was cut'), rightly 'חתכה' and 'שנחתך', not the noun 'חיתוך'; clamp: a verb here ('stock to clamp'), rightly 'להדק', not the device 'מהדק' or 'כליבה'. (other sense: cut, clamp)

## Check

- `docs/user-guide`: 0 page errors (3 before read 3: headings that did not agree with the references to them), 0 segments missing; glossary: 694 uses, 602 ok, 71 other sense, 21 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9261 uses, 8196 ok, 893 other sense, 172 violations.
- The glossary of these numbers is `data/glossary` with `pilot/docs-i18n/he-wordlist.tsv` added as its `he.tsv`.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 480 | 3781925 | 4771892 | 1290338 | 28.51 | 115 |
| glossary | 90 | 360 | 650507 | 1324104 | 62055 | 6.71 | 11 |
| opus-retry | 3 | 12 | 33675 | 43450 | 1648 | 0.31 | 0 |
| read1 | 103 | 412 | 2562317 | 3231446 | 171529 | 24.58 | 25 |
| read2 | 103 | 412 | 2499667 | 3204504 | 135792 | 23.36 | 23 |
| retry | 89 | 356 | 945912 | 1576104 | 131575 | 5.26 | 15 |
| wordlist | 7 | 154 | 742759 | 4195540 | 161442 | 13.13 | 31 |

Wall time: 2026-12-23 19:14 PST to 2026-12-23 23:04 PST. List price is what the tokens would cost on the API; the run used a subscription. Read 3 is not in the table.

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
| 2, all 150 segments | 0 / 5 / 1 / 3 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: Z stop / upper stop was a mechanical stopper (as in workholding); now the end of travel of Z.
- `1791ce79`: Tooltip was written as "tool description", which reads as the cutting tool; now the hover text used elsewhere.
- `35b0292c`: Tooltip read as "tool description" of an operation that has no tool; now hover text.
- `5b4707d5`: "Reads incomplete" said the operation is called incomplete; now shown in that state. Also a broken verb form at "bridged hole".
- `c9244071`: Part-in-spindle was "part inside the main axis"; the spindle is not an axis.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 107 uses, 98 ok, 9 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 1906 uses, 1719 ok, 175 other sense, 12 violations.
- Violations in the segments of this run: 0.

Open for a native reader: מעוכב for a held post; "blocked" would be clearer. The link text "First run" differs between pages.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/he.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/he.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "את בלוקי `G03` עצמם" ("the blocks themselves") -> "אותם בלוקי `G03`" ("the same blocks"), and fixed "אם הקשתות לא ניתן לכתוב" -> "אם לא ניתן לכתוב את הקשתות".
- 809aaedb: "הפינות הגסות שלהן" -> "פינות העיבוד הגס שלהן" (matching "היסט העיבוד הגס").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 109 uses, 99 ok, 10 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
