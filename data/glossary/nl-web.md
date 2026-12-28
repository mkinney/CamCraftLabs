<!-- provenance: result of the web check of the doubtful Dutch words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Dutch

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/nl.md](questions/nl.md).

| Terms looked up | 221 |
|---|---|
| have a word from two publishers (`high`) | 16 |
| from one publisher (`medium`) | 47 |
| only a translated page, a near sense or a weak page (`low`) | 73 |
| nothing found | 85 |
| pages and documents cited | 58 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 1 | tool | snijgereedschap | MARKOV-1984 p. 327 | high | the native reader's word |
| 11 | finish | eindbewerking | MARKOV-1984 p. 126 | high | the native reader's word |
| 56 | rough | grove verwerking | MARKOV-1984 p. 282 | high | the native reader's word |
| 74 | finishing | eindbewerking | MARKOV-1984 p. 126 | high | the native reader's word |
| 74 | finishing | afwerking | IATE 1598113 | high | the native reader's word |
| 94 | cut | snede | MARKOV-1984 p. 83 | high | the native reader's word |
| 125 | roughing | grove verwerking | MARKOV-1984 p. 282 | high | the native reader's word |
| 125 | roughing | afruwen | IATE 1627077 | medium | the native reader's word |

Both readers think that these words are wrong too, but the rows stay as they are:

- feed, *toevoer*: no other word with two publishers
- index, *indextafel*: no other word with two publishers
- air, *lege snede*: no other word with two publishers
- holder, *beitelhouder*: no other word with two publishers
- trunnion, *tap*: no other word with two publishers
- vise, *bankschroef*: no other word with two publishers
- peck, *universeel-diepboren*: no other word with two publishers
- counterbore, *verzinkboor*: no other word with two publishers
- counterbore, *vlakverzinkboor*: no other word with two publishers

Every new word is in `nl-web.tsv`.

## The hints of the second model

63 hints: 16 right, 29 partly right, 2 wrong, 16 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Open*: no usable page. The verdict is that of the second reader.
In the last column "I" is the first reader, who may name a page that was dropped later (see the notes).

