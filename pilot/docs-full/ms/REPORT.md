<!-- provenance: report of the full docs translation run (xlate-ms-job); made by the driver, our own text. -->
# CamCraft docs in Malay: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `44e08de6b5`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ms` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ms/user-guide` and `pilot/docs-full/ms/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/ms-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/ms-web.md](../../../data/glossary/ms-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3. It was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 11 class A in 5159 warning segments (0.21 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Read 4: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 4 (6) | 0 / 1 (1) | 0 / 4 (4) | 0 / 4 (4) | 1 / 2 |
| site/content | 4743 | 4743 | 0 | 49 / 112 (161) | 11 / 19 (30) | 14 / 80 (94) | 0 / 63 (63) | 9 / 66 |

The first version of this table had 4772 planned and 29 still refused for `site/content`. That was a fault of the count: at
that commit `status` already gave 0 segments to translate, and the site has 4743 different segments. No segment was open
before read 3 and none is open now. The columns of read 3 and read 4 hold what the readers named and the same faults that a
search then found in other segments; the next sections give them apart.

## Read 3

A third meaning read (2026-12-24) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs, because that command was refused in the session.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; "only", "not",
  "never", "must" and the like; an order, an axis, a direction, a side, a sign or a limit; a clamp, a spindle or a
  collision. That is 3829 of the 5273 segments (350 of the user guide, 3479 of the site), in 48 parts of about 80, one
  reader for each part, at most 5 at a time. Each reader had `rules.md` and a list of returning errors, and logged each
  segment. A script checked that no segment is missing from the logs.
- **Test of the readers:** 32 errors were planted in 8 of the parts, only in the readers' copies. The readers found 32 of 32.
- **Search after the read:** the faults that the readers named were looked for in all segments. A script also compared all
  segments for a lost "only" or a lost negation: 12 hits, all correct as they are.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 8 | 49 | 57 |
| Same faults in other segments, found by the search | 6 | 35 | 41 |
| Read 4, named by the readers | 0 | 9 | 9 |
| Same faults in other segments, found by the search | 0 | 58 | 58 |

The readers named 61 findings and called them all class B. Each was compared with the English. 4 were not applied, and 8 were
raised to class A, because the reader of the page could set or judge a height wrongly. All corrections went through `plan`
and `apply`; none was refused. Two more segments changed only so that the references on the Agie page agree with their
headings; this closes the 2 page errors of the user guide.

- **A, collision check** (`f179920751f54150`) was limited to parts of the machine against each other. 1 segment.
- **A, "clears"** was *melepasi*, to go past. 4 segments: `d1a19343ae84c5e0`, `e347220b9819ba95`, `96851b95f1cc5800`,
  `6899bc198649ffe3`.
- **A, clearance height** read as a gap. 9 segments: `7bd7fed5b17f82fb`, `373053de5d909d92`, `fd303bbe1cd13426`,
  `ddbc6f5077eab1c9`, `75e51b9e1799d22e`, `f7b929f504e2ea36`, `d93f182104832804`, `6a91cebeb570d654`, `cebc4914d03fcafc`.
- **B, wrong sense of a shop word:** to post as sending mail (now *pascaproses*); tapping (now *pengetapan*); an edge break
  as a fracture (now *serongan tepi*); suppressed as blocked (now *dinyahaktifkan*); a tilting rotary; a form gauge as a
  measuring gauge (now *mata alat bentuk*); "finish with" as to complete; a sheet as sheet metal only; the Agie "work" as a
  job (now *objek kerja*); the app as an NC program; C-axis turning as lathe work; and single ones.
- **Not applied:** `e85cc854f8a45345` (a sentence of the notice, as intended), `142c833527913a61` (*pelayar* is the word for
  the Browser panel in about 60 segments), `83fd9ad63f2414fa` and `467785a099d4a7b6` (*bahan kerja* is the word for stock in
  most segments; the glossary page was aligned with it instead).

## Read 4

Read 3 has 14 of class A, more than 10. So new readers read 1584 segments, in 19 parts: all 1496 segments, listed by the
script or not, of the 10 pages with a class A fault (command line, posting, first 4-axis part, first router part, multi-axis,
2D, laser and waterjet operations, refusals, troubleshooting), all other segments that read 3 had changed, and the true text
of the 32 segments with a planted error. No errors were planted in read 4. The logs are complete.

**0 of class A**, 9 of class B, all applied (two with other words than the reader proposed):

