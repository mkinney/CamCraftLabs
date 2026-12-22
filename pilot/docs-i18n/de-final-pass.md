<!-- provenance: record of the German final pass of the user-guide pilot (CamCraftLabs#923); our own text. -->
# German pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every de page carries the banner and the notice that no native speaker has read it. The glossary rows of de come from the book, termbase and catalogue passes of #593/#756, not from a review of this pilot.

## Passes

1. **Draft:** Claude Sonnet 5.5 answered the job files of tools/docs-i18n for CamCraft `docs/user-guide` at
   `15430b2b83` (CamCraftLabs#773); the pages are built at the pilot's commit `1a74f4d42a`. `apply` checked and
   stored the answers.
2. **Meaning review:** the local open model (Qwen4, `qwen4-35b-a3b-nibbler`, the local model of the machine that did
   the work) read every segment against the English (numbers, lost or added facts, untranslated text), 2026-12-21,
   page by page in batches.
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency, keep-English
   terms). Passes 2 and 3 gave 63 flags on 58 segments.
4. **Final pass (Claude Opus 5.5):** each flag agreed, disagreed or partly, with a reason (table below); the agreed
   and partly-agreed corrections went through the tool: the segment was opened again (its memory line deleted), the
   corrected text was an answer to `plan`/`apply` with the same token, link and number checks as a draft, and `model`
   of such a segment is `claude-sonnet-5-5, claude-opus-5-5 final pass`; `reviewed` stays `no`. 21 segments were
   corrected.

The review model is not a native speaker. Some of its batches collapsed into a placeholder answer; those batches were
asked again with a stricter prompt (de start-options batch 1 gave one flag on re-ask; one flag of de themes batch 3 was caught by the agent doing the work, which the review model missed twice, and is marked as such). Flags that name a segment the model could not check were dropped
before the final pass.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as de, fr and ro). All their segments are in the
memory, so nothing is translated for that commit alone.

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 63 flags | 18 agreed, 5 partly, 40 disagreed |
| Changed code, link, number or structure; page errors | 0 | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 6 | **5** |

The boundary violation of the themes page is fixed (*Begrenzungsrollen*, the glossary word); the four *entry* violations and the one *boundary* of the MCP page stand, explained below. Most disagreements are where the review model applied a glossary word of another sense (trim, entry, sweep, round, flutes) or read an app label as translatable text.

### The 5 remaining violations

| Term | Segment | Why it stands |
|---|---|---|
| `entry` (4) | `456c9322`, `8ba0b3ab`, `342e0e9c`, `c3a7830b` | the glossary has only *Eintauchen* (plunging of a tool); the wire enters the wall at an *Einstieg* and the hole is an *Einfädelbohrung*; *Eintauchen* here would say the tool plunges |
| `boundary` | `849f6610` | the heading "Undo, approval and privacy boundaries" names app policy limits, not geometric boundaries: *Datenschutzgrenzen* is the German of that sense; *Begrenzung* would read as a geometric limit |

All of them are proposed, not applied, in [de-glossary-proposals.md](de-glossary-proposals.md).

## Terms the final pass set or confirmed

| Term | The word in the pages | Source |
|---|---|---|
| boundary | *Begrenzungsrollen* for the boundary roles of a theme (one segment corrected) | HEIDENHAIN-TNC640-CYC-DE p. 342 (`de-vendor-2.tsv`) |
| blind | the glossary-pushed *Tasche als Sacklochbohrung* (a pocket as a blind hole) became *eine nicht durchgehende Tasche*; the segment declares blind as another sense | the README quality note of the draft; DE-SCHOENHERR-2002 p. 146 gives *Sacklochbohrung* for the hole only |
| trim | *Nachschnitte* (finishing cuts) stays; the glossary word *Trimmen* is the CAD sense | wire EDM fact of the ro and nl final passes |

## The 63 flags

Verdicts of the final pass; "reason" is its line. The agreed and partly-agreed ones are stored in the memory
(21 segments corrected; the disagreed ones keep the draft text).