### Wrong

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| dwell | stilstandtijd | stilstandtijd (low), verblijftijd (low) | Heidenhain uses stilstandtijd for the programmed pause G4 and for dwell at the bottom of a hole; Siemens has verblijftijd. **Second reader:** Agreed: TNC7 p. 758, cycle 9 with G4, and many boring cycles. The same manual lists that cycle as Wachttijd on p. 99. |
| trochoidal | wervelfrezen | trochoïdaal (low), wervelfrezen (low) | Heidenhain uses wervelfrezen throughout its current manual for exactly this strategy; Sandvik has trochoïdaal, so both are in use. **Second reader:** Agreed: TNC7 pp. 71 and 359. The evidence is one maker's translated manual. |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| setup | OPSTELLING | opspanning (high) | TU Delft and Kenteq both use in één opspanning in exactly this sense, but opstelling itself was not met, so its other sense is not shown. **Second reader:** Same verdict, but opstelling is on a cited page: the Sandvik parting-off page has headings Conventionele opstelling and Opstelling voor afsteken met de Y-as, for the tool arrangement. |
| sheet | plaatijzer | plaatmateriaal (medium) | Kenteq and Hubs use plaatmateriaal for sheet stock, but plaatijzer itself was not met on any page. |
| jaw | klem | klauw (low) | The ProductAdviseurs article calls the whole vise a machineklem and the jaws spanbekken. **Second reader:** The article used as proof should be dropped. Kenteq shows that machineklem is the whole vise and klauw the chuck jaw, but klem alone was not met. |
| home | initiële positie,"thuis" | machinereferentiepunt (low), referentiepunt (low) | Siemens calls the position after switching on referentiepunt and Heidenhain has machinereferentiepunt, but the bad phrase itself was not met. |
| chip | spaander | spaan (high) | Sandvik uses spaan and spanen for metal chips throughout, but spaander itself was not met. |
| gauge | ijkmaat | kaliber (medium) | The Kenteq book defines kaliber as the fixed size check, but ijkmaat itself was not met. |
| allowance | toegave | nabewerkingsovermaat (low), toegift (low), werktoeslag (low) | Kenteq has toegiftsnijden, Sandvik toegift and Heidenhain nabewerkingsovermaat; the form toegave was not met. |
| cavity | indruk | vormholte (high), matrijsholte (medium) | TU Delft and Mikroniek both use vormholte for the mould cavity, but indruk itself was not met. |
| surface | oppervlakte | oppervlak (low) | The ID.nl article uses oppervlak for the surface of a 3D model, but no page setting it against oppervlakte was read. |
| collet | tangvormige klauwplaat | spantang (high) | Kenteq and Leitz use spantang, and klauwplaat is a jaw chuck in the same Kenteq book, but the bad phrase itself was not met. |
| plate | dikke plaat | plaat (medium) | Kenteq uses plaat alone for flat stock, but no page was read that shows what dikke plaat means. |
| entry | ingang | intrede (low) | Three Sandvik pages use intrede for the cutter entering the cut, not the proposed insteken or inloop, and ingang was not met. **Second reader:** Two cited Sandvik pages, not three. |
| vise | machine-bankschroef | machineklem (medium) | Kenteq and ProductAdviseurs use machineklem, but machine-bankschroef itself was not met. **Second reader:** Same verdict on Kenteq alone. |
| tilt | helling | zwenken (medium), kantelen (low) | TU Delft uses zwenken and Sandvik kantelen for tilting the head, but helling itself was not met. |
| job | opgave | opdracht (low) | A Siemens example has Opdrachtnummer for a customer job, but no CAM page with this sense was read. |
| exit | uitgang | uittreden (low) | Three Sandvik pages use uittreden for the cutter leaving the cut, but uitgang was not met. **Second reader:** Two cited Sandvik pages, not three. |
| probe | sonde | meettaster (low), tastsysteem (low) | Heidenhain uses tastsysteem and Siemens meettaster for the touch probe, but sonde itself was not met. |
| sheet metal | plaatijzer | plaatwerk (medium), plaatmetaal (low) | Hubs uses plaatwerk and plaatmetaal, but plaatijzer itself was not met. **Second reader:** Kenteq also has plaatwerk. |
| weldment | gelast onderdeel | lasconstructie (medium) | The welding institute NIL uses lasconstructie for the whole and onderdelen for the single parts that are welded into it. **Second reader:** NIL uses lasconstructie for the whole and te lassen onderdelen for the parts, but the phrase gelast onderdeel itself was not met. |
| dowel | pasbout | paspen (high) | Elesa+Ganter and SOM use paspen, and SOM names bolts and paspennen as different things, but pasbout itself was not met. |
| constrain | BEPERKEN | beperking (low) | A Dutch Onshape course glosses constraints as beperkingen, so the family is in use, but mostly it keeps the English word. |
| indicator | indicator | meetklok (low), zwenktaster (low) | Hoffmann uses zwenktaster and Kenteq and Heidenhain meetklok, but indicator itself was not met. |
| cut-off | doorslijpen | afsteken (high) | Kenteq and Sandvik use afsteken for parting off on a lathe, but doorslijpen itself was not met. |
| end mill | kolffrees | vingerfrees (high), schachtfrees (low) | Kenteq, TU Delft, Sandvik and Heidenhain use vingerfrees or schachtfrees, but Leitz uses kolfgereedschappen for shank tools, so kolf is a trade word. |
| grooving | insteekfrees | insteken (high), groefsteken (low) | Kenteq uses insteken and Sandvik groefsteken for the lathe operation, but insteekfrees itself was not met. |
| boring bar | kotterspil | boorbaar (low), kotterbaar (low) | Sandvik and Heidenhain use kotterbaar for the tool, but kotterspil itself was not met. |
| feeder | voeder | opkomer (medium) | The TU Delft article gives opkomers for risers and feeders, but voeder itself was not met. |
| overcut | te diep gesneden | contourbeschadiging (low) | Heidenhain and Siemens use contourbeschadiging for cutting into the contour, but the bad phrase itself was not met. |
| skeleton | restplaat | rooster (low) | TRUMPF uses rooster for the sheet left around the parts; Bystronic uses restplaat, apparently for a remnant, but does not define it. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| feed | toevoer | voeding (low) | The Kenteq book uses toevoer for the supply of coolant, and Siemens and Sandvik use voeding for the feed. |
| draft | AANZET | lossend (low) | TU Delft and Heidenhain use aanzet for what the tool takes or how fast it moves, and Hubs calls the mould angle trekhoek. **Second reader:** Same verdict on TU Delft and Heidenhain alone; leave Hubs out of the reason. |
| index | indextafel | indexeren (low) | Two Mikroniek issues use indexeertafel for the table and indexeren for the motion. **Second reader:** The pages spell the table indexeertafel. |
| rough | grove verwerking | voorbewerken (low) | The native reader settled voorbewerken, and Sandvik uses voorbewerken for roughing a pocket. |
| air | lege snede | none | In the Heidenhain manual lege snede is a repeat pass without infeed at the finished thread depth, which is a spring pass. |
| holder | beitelhouder | freeshouder (medium), gereedschapshouder (low) | The Kenteq book uses beitelhouder only for the holder of a turning tool on the lathe slide, and freeshouder for a cutter holder. |
| roughing | grove verwerking | voorbewerken (low) | The native reader settled voorbewerken, and Sandvik defines voorbewerken as metal removal before finishing. |
| trunnion | tap | zwenktafel (low) | PFERD uses tap for a cylindrical guide pin, and Heidenhain calls the tilting table zwenktafel. |
| vise | bankschroef | machineklem (medium) | Kenteq and ProductAdviseurs use machineklem on the milling table, and a Kenteq tool list names bank-schroef and machine-klem as two tools; only the translated Hubs guide has bankschroef. **Second reader:** Same verdict on Kenteq alone (Frezen 1 p. 11, and the tool list on PDF p. 15 of the Basisvaardigheden book); ProductAdviseurs and Hubs should be dropped. |
| peck | universeel-diepboren | kloppend frezen (low) | In the Heidenhain manual universeelboren is only the name of single cycles, and the action is spaanbreken or verwijderen van spanen. |
| counterbore | verzinkboor | vlakke verzinking (low), vlakverzinken (low) | Hoffmann uses verzinkboor for the cutting tool, and PFERD calls the hole vlakke verzinking. |
| counterbore | vlakverzinkboor | vlakke verzinking (low), vlakverzinken (low) | Hoffmann uses vlakverzinkboor for the cutting tool, and PFERD calls the hole vlakke verzinking. |
| end mill | stiftfrees | vingerfrees (high), schachtfrees (low) | The Hoffmann page sells stiftfrezen for straight grinders, and Sandvik calls the end mill vingerfrees. |
| tip angle | Puntshoek | punthoek (high), tophoek (low) | Kenteq, PFERD and Heidenhain all write punthoek without the s; Hoffmann has tophoek. |
| two-plate mold | tweeplaatsmatrijs | tweeplatenmatrijs (medium) | The TU Delft article writes tweeplatenmatrijs, with platen and not plaats; one publisher only. |
| three-plate mold | drieplaatsmatrijs | drieplatenmatrijs (medium) | The TU Delft article writes drieplatenmatrijs, with platen and not plaats; one publisher only. |

