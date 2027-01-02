<!-- provenance: report of the full docs translation run (xlate-sv-job); made by the driver, our own text. -->
# CamCraft docs in Swedish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/sv`, started from the pilot memory `pilot/docs-i18n/memory/sv`.
- Pages: `pilot/docs-full/sv/user-guide` and `pilot/docs-full/sv/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 0 / 1 (1) | 0 / 1 (1) | 0 / 0 |
| site/content | 4707 | 4707 | 0 | 44 / 131 (175) | 5 / 27 (32) | 22 / 300 |

The first version of this table had 4697 accepted and 10 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English, so no segment was open before read 3.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers (subagents of one session) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has one of these: a warning or refusal word, `only`, `not`,
  `never`, `cannot`, `must`, `no`, `without`, `unless`, `except`, `until`, `always`, `should`; an order word (`before`,
  `after`, `first`, `then`, `last`, `next`); an axis letter; a direction or side (`climb`, `conventional`, `clockwise`,
  `left`, `right`, `inside`, `outside`, `above`, `below`, `top`, `bottom`, `toward`); a sign; a limit (`limit`, `max`,
  `min`, `at least`, `at most`, `more than`, `less than`, `within`); `clamp`, `spindle`, `rapid`, `collision`, `crash`,
  `gouge`, `wrong`. That is 3563 of the 5227 segments with words, in 45 parts of at most 80, one reader for each part. One
  reader reported fewer segments than its part has, so a second one read that part again.
- **Test of the reader:** 22 faults (a lost "not", before/after, above/below, at least/at most, must/can and so on) were
  put into copies of 2 parts. The readers found 21 of 22. They missed "by material" turned into "before material". These
  faults are plainer than some real ones.

| Read 3 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 2 | 28 | 28 |
| Same faults in other segments, found by a search after the read | 23 | 18 | 41 |

Each correction was compared with the English before it was applied; some got other words than the reader proposed. Two B
findings were wrong and were not applied: a heading name that `build` already translates, and a label of the app that stays
in English. All changes went through `plan` and `apply`. A fresh reader then read the 69 changed segments again and named 2:
one was right (*gauge length* had become the tool length; corrected in 2 segments), one was not (the page means the
clearance plane). With the search, class A is above 10, so there was a fourth read (below).

- **A, brake of a rotary axis:** "unclamps" and "clamps" said *klämman*, which reads as the clamp that holds the part. Now
  the brake or the lock of the rotary axis.
- **A, clearance height:** a link that "travels at the clearance height" went at the height of a safety distance
  (*säkerhetsavstånd*). Now *frigångsplan*, the word that most pages already had. The search found the same word for the
  clearance height, radius or cylinder in 20 more segments. A reader named one such segment as A, so all count as A here.
- **B, tool library:** *verktygstabell* is the tool table in the control; the library of the app is now *verktygsbibliotek*
  on all pages.
- **B, other:** *lutningsbar* (able to tilt) for a tilt; the preset of the control as a default setting; flutes as slots;
  "square to" as perpendicular to; an addition or a wrong reference in single segments.
- **Cause:** for *tilt*, *clamp*, *air* and *tool library* the glossary has no Swedish word that is right in these
  segments. They declare another sense now. The glossary rows themselves are not changed here.

## Read 4

The readers of read 4 were new again. They read every segment with words, also the ones that the script had not listed, of
the 9 memory files that had a class A in read 3: posting, first continuous 4-axis part, machines and TCP, multi-axis
operations, operations overview, 2D, 3D, plasma and turning. That is 1358 segments in 17 parts, after the corrections of
read 3. One part was read twice, because its first reader reported fewer segments than it has.

| Read 4 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 2 | 2 | 2 |
| Same faults in other segments, found by a search after the read | 0 | 5 | 5 |

- **B:** the stock of the project as "the material"; a geometric *feature* as *funktion*, now *geometrielement*.
- **A, not applied, open for the native reader:** one reader took *snabbmatning* for a fast feed, not G0, in 2 segments. The
  glossary has *snabbmatning* for rapid from a Swedish Haas mill manual, and *snabbtransport* from Heidenhain and Siemens
  manuals, and it records the conflict. The guide has *snabbtransport* in 2 segments and *snabbmatning* elsewhere. So this is one
  choice of a term for the whole guide, not a fault of 2 segments.

The corrections of read 4 were checked by the tool, not by one more reader.

## Not read a third time

1293 of the 5227 segments: the script did not list them, and they are not in the files of read 4. In `e2525274ecc70619` and `d807fd4767e3158d` the
program messages are in English only, which the rules permit. This is not a native review.

## Glossary flags kept, with the reason

- `site/content` 6d6b0356feb1c5ad: tool library: here the library files of another CAM program (Fusion 360, HSMWorks), in Swedish 'verktygsbibliotek'; 'verktygstabell' is the tool table in the CNC control, so it would name the wrong thing. (other sense: tool library)
- `site/content` 955ab533f202d695: This is the tool library of the CAM program; 'verktygstabell' is the tool table (offsets) in the CNC control, so it is the wrong sense here. 'Verktygsbibliotek' is the usual Swedish CAM term. (other sense: tool library)
- `site/content` 9d5628a20f2c3185: These are tool libraries that CAM vendors ship with their software, not the tool table of a CNC control, which is what 'verktygstabell' means. 'Verktygsbibliotek' is the usual Swedish CAM term. (other sense: tool library)
- `site/content` 1733b26a2dabb47c: "finish" here is surface finish as a machining principle (next to chips and rigidity), not the finishing pass; "ytfinhet" is correct. (other sense: finish)
- `site/content` 3a12dc409447d4a8: "tool library" here is the CAM app's library that is imported and exported; "verktygstabell" is the tool table in the CNC control, so "verktygsbibliotek" is correct. (other sense: tool library)
- `site/content` ff5ad28997b968e2: holder: the English means tool holders in general (body that clamps a cutter in the spindle); 'stålhållare' is only the lathe tool holder for turning tools, so 'verktygshållare' is correct and stays. (other sense: holder)
- `site/content` f5adf93823a3ce14: "stålhållare" is a lathe tool holder; here holder is the body that clamps the shank of a cutter in the spindle, which is "verktygshållare", so the text is correct. (other sense: holder)
- `site/content` 91c6df1ebf914a10: "stålhållare" is a lathe tool holder; here the holder clamps a rotating cutter on a mill with an A axis, so "verktygshållaren" is the correct word. (other sense: holder)
- `site/content` c77ba33fe7af5b6c: "setup" here is the software setup that connects the AI agent to CamCraft, not a clamping of the work, so "konfiguration" is correct. (other sense: setup)
- `site/content` e3edb178c326c009: The glossary word 'stålhållare' is a lathe tool holder (for turning tools); here holders are the bodies that clamp a cutter and fit the spindle taper, which is 'verktygshållare'. (other sense: holder)
- `site/content` e46f6735036df128: The glossary word 'stålhållare' is a lathe tool holder (for turning tools); the built-in holder library holds spindle tool holders, which is 'verktygshållare'. (other sense: holder)
- `site/content` f25bda2179b5f154: The text already uses the glossary word 'cykel': 'borrcyklernas' is a compound in the definite plural genitive (cykel, cykler, cyklernas) that the checker missed.
- `site/content` 6e3c905c9651ebfc: "Fasta cykler" is the correct plural of the glossary term "fast cykel"; the checker missed the inflection.
- `site/content` db06a443fae43de9: "banorna" (de faktiska banorna för inkörning och utkörning) is the definite plural of the glossary word "bana"; the checker missed the inflection.
- `site/content` 37987df46495070e: The holder here clamps a rotating milling cutter (shank and holder check of the verifier); "stålhållare" is the holder of a lathe tool, so "verktygshållare" is correct and stays. (other sense: holder)
- `site/content` 6b347c80fb948c44: "axlarnas" (and "rotationsaxlarnas") is the definite plural genitive of the glossary word "axel"; the checker missed the contracted stem axl-.
- `site/content` 59b94d04b638a0a0: "borrcykler" is a compound with "cykler", the plural of the glossary word "cykel"; the checker missed the contracted stem cykl-.
- `site/content` 08f83922baf534e5: The text already uses the glossary word: 'verktygsnumret' is the definite singular of 'verktygsnummer'; the checker missed the inflection.
- `site/content` f4eebafcdff04571: holder: 'stålhållare' is a holder for lathe turning tools; here it is the library of milling holders with a spindle taper (SK50), so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 3a02f7253e280bd5: holder: 'stålhållare' is a holder for lathe turning tools; here it is a floating tap holder in a mill spindle, so 'flytande verktygshållare' is correct. (other sense: holder)
- `site/content` 15c4a1fabf3497d7: setup: 'Setups' is the name of an app page and stays in English. allowance: the permitted cut depth into the spoilboard, not material left for a later operation, so 'arbetsmån' would be wrong. (other sense: setup, allowance)
- `site/content` 618cc4f02e62f483: allowance: the extra 0.3 mm of cut depth below the sheet (Z -18.3 mm), not material left for a later operation, so 'arbetsmån' would say the opposite. (other sense: allowance)
- `site/content` c070efa2726c6d6c: The text already uses the verb forms of the glossary words: 'planskär' (planskärning), 'grovbearbeta' (grovbearbetning) and 'färdigbearbeta' (färdigbearbetning); the English has imperatives, so the verbs are correct and the checker missed them.
- `site/content` 56c1106e17fc2006: holder: this is the holder of a drill in a milling setup; 'stålhållare' is a lathe tool holder and would be wrong, 'verktygshållare' is the correct word. (other sense: holder)
- `site/content` 4e053c56da6ba8fa: feed: a verb here (the shank feeds into uncut stock), not the feed rate the glossary means; 'matas in i' says this correctly. (other sense: feed)
- `site/content` 24cc337a4c0f49a2: holder: the holder of a rotating tool; 'stålhållare' is a lathe tool holder, so 'verktygshållare' stands. air: the shank or holder stands in empty space where material was cleared, not a tool moving at feed without cutting ('tomskär'), so 'i fria luften' stands. (other sense: holder, air)
- `site/content` 726a8655e84ef076: The text already uses 'planskär', the imperative of the glossary word 'planskärning', for the CAM face operation; the checker missed the verb form.
- `site/content` 350454cbc65b7b01: "banläget" is already a correct compound of the glossary word "bana" (compound form "ban-"), which the checker missed; it is right for the G64 path mode.
- `site/content` 88a0e8095d082f96: "fasta cyklerna" is already the definite plural of the glossary term "fast cykel"; the checker missed the inflection (cykel -> cykl-).
- `site/content` 4426ea1525be1d15: "Ytfinhet" is the correct term for surface finish and already contains the compound form "yt-" of "yta"; "surface" here means the finish of a machined part, not zero-thickness face geometry. (other sense: surface)
- `site/content` dcba215915e4322c: The text already uses "cykler" (twice), the regular plural of the glossary word "cykel", in the right sense; the checker missed the inflection.
- `site/content` d2596246bb695da5: 'verktygsbiblioteket' is the CAM app's tool library, where the Suggest feeds and speeds button is; 'verktygstabell' is the tool table in the CNC control, so it would point to the wrong place. (other sense: tool library)
- `site/content` b4bdec939c583eb4: Already uses the glossary word: 'fasta cykler' is the plural of 'fast cykel'; the checker missed the inflection.
- `site/content` 7aaf0eb7c6e9f89a: Already uses the glossary word: 'axlar', 'axlarna' and 'axlarnas' are plural forms of 'axel'; the checker missed the inflection.
- `site/content` a940c3548ffb8c98: Already uses the glossary word: 'fasta cykler' is the plural of 'fast cykel'; the checker missed the inflection.
- `site/content` dc3e622965f0ecea: Already uses the glossary word: 'axlarnas' is the genitive plural of 'axel'; the checker missed the inflection.
- `site/content` 1ef3125946c68e61: "skuren" is the past participle of the glossary verb "skära" (skära, skar, skuren), so the glossary word is already used; the checker missed the inflection.
- `site/content` 9fd1b7c20a24a92e: "pitch" here is the regular spacing of chatter marks, not thread or tooth pitch; "stigning", "gängstigning" and "tanddelning" would be wrong, and "märken med jämnt avstånd" says the real meaning. (other sense: pitch)
- `site/content` 82737f4a0ddf119f: "holder" here is the holder of a milling cutter or drill in the spindle; "stålhållare" is a lathe tool holder (known glossary error), and "verktygshållare" is the correct word. (other sense: holder)
- `site/content` 2e2a982561114f3c: stålhållare is a holder for lathe tools; this is the spindle holder of a drill or milling cutter, so verktygshållare is correct. (other sense: holder)
- `site/content` c9a66807d9637bc8: stålhållare is a holder for lathe tools; stick-out here is measured from the spindle tool holder, so verktygshållare is correct. (other sense: holder)
- `site/content` f9c3af57dd5c604c: stålhållare is a holder for lathe tools; this holder carries a rotating cutter with a shank into a pocket, so verktygshållare is correct. (other sense: holder)
- `site/content` 8a78a5233b103c20: stålhållare is a holder for lathe tools; this holder has a diameter and length and carries a fluted cutter, so verktygshållare is correct. (other sense: holder)
- `site/content` c291fa0f0d41e86f: stålhållare is a holder for lathe tools; this is the holder of a drill (known glossary error), so verktygshållare is correct. (other sense: holder)
- `site/content` 7563b94f2c75ed14: stålhållare is a holder for lathe tools; this is the milling holder in the collision checks, so verktygshållare is correct. (other sense: holder)
- `site/content` bd79bdf1de140bca: stålhållare is a holder for lathe tools; this is the holder of a milling cutter or thread mill, so verktygshållare is correct. (other sense: holder)
- `site/content` a17a69510d94df6c: stålhållare is a holder for lathe tools; the page is about holders for drills and milling cutters, so verktygshållare is correct. (other sense: holder)
- `site/content` ee6f2feb220b36e5: Here 'clamp' is the brake that locks the rotary axis (clamp code, microARC 4 has none), not a device that presses the work down; 'klämma' or 'spännjärn' would wrongly mean workholding, and 'låsning av rotationsaxeln' / 'axellåsning' is the right sense. (other sense: clamp)
- `site/content` a90e322dcc82ab99: 'tilt' is a noun here (the lean itself), correctly 'lutning'; the glossary word 'lutningsbar' is an adjective meaning 'tiltable' and would be wrong in this sentence. (other sense: tilt)
- `site/content` d1964dc9f038d1f4: 'slutbearbetar' is the present-tense verb of the glossary word 'slutbearbetning', in the right sense; the checker missed the inflection.
- `site/content` 08a0052f709f5503: "Drill tab > Drill" is a bold app menu path that stays in English; no holding tab is meant. (other sense: tab)
- `site/content` d4a94764a7820726: "Contour" is the operation name in the bold app menu path "2D tab > Contour", which stays in English. (other sense: contour)
- `site/content` 793daf7373222063: The text already uses "banor", the plural of the glossary word "bana"; the checker missed the inflection.
- `site/content` 276119ed444d0ce6: The text already uses "gängcykler", a compound with the plural of the glossary word "cykel"; the checker missed it.
- `site/content` b2d7df422b4585ca: "zero" is a verb here (auto-zero Z, zero Z manually); "nollställa" is the correct Swedish verb, while "nollpunkt" is the noun for the reference point. (other sense: zero)
- `site/content` 1f714edf0da1517c: 'verktygstabell' is the tool table of a CNC control, but this is the app's tool library (verktygsbibliotek); 'stålhållare' is a lathe tool holder, but these are general tool holder files (verktygshållare). (other sense: tool library, holder)
- `site/content` b5d1dda758b0977c: Stock and Paths are names of menu commands in the app here, so they stay in English. (other sense: stock, path)
- `site/content` b7e723ba237c0b53: Setup, Drill, Multi-axis, Toolpath and Stock are names of ribbon tabs and groups in the app here, so they stay in English. (other sense: setup, drill, multi-axis, toolpath, stock)
- `site/content` f512a6a1408a350b: 'verktygstabell' is the tool table of a CNC control; this is the app's tool library, browsed in its own window, and 'verktygsbiblioteket' is correct. (other sense: tool library)
- `site/content` 7269d179f362709b: Both glossary words have the wrong technical sense here: 'verktygstabell' is the tool table in the CNC control, while this is the app's tool library with .camtools import and export (verktygsbibliotek); 'stålhållare' is a lathe tool holder, while this is the general holder that clamps a cutter (verk (other sense: tool library, holder)
- `site/content` 8a4bc90707a9792d: The tool library here is the library in the CAM program, in Swedish 'verktygsbibliotek'; 'verktygstabell' is the tool table in the CNC control (tool numbers and offsets), so the glossary word has the wrong technical sense. (other sense: tool library)
- `site/content` 73343739a1455e10: This is a tool library imported into the CAM program from another system, in Swedish 'verktygsbibliotek'; 'verktygstabell' would read as the tool table of the CNC control, so the glossary word has the wrong technical sense. (other sense: tool library)
- `site/content` 5454d1d121c85f09: Already uses the glossary word: 'Axlarnas', 'rotationsaxlarna' and 'trådaxlarna' are plural forms and compounds of 'axel' that the checker missed.
- `site/content` 2023c5288f7e3fa2: Already uses the glossary word: 'fasta cykler' is the plural of 'fast cykel', which the checker missed.
- `site/content` 3c524ab7c55afead: 'stålhållare' is a lathe tool holder; here the holder clamps a rotating cutter (diameter, flutes) in the spindle, which is 'verktygshållare'. (other sense: holder)
- `site/content` d87afdfe79d74107: 'stålhållare' is a lathe tool holder; the CamCraft library holds spindle tool holders, which are 'verktygshållare'. (other sense: holder)
- `site/content` fe687a42bb81ed0d: 'stålhållare' is a lathe tool holder; this is the general holder library and holder profile for cutters, so 'verktygshållare' is right. (other sense: holder)
- `site/content` 288a4522a089632f: 'verktygstabell' is the tool table in the control, which this page keeps apart from a tool library; the .TCM file is the WinMax tool library, 'verktygsbibliotek'. (other sense: tool library)
- `site/content` b2fe61fa92c81757: 'kontrollsystem' reads as an inspection or monitoring system in Swedish; the CNC control is 'styrsystem', as in the rest of the page. 'verktygstabell' is the control's tool table, but the link names the page about CamCraft tool libraries, 'verktygsbibliotek'. (other sense: controller, tool library)
- `site/content` e90552631c5a4880: tilt: 'lutningsbar' is an adjective meaning 'tiltable'; here tilt is the noun for the angle, correctly 'lutning' (lutningstoleransen). holder: 'stålhållare' is a lathe tool holder; this is a milling spindle holder, correctly 'verktygshållare'. (other sense: tilt, holder)
- `site/content` b42599112d59f6cc: tilt: 'lutningsbar' is an adjective meaning 'tiltable'; the tolerance is on the tilt angle, correctly 'Lutningstolerans'. (other sense: tilt)
- `site/content` 4b181c4b8a913e65: tilt: 'lutningsbar' means 'tiltable'; here tilt is the actual angle off +Z and the tilted state, correctly 'lutning', 'lutar', 'lutat'. holder: 'stålhållare' is a lathe tool holder; the milling holder is 'verktygshållare'. (other sense: tilt, holder)
- `site/content` 33fd1d10fc8f4e7c: holder: 'stålhållare' is a lathe tool holder; this is the milling holder that clamps the cutter shank, correctly 'verktygshållare'. (other sense: holder)
- `site/content` c96e69748bca0a85: holder: 'stålhållare' is a lathe tool holder; the milling holder is 'verktygshållare'. tilt: 'lutningsbar' means 'tiltable'; the moves are tilted ('lutade'), and 'Max tilt' is an app field name that stays in English. (other sense: holder, tilt)
- `site/content` 38f5dd5c81be860c: 'stålhållare' is a lathe tool holder; here the holder clamps a rotating cutter with a shank in the spindle on a multi-axis mill, so 'verktygshållare' is the correct word. (other sense: holder)
- `site/content` 443466099c73d76d: 'färdigbearbetar' is the verb form of the glossary word 'färdigbearbetning', which the checker missed; the English 'finishes' is a verb here and the sense is the same.
- `site/content` e94dd814fe9dd6fb: "To rough" is a verb here, the glossary row is the noun; "grovbearbeta" is the correct verb of "grovbearbetning", same stem and sense. (other sense: rough)
- `site/content` b80d8b611b6182ae: "To rough" and "finish" are verbs here, correctly "grovbearbeta" and "slutbearbeta" (verbs of the glossary nouns); "Passes" is only the name of the app tab and stays in English. (other sense: rough, pass, finish)
- `site/content` 2cf3eb8651d20a38: "To rough" is a verb here, the glossary row is the noun; "grovbearbeta" is the correct verb of "grovbearbetning", same stem and sense. (other sense: rough)
- `site/content` e3cc94542755f36c: 'tilt' is a noun here (a B or C tilt, under a tilt); 'lutning' is correct. The glossary word 'lutningsbar' is an adjective meaning 'tiltable' and would change the sense. (other sense: tilt)
- `site/content` 6fc08dd84c99b500: 'tilt' is a noun here (the commanded B or C tilt); 'lutning' is correct. 'lutningsbar' means 'tiltable', a capability, which the English does not say. (other sense: tilt)
- `site/content` dba71cdffc3b43bd: 'the tilt' is the programmed tilt that the post refuses; 'lutningen' is correct. 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` 71760ffbbecf36f5: 'tilted' and 'tilt' describe the orientation of the stock, not a tiltable axis or tool; 'lutar' and 'lutningen' are correct, 'lutningsbar' (tiltable) would be wrong. (other sense: tilt)
- `site/content` d23aee13c7a30faa: 'holder' is the milling tool holder in the spindle; 'verktygshållaren' is correct. 'stålhållare' is a lathe tool holder, a known glossary error. (other sense: holder)
- `site/content` dbb60345911965e9: 'no tilt (A0)' is a noun for the tilt angle of the operation; 'ingen lutning' is correct. 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` 21cebb6d14ee748d: The text already uses the glossary word: 'borrcykler' is a compound with the plural of 'cykel', which the checker missed.
- `site/content` e8bbfa7b4806328c: 'tilt' is a verb here (the machine tilts the tool); 'lutar' and 'kan luta' are correct. 'lutningsbar' would say that the machine itself can be tilted. (other sense: tilt)
- `site/content` 678d36dce1429485: 'not a tilt' is a noun that contrasts a spindle rotary with a tilt; 'inte en lutning' is correct. 'lutningsbar' is an adjective meaning 'tiltable' and does not fit. (other sense: tilt)
- `site/content` af75a4b9074a10d1: 'tilt' is a noun here (an inclined orientation) = 'lutning'; the glossary word 'lutningsbar' is an adjective meaning 'tiltable' and would be wrong. (other sense: tilt)
- `site/content` 204594ff49cfc7c0: 'A refused tilt' is the inclination itself = 'lutning'; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` a5cf1440f2864439: 'its tilt' is the stored inclination of the operation = 'lutning'; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` f221ff7f43130f6c: Already correct: 'NC-banor' is a compound with the plural of the glossary word 'bana'; the checker missed the inflection.
- `site/content` 3c04030c683ca53d: 'side tilt' and 'max tilt' are angles = 'sidolutning', 'max. lutning'; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` f9443e55ed5cdf8f: The name of an angle: 'Sidolutningsvinkel' is built on the noun 'lutning'; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` 61ba03872ffccecd: The name of a limit angle: 'Max. lutning' is the noun; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` 3e5f5b1f87fd2d30: 'side tilt' is an angle setting = 'sidolutning'; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` f89173813920858d: 'in air' means clear of the part after a retract = 'i luften'; 'tomskär' is feeding through empty space and would be wrong. 'cut' occurs only in the quoted program message, which stays in English. (other sense: air)
- `site/content` 83a40d10c8769246: 'tool' occurs only in the quoted program message 'tilts the tool', which stays in English; the Swedish sentence has no place for 'verktyg'.
- `site/content` e38bc66199ca46c2: The milling holder in the spindle is 'verktygshållare'; 'stålhållare' is a lathe tool holder and would be wrong on this page. (other sense: holder)
- `site/content` f188a7d35630ff56: The names of angles: 'sidolutning' and 'max. lutning' are nouns; 'lutningsbar' means 'tiltable' and does not fit. (other sense: tilt)
- `site/content` 0a56575f69e4f232: flank is the ruled side wall of the workpiece, not the relief face of a cutting edge; 'släppningsyta' would be wrong, 'flank' is right. (other sense: flank)
- `site/content` b76171a456eaa2ba: flank is the ruled wall of the workpiece, not the relief face of a cutting edge; surface is already translated with 'ytor', the plural of 'yta', which the checker missed. (other sense: flank)
- `site/content` d51a28b762b5dd40: path is already translated with 'kollisionsbanor', a compound with the plural of 'bana', which the checker missed.
- `site/content` 05786fb118244a8d: holder is the milling tool holder, 'verktygshållare'; 'stålhållare' is a lathe tool holder and would be wrong. flank is the wall of the part, not the relief face of a cutting edge. (other sense: holder, flank)
- `site/content` 52c92c4055765852: flanks are the vertical walls of the model, not the relief faces of a cutting edge; 'släppningsyta' would be wrong. (other sense: flank)
- `site/content` 1ed1d67018aba439: flank is the ruled side wall of the workpiece, not the relief face of a cutting edge; 'släppningsyta' would be wrong, 'flank' is right. (other sense: flank)
- `site/content` dcaabc2dc3e9c61d: finish is already translated with 'färdigbearbetar/färdigbearbeta', the verb form of 'färdigbearbetning', which the checker missed. holder is the milling tool holder, 'verktygshållare'; 'stålhållare' is a lathe tool holder and would be wrong. (other sense: holder)
- `site/content` c64557b6f04db055: "grovbearbetar" and "färdigbearbetar" are the verb forms of the glossary words grovbearbetning and färdigbearbetning; the English uses verbs here and the checker missed the inflection.
- `site/content` 8dd9a5b914592d0e: "grovbearbetar" is the verb form of the glossary word grovbearbetning; the English uses a verb here and the checker missed the inflection.
- `site/content` 34579d176678f0af: "färdigbearbetar" is the verb form of the glossary word färdigbearbetning; the English uses a verb here and the checker missed the inflection.
- `site/content` 72d5fb61f51c4646: 'Contour' occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` aa683f299e2b6df4: 'Side tilt' is the sideways lean angle of the tool, correctly 'sidolutning'/'lutar'; the glossary word 'lutningsbar' means 'tiltable' (a property of a table or head) and is wrong here. (other sense: tilt)
- `site/content` b27f5ce7c5398f5f: The holder here is the holder of a rotating milling tool, correctly 'verktygshållare'; the glossary word 'stålhållare' is a lathe tool holder and is wrong on this multi-axis milling page. (other sense: holder)
- `site/content` a995d19a5102be60: 'Passes' is only the name of the app tab, which stays in English; the segment has no other 'pass'. (other sense: pass)
- `site/content` b88f85ff83eafcd6: holder: 'stålhållare' is the holder of a lathe tool; this is a milling page and the holder clamps a rotating cutter, so 'verktygshållaren' is right. (other sense: holder)
- `site/content` 52a29dd0ac8e3318: holder: 'stålhållare' is a lathe tool holder, wrong for a ball-nose milling tool; tool library: 'verktygstabell' is the tool table in the CNC control, while this is the tool library of the CAM program, 'verktygsbiblioteket'. (other sense: holder, tool library)
- `site/content` a4f837a478ef024a: path: the text already uses the glossary word 'bana' in its plural 'banor' ('innanför deras banor'); the checker missed the inflection.
- `site/content` 92c3d6baeb10dbe3: path: the text already uses the glossary word 'bana' in its plural 'banor' ('banor med kompensering i styrsystemet'); the checker missed the inflection.
- `site/content` f9d9a182d225805c: holder: 'stålhållare' is a lathe tool holder, wrong for a milling cutter, so 'verktygshållaren' is right; rough: here a verb in the imperative ('rough the rest first'), correctly 'grovbearbeta', while the glossary word is the noun for the stage or operation. (other sense: holder, rough)
- `site/content` d807fd4767e3158d: Every flagged term stands only inside messages that the program prints, which stay in English; 'Rotary' is part of the operation name Rotary Flow. The other terms have their glossary sense, so they are not listed in other_sense: these flags are false because the text is quoted. (other sense: rotary)
- `site/content` 168fff8671a3b8b1: 'Rotary' occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English. (other sense: rotary)
- `site/content` 7e98847482455ec9: 'Square end rim' means a rim at 90 degrees to the axis, which 'vinkelrätt mot axeln' says; 'fyrkantig' means square in shape and would be wrong. (other sense: square)
- `site/content` cc140053f71804bd: 'Stålhållare' is a lathe tool holder; this is the holder of a ball-nose mill in the spindle, so 'verktygshållaren' is right. (other sense: holder)
- `site/content` 5fd1154a7d56a22e: 'cut in shorter pieces' means that a move is divided into shorter moves, not a cutting action; 'delas upp' is right. (other sense: cut)
- `site/content` 2f1d47c8f24f3db0: 'lutningsbar' means 'tiltable' (an adjective for a table or head); the text needs the noun for the angle, and 'sidolutningsvinkel' is right. (other sense: tilt)
- `site/content` 61f35e43254ed8c4: 'lutningsbar' means 'tiltable'; the text names the side tilt angle of the tool, and 'sidolutning' is right. (other sense: tilt)
- `site/content` 42a350d7ea0a95aa: 'stålhållare' is the holder of a lathe tool; here it is the holder of a rotating mill, and 'verktygshållare' is right. (other sense: holder)
- `site/content` 00d8683a8f0bb09f: Both terms are verbs here; the text has the matching verbs 'grovbearbetar' and 'färdigbearbetar' of the glossary nouns. (other sense: rough, finish)
- `site/content` 16b0cd29df2e089a: 'stålhållare' is the holder of a lathe tool; here it is the holder of a rotating mill, and 'verktygshållare' is right. (other sense: holder)
- `site/content` 258f257d7b0c07e9: 'lutningsbar' means 'tiltable'; the text names the side tilt of the tool, and 'sidolutning' is right. (other sense: tilt)
- `site/content` e2525274ecc70619: All flagged terms stand only inside quoted program messages (and the operation name Rotary Guided), which stay in English. (other sense: rotary, ball-nose, tool, end mill, stock to leave, axis, pass, part, stepdown, setup, stock, radial, lead)
- `site/content` 20d7a83c4e9b5baf: 'stepdown' stands only in the end of a quoted program message, as a parameter name beside max_passes; it stays in English. (other sense: stepdown)
- `site/content` d89d9994b058a9b8: 'stålhållare' is the holder of a lathe tool; here it is the holder of a rotating mill, and 'verktygshållare' is right. (other sense: holder)
- `site/content` c557a57a99a3b009: 'roughs' is a verb here; the text has the matching verb 'grovbearbetar' of the glossary noun. (other sense: rough)
- `site/content` 55ab82be6e499b77: 'flank' is the side of the tool's cone that lies on the chamfer plane; 'släppningsyta' is the relief face behind a cutting edge and would be wrong. (other sense: flank)
- `site/content` 26086e24b827bf65: 'flank of the cone' is the side of the cone; 'släppningsyta' is the relief face behind a cutting edge and would be wrong. (other sense: flank)
- `site/content` bb439b70ef37704f: Tilt is the noun here (the angle of each move); 'lutning' is right, while 'lutningsbar' is an adjective meaning 'able to tilt'. (other sense: tilt)
- `site/content` e832227be6ff7c79: Flank is the conical side of the chamfer mill laid on the break; 'släppningsyta' is the clearance face behind a cutting edge, so 'konens sida' stands. (other sense: flank)
- `site/content` c5be1d948e8d57e4: Tilt is the noun for the 5-axis tilting motion; 'lutning' is right, while 'lutningsbar' only means 'able to tilt'. (other sense: tilt)
- `site/content` 87a383e44b743a3d: Max tilt is an angle limit; 'maximal lutning' is right, while the adjective 'lutningsbar' (able to tilt) does not name an angle. (other sense: tilt)
- `site/content` a7cb07dbcf11c75c: Holder is the holder of a rotating milling tool; 'stålhållare' is a lathe tool holder, so 'verktygshållare' stands. (other sense: holder)
- `site/content` 872474a5f9081d9c: Tilt cap is a limit on the tilt angle; 'lutningsgränsen' is right, while the adjective 'lutningsbar' means 'able to tilt'. (other sense: tilt)
- `site/content` a74cbbfa1fd32e4e: Max tilt is an angle, so 'maximala lutningen' is right and 'lutningsbar' (able to tilt) is not; the holder carries a milling tool, so 'verktygshållare' is right and 'stålhållare' (lathe tool holder) is wrong. (other sense: tilt, holder)
- `site/content` 50f072efb742d2ab: Side tilt and tilt limit are angles; 'sidolutning' and 'lutningsgränsen' are right, while 'lutningsbar' means 'able to tilt'. (other sense: tilt)
- `site/content` 995f327fae6dd752: Side tilt and max tilt are angle settings; 'sidolutning' and 'maximala lutning' are right, while 'lutningsbar' means 'able to tilt'. (other sense: tilt)
- `site/content` bc8c1491c7791cb8: Holder is the holder of a rotating milling tool; 'stålhållare' is a lathe tool holder, so 'verktygshållaren' stands. (other sense: holder)
- `site/content` 5864b840652dc93d: Side tilt is an angle setting, so 'sidolutningen' is right, and Max tilt is a field label kept in English; 'lutningsbar' means 'able to tilt'. (other sense: tilt)
- `site/content` 162ced82b6bf8fa1: Slot Undercut is the name of a milling operation that cuts an undercut slot; 'motsläppning' is a relief groove or relief, so 'Spår med underskärning' stands. (other sense: undercut)
- `site/content` 9766c860a61168d9: The text already uses the glossary word: 'cyklerna' is the definite plural of 'cykel', which the checker missed.
- `site/content` cc23ed77792f2299: "har skurit in i" already uses the glossary verb "skära" (supine "skurit") for "cut into"; the checker missed the strong-verb inflection.
- `site/content` 0b9543c84f9f98c5: The tool library here is the CAM program's own library, 'verktygsbibliotek' in Swedish CAM usage; 'verktygstabell' is the tool table of the CNC control and would point to the wrong place. (other sense: tool library)
- `site/content` cf89279eb6659d4b: 'faces' is a verb here; the text already uses 'planfräser', the verb form of the glossary word 'planfräsning', which the checker missed. (other sense: face)
- `site/content` 57757270fec7258c: holder: the glossary word 'stålhållare' is a holder for lathe tools; this is a milling page and the holder clamps a rotating cutter, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` f5a138553060eacd: rib: here it is a ridge of uncut material left between two rows, not a stiffening wall of the part, so 'förstärkningsribba' would be wrong and 'rygg av obearbetat material' is correct. (other sense: rib)
- `site/content` 36f4b0577c6cbdfe: centerline: here it is the name of an app choice (tool center rides on the chain) that stays in English, not a drawn chain line marking an axis of symmetry. (other sense: centerline)
- `site/content` f74371baaee0f646: Helix is the name of an option under Entry > Type (as Ramp, Plunge and Arc are) and is printed as such in the message, so it stays in English; a Swedish word would not match the app label. (other sense: helix)
- `site/content` d24beb001e6e72f1: "3+2-lutning" is the correct noun for a 3+2 tilt; the only glossary word, "lutningsbar", is an adjective meaning "tiltable" and would change the sense. (other sense: tilt)
- `site/content` 67aba2644ed838b6: The text already uses the glossary word: "Banor" is the plural of "bana"; the checker missed the inflection.
- `site/content` 47a0c921893cec57: "kan inte lutas" and "lutningen" correctly give the tilt setting; the only glossary word, "lutningsbar", is an adjective meaning "tiltable" and does not fit "Clear the tilt". (other sense: tilt)
- `site/content` 7bd7fed5b17f82fb: This is a milling page (2D Pocket): the holder clamps a milling cutter in the spindle, which is 'verktygshållare'; the glossary word 'stålhållare' is a lathe tool holder and would be wrong here. (other sense: holder)
- `site/content` d7fb576ccdd97105: 'passes' is a verb here (the tool goes past the open edge), correctly 'går förbi' / 'passerar'; the glossary word 'stick' is the noun for one trip of the tool and does not fit. (other sense: pass)
- `site/content` 0bf9652d98d5c6d5: "cut" is already translated with the glossary word "skära": "har skurit" is its correct perfect form (supine), which the checker missed.
- `site/content` b2688729327d177d: "2D Pocket" is the name of an operation in the app and stays in English; no pocket as a shape is mentioned. (other sense: pocket)
- `site/content` 591e6811f41c6f24: "feeds down" is a verb for the tool motion, correctly "matar ner"; the glossary row is the noun for the feed rate. (other sense: feed)
- `site/content` dc5d4acac4df6d1c: "2D Pocket" is the name of an operation in the app and stays in English; no pocket as a shape is mentioned. (other sense: pocket)
- `site/content` 373eb99b1531d075: "Helix" is only the label of an option in the Entry > Type list (and part of a program message), so it stays in English. (other sense: helix)
- `site/content` 2f833d718acf5482: The holder here is the milling tool holder in the spindle, correctly "verktygshållare"; "stålhållare" is the holder of a lathe tool and would be wrong. (other sense: holder)
- `site/content` 43c8679aedf9a577: "as Pocket" refers to the Pocket operation by its name, which stays in English. (other sense: pocket)
- `site/content` 3ceb4fdb70721943: "2d/slots" is a folder path in the repository used as link text; it must not be translated. (other sense: slot)
- `site/content` 5455083301c61d3e: "finishes with a lap" means that the cut ends with a lap, correctly "avslutas med"; it is not a finishing pass. (other sense: finish)
- `site/content` f2609ec09e5626b3: "Trochoidal slot" is the name of an operation in the app and stays in English; the word is not used on its own. (other sense: trochoidal)
- `site/content` 283b1abbc53f8cc7: Face, 2D Contour and Slot are names of operations in the app and stay in English. (other sense: face, contour, slot)
- `site/content` 4e65402a7cddf817: tool library is the library of the CAM app (verktygsbibliotek), while verktygstabell is the tool table of a CNC control; flank is the angled side of the dovetail cutter that forms the dovetail angle, not the relief surface behind a cutting edge (släppningsyta). (other sense: tool library, flank)
- `site/content` e9487a745d0a808b: The text already uses the glossary word: "har skurit" is the supine of "skära", which the checker missed.
- `site/content` 846ecb0a3412f4c5: The holder here is the holder of a milling cutter (verktygshållare); stålhållare is the holder of a lathe tool and would be wrong on a milling page. (other sense: holder)
- `site/content` ec3e31df8fcb0f3c: "verktygshållaren" is the correct word for the milling tool holder in the spindle; the glossary word "stålhållare" is a holder for lathe tools and would be wrong on this 2D milling (Engrave/Trace) page. (other sense: holder)
- `site/content` c05a163c5986f76c: Milling page: 'verktygshållaren' is the right word for the holder of a rotating tool; 'stålhållare' is a lathe tool holder and would be wrong. Separate from the flag: 'avvisas med namn' can read as refused because of its name. (other sense: holder)
- `site/content` f7dcbfba8e3cf529: '2D Chamfer' is the name of the operation here and stays in English; the segment has no other chamfer. (other sense: chamfer)
- `site/content` e2bd03c71c1fb079: 'drill' is part of the example folder name 2d/drill-overfeed, which must stay as it is. (other sense: drill)
- `site/content` 696f5ed22f4554a6: 'fasta cykler' is the plural of the glossary term 'fast cykel'; the checker missed the inflection.
- `site/content` e30b908c66294be9: "borrcyklernas" is already a compound of the glossary word "cykel" (genitive plural, cykler-); the checker missed the inflection.
- `site/content` 2ec17b3945effd48: The holder here is that of a cross drill; "stålhållare" is a lathe tool holder for turning tools, so "verktygshållaren" is the correct word. (other sense: holder)
- `site/content` 9e149e04038ba048: surface: already translated with the glossary word, 'ytorna' and 'ytor' are plural inflections of 'yta' that the checker missed. holder: this is a milling tool holder next to flutes and shank; 'stålhållare' is a lathe tool holder, so 'verktygshållare' is right. (other sense: holder)
- `site/content` 77db5496b885d214: boundary: capitalised 'Boundary' is the name of the settings group on the Geometry tab, an app label that stays in English, not a limit curve as such. (other sense: boundary)
- `site/content` 197b4188d5adbc2c: tool library: this is the tool library of the CAM app, 'verktygsbibliotek' in Swedish; 'verktygstabell' is the tool table in a CNC control and would point the reader to the wrong place. (other sense: tool library)
- `site/content` 5b3fbdb4e9eb16f8: boundary: 'Boundary-controlled' refers to the Boundary settings by their app label, which stays in English as in the other segments of this page. (other sense: boundary)
- `site/content` 87ae94944d858cf1: holder: 'stålhållare' is a lathe tool holder, wrong for a milling tool on a 3D Pocket; 'verktygshållare' / 'hållarband' is correct. part: occurs only in the app label 'Bottom of Part Z', which stays in English. (other sense: holder, part)
- `site/content` b30797e86b554c70: finishing: here a verb ('a face mill finishing after a rough'); the text already uses 'färdigbearbetar', the verb form of the glossary word 'färdigbearbetning', which the checker missed.
- `site/content` d5acc7155107a00d: surface: the text already uses '3D-ytor', the plural of the glossary word 'yta' in a compound, which the checker missed.
- `site/content` be1190f0425486c3: holder: 'stålhållare' is a lathe tool holder, wrong for a milling tool assembly (flutes, shank and holder) on 3D Finish; 'verktygshållare' is correct. (other sense: holder)
- `site/content` a8ed6d9186228663: 'flank' is the conical side of the chamfer mill that carries the flutes, not the relief face behind a cutting edge; 'släppningsyta' would name the wrong surface, 'konens mantelyta' is right. Not flagged, but worth a check: 'inne i skäret' for 'inside the cut' can read as inside the cutting edge. (other sense: flank)
- `site/content` aa7835c37ccb9b4c: 'tool library' is the CAM program's own library; 'verktygstabell' is the tool table in the CNC control, so it would point to the wrong place. 'verktygsbibliotek' is the usual CAM word. Not flagged, but worth a check: 'förhållande' for the EDM 'condition' (a set of spark parameters). (other sense: tool library)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is; no cutting action or removed material is meant. (other sense: cut)
- `site/content` 37e2a3f938d702a5: "axlarna" is the definite plural of the glossary word "axel"; the checker missed the inflection.
- `site/content` c8571d5f3f48b291: "threading" here is feeding the EDM wire through the start hole, not cutting a screw thread, so "gängning" would be wrong; "through" is a preposition (through solid material = "genom massivt material"), not a through feature. (other sense: threading, through)
- `site/content` 816d00e94844b902: "tool library" is the library of the CAM app, in Swedish "verktygsbibliotek"; "verktygstabell" is the tool table in the CNC control, the wrong technical sense here. (other sense: tool library)
- `site/content` d791476ba5ae901b: "finish" is a verb here and the text already has "färdigbearbeta", the verb form of the glossary word "färdigbearbetning"; the checker missed it.
- `site/content` 008a66b421a9421f: "Allowance" here is the largest permitted sideways move (undersize less spark gap), not material left for a later operation, so "arbetsmån" would be wrong. (other sense: allowance)
- `site/content` 9759e91e0a774326: "the allowance left" is how much of the permitted electrode move remains, not stock left on a surface, so "arbetsmån" would be wrong. (other sense: allowance)
- `site/content` dacf657e614d26fb: "allowance refusals" are refusals of a move larger than the permitted one (undersize less gap), not about stock left on a surface, so "arbetsmån" would be wrong. (other sense: allowance)
- `site/content` fdaa1ccdb42d71f6: allowance here is the sideways move the electrode may make (undersize minus gap, as the refusals listed under it show), not material left for a later operation, so arbetsmån would be wrong (other sense: allowance)
- `site/content` 4831e0a629b2c417: "cut" occurs only inside the quoted program messages ("plasma cutting work", "cuts only plasma operations"), which stay in English; the translated prose has no "cut" to render. (other sense: cut)
- `site/content` 28adb0c52fe2992f: "Blank" is an adjective here (optional values left empty), not a piece of stock; "Tomma" is correct and "ämne" would be wrong. (other sense: blank)
- `site/content` e20baca51da0bcef: The tool library here is the CAM app's library, "verktygsbibliotek"; the glossary word "verktygstabell" is the tool table of a CNC control and would mislead, also next to the controller table in the same segment. (other sense: tool library)
- `site/content` 9dd4d59dd0d7a341: "Banregler" already uses the glossary word "bana" in its compound form "ban-"; the checker missed it.
- `site/content` 78567176cf274d26: The whole segment is the start of a message that the program prints, in straight quotes; it stays in English so the reader can match it on screen, so contour, kerf and part are literal message text here, not terms to translate. (other sense: contour, kerf, part)
- `site/content` 5b086979f8bbeb99: "In air" is where the point lies (clear of the material), not a tool move at feed; "tomskär" (an air cut) cannot describe the position of a point, "i luften" is right. (other sense: air)
- `site/content` 5b139e02df4f3f47: "Blade flanks" are the two sides of the parting blade that bound the kerf, not the relief face of a cutting edge ("släppningsyta"), so "bladets båda sidor" is right. "Travels in air" says that the Z positioning move is clear of the material; the English states no feed or cutting pass, which "tomskär (other sense: flank, air)
- `site/content` f5eed098e6576b1d: "Turning insert" is already "svarvskär", the standard Swedish compound on the same stem as "svarvning"; the checker missed it because the compound drops "-ning".
- `site/content` bcd9137df8421eac: "flank" here is the side face of the parting blade that lies on the parting plane, so "sidoyta" is right; "släppningsyta" is the clearance face behind a cutting edge and would name the wrong surface. (other sense: flank)
- `site/content` 2747db1078ede722: The text already uses the glossary word "cykel" in its plural forms: "G76-cyklerna" and "cykler"; the checker missed the inflection.
- `site/content` 96efb1dfdaf2e827: "rough the bar near it" is a verb (an instruction), not the roughing stage; the text already uses "grovbearbeta", the verb form of the glossary word "grovbearbetning", which the checker missed. (other sense: rough)
- `site/content` 8bdcac1df6d62e71: "stands on the axis or through it" is a preposition: the crown reaches past the axis, it is not a through feature of the part; "går genom den" is right and "genomgående" would be the wrong sense. (other sense: through)
- `site/content` 2219c34ed23a0220: 'stålhållare' is a lathe tool holder, but this holder clamps a milling cutter, so 'hållare/verktygshållare' is right; 'clamps' is a verb here (spänner fast), not a clamping device; 'verktygstabell' is the tool table of a CNC control, while this is the CAM tool library (verktygsbibliotek). (other sense: holder, clamp, tool library)
- `site/content` 8016cee10cd9f7fc: 'stålhållare' is a lathe tool holder, but this is the general holder body in the tool editor (hållarkropp); 'verktygstabell' is the tool table of a CNC control, while the link names the page on CAM tool libraries (verktygsbibliotek). (other sense: holder, tool library)
- `site/content` d4b15daa5c421ce2: 'stålhållare' is a lathe tool holder, but this holder takes a fluted tool with a shank, so 'hållare' is right; 'verktygstabell' is the tool table of a CNC control, while the link names the page on CAM tool libraries (verktygsbibliotek). (other sense: holder, tool library)
- `site/content` 0dc0a2ba824b33e5: 'verktygstabell' is the tool table of a CNC control; the text means the library files of other CAM systems, so 'verktygsbiblioteksfiler' is right. (other sense: tool library)
- `site/content` cfc94b7611c11a67: "stålhållare" is a lathe tool holder; here holder is the spindle-side holder of any cutter, so "verktygshållare" is right. (other sense: holder)
- `site/content` c99de25c454f5927: "stålhållare" is a lathe tool holder; here it is the cylindrical holder body used in collision checks, so "verktygshållare" is right. (other sense: holder)
- `site/content` 9582aeff3ad2506c: Already uses the glossary word: "verktygsnumret" is the definite form of "verktygsnummer"; the checker missed the inflection.
- `site/content` f6af639cd54ed3c6: "stålhållare" is a lathe tool holder; here it is the cylindrical holder of mills and drills, so "verktygshållare" is right. (other sense: holder)
- `site/content` 2d84e2d9a290221f: "stålhållare" is a lathe tool holder; this heading covers holders of all cutters, so "Verktygshållare" is right. (other sense: holder)
- `site/content` 56935c7865b81d8d: "stålhållare" is a lathe tool holder; here it is the holder cylinder, profile or model of any tool, so "verktygshållare" is right. (other sense: holder)
- `site/content` 489b0ccd29814a23: Already uses the glossary word: "ytor" is the plural of "yta"; the checker missed the inflection.
- `site/content` 52f9ecc30ef43d3a: Here 'boundaries' are the start and end points of program sections in post output, not a limit curve for a toolpath; 'begränsning' would read as 'limitation'. (other sense: boundary)
- `site/content` 6d3e8c2bae565e78: Here 'boundaries' are the start and end of the thread cycle in post output, not a limit curve for a toolpath; 'begränsning' would read as 'limitation'. (other sense: boundary)
- `site/content` 33714d5247219cb6: Here 'boundaries' are the points where one operation ends and the next starts, not a limit curve for a toolpath; 'begränsning' would read as 'limitation'. (other sense: boundary)
- `site/content` fe0b3321e596a639: The text already uses the glossary word: 'axlar' is the regular plural of 'axel'; AXIS is a literal keyword and stays.
- `site/content` f4876ed063f4262a: TAP and FLOATINGTAP are literal cycle keywords of the post-processor, not the tool; they must stay unchanged, so 'gängtapp' does not fit. (other sense: tap)
- `site/content` 01fac2f3703a7b34: The holder here clamps a rotating cutter with flutes and a shank; "stålhållare" is a lathe tool holder, so "verktygshållaren" is correct. (other sense: holder)
- `site/content` e82ef516839d36c5: The holder here is that of a milling cutter in a 3D Pocket operation; "stålhållare" is a lathe tool holder, so "verktygshållare" is correct. (other sense: holder)
- `site/content` 713c9435afd721bf: Here 'cavity' is an enclosed void inside a mesh solid, described by an inward-facing shell, not a mould cavity; 'hålrum' is correct and 'formrum' would be wrong. (other sense: cavity)
- `site/content` 3bbdeefbcfb3ca27: "färdigbearbetade ytan" is the participle of färdigbearbeta, the same word as the glossary's färdigbearbetning; the checker missed the inflection.
- `site/content` f55266a2490e41f6: The holder here clamps a shank tool in the spindle: verktygshållare is correct; stålhållare is a lathe tool holder for turning tools, the wrong technical sense. (other sense: holder)
- `site/content` db0601396d57a0ed: The holder here is the spindle tool holder that sets the stickout: verktygshållare / verktygets hållare is correct; stålhållare is a lathe tool holder, the wrong technical sense. (other sense: holder)
- `site/content` fd9cbd2208581373: Clearance of the spindle tool holder to part and stock: verktygshållare is correct; stålhållare is a lathe tool holder, the wrong technical sense. (other sense: holder)
- `site/content` 0d028e2ed82ec5c7: Same spindle tool holder as in the entry above it: verktygshållare is correct; stålhållare is a lathe tool holder, the wrong technical sense. (other sense: holder)
- `site/content` c700eaff04c65ffa: Holder body and collar of a tool with stick-out and neck, so a spindle tool holder: verktygshållare is correct; stålhållare is a lathe tool holder, the wrong technical sense. (other sense: holder)
- `site/content` 34853e3f8ac403a2: The glossary word 'stålhållare' is a lathe tool holder; here the holder clamps a rotating cutter in the spindle, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 1a328a48485e3ff1: The text already uses the glossary verb 'skära': 'har skurit ur' is its supine form, which the checker missed.
- `site/content` 8b508d6776898e5b: The glossary word 'lutningsbar' means 'able to tilt'; here the tilt is the actual inclination of the operation and tool, so 'lutad' and 'lutningen' are correct. (other sense: tilt)
- `site/content` 1c0bf4e02d1f8bd9: The glossary word 'stålhållare' is a lathe tool holder; here it is the holder body of a milling tool, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` f701fdd361106dee: The glossary word 'stålhållare' is a lathe tool holder; here the holder sits in the milling spindle, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` b2924cb003c284d5: The glossary word 'stålhållare' is a lathe tool holder; here the holder sits in the spindle of a mill (Tormach PCNC), so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 1ee5a7fcd8a4e861: 'Pocket' occurs only in the operation name '2D Pocket', which stays in English like '2D Adaptive' and '2D Offset'. (other sense: pocket)
- `site/content` 9c9a20070cce2e17: 'Setup' occurs only in the app path 'Setup > Stock', a page name that stays in English. (other sense: setup)
- `site/content` 92834bcee0be1720: The glossary word 'stålhållare' is a lathe tool holder; here the holder takes a round cutter shank, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` cfbe2b1643efda5f: The glossary word 'stålhållare' is a lathe tool holder; here the holder takes the shank of a rotating tool, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` c01b9d56291ad51d: "surface model" is already "ytmodell", the regular compound of the glossary word "yta" (stem "yt-"); the checker missed it.
- `site/content` a68e806ff756c0b7: "coarse surfaces" is already "grova ytor", the plural of the glossary word "yta"; the checker missed the inflection.
- `site/content` b6bd91ccb095d487: "exact surfaces" is already "exakta ytor", the plural of the glossary word "yta"; the checker missed the inflection.
- `site/content` 721c7db931218b9b: holder: 'stålhållare' is the holder for a lathe turning tool; here it is the general tool holder model (STEP) that clamps a cutter in the spindle, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` c2e53bb6c77e2fa5: holder: 'stålhållare' is the holder for a lathe turning tool, here general tool holders are meant ('verktygshållare'). tool library: 'verktygstabell' is the tool table in the CNC control, here it is the CAM program's library ('verktygsbibliotek'). (other sense: tool library, holder)
- `site/content` 5258ffe5c0284000: tool library: 'verktygstabell' is the tool table in the CNC control; here it is a CAM tool library file (camcraft-tools), for which 'verktygsbibliotek' is the correct Swedish CAM term. (other sense: tool library)
- `site/content` 95e45f7665d5e576: holder: 'stålhållare' is a lathe tool holder; here it is the holder of a rotating cutter in the spindle, checked together with its shank, so 'verktygshållare' is right. (other sense: holder)
- `site/content` 9abf686be04563b5: stock: it occurs only in the screen label 'Set stock and WCS now' and the page name 'Stock', which stay in English. (other sense: stock)
- `site/content` 5ba8f80bc279cd4a: holder: 'stålhållare' is a lathe tool holder, but these lists hold spindle tool holders ('verktygshållare'); tool library: 'verktygstabell' is the tool table of a CNC control, but this is the library window of the CAM app ('verktygsbiblioteket'). (other sense: holder, tool library)
- `site/content` 8813feb612becd0e: axis: the text already uses the glossary word; 'axlarnas' is the definite plural genitive of 'axel', which the checker missed.
- `site/content` bf3e9511b3cfe5cb: "cyklernas" is the definite plural genitive of the glossary word "cykel"; the checker missed the inflection.
- `site/content` 6b31d2751c253463: "verktygsnumret" is the definite singular of the glossary word "verktygsnummer"; the checker missed the inflection.
- `site/content` b88ddbaec3b11ced: Tool library is the CAM app's library window (verktygsbibliotek); verktygstabell is the tool table of a CNC control. 'Cutting part' is a portion of the tool, not a workpiece (detalj). The holder is a milling/drilling holder (verktygshållare); stålhållare holds a lathe tool. (other sense: tool library, part, holder)
- `site/content` d5c6b3fa7eededc2: Flank is here the sloping side of the dovetail cutter head that sets its angle to the bottom face, not the relief surface behind a cutting edge (släppningsyta). (other sense: flank)
- `site/content` 22b7d1bcd80f58ac: Tool library is the CAM app's library window (verktygsbibliotek); verktygstabell is the tool table of a CNC control. (other sense: tool library)
- `site/content` 07a1c1aacc744bac: The section is about milling holders with a spindle taper (verktygshållare); stålhållare holds a lathe tool. (other sense: holder)
- `site/content` 083e1f6d31231a11: The holder of a milling tool is verktygshållare; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` 063b7502208ffed3: BT, CAT and TTS spindle holders are verktygshållare; stålhållare holds a lathe tool. 'Fits' is a verb here (passar i), not the noun passning. (other sense: holder, fit)
- `site/content` e2cab3264858dbbf: The library holder is a spindle holder for rotating tools (verktygshållare); stålhållare holds a lathe tool. (other sense: holder)
- `site/content` bcfb250d3f4cdcbf: Spindle holders are verktygshållare; stålhållare holds a lathe tool. Tool library is the CAM library file format (verktygsbibliotek), not the tool table of a CNC control (verktygstabell). (other sense: holder, tool library)
- `site/content` c9c7b7f5f7c4c037: Taper is already translated with 'konor', the plural of the glossary word kona. Spindle holders are verktygshållare; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` d8e3214d89768547: HSK, SK and ISO30 spindle holders are verktygshållare; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` 109287afbbb22dc9: BT50 and CAT50 spindle holders are verktygshållare; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` 7cc382ca03c8d5aa: Taper is already translated with 'konorna', the definite plural of the glossary word kona. SK50 spindle holders are verktygshållare; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` a704308877e07fe0: Tool library is the CAM app's library window (verktygsbibliotek), not the tool table of a CNC control (verktygstabell). Spindle holders are verktygshållare; stålhållare holds a lathe tool. (other sense: tool library, holder)
- `site/content` 30d749dc47529e25: Shrink-fit, ER and Weldon holders are verktygshållare for rotating tools; stålhållare holds a lathe tool. (other sense: holder)
- `site/content` 9e4692173e8bbc88: User holders are spindle holders for rotating tools (verktygshållare); stålhållare holds a lathe tool. (other sense: holder)
- `site/content` edc6084822f90412: The holder here is a spindle tool holder (ER collet, Weldon, shrink-fit, gauge line); 'stålhållare' is a lathe tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` a8da0bff25a81a15: The holder here is any holder of a tool assembly, mainly in the spindle; 'stålhållare' means only a lathe tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 20248fc92a8afc75: The holder model here can be for a spindle tool (tool axis, tip to spindle); 'stålhållare' means only a lathe tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` e68dce76ac0859ff: The tool library here is the app's stored library with tool bodies; 'verktygstabell' is the tool table of a CNC control, so 'verktygsbiblioteket' is correct. (other sense: tool library)
- `site/content` 1706ce0ba19d5b2e: This is the app window named Tool library; 'verktygstabell' is the tool table of a CNC control, so 'verktygsbiblioteket' is correct. (other sense: tool library)
- `site/content` 090f2e6b6c565f4c: The holder here is a general holder component with a gauge length, for spindle tools too; 'stålhållare' means only a lathe tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` e080901226b7e770: The built-in holders here are general library components, not only lathe holders; 'stålhållare' means only a lathe tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 8c6f13abb552d84f: 'verktygstabell' is the controller's tool table, which this page keeps apart from CamCraft's tool library; 'verktygsbibliotek' is the correct word for the library. (other sense: tool library)
- `site/content` 9c2251283e5712a8: 'stålhållare' is a lathe tool holder; here the holder clamps a rotating cutter in the spindle, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` f97c2a975dd5ad2d: 'stålhållare' is a lathe tool holder; the imported holder bodies here are general spindle tool holders, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 140f320fce2254f4: 'stålhållare' is a lathe tool holder; the holders that arrive with an import are general tool holders, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` ccd7e78983ff28b8: The text already uses 'verktygsnumren', the definite plural of the glossary word 'verktygsnummer'; the checker missed the inflection.
- `site/content` d5b61bcb669275e9: 'stålhållare' is a lathe tool holder; this is the holder geometry of milling tools from a PathPilot table, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 4fcf5f959fd61298: 'stålhållare' is a lathe tool holder; the gauge length here belongs to a milling spindle holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 962b5b4fbcb2c72b: 'stålhållare' is a lathe tool holder; this is the spindle holder in a Hurco WinMax library, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` e4626dfba4014bcb: 'stålhållare' is a lathe tool holder; this is the body of a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` e1cdd3af6a77ed4f: 'stålhållare' is a lathe tool holder; this is the length of a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` b8a23c9bd2a12f5a: 'stålhållare' is a lathe tool holder; the library holder here is a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` ee27781212f10bd6: 'stålhållare' is a lathe tool holder; the drawn profile and imported body are of a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 2034ee52a497e652: 'stålhållare' is a lathe tool holder; the holder with a gauge length here is a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 82699173835dc179: 'stålhållare' is a lathe tool holder; this round holder around a tool shank is a spindle tool holder, so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 8a4e807d6ce76461: Here holder is the spindle-side holder of a milling cutter or drill; 'stålhållare' is a lathe tool holder (known glossary error), so 'verktygshållare' is correct. (other sense: holder)
- `site/content` 91d701a2e5ab766d: Here allowance is how far a through cut may go down into the spoilboard, not material left for a later operation, so 'arbetsmån' would be wrong. (other sense: allowance)
- `site/content` 6be256a8019248d2: "stålhållare" is a lathe tool holder; here the holder is the spindle-side body that clamps a rotating cutter near a fixture, which is "verktygshållare", already in the text. (other sense: holder)
- `site/content` dbeb97c3c905abff: "stålhållare" is a lathe tool holder; here the holder is the milling tool holder that strikes a vise jaw, which is "verktygshållare", already in the text. (other sense: holder)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 814 uses, 672 ok, 142 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 11026 uses, 9369 ok, 1578 other sense, 79 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 95 | 396 | 3023199 | 3115508 | 993772 | 22.34 | 93 |
| glossary | 81 | 326 | 474933 | 1072670 | 71710 | 5.45 | 12 |
| read1 | 95 | 380 | 2096599 | 2689824 | 172292 | 20.76 | 25 |
| read2 | 95 | 382 | 2010375 | 2697976 | 116189 | 18.95 | 18 |
| retry | 13 | 52 | 82940 | 188190 | 9670 | 0.45 | 1 |