- the tangential lead, a move in and out, had the word for the lead angle (`4a8f1ab46b07f0b2`, `42a350d7ea0a95aa`,
  `277ca1ed83c88fc8`);
- "always cut", the order used until now, read as "is always used" (`0bf9652d98d5c6d5`, `fdbc9c9a18741ff9`);
- the workpiece was the word for stock (`f221ff7f43130f6c`; 5 more from the search);
- the rotary clamp could read as a part clamp (`ee6f2feb220b36e5`; 1 more);
- the app that checks a wire job was an NC program (`a93f4cb4c86f3325`);
- *kedalaman pemotongan* for stepdown can read as the full depth of cut (`007beef5fdfbf0cb`). The word stays, and
  "(stepdown)" now stands beside it at its first use in 53 other segments; two of these also had
  another fault of this list.
- The search also found the flutes of a part as musical flutes (`e75477ffb53b3055`).

These 67 texts were not read again by another reader. Not read a third time: the segments that the script did not list and
that are not on the 10 pages of read 4. This is not a native review.

**For the native reader:** *seruling* (a row of the word list, a musical flute) still stands for cutter flutes in some
segments. *Kedalaman pemotongan* for stepdown, *pelayar* for the Browser panel and *serongan tepi* for an edge break need a
native opinion. Stock is *bahan kerja*, but *stok* on the Agie page and in parts of the command line page. A work offset is
*ofset kerja* or *ofset titik sifar bahan kerja*.

## Glossary flags kept, with the reason