### Open

joint (*gewricht*), shell (*SCHAAL*), datum (*referentie-oppervlakte*), land (*fase*), mesh (*raster*), overlap (*overdekking*), counterbore (*Kopboring*), bounding box (*Omsluitende kubus*), flow leader (*vloeigeleider*), hinge land (*lengte van het scharniervlies*), tap drill (*tapboor*), spot face (*vlakgefreesde zitting*), flood coolant (*overvloedige koeling*), driven dimension (*aangedreven maat*), air cut (*luchtsnede*), overburn (*doorsnijden voorbij het startpunt*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/nl`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| holder | beitelhouder | freeshouder | 9 | guide/_index, guide/operations/operations-turning, guide/set-up/tools, guide/set-up/workholding |
| vise | bankschroef | machineklem | 22 | guide/automate/mcp, guide/model-to-machine, guide/reference/troubleshooting, guide/set-up/setups, guide/set-up/workholding, vendor-fixtures |

## More sources, 2026-12-27 (CamCraftLabs#756)

A pass over the terms that had no good source, most of them the product terms and the ranks from 301. The two readers and the
rules are those above. Words of the first reader that the second one refused are in the table of rejected words or left out.

- *melt temperature* is `massatemperatuur`. `Smelttemperatuur` is the melting point on the foundry page.
- `Plasmagas` is not the assist gas of a laser.
- Left out because somebody else than the publisher put it online: *VM 113 Buigen* of FME-CWM, on the site of the Nederlands Instituut voor
  Lastechniek. Its colophon names FME-CWM alone. The words that rested on it alone have no row now.
- The Mikroniek articles are from 1979 to 1989: a native reader should say whether their words are still the usual ones.
- Refused us, and nothing was read there: `maken.wikiwijs.nl`, `research.tudelft.nl`, `mtsprout.nl`, `resinex.com`.
- Lowered in the review, because each would be the only word that the check accepts and make another right word an error: *through* `doorlopend` (`doorgaand` is right too), *5-axis* `vijfassig` (one spelling) and *punch* `pons` (the tool that makes holes only). The rows stay as `low`.
- Lowered for CamCraftLabs#1502, because each would be the only word that the check accepts and make another right word an error: *mold* `matrijs` (the casting words `mal` and `gietvorm` would be errors; the TU Delft casting article writes `matrijs` itself, and no page we read gives the casting words). The rows stay as `low`.

## Nothing found

post, link, tab, chain, joint, round, reach, condition, tabs, square, mate, shell, air, fillet, land, frame member, envelope, skin, balloon, feature, loft, gauge length, outline, containment, parallels, setup sheet, mesh, overlap, bounding box, flow leader, hinge land, tap drill, spot face, flood coolant, driven dimension, air cut, overburn, edge gate, fan gate, tunnel gate, tab gate, core pin, parting line, parting plane, sink mark, flash, vent, short shot, living hinge, master, cure, chill, hot spot, crucible, taper tap, plug tap, bottoming tap, pierce height, pierce delay, torch height control, taper compensation, micro-joint, bend relief, wire offset, T-slot cutter, sine plate, angle plate, canned cycle, subprogram, incremental, polar coordinates, tool table, bend allowance, assist gas, bend, nesting, centerline, controller, stainless, slider, elastomer, Shore hardness, quench, hardening, press brake.

This says that the readers found no usable page, not that no word exists.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- PDF files over 10 MB, encrypted files, and sites that refuse automated readers or answered 403 were not read.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second publisher beside a page written in the language.
- The words of the native reader of 2026-12-24 (`nl-review.tsv`) stay. The words that the rules from this reader refuse (`tools/docs-i18n/rules.d/nl.md`) are now `low`; `snijden` stays, because the rules keep it for a knife, turning, wire and laser.
- *trochoidal* and *dwell*: the hints are wrong. Heidenhain uses `wervelfrezen` and `stilstandtijd` in exactly our sense.
- *air*: `lege snede` is a spring pass at Heidenhain. The row stays until a reader has answered, because the rules for the guides use the word.
- Three pages were dropped: two are machine-translated and one is an anonymous advice site.
- The titles of some Kenteq school books are inferred from their contents, because the free preview has no title page.
