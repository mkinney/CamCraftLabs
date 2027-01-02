<!-- provenance: report of the full docs translation run (xlate-de-job); made by the driver, our own text. -->
# CamCraft docs in German: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/de`, started from the pilot memory `pilot/docs-i18n/memory/de`.
- Pages: `pilot/docs-full/de/user-guide` and `pilot/docs-full/de/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third read of the segments with a warning, a limit, a direction and the like, and a fourth read of the pages where it found a class A error: see "Read 3 and read 4".

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 1 / 3 (4) | 0 / 0 (0) | 0 / 1 |
| site/content | 4692 | 4692 | 0 | 67 / 120 (187) | 10 / 25 (35) | 18 / 167 |

## Read 3 and read 4

**Read 3.** A script listed each segment whose English holds a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3,611 of the 5,227 segments. Fresh Claude Opus readers read them beside the English in 45 parts of about 80, for changed meaning only. Each reader wrote the critical English words and their German words for each segment; a script checked that no segment was left out and that the German words are in the text. Each correction was then judged by the agent that ran the read, and the accepted ones went through `apply`. The readers were subagents of that agent, not separate `claude -p` runs. Parts 1 to 5 were read twice, and some of the second readers could see the first answers.

**Read 4.** The readers gave the same error (`Winkelfräser` for a chamfer mill) class A in two segments and class B in nine. Counted evenly, read 3 has 15 of class A, more than 10. So the selected segments of the five pages with a class A error (2D, 3D and multi-axis operations, first router part, SolidCraft-CamCraft MCP) got a fourth read by new readers, in the same way.

| Read | Part | Segments read | Reported: A / B | Applied: A / B | Rejected: A / B |
|---|---|---:|---|---|---|
| 3 | docs/user-guide | 318 | 1 / 15 | 1 / 14 | 0 / 1 |
| 3 | site/content | 3293 | 6 / 225 | 5 / 214 | 1 / 11 |
| 4 | docs/user-guide | 38 | 0 / 0 | 0 / 0 | 0 / 0 |
| 4 | site/content | 651 | 0 / 14 | 0 / 14 | 0 / 0 |

What was wrong, most frequent first:

- Setting and option names that the app shows in English stood only in German. They are now "English (German)".
- The clearance height was `Sicherheitsabstand`, a distance. It is now `Sicherheitshöhe`.
- The table of an A, B or C axis was `Maschinentisch`, which does not turn. It is now `Rundtisch` or `Drehtisch`.
- A chamfer mill was `Winkelfräser`, another tool. It is now `Fasenfräser`.
- Stock that is not cut yet was `Restmaterial`; the reach of a tool was `Auskraglänge` (stick-out), in four of the class A segments.

**The same errors in other segments.** A script then looked for these errors in all segments, also those that no reader had: 107 more were corrected after read 3 and 4 after read 4 (setting names, clearance height, one table, words in brackets that the English does not have).

**Rejected.** All 13 changed `Span-Nutlänge` to `Schneidenlänge` for "flute length". The glossary has `Span-Nutlänge` from two sources with the meaning of the English, so the text stays. Whether a German shop prefers `Schneidenlänge` for an end mill is a question for the native reader.

**Refused segments.** The first version of this report counted 10 segments as still refused. `status` finds none open, before and after these reads, and no segment is left in English.

**Open for the native reader and the glossary.**

- The glossary row "chamfer mill" gives `Winkelfräser` and says itself that the sense is only close. It was not changed here; the segments declare another sense.
- A rotary is `Rundachse`, `Drehachse`, `Rundtisch` or `Drehtisch`, and some operation names are German in one place and English in another. The meaning is right, the words are not uniform.
- The segments outside the selection had no third read.

## Glossary flags kept, with the reason

- `docs/user-guide` 8a137c394591fa81: "zero" is the angle value 0 degrees of the rotary axes A and B, not the reference point the program measures from; "Nullpunkt" would be wrong here. (other sense: zero)
- `site/content` 1733b26a2dabb47c: "finish" here is the surface finish as a machining topic, listed beside chips and rigidity, not the finishing pass; "Oberflächengüte" is correct and "Schlichten" would be wrong. (other sense: finish)
- `site/content` c481c411aa2dc11f: "facing" here is the milling recipe, listed with squaring and pockets while lathe work is a separate item; "Planfräsen" is correct and "Plandrehen" is the turning word. (other sense: facing)
- `site/content` f179920751f54150: Here 'sweep' is the continuous collision check of a move along its whole path, not the CAD feature that makes a solid from a profile; 'Austragung' would be wrong, and 'durchgehend über den gesamten Weg' says the right sense. (other sense: sweep)
- `site/content` dc0e2395e017ec8a: exit: here the hole itself opens into the air instead of ending on a floor; it is not the tool leaving the material, so Werkzeugaustritt would be wrong. (other sense: exit)
- `site/content` db06a443fae43de9: Wire EDM text: entry, exit and path are the lead-in and lead-out moves of the wire. Eintauchen is a plunge of a milling tool, and Werkzeugaustritt and Werkzeugbahn name a cutting tool; 'Ein- und Austrittswege des Drahts' is correct. (other sense: entry, exit, path)
- `site/content` 7e7fa6e7eeb4f75c: 'cut' is a verb here (the region that generate will cut), correctly translated as 'schneiden'; the glossary noun 'Schnitt' means one cutting action or the removed material. (other sense: cut)
- `site/content` 1fc876dddbe85cb4: 'turning rotary' is a rotary axis used for turning, read from the axes of the file; 'Rundachse' is right, 'Rundtisch'/'Drehtisch' would name a table. (other sense: rotary)
- `site/content` ca308e0f3f1de122: 'rotary axis' is the axis, in a list of what the file may not state; 'Rundachse' is right, a table word would narrow the rule. (other sense: rotary)
- `site/content` 0a44881de2e01792: 'rotary axis' is the axis, in a list of what the file may not have; 'Rundachse' is right, a table word would narrow the rule. (other sense: rotary)
- `site/content` b4e94f70b0ac68b0: 'Rotary axes' covers tilting heads as well as tables, and 'rotary operations' are named after the axis; 'Rundachse' is right, a table word would be wrong for a head. (other sense: rotary)
- `site/content` 6b347c80fb948c44: 'rotary letters and angles' are the axis letters (A, B, C) and axis angles; 'Rundachsen' is right, a table has no axis letter of its own. (other sense: rotary)
- `site/content` 59b94d04b638a0a0: 'posts through the FluidNC post' means 'by means of', not a through hole; 'X and Y cut at' and 'Z cuts at' are verbs ('schneiden'), not the noun 'Schnitt'. (other sense: through, cut)
- `site/content` 79efa7162a8a2d76: 'rotary axis' is the axis, in contrast to the linear axis; 'Rundachse' is right, a table word would be wrong. (other sense: rotary)
- `site/content` bba726ef51784455: 'rotary' is each rotary axis of a trunnion or a tilting head; 'Rundachse' covers both, while 'Rundtisch'/'Drehtisch' would be wrong for a head. (other sense: rotary)
- `site/content` c147ee6bc082a46a: "Rotary work" is any machining with rotary axes, in contrast to the three linear axes; Rundtisch/Drehtisch names only a table and would narrow the refusal, so "Bearbeitungen mit Drehachsen" is right. (other sense: rotary)
- `site/content` 15c4a1fabf3497d7: "Spoilboard allowance" is how deep the cut may go into the spoilboard, not material left on a surface; Aufmaß would state the opposite. (other sense: allowance)
- `site/content` 618cc4f02e62f483: "Through-cut allowance" is the extra depth below the sheet (18 mm + 0.3 mm = Z -18.3 mm), not material left for a later operation; Aufmaß would be wrong, Tiefenzugabe is right. (other sense: allowance)
- `site/content` c7a68b3e9a53cfbe: "C rotary axis" is the C axis of a machine posted with Fanuc Lathe, not a table; "Rundachse" is the correct term, and Rundtisch/Drehtisch would name a device that the English does not mention. (other sense: rotary)
- `site/content` 73971d885f41e660: "a rotary" is any rotary axis stated in the machine file, next to the spindle; "Rundachse" covers this, while Rundtisch/Drehtisch would narrow the refusal to a rotary table. (other sense: rotary)
- `site/content` ba7e7df2c5feb5e0: "cut faster" is a verb (to remove material), not the noun for one cut; "schneller zerspanen" says this. (other sense: cut)
- `site/content` 72c6a7f6068ca410: "starts true" means the drill starts on position and does not wander; "Rundlauf" is runout/concentricity and would be wrong. (other sense: true)
- `site/content` 80eaf9910edb5da8: "rotary axis" is the machine axis, correctly "Rundachse"; "Rundtisch" and "Drehtisch" name a table, which the English does not mention. (other sense: rotary)
- `site/content` 4e053c56da6ba8fa: "uncut stock" is material not yet cut that the shank runs into; "Restmaterial" is material left over after the planned cuts, the wrong sense here. (other sense: uncut stock)
- `site/content` 750270f01082e01b: "uncut stock" is material not yet cut that the drill enters; "Restmaterial" is material left over after the planned cuts, the wrong sense here. (other sense: uncut stock)
- `site/content` 504bbbfdccd0eda5: "Fasenfräser" is the correct German name of a chamfer mill; "Winkelfräser" is an angle milling cutter, a different tool (see the glossary note). (other sense: chamfer mill)
- `site/content` 409e9a76e01c273d: "rotary" here means any machine-declared rotary axis (A or B, table or head), so "Rundachse" is right; "Rundtisch"/"Drehtisch" names only a table and would narrow the statement. (other sense: rotary)
- `site/content` 5e73f6da4e9a7fba: "posted" and "can post" are verbs here (to output A and B words in the G-code), not the post-processor as a noun; "ausgegebenen" and "ausgeben" say this correctly. (other sense: post)
- `site/content` 958187b8965d91ad: rotary: the English means a rotary axis of the machine, which is 'Rundachse'; 'Rundtisch' and 'Drehtisch' name a table, and the axis can also be in a head, so they would narrow the meaning. (other sense: rotary)
- `site/content` 6ee6e0528e224b22: chamfer mill: 'Fasenfräser' is the exact German shop word for a chamfer mill; 'Winkelfräser' is an angle milling cutter (angled guides, dovetails), a different tool, and the glossary note itself calls the sense only close. (other sense: chamfer mill)
- `site/content` 59924df8fb4cc051: "cut" is a verb here ("could not cut adaptively"), correctly translated as "schneiden"; the glossary noun "Schnitt" means one cutting action. (other sense: cut)
- `site/content` da2ebc93968269fa: "the other required checks pass" is the verb 'to succeed' said of checks, not a trip of the tool; "bestanden sind" is right and Durchgang would be wrong. (other sense: pass)
- `site/content` cc942d8b7b79fb31: "are best cut in the same setup" is the verb 'to machine' said of features, not one cutting action or the material removed; "bearbeitet" is right and the noun Schnitt does not fit. (other sense: cut)
- `site/content` cd4b98e34fb0fc29: The table here is the rotary table that G0 A-90 turns (Rundtisch); Maschinentisch is the fixed or linear machine table and would be wrong. (other sense: table)
- `site/content` ee43b1ea1101a629: The table that stays at A0 is the rotary table of the A axis (Rundtisch); Maschinentisch has no A position. (other sense: table)
- `site/content` c4b3fc9acafd0a3b: The table that turns is the rotary table of the 4th axis (Rundtisch); Maschinentisch does not turn. (other sense: table)
- `site/content` e8ea866d679caef3: 'air' here is empty space where CamCraft sees no stock (Luft), not a tool move at feed in empty space (Luftschnitt/Leerschnitt); 'cuts through' is a verb (schneidet ... durch), not the noun Schnitt for one cutting action. (other sense: air, cut)
- `site/content` d2378b76ed4635b6: "Cut the outline" is the verb, an instruction to machine the contour; the glossary means the noun (one cutting action). "schneiden" is correct. (other sense: cut)
- `site/content` 596c2903ef5b1a9e: "The flat end cuts the pocket floor" is the verb, and "uncut stock" is an adjective for remaining material; the glossary means the noun. "schneidet" and "Restmaterial" are correct. (other sense: cut)
- `site/content` 0714c0f7f6d08f02: "Rotary operation" is an operation type that machines about a rotation axis, not the table device; "Rundtisch"/"Drehtisch" would wrongly limit it to a rotary table, and "Arbeitsgang mit Rundachse" is correct. (other sense: rotary)
- `site/content` 5eb146d731a2b8f9: Here orbit is the sideways orbiting of the sinker EDM electrode, which is Planetärbewegung in German; the glossary word Drehen only fits turning the camera view and would read as rotation or lathe turning. (other sense: orbit)
- `site/content` 5454d1d121c85f09: "rotary A and B" are axes in a list of axis travels; German is "Rundachse". "Rundtisch"/"Drehtisch" name a table, which is wrong here: an A or B axis can also sit in the head. (other sense: rotary)
- `site/content` f6cde87aa1a6539c: The English says "rotary axis"; German is "Rundachse". "Rundtisch"/"Drehtisch" name a table, which is wrong here: the text asks where the axis sits, and that can be the table or the head. (other sense: rotary)
- `site/content` 07948ac772ae7969: Here 'table' is the rotary table that carries the rotary axis (table, not head); Rundtisch is the correct term, Maschinentisch would name the plain fixed-orientation machine table. (other sense: table)
- `site/content` ec3672889f21c1fe: Here 'table' is the rotary table that turns the A axis; Rundtisch is the correct term, Maschinentisch would name the plain machine table and lose the rotary sense. (other sense: table)
- `site/content` b48b55de1862b40f: Here 'table' is the rotary table that turns the A axis; Rundtisch is the correct term, Maschinentisch would name the plain machine table and lose the rotary sense. (other sense: table)
- `site/content` d968e65b2412395a: 'rotary' is any rotary axis here, in a head or a table: the text adds 'for a table that turns the work' as a special case. Rundtisch/Drehtisch would limit it to tables; Drehachse is right. (other sense: rotary)
- `site/content` d1a9635b310bc524: 'rotary moves' are moves of a rotary axis (A/B/C), on a head or a table; Rundtisch/Drehtisch names only a table. Drehachsenbewegungen is right. (other sense: rotary)
- `site/content` b548ae6077af7f1d: 'rotary letter' is the address letter of a rotary axis (A, B, C), not a table; Drehachsenbuchstabe is right. (other sense: rotary)
- `site/content` 7738f2fb9e8c6eaf: 'that rotary's travel' is the angular range of any rotary axis, head or table; Rundtisch/Drehtisch would be too narrow, Drehachse is right. (other sense: rotary)
- `site/content` 8247571b84abeb5d: 'a lone rotary about X' is a single rotary axis about X, a statement about kinematics, not about a table; Drehachse is right. (other sense: rotary)
- `site/content` 4b181c4b8a913e65: 'tilted-tool path' is the branch of the check that handles tilted tools, not a toolpath; Werkzeugbahn would be wrong. (other sense: path)
- `site/content` 84852c1c36e7be81: 'Rotary angle' is the commanded angle of any rotary axis, head or table; Rundtisch/Drehtisch would be too narrow, Drehachse is right. (other sense: rotary)
- `site/content` b80d8b611b6182ae: 'Passes' occurs only as the name of the Passes tab in the app, which stays in English; the segment does not speak of a tool pass anywhere else. (other sense: pass)
- `site/content` 62d13a39f2f37367: 'rotary axes' are the machine axes (Rundachsen); Rundtisch/Drehtisch names only a table, and the text also covers machines that orient the tool with a head. (other sense: rotary)
- `site/content` da44a7415c2cc291: 'rotary' here is a rotary axis with a travel and an angle, in a table or a head (Rundachse); Rundtisch/Drehtisch would wrongly limit the check to tables. (other sense: rotary)
- `site/content` 2eb024012ef28356: 'finish surface' is the finished part surface that is protected from gouging, not the finishing pass; 'Fertigfläche' is right and 'Schlichten' would name the machining step. (other sense: finish)
- `site/content` f548c46639dcf723: 'rotary motion' is the motion of the rotary axes (A and C), not a rotary table; 'Rundtisch' or 'Drehtisch' would name the device, so 'Bewegungen der Drehachsen' stands. (other sense: rotary)
- `site/content` c93301a1e0d06c29: The tool is a chamfer mill for deburring edges, in German 'Fasenfräser'; 'Winkelfräser' is an angle milling cutter, a different tool, so the glossary word has the wrong technical sense. (other sense: chamfer mill)
- `site/content` 83a40d10c8769246: table: a 4th-axis table is a rotary table, correctly Rundtisch; Maschinentisch is the fixed or linear machine table and would be wrong here. (other sense: table)
- `site/content` 08c3e9acb9433899: cut: a verb here (a new operation cuts nothing), correctly schneidet; the glossary Schnitt is the noun for one cutting action. (other sense: cut)
- `site/content` 05786fb118244a8d: lead: the lead angle of the tool axis along the feed direction, paired with side tilt, correctly Voreilung; it is neither a lead-in move (Anfahrweg) nor a thread lead (Steigung). (other sense: lead)
- `site/content` 55782e71d240afb1: 'pass' occurs only in the tab name Passes, an app label that stays in English (and inside the token for the label Pass count); there is no running-text 'pass' to translate as Durchgang. (other sense: pass)
- `site/content` 6b186a4f7fef14d2: 'fits' is a verb here (every axis suits the model equally well), correctly 'passt zu'; Passung is the noun for the tolerance fit of mating parts and would be wrong. (other sense: fit)
- `site/content` 38d2d90d68e10b83: "contour" occurs only in the operation name "Rotary Contour" inside a quoted program message; names and printed messages stay in English. (other sense: contour)
- `site/content` 72d5fb61f51c4646: "through the work offset" is a preposition (the axis passes through the work zero), not a through hole or a cut through the part; "durch" is correct. (other sense: through)
- `site/content` aa683f299e2b6df4: plunge: already translated with the glossary verb eintauchen in its separated form (taucht ... ein), which the checker missed; table: a 4-axis table is a rotary table (Drehtisch), not the fixed machine table (Maschinentisch); air: the tool takes its pose in free space above the part, not an air cut  (other sense: table, air)
- `site/content` 975eab4b45b1c007: lead: An- und Abfahrweg already contains the glossary word Anfahrweg in elided form (An-[fahrweg] und Abfahrweg), which the checker missed; Steigung is the threading sense and would be wrong.
- `site/content` a995d19a5102be60: pass: occurs only in Passes, the name of an app tab, which stays in English; no tool pass is described with this word here. (other sense: pass)
- `site/content` 7b46686230faf148: "pass" occurs only in the field name "Max passes", an app label that stays in English; there is no other pass in the segment to translate as Durchgang. (other sense: pass)
- `site/content` 813fcc361470c5a0: "through" means during the half circle and end to end through the operation, not a through hole; "in the air" is where the leaned tool turns clear of the part, not an air cut at feed, so Luftschnitt/Leerschnitt would be wrong. (other sense: through, air)
- `site/content` e75477ffb53b3055: "cuts" is a verb here (the tool cuts along the flutes), correctly "schneidet"; the glossary row "Schnitt" is the noun for one cutting action. (other sense: cut)
- `site/content` 5fd1154a7d56a22e: "cut in shorter pieces" means the move is divided into shorter pieces, correctly "unterteilt"; no material is cut, so "Schnitt" would be wrong. (other sense: cut)
- `site/content` 9bcdafae32b08022: "Rotary dynamics" is the dynamics of the rotary axes (table or head) under the control; Rundtisch/Drehtisch would wrongly limit it to a table, so Drehachsendynamik is right. (other sense: rotary)
- `site/content` e5a8b2971b04e0b8: Bore is the name of a lathe operation here (internal turning with a boring bar), so Innenausdrehen is right; Aufbohren reads as enlarging a hole with a rotating tool and Bohrung is the hole itself. (other sense: bore)
- `site/content` 0b9543c84f9f98c5: "cut" is only a verb here (operations cut with a tool), correctly "schneiden/schneidet", not the noun "Schnitt"; "operation" occurs only inside the quoted program message, which stays in English. (other sense: cut, operation)
- `site/content` 9b112e2358d46e30: 'cuts' is a verb here (one operation machines one chain), not the noun for a single cut; 'bearbeitet' is correct. (other sense: cut)
- `site/content` 9d81b41f816ec6ed: 'cuts' is a verb here (Face cuts down in steps); 'schneidet' says exactly that, the noun 'Schnitt' does not fit. (other sense: cut)
- `site/content` 5606b84c06a796c6: 'Cut Z' is the name of an app field (shown as **Cut Z** elsewhere on the page) and stays in English like the other field labels. (other sense: cut)
- `site/content` 65648ca585cf5bbe: 'cuts' is a verb here (the option runs a finish sequence after the rough pass), not the noun for a single cut; 'führt ... aus' is correct. (other sense: cut)
- `site/content` fc91aa9885e8dd83: lead: already uses the glossary word Anfahrweg in the elided compound 'An- und Abfahrwege' (= Anfahrwege und Abfahrwege), which covers lead-in and lead-out; the checker missed the hyphenated form.
- `site/content` e1ea0bedaea71983: lead: already uses the glossary word Anfahrweg in the elided compounds 'An- und Abfahrwege' and 'An- oder Abfahrweg', which cover lead-in and lead-out; the checker missed the hyphenated form.
- `site/content` 43bf9d5678a96d1f: lead: already uses the glossary word Anfahrweg in the elided compound 'An- oder Abfahrweg' (= Anfahrweg oder Abfahrweg), which covers lead-in and lead-out; the checker missed the hyphenated form.
- `site/content` 41fca171d8c727fe: sweep: here it is the area the cutter passes over along an outline, not a solid made by moving a profile along a path; Austragung would be the wrong technical sense. (other sense: sweep)
- `site/content` a5883648d8468020: lead: the text already uses the glossary word Anfahrweg in the shortened pair 'An- und Abfahrwege' / 'An- oder Abfahrweg' (lead-in and lead-out), which the checker missed.
- `site/content` deb17648913c7090: contour: '2D Contour' is the name of the operation and stays in English; lead: the text already uses Anfahrweg in the shortened pair 'An- und Abfahrwegen', which the checker missed. (other sense: contour)
- `site/content` 0cabc366e99e122f: lead: the text already uses the glossary word Anfahrweg in the shortened pair 'An- und Abfahrwege' / 'An- und Abfahrwegen' (lead-in and lead-out), which the checker missed.
- `site/content` 67aba2644ed838b6: "solid" is an adjective here (the part has full material below the cut), rendered as "massiv"; the glossary noun Volumenkörper means a closed CAD volume body and would be wrong. (other sense: solid)
- `site/content` d04a94c7745146ca: pocket: only in the operation names 2D Pocket and 3D Pocket, which stay in English. plunge: already translated with the glossary verb eintauchen, split in the sentence (tauchen ... ein); the checker missed it. (other sense: pocket)
- `site/content` 59fc2fb4afc636c6: through: 'through MCP' means by way of MCP (über MCP), not a through hole. pass: 'a point that passes' means it passes the check (die Prüfung besteht), not a tool pass. (other sense: through, pass)
- `site/content` fd303bbe1cd13426: clearance: here it is the clearance height, a Z level that the microlift must not exceed, so Sicherheitshöhe is right; Sicherheitsabstand is a distance and would be the wrong technical sense after 'oberhalb'. (other sense: clearance)
- `site/content` 28291ef12c54f905: "is cut" is a passive verb (the area is machined), not the noun for one cutting action; "wird ... zerspant" is correct. (other sense: cut)
- `site/content` 1ffb98201c62b429: "cut" is a verb here (the rings cut a pass), not the noun "Schnitt"; "schneiden" is correct. (other sense: cut)
- `site/content` f1d4cef1b91cab83: "is cut" and "cuts" are verbs here, not the noun "Schnitt"; "wird ... zerspant" and "schneidet" are correct. (other sense: cut)
- `site/content` 5455083301c61d3e: "finishes with a lap" is the verb "ends with", not a finishing pass; "endet mit einem Umlauf" is correct, and "Schlichten" would claim a finishing cut that the English does not state. (other sense: finish)
- `site/content` 0141f505d1b4deea: flute here is the cutting length of the V-bit that must cover the depth of cut, not the groove; Schneidenlänge is the correct term, Nut/Spannut would name the chip groove or a slot. (other sense: flute)
- `site/content` ee5d71c7b6170a01: 'mm of flute' is the flute length (cutting length) on the cone compared with the maximum depth, not the groove; Schneidenlänge is the correct term, Nut/Spannut would be wrong. (other sense: flute)
- `site/content` b28e777358247b65: ID here means identifier (chain IDs, layer IDs), not inside diameter; Ketten-IDs and Layer-IDs are correct. (other sense: ID)
- `site/content` 385ae123edb933ef: "cuts one peck depth" and "cuts on" are verbs (the tap cuts); the glossary row is the noun (one cutting action). The verb "schneidet" / "schneidet weiter" is correct, and "Schnitt" would not fit. (other sense: cut)
- `site/content` 0b9fe0ce12b7bbc5: "air" here is the state of the space in the hole (no material there), not a tool move at feed in empty space; Luftschnitt/Leerschnitt would be wrong, and "leerer Raum (Luft)" says it correctly. (other sense: air)
- `site/content` 197b4188d5adbc2c: "cuts with" is a verb (schneidet), not the noun Schnitt; "operation" occurs only inside the message the program prints, which stays in English. (other sense: cut, operation)
- `site/content` 5b3fbdb4e9eb16f8: "a path that cuts one" is a verb (schneidet), not the noun Schnitt. (other sense: cut)
- `site/content` d84df1c2958ef399: "could not cut it" is a verb (schneiden), not the noun Schnitt. (other sense: cut)
- `site/content` 1ca927d470d08219: "nothing to cut" and "nothing left to cut" are verbs (schneiden) in printed messages, not the noun Schnitt. (other sense: cut)
- `site/content` a07c6788fb0fb4eb: "Retract Z" and "Clearance Z" are names of app fields and stay in English. (other sense: retract, clearance)
- `site/content` b30797e86b554c70: "3D Pocket" is the name of the CamCraft operation and stays in English; the segment does not speak of a pocket as a recess. (other sense: pocket)
- `site/content` 615710fcae0dfe08: 'closed shell' is a closed surface body without an open boundary, not the feature that hollows a solid; 'geschlossene Hülle' is the right term. (other sense: shell)
- `site/content` 937510b5b7d28aeb: 'cuts' is the verb here (the selection cuts only those edges), not the noun for one cutting action; 'schneidet' is right. (other sense: cut)
- `site/content` 91d1d52a52c3e7e6: "cut" is only a verb here ("before you cut", and "cuts" in a quoted program message that stays in English); the glossary means the noun Schnitt, and the verb "schneiden" is correct. (other sense: cut)
- `site/content` f84a38ce5e6514a0: 'cut' is a verb here (cannot cut different profiles), correctly 'schneiden'; the glossary noun 'Schnitt' means one cutting action. (other sense: cut)
- `site/content` c054d8ce4837a2a2: 'Cut' is part of the wire's product name 'Berco Cut', which stays unchanged. (other sense: cut)
- `site/content` b8b443d7da4f53ef: 'entry' is the place on the face where the wire lead meets the profile, 'Eintrittsstelle'; 'Eintauchen' is the plunge of a milling tool and is wrong for wire EDM. (other sense: entry)
- `site/content` 63e6136e2b3d5308: 'entry and exit points' are wire path points in air beside the stock, 'Eintritts- und Austrittspunkte'; 'Eintauchen' (plunging) and 'Werkzeugaustritt' (a tool leaving the material) are wrong for them. (other sense: entry, exit)
- `site/content` a300c85c3a6c75b4: "entry" is the point where the wire crosses into the profile through a straight side, not a tool plunging into material; "Eintauchen" would be wrong for wire EDM, "Einfahrstelle" is right. (other sense: entry)
- `site/content` 86e5a84d094fa366: "Passes" is the name of a tab in the app and stays in English; it is not one trip of the tool. (other sense: pass)
- `site/content` 2e31c30b8993c825: "orbit" is the sideways orbiting of the sinker electrode; "Drehen" fits only the camera view and here reads as rotating the electrode or turning, "Orbitalbewegung" is right. (other sense: orbit)
- `site/content` 11c4de87240bf35c: "orbit" is the orbiting of the sinker electrode (circular, vector, planetary); "Drehen" fits only the camera view and here reads as rotation or turning, "Orbitalbewegung" is right. (other sense: orbit)
- `site/content` 4ee216b655c191de: EDM orbit is the sideways orbiting of the electrode (Orbitalbewegung); 'Drehen' fits only turning the camera view and would read as rotation or turning. (other sense: orbit)
- `site/content` 8c1bcfaf3c25142a: The electrode orbits sideways without rotating; 'Drehen' is the camera-view word and would say that the electrode spins. (other sense: orbit)
- `site/content` 64a7b94fa091bed5: Orbit is the EDM electrode motion, not the view 'Drehen'; exit is the typed point where the orbit or side move ends (Austrittspunkt), not how a cutting tool leaves the material (Werkzeugaustritt). (other sense: orbit, exit)
- `site/content` d8f0d89b9bdb20b9: Radius of the EDM orbital motion; 'Drehen' would read as a turning radius or a view rotation. (other sense: orbit)
- `site/content` abf60c26970470a5: Circular, vector and planetary EDM orbits are Orbitalbewegungen of the electrode; a vector orbit does not turn at all, so 'Drehen' is wrong. (other sense: orbit)
- `site/content` 31e22f2917174dc3: Pattern, radius and move count belong to the EDM orbital motion; 'Drehen' is the camera-view word. (other sense: orbit)
- `site/content` 7e20ec005ee97d2d: XY orbit radius and vector orbit are the EDM orbital motion of the electrode; 'Drehen' would read as rotation or turning. (other sense: orbit)
- `site/content` d791476ba5ae901b: Orbiting a Sinker Burn enlarges the cavity by sideways electrode motion (Orbitalbewegung); 'Drehen' would say to rotate it. (other sense: orbit)
- `site/content` a92e49ea2cdc459b: The orbit here is the EDM orbital motion set on Passes, not turning the camera view ('Drehen'). (other sense: orbit)
- `site/content` 008a66b421a9421f: Allowance here is how far the wall may move (undersize less spark gap), a permitted offset, not material left for a later operation (Aufmaß). (other sense: allowance)
- `site/content` 9759e91e0a774326: The allowance left is the remaining permitted side move, not stock left on a surface; 'Aufmaß' would state a wrong fact. (other sense: allowance)
- `site/content` dacf657e614d26fb: The allowance refusals concern a side move larger than the permitted offset, not material left on a surface (Aufmaß). (other sense: allowance)
- `site/content` 942cb39533afe5ea: Orbit of the Sinker Burn is the EDM orbital motion of the electrode; 'Drehen' is the camera-view word. (other sense: orbit)
- `site/content` a83a02aa7015d275: The message is about an EDM orbit pattern of the machine (Orbitalbewegung), not turning the view or the part ('Drehen'). (other sense: orbit)
- `site/content` d8ed83a7cf58b24b: Maximum orbit radius is the limit of the EDM orbital motion; 'Drehen' would read as a turning radius. (other sense: orbit)
- `site/content` dc0bfc24658db555: The orbit radius is that of the EDM orbital motion; 'Drehen' would read as a turning radius. (other sense: orbit)
- `site/content` 71090c0ee681eb6f: Sinker orbit is the EDM orbital motion of the electrode; 'Drehen' is the camera-view word. (other sense: orbit)
- `site/content` fdaa1ccdb42d71f6: The side burn's allowance is the permitted side move of the wall (undersize less spark gap), not material left on a surface (Aufmaß). (other sense: allowance)
- `site/content` 38be9e9b51dd2b43: Here orbit is the sideways orbiting of the sinker EDM electrode; 'Drehen' fits only the camera view sense and would read as turning or rotating the electrode, so 'Orbitalbewegung' is the correct term. (other sense: orbit)
- `site/content` 9dd4d59dd0d7a341: "tab" here is a page tab of the app (Passes tab, Lead in / Lead out tab), correctly "Registerkarte"; "Steg" is the material bridge that holds a cut part and would be wrong. (other sense: tab)
- `site/content` 86f0aab75e92f173: "torch height control" is the closed-loop height regulation of the plasma torch (THC), not the CNC control unit; "Brennerhöhenregelung" is the correct German term and "CNC-Steuerung" would be wrong. (other sense: control)
- `site/content` f5eed098e6576b1d: The only 'cut' is the verb 'cuts with a ...' inside the quoted program message, which stays in English; the glossary word Schnitt is the noun for one cutting action. (other sense: cut)
- `site/content` 8a1e1a5851add092: 'cut' is only a verb here (threading cuts a thread, the groove it was asked to cut), correctly 'schneiden', not the noun Schnitt; 'fit' is the verb 'does not fit a pitch', correctly 'passt nicht zu', not a Passung between mating parts. (other sense: cut, fit)
- `site/content` 6363a8b3cc487e32: "An- und Abfahrwege" is the hyphen-shortened form of "Anfahrwege und Abfahrwege": the glossary word Anfahrweg is there, the checker missed it.
- `site/content` df6efd1aa95beb28: "An- und Abfahrwege" and "An- oder Abfahrweg" are hyphen-shortened forms that contain the glossary word Anfahrweg; the checker missed it.
- `site/content` d838af5baea7c3ef: "square WCS" here means a WCS aligned with the machine axes (an origin and an axis sign, no rotation), not a face or edge at 90 degrees; "senkrecht" would read as a vertical or perpendicular WCS, so "achsparallel ausgerichtet" is right. (other sense: square)
- `site/content` bd4f23ecdc3439e8: Orbit here is the sideways orbiting of the sinker EDM electrode, correctly 'Orbitalbewegung'; 'Drehen' fits only the camera view and would read as rotating the electrode or as turning. (other sense: orbit)
- `site/content` 1eb88f61b0429bd5: orbit is the sideways orbiting of the sinker electrode here (Planetärbewegung); the glossary word Drehen fits only turning the camera view and would read as rotation or turning. (other sense: orbit)
- `site/content` 4598e54ba2b21b15: orbit radius and orbit data belong to the orbiting of the EDM electrode (Planetärbewegung); the glossary word Drehen fits only the camera view and would read as rotation or turning. (other sense: orbit)
- `site/content` a03e42ddff053c11: orbit is the EDM electrode orbit here (Planetärbewegung), next to electrode size and condition; the glossary word Drehen fits only the camera view and would read as rotation or turning. (other sense: orbit)
- `site/content` 3bbdeefbcfb3ca27: "cuts into" is a verb (schneidet in), not the noun for one cutting action; "finish surface" is the finished surface of the part (Fertigfläche), not the finishing pass (Schlichten). (other sense: cut, finish)
- `site/content` 96851b95f1cc5800: Facing the stock down to clear a milling clearance plane is face milling (Planfräsen); the glossary word Plandrehen is facing on a lathe and would be the wrong process here. (other sense: facing)
- `site/content` 4761a791a45ae56a: 'rotary' is an adjective here for a kind of machining (work with a rotary axis), not the table as a device; 'Rundtisch'/'Drehtisch' would wrongly limit the refusal to table setups, while 'Bearbeitung mit Rundachse' covers every rotary axis. (other sense: rotary)
- `site/content` 5b018240e360648e: 'square to the setup' means aligned with the setup axes; 'senkrecht' would read as standing upright or perpendicular to the setup, so 'rechtwinklig zu den Achsen ausgerichtet' stands. (other sense: square)
- `site/content` 911364b45dc1a643: 'Rotary axes' are the machine axes (Rundachsen); 'Rundtisch'/'Drehtisch' names only a rotary table, which is the wrong technical sense here. (other sense: rotary)
- `site/content` e46baf2ce6b85c7e: 'rotary travels' are the travel ranges of the rotary axes (Rundachsen), not of a rotary table; 'Rundtisch'/'Drehtisch' would narrow the meaning. (other sense: rotary)
- `site/content` f6ec5c8b6d1d9737: 'rotary axis' is the axis with its direction vector (Rundachse), not a table; 'Rundtisch'/'Drehtisch' is the wrong technical sense here. (other sense: rotary)
- `site/content` 86d80ab4af3c3068: "declared finish" means the declared chamfers, deburrs and marks of the setup, not a finishing pass; "Schlichten" would name the wrong operation, and "Endbearbeitung (Fase, Entgratung oder Markierung)" gives the right sense. (other sense: finish)
- `site/content` 2448520df567962d: "cuts nothing" is the verb, correctly "schneidet nichts"; the glossary row means the noun (one cutting action, "Schnitt"). (other sense: cut)
- `site/content` 9abf686be04563b5: "stock" occurs only in the app label "Set stock and WCS now" and as the name of the Stock page; both stay in English. (other sense: stock)
- `site/content` 3eaf69c2e11aa0cd: Here the stick-out is added to the gauge length, so it is the holder length from the spindle gauge line; Werkzeuglänge is the whole tool length, which already includes the stick-out, and would count it twice. (other sense: gauge length)
- `site/content` 063b7502208ffed3: Gauge length here runs from the spindle gauge line to the holder nose, so it is a holder dimension without the tool projection; 'Werkzeuglänge' (measured tool length to the tip) would be wrong. (other sense: gauge length)
- `site/content` e2cab3264858dbbf: Gauge length is a property of the library holder (gauge line to holder nose), listed separately from the projection; 'Werkzeuglänge' would name the length to the tool tip. (other sense: gauge length)
- `site/content` 92ad4e6f58724899: 'Solid tool' means a one-piece cutting tool without inserts, not a closed volume body; 'Volumenkörper' would be wrong. (other sense: solid)
- `site/content` a704308877e07fe0: Gauge length is a field of the user holder form (gauge line to holder nose), not the measured tool length; 'Werkzeuglänge' would be wrong. (other sense: gauge length)
- `site/content` edc6084822f90412: 'Clamps' is a verb here: the holder grips the tool shank ('spannt'); no work clamp (Spannpratze, Spanneisen) is meant. (other sense: clamp)
- `site/content` 090f2e6b6c565f4c: This is the gauge length of the holder component alone, not the measured length of the whole tool; 'Werkzeuglänge' would name the wrong dimension, 'Bezugslänge des Werkzeughalters' is right. (other sense: gauge length)
- `site/content` cb56936ecb42a1f2: 'round' is an adjective here (a circular bore), correctly 'mit runder Bohrung'; 'Rundung' is a convex fillet on an edge and would be wrong. (other sense: round)
- `site/content` b5a391a3d6e9a848: 'round' is an adjective here (a circular bore), correctly 'in einer runden Bohrung'; 'Rundung' is a convex fillet on an edge and would be wrong. (other sense: round)
- `site/content` 44e732d11c331458: 'mesh' occurs only in the app group label **Mesh body** and in the printed message "mesh body not set:"; both must stay in English, so there is no 'mesh' in the prose to translate. (other sense: mesh)
- `site/content` 91d701a2e5ab766d: allowance here is the extra cutting depth past the sheet into the spoilboard, not material left on a surface; Aufmaß would say the opposite, Tiefenzugabe is right. (other sense: allowance)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 964 uses, 783 ok, 178 other sense, 3 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 13174 uses, 11087 ok, 2073 other sense, 14 violations.

## Time and tokens (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 94 | 404 | 3363241 | 3516422 | 1208540 | 25.89 | 108 |
| glossary | 70 | 282 | 384045 | 919768 | 48438 | 4.23 | 10 |
| read1 | 94 | 376 | 2236641 | 2812116 | 185503 | 22.17 | 26 |
| read2 | 94 | 376 | 2133125 | 2789419 | 112236 | 19.87 | 20 |
| retry | 7 | 28 | 56065 | 111100 | 6929 | 0.30 | 1 |

Wall time: 2026-12-23 08:36 PST to 2026-12-23 09:43 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 203 segments | 0 / 14 / 3 / 3 |
| 3, 42 safety paragraphs | 0 / 2 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: Z stop read as any stop (Anschlag); now Endanschlag, the end of travel of the Z axis.
- `a2b06200`: "Deeper than the flute" could be read as the depth of the groove; now compared with the flute length.
- `c2c8f0eb`: "A drill is cut with its point cone" said that the drill itself gets cut; now the drill makes the cut.
- `9bd50fdf`: "Rotary axis" was narrowed to a rotary table axis; a head axis counts too. Now Rundachse.
- `fa5dcdbb`: The refused tangential lead was only the lead-in; the lead-out was lost. Now both.
- `c1756c39`: "Pass lead" and "tangential lead" were only the lead-in; the lead-out was lost. Now both.
- `413ecf4c`: Mill-turn tilt refusal lost "by name"; "plunges under it" lost that the tool goes down below the pose to the part.
- `8cc602e6`: "The heights stay the radial part" was word for word and unclear; now the heights still give only the radial distance.
- `438c8717`: "Pass lead" was only the lead-in; the lead-out was lost. Now both.
- `23b285a1`: "Part turned about Y" and "turn the part about X" read as re-orienting the part; now the part rotates about the axis.
- `aabcdda6`: Tangential lead was only the lead-in; the gloss also lost that the stock is what the levels above left.
- `2aa76d08`: "Held with its distance" was word for word and unclear; now the post is blocked and the message gives the distance.
- `8c4f01fb`: "Its seat side" pointed to the vise, as if the vise was faced; now the seat side of the stock.
- `cf1c7fee`: "Its floor" pointed to the floor of the stock; now the floor of the vise.
- `03dc75ef`: "Rotary operation" was narrowed to one with a rotary table (Rundtisch); a head axis or spindle C counts too. Now any rotary axis.
- `8cc602e6`: "The machine's rotary" was narrowed to a rotary table axis (Rundtischachse); now any rotary axis of the machine.
- `5fe489ae`: 'field engine' is the height-field simulation.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 975 uses, 785 ok, 179 other sense, 11 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 13736 uses, 11535 ok, 2092 other sense, 109 violations.
- Violations in the segments of this run: 0.

Open for a native reader: The link text "First run" differs between pages; both come from the older translation.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `6c595ab1`: "round" (needs Rundung): "The round corners" is the adjectival sense; the page already says "runde Ebene" and "Ecken mit R2", and Rundung is the noun of a fillet. Kept: "Die runden Ecken".

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/de.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 809aaedb: "aus geraden Wände" -> "aus geraden Wänden" (dative plural).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 985 uses, 792 ok, 181 declared another sense, 12 violations.

This is not a native review. Tokens and time were not recorded.