| # | page | segment | kind | verdict | reason |
|---:|---|---|---|---|---|
| 1 | agie-wire-edm | `7daa0afa` | lost | disagree | The flag quotes text that is not in this segment: neither the EN nor the TL mentions a command run, a `FINE20` directory or "mit einem neuen Verzeichnis `FINE20` aus", so it belongs to another segment. This segment's translation is complete (all refused cases, no file written, AGIE_QN2 for those jobs) and uses the glossary word "Rohteil" in "Rohteildicken". |
| 2 | agie-wire-edm | `40e6ff30` | untranslated | disagree | German keeps Work in English for the Agie object (settled domain note). Here "work" is that control object, not the workpiece, so "Werkstück" would be wrong. |
| 3 | agie-wire-edm | `8f0ce782` | untranslated | disagree | German keeps Work and Piece in English for the Agie objects (settled domain note). Translating both as "Werkstück" would merge two different control objects, and "Werk" would be wrong. |
| 4 | agie-wire-edm | `cab65056` | untranslated | disagree | "Work" is the Agie object, which stays English in German (settled domain note) and matches the label **Work Details**. "Arbeitsqualität" translates the ordinary compound "work quality", so the two do not conflict. |
| 5 | agie-wire-edm | `85791cf4` | untranslated | disagree | The quoted sentence with "an diesem Work" is not in this segment, in either the English or the current German. Work also stays English in German as the Agie object (settled domain note). |
| 6 | agie-wire-edm | `51cacb10` | untranslated | disagree | "Piece" is the Agie object saved on the control, and German keeps it in English (settled domain note). The glossary's "Werkstück" is for the physical workpiece, which is not what is saved here. |
| 7 | brother-hs70a-first-test | `a0b489e4` | lost | disagree | Nothing is lost: the English "each one" is itself elliptical and does not name the noun, and German "jede" is a complete accusative object that refers back to the feminine noun "Frage", as the flag itself reads it. Adding the noun would be a style choice, not a correction; this assumes the preceding text speaks of questions, which the segment alone does not show. |
| 8 | solidcraft-camcraft-mcp | `2e53bdcd` | untranslated | agree | "Tool" is a plain table header, not a bold app label or code, so it should be translated. The glossary row covers both the cutting tool and the software command or tool and gives "Werkzeug", so no other-sense declaration is needed. |
| 9 | start-options | `e0f66aec` | added | disagree | "Exit" here is the command-line sense: the program ends after printing the help. German "beenden" is transitive and needs an object, so "beendet das Programm" is the standard wording for this and adds no new meaning. The glossary row exit = Werkzeugaustritt (how the tool leaves the material) does not apply, so the other_sense declaration stays. |
| 10 | themes | `1d654797` | added | agree | The English gives only the literal error string "unknown token"; the gloss "(unbekanntes Token)" is an addition and could read as part of the printed message. Only the gloss is removed. |
| 11 | work-origin | `ad0fb9ef` | untranslated | disagree | The example is a code span showing the line exactly as the app displays it. CamCraft has no German catalogue, so the app shows this text in English, and code spans must be kept exactly; a German version would not match what the user sees on screen. |
| 12 | agie-wire-edm | `a45a6149` | term | disagree | In wire EDM a trim is a finishing (skim) cut after the main cut. The glossary row "trim: cut curves or surfaces back to an intersection; use: Trimmen" is another sense, so "Nachschnitte" is correct and trim is rightly declared in other_sense. |
| 13 | agie-wire-edm | `e56744d6` | fluency | partly | Taken: "residente Werkzeugbahn" is not idiomatic German, so it becomes "hinterlegte". Dropped: the bare word "Steuerung", because the glossary requires "CNC-Steuerung". |
| 14 | agie-wire-edm | `35732026` | consistency | disagree | In wire EDM, skim and trim both name the finishing cut after the main cut, so one German word is correct for both. The glossary gives "skim: Nachschnitt", and "Trimmen" covers only cutting curves back to an intersection. |
| 15 | agie-wire-edm | `14caa2c8` | term | disagree | The entry here is the place where the wire path meets the face. The glossary row "entry: how the tool enters the material; use: Eintauchen" describes a plunging tool and would be false for a wire, and entry is already declared in other_sense. |
| 16 | agie-wire-edm | `dd3c71d2` | term | disagree | The trims here are the wire EDM finishing cuts on the separation segment, so "Nachschnitte" is correct. "Trimmen" means cutting curves back to an intersection, and trim is declared in other_sense. |
| 17 | agie-wire-edm | `187069b5` | fluency | partly | Taken: "Eine Tasche als Sacklochbohrung" wrongly turns the pocket into a drilled hole. Dropped: the proposed "als Sackloch ausgebildete Tasche", because it still forces the hole word onto a pocket; "nicht durchgehende Tasche" states the meaning. |
| 18 | agie-wire-edm | `80bbe0b8` | term | disagree | The three trims are finishing cuts after the main pass and the separation, so "Nachschnitte" is correct. The glossary word "Trimmen" belongs to the curve-trimming sense, and trim is declared in other_sense. |
| 19 | agie-wire-edm | `b4419e56` | fluency | agree | "Residente Technologie" is a literal calque and not readable German. The technology is stored in the control, so "in der CNC-Steuerung hinterlegte Technologie" says it correctly with the glossary word for control. |
| 20 | agie-wire-edm | `5cd49491` | term | disagree | Trim 1 is the first finishing cut after the main cut in wire EDM, which is "Nachschnitt 1". The glossary's "Trimmen" is the curve-trimming sense, and trim is declared in other_sense. |
| 21 | agie-wire-edm | `2a39f312` | term | disagree | Trim 2 is the second finishing cut in wire EDM, which is "Nachschnitt 2". The glossary's "Trimmen" is the curve-trimming sense, and trim is declared in other_sense. |
| 22 | agie-wire-edm | `ee148111` | term | disagree | Trim 3 is the third finishing cut in wire EDM, which is "Nachschnitt 3". The glossary's "Trimmen" is the curve-trimming sense, and trim is declared in other_sense. |
| 23 | agie-wire-edm | `e263c609` | term | disagree | "The main cut and four trims" is the wire EDM sequence of Hauptschnitt and Nachschnitte. "Trimmen" would wrongly mean cutting curves back to an intersection, and trim is declared in other_sense. |
| 24 | agie-wire-edm | `ae977f00` | consistency | disagree | The glossary row is "wire: use: Drahtelektrode; Draht", so "die Drahtelektrode" translates "the wire" and adds nothing. If another segment leaves the word out, that segment needs the correction, not this one. |
| 25 | agie-wire-edm | `2175b17b` | term | disagree | The approach here is the 3 mm move of the wire up to the part, and "Anfahrt" is correct German for it. The glossary has no row for approach: "Anfahrweg" is given for lead and "Eintauchen" for a tool entering material. |
| 26 | agie-wire-edm | `eec86cf4` | consistency | disagree | This segment already uses the glossary word "CNC-Steuerung" for control. Any deviation is in the other segment, so nothing changes here. |
| 27 | agie-wire-edm | `cc6d3d1f` | consistency | partly | Taken: "Schruppecke" is an unclear coinage, and "beim Schruppen" matches the wording already used for the offsets. Dropped: "entfernteste", because the source says "longest" and the value is a length added to two offsets. |
| 28 | agie-wire-edm | `c3a7830b` | consistency | disagree | "Trennung" is the direct translation of "separation". "Trennabschnitt", "Trennsegment" and "Trennschnitt" render the different English terms separation section, separation segment and section or separation cut, and all share the stem "Trenn-". |
| 29 | agie-wire-edm | `8f0ce782` | consistency | disagree | "Ein früheres Piece" is normal German and not an anglicism, and it matches "einen früheren Auftrag". Piece stays in English as the name of the Agie object, and "bearbeitetes" would add a meaning the source does not have. |
| 30 | agie-wire-edm | `51cacb10` | consistency | disagree | The source itself uses different terms: "separation section" is the 1 mm portion (Trennabschnitt) and "section cut" is the cut that severs it (Trennschnitt). Merging them would lose that distinction. |
| 31 | brother-hs70a-first-test | `0f2c382e` | consistency | disagree | The phrase "cut the wire and remove the slug" does not occur in this segment, in the English or in the German, so there is nothing to change here. The wording difference is settled in the segment of flag 3. |
| 32 | brother-hs70a-first-test | `e76696f3` | fluency | agree | "Lassen Sie ... aus" is colloquial and can also be read as "omit". The source says to keep them off, so "ausgeschaltet lassen" is right; "Schalten Sie ... aus" would mean switching them off now. |
| 33 | brother-hs70a-first-test | `c3bcd292` | consistency | agree | The same English instruction should read the same way on the page. "Abschneiden" and "entfernen" are also the closer words for "cut" and "remove", so this segment takes the wording the reviewer quotes from item 8. |
| 34 | brother-hs70a-first-test | `a0b489e4` | fluency | agree | "Jede" without a noun is hard to follow in a standalone sentence. "Each one" refers to the questions on the page, so "jede Frage" is correct and clear. |
| 35 | brother-hs70a-first-test | `d275be7f` | term | agree | The strokes here are the axis travels of the machine, for which "Verfahrwege" is the usual German term. "Hub" suggests a reciprocating or lifting stroke, and the reviewer reports "Verfahrwege" for the same values in item 13. |
| 36 | contour-whole-model | `dc95eb1f` | fluency | disagree | The possessive refers to the subject "Eine 2D Contour" (feminine), so the stem "ihr-" is correct, and the ending "-en" agrees with the masculine accusative "Schnitt". "Seinen Schnitt" would be wrong here. |
| 37 | contour-whole-model | `a06de4d1` | term | disagree | The glossary row round = "Rundung" means a convex fillet, which would be false for a chamfer. Here "round" means a chamfer that runs around a circular outline; "kreisförmige Fase" says that, while "runde Fase" could be read as a rounded edge. |
| 38 | contour-whole-model | `eb7c2f71` | fluency | partly | Taken: "im Schnitt" can be read as "on average", so it becomes "im Eingriff" (glossary: engagement = Eingriff), and "aufnehmen kann" becomes the idiomatic "aushält". Dropped: the added "im Werkstoff", which is redundant next to "im Eingriff". |
| 39 | contour-whole-model | `b9ea78c9` | term | disagree | The glossary row sweep = "Austragung; Pfadaustragung" is the CAD feature that moves a profile along a path to make a solid. Here "sweeps" are the areas the tool passes over around two outlines, so "Austragung" would be false and the other_sense declaration is right. |
| 40 | solidcraft-camcraft-mcp | `f99626a5` | fluency | disagree | "ihre" refers to the feminine noun "die gespeicherte Geometrie" in the same sentence, so the reference is clear and grammatical. "seine Schnitte" would wrongly point to CamCraft or to the part in the previous sentence. |
| 41 | solidcraft-camcraft-mcp | `0a307bad` | fluency | agree | "überbrücken" is transitive and cannot take "zu" this way. The sentence means that each CLI connects to its own app window. |
| 42 | solidcraft-camcraft-mcp | `85f15729` | fluency | agree | The glossary form "Durch alles" is capitalised as a label, but here it is running text in mid-sentence, so it must be lower case. The wording itself stays. |
| 43 | solidcraft-camcraft-mcp | `aaabf9fa` | fluency | agree | "save" here means the saved file, not the act of saving, and only a file has an extension. The possessive changes to "ihre" to match "Datei". |
| 44 | solidcraft-camcraft-mcp | `7cffae12` | fluency | agree | The current text is grammatical, but "das Lesen der genauen Datei im Fenster" misleads: it reads as an accurate file, or as reading inside the window. The source means granting read access to exactly this file, in the window. |
| 45 | solidcraft-camcraft-mcp | `d40cdfbd` | fluency | agree | The bare operation names after "Arbeitsgang" read as a broken sentence. "vom Typ" with quotation marks sets them off and keeps the glossary words. |
| 46 | solidcraft-camcraft-mcp | `a2b31a73` | fluency | disagree | "Die Platte mit Durchgangsbohrung" is correct German: a noun after "mit" that names a design feature normally takes no article (as in "Welle mit Passfeder"). The glossary word "Durchgangsbohrung" is used correctly. |
| 47 | solidcraft-camcraft-mcp | `7d7cf728` | consistency | disagree | "folgen" is the direct and correct rendering of "follow", and it is used consistently within this segment. By the flag's own quotes, [51] also uses "folgen"; "nachgeführte Auswahl" there is an attributive form of the same idea, and no glossary row for this page requires "nachführen". |
| 48 | solidcraft-camcraft-mcp | `a445a784` | term | disagree | "limit changes" here means changes to set limit values that can trigger an approval prompt; nothing in the segment points to machine travel limits. "Grenzwertänderungen" is right, "Grenzänderungen" would suggest changes to a border, and the glossary rows for this page have no entry for "limit". |
| 49 | start-options | `b86ad171` | consistency | disagree | This segment is only the column header "Environment variable" = "Umgebungsvariable", which is correct and contains no "default". The noun "Standard" as a column header and the adverb "standardmäßig" in prose are also both normal German, not an inconsistency. |
| 50 | start-options | `823425fd` | consistency | disagree | "Frist von fünf Sekunden" is a correct rendering of "five-second deadline", and the segment contains neither "default" nor "automatic". The default/standard wording the flag complains about is in other segments, and "automatisch" for "automatic" is correct there. |
| 51 | themes | `a0b252db` | fluency | agree | "namentlich ablehnen" is unidiomatic and can be read as "in particular". The English means that the refusal names the file, so the text now says that directly. |
| 52 | themes | `6186305c` | fluency | disagree | "Hof" is an established German word for a halo or ring around something ("Hof um den Mond", "Lichthof"), not only a yard. "Dunkler Hof unter einer gewählten Kante" is correct, and the glossary has no row for halo. |
| 53 | themes | `4166ef8c` | term | disagree | The glossary row "flutes" (Schneidenzahl) is the number of cutting edges. Here "flutes" is the physical fluted part of the tool in the 3D preview, so "Schneidenzahl" would be false and "Spannuten" is right; the other_sense declaration stays. |
| 54 | themes | `1d654797` | term | agree | The glossary row "boundary" gives "Begrenzung", and it fits here: these are the roles of boundary curves. "Begrenzungsrollen" is the regular compound and keeps the term consistent. |
| 55 | vendor-fixtures | `60099b34` | fluency | agree | "sind die, die die App zeigt" stacks three "die" and is hard to read. The new wording keeps the meaning, that the labels match the app. |
| 56 | vendor-fixtures | `0b89bdd9` | fluency | agree | With only commas, **Units** reads as one of three alternatives. A colon makes it the label and leaves **Millimeters** and **Inches** as its two choices; the labels stay English. |
| 57 | vendor-fixtures | `8cbfda86` | fluency | disagree | The quoted phrase "die ein Bauteil über ihre Vorkommen verschiebt" is not in this segment, and the English says nothing about occurrences. The flag belongs to another segment; this translation matches its source. |
| 58 | vendor-fixtures | `178561d1` | fluency | agree | "vor dem Fortfahren von oben" can be misread as "continuing from above". A subordinate clause ties "von oben" to the viewing. |
| 59 | vendor-fixtures | `178561d1` | consistency | agree | The page already renders "before going on" as "bevor Sie fortfahren" in the segment on STEP units. The correction from flag 4 uses the same wording. |
| 60 | vendor-fixtures | `dab73fd2` | fluency | partly | Taken: "Ein Modell eines Maschinenschraubstocks von einem Hersteller" is clumsy (though it has one genitive, not two), so it is tightened with the glossary word kept. Dropped: "ausgeliefert in PR #802, #788" correctly renders "shipped in", and "mitgeliefert" would mean bundled with something. |
| 61 | work-origin | `c7fade81` | term | disagree | The glossary row defines air as "tool moving at feed in empty space" (Luftschnitt; Leerschnitt), but here "in the air above the part" is the place where the program wrongly cuts. "in der Luft über dem Bauteil" says exactly that, and the segment already declares air in another sense. |
| 62 | work-origin | `029e556a` | fluency | disagree | "Die Worte" is the correct plural for connected wording and faithfully renders "The words", meaning the origin described in words. The flag itself notes that other segments of the page use the same word, so changing it only here would break the reference, and "Textzeile" adds a UI element the source does not name. |
| 63 | work-origin | `60da027b` | fluency | disagree | The clause is grammatical: "darauf warten, angewendet zu werden" is a correct infinitive construction and matches "waiting to be applied". The proposed "solange keine Eingeben auf ihre Anwendung warten" is itself ungrammatical, and the other proposal is only a matter of style. |


## Questions for a native reader

- Whether *Einstieg* (or *einfahren*) should become the glossary row for the wire entry; the check enforces *Eintauchen*, which is the tool plunge.
- Whether *Anfahrt* is the right word for the 3 mm approach move; the glossary has no row for approach.

## Meaning check after the merge (2026-12-22)

All 451 segments were read again against the English, for changed meaning only, by a Claude agent that had no part in
the passes above. 21 segments were corrected. The ones that touch an instruction:

- MCP page: a headless server does not show the approval window, and the reader must not assume that it does. *nehmen Sie das nicht an* could be read the other way round.
- MCP page: a stale *toolpath* (*Werkzeugbahn*) is a reason to stop; the page had the file path (*Pfad*).
- Agie: the program has no stop before the separation cut. *gibt keine Pause vor* could be read as "does not ask for one".

The corrected segments have `claude-opus-5-6 review fix` in `model`; `reviewed` stays `no`. The check now reports 3 glossary
violations. No longer reported: `456c9322` (entry), `8ba0b3ab` (entry). `data/glossary` is unchanged. This is not a native review.
