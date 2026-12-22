<!-- provenance: record of the French final pass of the user-guide pilot (CamCraftLabs#923); our own text. -->
# French pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every fr page carries the banner and the notice that no native speaker has read it. The glossary rows of fr come from the book, termbase and catalogue passes of #593/#756, not from a review of this pilot.

## Passes

1. **Draft:** Claude Sonnet 5.5 answered the job files of tools/docs-i18n for CamCraft `docs/user-guide` at
   `15430b2b83` (CamCraftLabs#773); the pages are built at the pilot's commit `1a74f4d42a`. `apply` checked and
   stored the answers.
2. **Meaning review:** the local open model (Qwen4, `qwen4-35b-a3b-nibbler`, the local model of the machine that did
   the work) read every segment against the English (numbers, lost or added facts, untranslated text), 2026-12-21,
   page by page in batches.
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency, keep-English
   terms). Passes 2 and 3 gave 40 flags on 37 segments.
4. **Final pass (Claude Opus 5.5):** each flag agreed, disagreed or partly, with a reason (table below); the agreed
   and partly-agreed corrections went through the tool: the segment was opened again (its memory line deleted), the
   corrected text was an answer to `plan`/`apply` with the same token, link and number checks as a draft, and `model`
   of such a segment is `claude-sonnet-5-5, claude-opus-5-5 final pass`; `reviewed` stays `no`. 17 segments were
   corrected.

The review model is not a native speaker. Some of its batches collapsed into a placeholder answer; those batches were
asked again with a stricter prompt (fr start-options batch 1 was confirmed clean by a third review; the first answer for fr themes was truncated and one of its flags, naming a real segment, is recovered and marked as such). Flags that name a segment the model could not check were dropped
before the final pass.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as de, fr and ro). All their segments are in the
memory, so nothing is translated for that commit alone.

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 40 flags | 13 agreed, 4 partly, 23 disagreed |
| Changed code, link, number or structure; page errors | 0 | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 7 | **7** |

All seven violations stand, explained below: three *air* (the glossary row is an air-cutting pass, the pages mean the place), two *exit* (the glossary word is the noun; the text has the verb) and two *WCS* (the name of the app page). Most disagreements are where the review model applied a glossary word of another sense (pass, compensation, cycle, drill, path, control) or asked for a translation of an app label that has no French catalogue.

### The 7 remaining violations