Wall time: 2026-12-23 08:36 PST to 2026-12-23 09:33 PST. List price is what the tokens would cost on the API; the run used a subscription. Reads 3 and 4 are not in this table: the session reports only a total for each reader.

## Second run (2026-12-28)

CamCraft's pages changed between `322142d5cf` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 203 segments that were
new or changed (201 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 203 segments | 0 / 7 / 3 / 1 |
| 3, 42 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 2 / 1 / 0 / 0 |

Class A:

- `413ecf4c`: 'plunges under it' could read as plunging under the part.
- `49a91850`: pitch and lead were both 'stigning'.

Class B:

- `54bd2f2c`: "The reader" (the program parser) was "läsaren", which reads as the human reader.
- `fa5dcdbb`: "Standing part" was "stillastående" (not moving), it means upright; pose was "inställning" (setting); garbled sentence on entering the pass repaired.
- `413ecf4c`: "C stamp" was "C-stämpel" (punch or rubber stamp); it is the C value the program states. Plunge below the leaned pose clarified.
- `5b4707d5`: Lead angle of the cutter was "framlutningsvinkel" (tool tilt); now "ställvinkel". One-row condition on the wide face was garbled.
- `8aa7afdb`: "Fits" was "får plats" (has room), nonsense for a very wide channel; "framsteg" means progress, now "framåtsteg".
- `5fe489ae`: "Field engine" was "fältmotor", an electric motor; it is the height-field simulation.
- `2aa76d08`: "Held with its distance" did not say that the post is blocked and that the message gives the distance.
- `5110f30f`: "also checks whether earlier moves cleared the core" read as "checks even if earlier moves cleared the core" ("även om").
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 886 uses, 716 ok, 142 other sense, 28 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 12127 uses, 10091 ok, 1668 other sense, 368 violations.
- Violations in the segments of this run: 8 ("tool library" 7, "cut" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: *Formrum* (glossary) for a machined cavity suggests a mould. The checker asks for *verktygstabell* where the rule says *verktygsbibliotek*.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/sv.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/sv.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 809aaedb: "grovbearbetade hörn" -> "grovbearbetningshörn" (matching "grovbearbetningsoffseten").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 893 uses, 721 ok, 144 declared another sense, 28 violations.

This is not a native review. Tokens and time were not recorded.
