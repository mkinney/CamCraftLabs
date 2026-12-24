<!-- provenance: report of the full docs translation run (xlate-ms-job); made by the driver, our own text. -->
# CamCraft docs in Malay: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `44e08de6b5`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ms` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ms/user-guide` and `pilot/docs-full/ms/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-full/ms/wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 11 class A in 5159 warning segments (0.21 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 4 (6) | 0 / 1 (1) | not run | 1 / 2 |
| site/content | 4772 | 4743 | 29 | 49 / 112 (161) | 11 / 19 (30) | not run | 9 / 59 |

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

## Check

- `docs/user-guide`: 2 page errors, 0 segments missing; glossary: 397 uses, 364 ok, 33 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6044 uses, 5512 ok, 516 other sense, 16 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 452 | 3516604 | 4073438 | 1089396 | 25.37 | 96 |
| glossary | 40 | 160 | 246131 | 549015 | 24296 | 2.57 | 5 |
| read1 | 103 | 414 | 2562442 | 3223750 | 203422 | 25.21 | 32 |
| read2 | 103 | 412 | 2467500 | 3170589 | 138074 | 23.14 | 21 |
| retry | 13 | 52 | 107733 | 213289 | 9417 | 0.55 | 2 |
| wordlist | 8 | 164 | 745413 | 3524412 | 205158 | 12.81 | 35 |

Wall time: 2026-12-23 22:58 PST to 2026-12-23 23:52 PST. List price is what the tokens would cost on the API; the run used a subscription.