| Term | Segment | Why it stands |
|---|---|---|
| `air` (3) | `dd74d35f`, `2175b17b`, `c7fade81` | the glossary row is "tool moving at feed in empty space" (*passe à vide*), an air-cutting pass; the pages say the wire moves *dans l'air* (in the air), a place, not a pass; *passe à vide* would change the meaning |
| `exit` (2) | `e0f66aec`, `4b9a4878` | the glossary word *sortie* is the noun for how the tool leaves the material; here "exit" is the verb of a command-line option ("Print the help text and exit"), and *quitte* is right; the Romanian final pass decided the same segment the same way (#883) |
| `WCS` (2) | `ad0fb9ef`, `bb36ee7d` | "page WCS" is the name of the app page, kept as the app shows it; the enforced expansion *système de coordonnées de travail* is given on the work-origin page, where WCS is first explained |

All of them are proposed, not applied, in [fr-glossary-proposals.md](fr-glossary-proposals.md).

## Terms the final pass set or confirmed

| Term | The word in the pages | Source |
|---|---|---|
| dowel | *des goujons* (plural, as the attribute of the diamonds) keeps the glossary word | ROUTLEDGE-FTD-1994 p. 1613 (`fr-books.tsv`); FR-BARBEY-1979 p. 22 for *goupille* |
| wire EDM | the added apposition "post d'électro-érosion à fil" was dropped: the English only names the post | DPE-I1-2015 p. 31 (`fr-books.tsv`) keeps the row for the running text; two segments corrected |

## The 40 flags

Verdicts of the final pass; "reason" is its line. The agreed and partly-agreed ones are stored in the memory
(17 segments corrected; the disagreed ones keep the draft text).

| # | page | segment | kind | verdict | reason |
|---:|---|---|---|---|---|
| 1 | agie-wire-edm | `d9720c00` | untranslated | disagree | The glossary row for "pass" says to use "passe", and its French plural is "Passes", so the header is correctly translated and only happens to be spelled like the English. The flag itself also concludes there is no clear error. |
| 2 | agie-wire-edm | `c578256a` | added | agree | The English only names the post; "le post d'électro-érosion à fil" is an added gloss. "Wire EDM" occurs here only inside the bold app label, which stays English in fr, so the glossary row (électro-érosion à fil) does not have to appear in the running text and the term is declared in other_sense. |
| 3 | agie-wire-edm | `51cacb10` | added | disagree | The glossary row "compensation: control-side adjustment for tool radius or length; use: compensation du rayon de l'outil; compensation de fraise" requires this expansion, so it is the prescribed term and not an added detail. It is also true here: the wire is the tool, and the check is on which side of the contour its radius is compensated (outside a punch, inside a die opening). |
| 4 | brother-hs70a-first-test | `cae5baa7` | added | agree | The English only gives the post's display name "Brother HS Wire EDM"; the apposition "post d'électro-érosion à fil" is not in the source and repeats "Le post". "Wire EDM" occurs here only inside a product label that stays English, so the glossary row (électro-érosion à fil) does not apply and the term is declared in another sense. |
| 5 | solidcraft-camcraft-mcp | `ff47272f` | added | disagree | Glossary row 'drill: use: foret' covers both the tool and the operation, and 'operation: use: opération', so 'opération de perçage au foret' is the natural French for 'drill operation' with the glossary word enforced. A drill operation is by definition done with a drill, so 'au foret' adds no false or new information. |
| 6 | solidcraft-camcraft-mcp | `fe7ba3a7` | lost | disagree | In this segment "path" is the toolpath of an operation (glossary row: path = trajectoire), and a stale path is a toolpath that is out of date and must be regenerated, not a file path. "Une trajectoire périmée" renders the condition correctly, and nothing is missing from the list. |
| 7 | themes | `1d654797` | added | agree | The source quotes only the literal app message "unknown token", which stays English on screen because fr has no catalogue. The gloss "(jeton inconnu)" is not in the source and could be read as part of the message, so it is removed. |
| 8 | themes | `5fa2a4d0` | lost | disagree | Nothing is lost: "Écart" renders "Gap", "sous" renders "below" and "la ligne de légende" renders "the caption row". The flag's own note also concludes there is no clear loss. |
| 9 | vendor-fixtures | `2aa8b26b` | added | disagree | The label **Use as fixture** stays English in fr because there is no app catalogue, and "pour en faire un montage" only gives its meaning in French, using the glossary word (fixture: montage). It adds no new fact or step, and without it a French reader would not see what the command does. |
| 10 | agie-wire-edm | `869a79f6` | consistency | agree | "Select a die opening" is a section heading of this page, not an app label, so the cross-reference must match the translated heading "Sélectionner une ouverture de matrice". Only this segment is corrected here; the other two references belong to other segments. |
| 11 | agie-wire-edm | `ae977f00` | term | disagree | Neither the English source nor the French of this segment mentions explicit skims or "passes de finition explicites", so there is nothing to correct here. The segment translates its source faithfully. |
| 12 | agie-wire-edm | `83a8dd30` | fluency | disagree | The sentence describes the straight path from the threading hole to the entry point X−12.5 Y0, and "rejoindre un point" means to reach it, which is correct. "S'approche de" would suggest that the hole moves or that the path stops short of the point. |
| 13 | agie-wire-edm | `5224f877` | consistency | partly | Taken: "centres d'extrémité" is vague. Dropped: "faces d'extrémité", because the caps of an R10 racetrack are its semicircular ends, not the flat end faces of the solid, so the proposed wording would be false. |
| 14 | brother-hs70a-first-test | `b2e1eda3` | term | agree | The 0.04 mm gap is the spark gap between wire and workpiece (0.25/2 + 0.04 = 0.165 mm). « jeu » reads as a mechanical clearance, and the flag reports « distance d'étincelage » as the term used elsewhere on the page. |
| 15 | brother-hs70a-first-test | `0f2c382e` | term | disagree | The glossary row covers a built-in control routine such as a drilling cycle (« cycle automatique; cycle fixe »). Here « cycle start » means starting the program on the control, so « départ du cycle » is correct, « cycle automatique » would say something false, and the segment already declares « cycle » in another sense. |
| 16 | contour-whole-model | `22e7eae5` | fluency | partly | The phrase is ambiguous: 'jusqu'au dessus du brut' reads like 'above the stock', so I took 'jusqu'au sommet du brut'. I dropped the spelling claim, because 'le dessus' is a valid noun and 'jusqu'au-dessus' would give the wrong meaning. |
| 17 | contour-whole-model | `1d71fdaf` | fluency | agree | The trailing 'seulement' copies the English word order; 'ne ... que' is the natural French restriction and keeps the meaning. |
| 18 | contour-whole-model | `a06de4d1` | term | disagree | Here 'round' is the adjective 'circular' (a chamfer around a round shape), which the glossary row itself lists as a separate sense and the segment declares as other_sense. 'Arrondi' is a convex fillet, so 'chanfrein arrondi' would say something false. |
| 19 | contour-whole-model | `a06de4d1` | fluency | agree | 'Band' (depth band) and 'strip' (thin leftover material) are different things, and 'La dernière bande coupe sa bande' confuses them. I used 'bande de profondeur' for band and 'mince bande' for strip, as in the segment of flag 2. |
| 20 | contour-whole-model | `b9ea78c9` | fluency | disagree | The partitive is correct French and gives the right meaning: some stock is left uncut near (x, y), as the explanation after the colon says. 'Le brut reste près de' would suggest that the whole raw block stays near that point. |
| 21 | contour-whole-model | `5afdb394` | fluency | agree | 'En le nommant à la place' is a word-for-word copy and has no clear referent. The meaning is that the contour stops there and names the place, instead of giving the 'levels below skipped' note. |
| 22 | solidcraft-camcraft-mcp | `f99626a5` | fluency | agree | "le" elides before the vowel of "AI", so "l'AI Chat intégré" is correct. The label itself stays English. |
| 23 | solidcraft-camcraft-mcp | `85f15729` | fluency | disagree | "Fonction" is an established French CAD word for a modelling feature (for example in the French SolidWorks interface), and the page uses it consistently. The glossary rows given here have no entry for "feature" that requires another word. |
| 24 | solidcraft-camcraft-mcp | `f92855f8` | fluency | partly | Taken: "refuse en le nommant un corps" is a clumsy calque and hard to read. Dropped: the proposed "refuse par son nom" is also a calque; the meaning is that the refusal message names the item. |
| 25 | solidcraft-camcraft-mcp | `ffa187ea` | fluency | partly | Dropped: the assembly is the actor in the English ("the assembly moves, turns or repeats a part"), so that clause is correct and the proposed rewrite changes the meaning. Taken: the sentence is hard to read because of the calque "en le nommant", corrected here as in flag 3. |
| 26 | solidcraft-camcraft-mcp | `fe7ba3a7` | consistency | disagree | These are two different things: here "gate" is the program-level verification result, which passes or fails ("contrôle échoué"), while "verrou" is used for the approval gate that blocks a call until a person confirms it. One French word for both would blur the distinction. |
| 27 | solidcraft-camcraft-mcp | `fe7ba3a7` | fluency | disagree | The segment is about generation notes and `verify` findings, so a "stale path" is a toolpath that is out of date and must be regenerated, not a file path. The glossary row "path: the toolpath of an operation; use: trajectoire" applies. |
| 28 | solidcraft-camcraft-mcp | `849f6610` | fluency | disagree | "Annulation" is the normal French noun for the undo function; "Annuler" is the command label. The heading is a list of nouns, so the noun is right and an infinitive would break the parallel. |
| 29 | solidcraft-camcraft-mcp | `a445a784` | term | disagree | "Approval controls" here are safeguards that require confirmation, not UI widgets or the CNC control, so the glossary row "control: commande; commande numérique" does not fit. "Commandes d'approbation" would read as commands that approve, which is misleading in a safety text. |
| 30 | start-options | `1c97de78` | consistency | disagree | The flag quotes « Essayez d'abord ce système graphique », which is not in this segment. This segment is only the placeholder description "part of an adapter name", and « partie d'un nom d'adaptateur » renders it correctly, with part in the declared other sense. |
| 31 | start-options | `823425fd` | fluency | agree | In « clients de lien d'interface authentifiés » it is unclear what is authenticated, and « en direct » is a calque of "live", which here means connected and active. The glossary word « lien » is kept, and « interface » stays as in the rest of the segment. |
| 32 | start-options | `4169a560` | term | disagree | The glossary row "table" = « table ; table de la machine » is for the machine table the work is mounted on. A table of options in a source file is « tableau » in French, « table » would be wrong here, and the segment already declares the other sense. |
| 33 | themes | `858f28d1` | term | disagree | The note is about a "Control hint" segment, but this segment is "Glyph of a nav button that is off", which contains neither "control" nor "pilotage". "Glyphe d'un bouton de navigation désactivé" is a correct translation. |
| 34 | themes | `bc1d861d` | term | disagree | The note is about "a library thumbnail", but this segment mentions neither a library nor a thumbnail. The translation follows the glossary rows it does use (holder: porte-outil; tool: outil), and "tableau d'outils" would add something the source does not say. |
| 35 | themes | `ec6f8f22` | fluency | agree | The source means the diamond markers of the plate's several dowels, so the singular "de goujon" reads wrongly; the plural "des goujons" is natural and keeps the glossary word (dowel: goujon). |
| 36 | vendor-fixtures | `06da20ae` | term | agree | A vise or fixture jaw is "mors" in French workholding usage; "bec" means a beak, nozzle or tool nose and is wrong here. "Mors" is masculine, so "un mors fixe" needs no other change. |
| 37 | work-origin | `c7fade81` | term | disagree | The glossary row for air is "tool moving at feed in empty space; passe à vide", but here "in the air above the part" names the wrong place where the program cuts because the zero is off. "Dans l'air au-dessus de la pièce" is correct; "en passe à vide" would suggest a normal type of pass and lose the location, so the segment declares air in another sense. |
| 38 | work-origin | `d57619ef` | fluency | disagree | The sentence is grammatical: French allows the subject to follow the verb after a fronted "où", as in "où il dit que se trouve l'origine". "Où CamCraft situe l'origine" is only a style alternative, and it could be read as CamCraft placing the origin rather than reporting it. |
| 39 | work-origin | `13764040` | fluency | disagree | "Reprise" is the usual French machining word for re-clamping a part for another operation ("reprise de pièce", "usinage en reprise"), and "(retournée ou tournée)" makes the sense clear. "Re-serrée" would only mean tightened again. |
| 40 | work-origin | `03bd26b9` | fluency | agree | "L'origine du monde" is a word-for-word calque that reads as "the origin of the world" in French. The world origin in CAD is the origin of the global coordinate system, "l'origine du repère global"; "origine" stays as the glossary word. |


## Questions for a native reader

- The English "stale path" is ambiguous (a toolpath that is out of date, not a file path); the page reads it as the toolpath. A native reader may want the English source clearer.
- *des goujons* for the dowel diamonds: confirm the plural attribute with a native reader.

## Meaning check after the merge (2026-12-22)

All 451 segments were read again against the English, for changed meaning only, by a Claude agent that had no part in
the passes above. 27 segments were corrected. The ones that touch an instruction:

- MCP page: allow the read of that one file only; the page had "the exact reading of the file".
- Agie: the threading hole is in the opening, at least 3 mm from the wall; the page put it inside the wall.
- Agie: a straight side or face is *rectiligne* or *plane*. In the singular, *droit* reads as the right-hand side.

The corrected segments have `claude-opus-5-6 review fix` in `model`; `reviewed` stays `no`. The check now reports 6 glossary
violations. No longer reported: `dd74d35f` (air). `data/glossary` is unchanged. This is not a native review.