- `docs/user-guide` dd7da52e744c3cb5: "cut the wire" is a verb: the operator severs the EDM wire. The glossary means a machining cut or the material it removes; "memutuskan wayar" is the right sense. (other sense: cut)
- `docs/user-guide` 38878ab5d746d43f: "cuts it" is a verb: the M code makes the AWT sever the wire. The glossary means a machining cut or the material it removes; "memutuskan wayar" is the right sense. (other sense: cut)
- `site/content` e124d81af214304f: "tool table" is the control's data list of tools, so "jadual mata alat" is right; "meja" is the physical machine table and would be wrong here. (other sense: table)
- `site/content` 28bfcb38ba7cd931: "tool table" is the data list of tools in the machine file, so "jadual mata alat" is right; "meja" is the physical machine table and would be wrong here. (other sense: table)
- `site/content` 4e053c56da6ba8fa: "feeds" is a verb inside the quoted program message (the shank moves into uncut stock), not the feed rate the glossary means; the gloss in brackets already says it with the verb "disuap", from the same root as "suapan". (other sense: feed)
- `site/content` c359cb21fd25ca01: "would cut" and "cuts deeper" are verbs; the text has the verb "memotong" (same root potong), while the glossary row is the noun for one cutting action. (other sense: cut)
- `site/content` 43a799ea3acadad1: "cuts the indexed linear moves in G94" is a verb; the text has the verb "memotong" (same root potong), while the glossary row is the noun for one cutting action. (other sense: cut)
- `site/content` df1d5ee2a317cfb9: "air cut" here is a test run in the air that removes no material, not a cutting action; "larian di udara tanpa memotong" says this, and "pemotongan" or "potongan" would suggest real cutting. (other sense: cut)
- `site/content` 25e6fa8bb4128102: The glossary word 'seruling' is the musical instrument (a flute you play), not the helical groove or cutting edge of a cutter; the text's 'lurah (flute)' says the shop sense clearly, so the glossary row should be corrected. (other sense: flutes)
- `site/content` 19c7ea17194c7234: Already uses the glossary word: "mengimpal" is the regular meN- verb form of "kimpal" (the initial k drops), which the checker missed; it is the right verb for welding mesh vertices.
- `site/content` 019342d9a7320016: "flat or face mill" is the cutting tool (an end mill or face mill made under New tool), not the milling machine or the verb to mill; "mata pengisar" is right, and "mesin kisar" would mean the machine. (other sense: mill)
- `site/content` 3c524ab7c55afead: flutes: 'seruling' is the musical instrument, the wrong sense for a cutter; 'galur pemotong (flute)' is a correct plain description. table: the tool table is a data table in the control ('jadual'), not the machine table ('meja'). (other sense: flutes, table)
- `site/content` 294a3a8b73d59046: table: the PathPilot tool table is a data table in a .csv file ('jadual'), not the machine table ('meja'). (other sense: table)
- `site/content` b2fe61fa92c81757: table: the controller table is the control's tool data table ('jadual mata alat'), not the machine table ('meja'). (other sense: table)
- `site/content` 4b181c4b8a913e65: "takes the tilted-tool path" means the check uses its branch of logic for tilted tools, not a toolpath; "laluan alat" would wrongly say that the tool moves along a path, and the text already gives the real meaning. (other sense: path)
- `site/content` a4708dca80daee16: 'feed' here is the direction of tool travel (along/with the feed), not the feed speed the glossary row defines; 'kadar suapan' would say feed rate, and 'arah suapan' correctly says feed direction with the same root. (other sense: feed)
- `site/content` 552af836d70801d2: 'feed' here is the feed direction that the sideways lean is measured across, not the feed speed the glossary row defines; 'kadar suapan' would say feed rate, and 'arah suapan' correctly says feed direction with the same root. (other sense: feed)
- `site/content` 646bb1dd6b5c1727: "path" occurs only inside the quoted program message ("of the posed path"), which must stay in English; the running text has no "path" to translate.
- `site/content` f89173813920858d: "cut" occurs only inside the quoted program message ("never on a cut"), which must stay in English; the running text has no "cut" to translate.
- `site/content` e1a2c10549f010fa: "flutes" here is the fluted cutting section of the tool body in a clearance check, not the number of cutting edges; "seruling" is the musical instrument and would mislead, so the plain description with the English term in brackets stands. (other sense: flutes)
- `site/content` 34579d176678f0af: "cut" is a verb here and the text already uses "memotong", the correct verb form of the same root (potong) as the glossary words "pemotongan" and "potongan"; the checker missed the inflection.
- `site/content` ea47b32b2c870cf6: "cuts its seam" is the software splitting the part surface along a line to unroll it, not a machining cut or removed material; the verb "memotong" says this correctly. (other sense: cut)
- `site/content` a547bea8ecfb86cf: "cuts" is a verb here (the tool cuts on its centre line); the glossary row is the noun, and the text already uses the verb of the same root, "memotong". (other sense: cut)
- `site/content` 8cc602e66ccb8ca5: "its side cuts and not its tip" is a verb; the glossary row is the noun, and the text already uses the verb of the same root, "yang memotong". (other sense: cut)
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name "Rotary Flow" inside the quoted program message, which must stay in English. (other sense: rotary)
- `site/content` 0f859b1308eb6589: "cut" is a verb here (the deep levels cut only part of each turn); the glossary row is the noun, and "memotong" is the correct verb from the same root "potong". (other sense: cut)
- `site/content` 976b1d14ad728596: "Rotary" occurs only in "Rotary Flow", the name of an operation and its section in the app, which stays in English; the segment does not speak of a rotary axis or table. (other sense: rotary)
- `site/content` 9a430e3a638d42c3: The text already uses the glossary word: 'menyerongkan' is the verb form of 'serong' (meN- + serong + -kan, the s becomes ny), which the checker missed.
- `site/content` 9d81b41f816ec6ed: 'cuts' is a verb here (Face cuts down from the stock top); 'memotong' is the correct verb of the same root, while the glossary words are nouns for one cut. (other sense: cut)
- `site/content` 57757270fec7258c: 'flutes' here is the fluted cutting section of the tool, next to shank and holder, not the number of cutting edges; 'seruling' is the musical instrument and would mislead, so the plain description with the English term in brackets stands. (other sense: flutes)
- `site/content` 65648ca585cf5bbe: "cuts" is a verb here (the operation cuts a finish sequence); the glossary term is the noun, and the active verb "memotong" from the same root is correct. (other sense: cut)
- `site/content` c65bfb27ff80baa9: "cuts at" and "cuts to" are verbs here (the band or pass cuts at an allowance); the glossary term is the noun, and the active verb "memotong" from the same root is correct. (other sense: cut)
- `site/content` 36f4b0577c6cbdfe: "Centerline" is the name of an app option beside Left and Right (the tool center rides on the chain), not a drawn axis of symmetry; the option name stays in English. (other sense: centerline)
- `site/content` ebaae1fef03f6bf4: "cuts" is a verb both times here (the run cuts on its air side; the offset cuts the kept part), correctly translated with the verb "memotong"; the glossary words are nouns for a cutting action or the removed material. (other sense: cut)
- `site/content` 7bd7fed5b17f82fb: The glossary word "seruling" is the musical flute, the wrong sense for the cutting part of a milling tool; the text has "flut (alur pemotong mata alat)", which says the right thing. (other sense: flutes)
- `site/content` 6a1e2882052e2b99: "tool" stands only in the app option name "Entered tool", which stays in English, and inside "toolpaths", which is translated as "laluan alat"; no cutting tool is named on its own. (other sense: tool)
- `site/content` 2f833d718acf5482: flutes: here the fluted cutting section of the tool (next to shank and holder), not the number of cutting edges; 'seruling' is the musical instrument, so the plain description with the English term in brackets stands (other sense: flutes)
- `site/content` c05a163c5986f76c: 'seruling' is the musical flute, a wrong technical sense; here 'flutes' is the fluted cutting section of the tool above the cone, not a flute count, and 'lurah pemotong' (cutter grooves) says that. (other sense: flutes)
- `site/content` 9e149e04038ba048: Here 'flutes' is the fluted cutting portion of the tool, kept clear along with shank and holder, not the number of cutting edges; 'seruling' is the musical instrument in everyday Malay and would mislead, while 'bahagian pemotong mata alat (flutes)' says the right thing. (other sense: flutes)
- `site/content` 718381da37e1f5ff: 'roughing' occurs only in 'Rest roughing', the name of an app option (the same label as token 3), which stays in English like Offset shells and Offset rings. (other sense: roughing)
- `site/content` b30797e86b554c70: "feed" here is a cutting move ("a feed in sideways", "feeds in from there", "a feed already made at the level's depth"), not the feed rate that the glossary means; "suapan" / "menyuap masuk" names the move correctly, and "kadar suapan" would wrongly say a speed. (other sense: feed)
- `site/content` 48bb1ee53ddf1469: 'cut into the raster' is a verb: the boundaries, faces or items clip the raster area; no cutting action or removed material is meant, and 'memangkas masuk ke dalam' says this. (other sense: cut)
- `site/content` f84a38ce5e6514a0: "cannot cut different upper and lower profiles" is a verb; the text has the verb of the same root, "memotong", which is correct. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts every straight stretch to size" is a verb; the text has the verb of the same root, "memotong", which is correct. (other sense: cut)
- `site/content` 78567176cf274d26: The whole segment is a message the program prints in straight quotes, which stays in English; 'part' has its normal sense but is inside the quoted text.
- `site/content` 0893372640a65315: The whole segment is a message the program prints in straight quotes, which stays in English; 'part' and 'cut' are inside the quoted text.
- `site/content` 2825d8b55ec82fd0: The whole segment is a message the program prints in straight quotes, which stays in English; 'cut' and 'part' are inside the quoted text.
- `site/content` 979d03d62c4efa6d: The whole segment is a message the program prints in straight quotes, which stays in English; 'cut' and 'part' are inside the quoted text.
- `site/content` 86f0aab75e92f173: The whole segment is a message the program prints in straight quotes, which stays in English; 'cut' is inside the quoted text.
- `site/content` 3b027cfe8e84545d: The only text outside the quotes, 'Common refusals:', is translated; 'cut', 'path' and 'plane' occur only inside messages the program prints in straight quotes, which stay in English.
- `site/content` f5eed098e6576b1d: "cut" occurs only as the verb "cuts with a ..." inside the quoted program message, which must stay in English; the glossary means the noun. (other sense: cut)
- `site/content` 2747db1078ede722: "cut" is a verb here (the cycles cut each depth once); the text has the verb "memotong" from the same root as the glossary nouns pemotongan/potongan. (other sense: cut)
- `site/content` 39f5dff1cc8b2433: "cut" is a verb here (to cut one modeled cone); the text has the verb "memotong" from the same root as the glossary nouns pemotongan/potongan. (other sense: cut)
- `site/content` 0ec526c6a8c6e104: "form gauge" is here the ground form cutting tool that sinks the groove, not a measuring tool; "tolok" would be the wrong sense, and "mata alat bentuk" is right. (other sense: gauge)
- `site/content` 9d919a88e1f41248: The glossary word 'seruling' is the musical instrument (a woodwind flute), a wrong literal rendering for a cutter; the text correctly describes the fluted cutting portion and gives the English term in brackets. (other sense: flutes)
- `site/content` 01fac2f3703a7b34: The glossary word 'seruling' is the musical instrument, the wrong sense for the cutting part of a milling cutter; 'flut' is the technical loanword and is correct here. (other sense: flutes)
- `site/content` e8d105729e1976dd: 'Older programs' means older versions of the CamCraft app, not NC programs that the machine runs; 'program' or 'atur cara' here could be read as old NC programs. (other sense: program)
- `site/content` 819b3de316c246da: "Chamfer" occurs only in the operation name 2D Chamfer, which stays in English; the action itself is already "menyerongkan", an inflection of "serong" (meN- drops the s) that the checker missed. (other sense: chamfer)
- `site/content` 6b31d2751c253463: The glossary word 'seruling' is the musical instrument (a literal mistranslation), not the helical grooves of a cutter; 'alur pemotong (flute)' is a plain description with the English term in brackets and says what the English means. (other sense: flutes)
- `site/content` 02e9c0f8f102370b: mill: here the noun is a cutter (face mill, end mill = pengisar muka, pengisar hujung), not the milling machine (mesin kisar) or the verb (mengisar); flutes: the glossary word seruling is the musical instrument, a wrong sense for cutter flutes, and the text has the technical loanword flut. (other sense: mill, flutes)
- `site/content` 2a42cfaaaad54f5a: "nest" here is the pocket machined into a soft jaw that the part sits in, not the arranging of parts on a sheet (penyarangan); the text describes the pocket and gives the English term in brackets. (other sense: nest)
- `site/content` 163a954aebadc50a: "beside the program" is the installed CamCraft app, not an NC program. (other sense: program; read 3)
- `site/content` f5eed098e6576b1d, e0adc89de4125fa5: "form gauge" is the form cutting tool of the lathe, not a measuring gauge. (other sense: gauge; read 3)
- `site/content` ba804eca63f168f2, e8bb0055a6b00f60: "turning" is the C axis that rotates the work, not lathe turning. (other sense: turning; read 3)
- `site/content` e75477ffb53b3055: "flutes" are the grooves of the part, not of the cutter. (other sense: flutes; read 4)
- `site/content` a93f4cb4c86f3325: "The program checks" is the CamCraft app, not an NC program. (other sense: program; read 4)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 397 uses, 364 ok, 33 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6044 uses, 5505 ok, 523 other sense, 16 violations (all kept, with the reason above).
- The glossary of these counts is a copy of `data/glossary` with `pilot/docs-i18n/ms-wordlist.tsv` as its `ms.tsv`, as in the first run.
- The word list is in `pilot/docs-i18n`, because the site build allows no other file in the folder of a language.

## Time and tokens (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 452 | 3516604 | 4073438 | 1089396 | 25.37 | 96 |
| glossary | 40 | 160 | 246131 | 549015 | 24296 | 2.57 | 5 |
| read1 | 103 | 414 | 2562442 | 3223750 | 203422 | 25.21 | 32 |
| read2 | 103 | 412 | 2467500 | 3170589 | 138074 | 23.14 | 21 |
| retry | 13 | 52 | 107733 | 213289 | 9417 | 0.55 | 2 |
| wordlist | 8 | 164 | 745413 | 3524412 | 205158 | 12.81 | 35 |

Wall time: 2026-12-23 22:58 PST to 2026-12-23 23:52 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `44e08de6b5` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 139 segments that were
new or changed (138 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 25 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 139 segments | 0 / 4 / 4 / 2 |
| 3, 25 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 0 |

Class B:

- `5b4707d5`: "Bridged hole" was "dirintangi" (obstructed); it is a hole the passes cross without lifting.
- `42780d53`: Hand of the cutter was "arah tangan" (direction of a human hand); it is the cutting rotation direction.
- `5efeb55a`: "Can have cut" was "boleh dipotong" (can be cut); it means the earlier setup may already have cut it.
- `fab886fe`: "Cut away" was only "dipotong" (cut); the stock must have been removed where the fixture stands.
- `6e35c899`: 'neither word' could read as 'not both'.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 472 uses, 342 ok, 37 other sense, 93 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 5778 uses, 4345 ok, 581 other sense, 852 violations.
- Violations in the segments of this run: 9 ("program" 5, "cut" 4). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: The glossary has *aturcara*, the guide writes *atur cara*. Older pages still have *seruling* (the musical instrument) for a flute.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `809aaedb`: "control" (needs alat kawalan or unit kawalan mesin): the kept wording of the unchanged sentence says "Pengawal", the established word of the pages (43 earlier flags keep it). Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ms.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed word order "`G03` baris program" -> "baris program `G03`".
- 809aaedb: "bucu-bucu kasarnya" -> "bucu-bucu larikan kasarnya" (matching "larikan kasar").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 476 uses, 345 ok, 38 declared another sense, 93 violations.

This is not a native review. Tokens and time were not recorded.
