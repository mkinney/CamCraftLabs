<!-- provenance: result of the web check of the doubtful German words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: German

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/de.md](questions/de.md).

| Terms looked up | 47 |
|---|---|
| have a word from two publishers (`high`) | 20 |
| from one publisher (`medium`) | 8 |
| only a translated page, a near sense or a weak page (`low`) | 16 |
| nothing found | 3 |
| pages and documents cited | 88 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 15 | drawing | Zeichnung, technische | WFT-3-2004 p. 228 | high | Zeichnung |
| 92 | skim | Nachschnitttechnologie | WFT-2-2004 p. 322 | high | Nachschnitt |
| 222 | spot drill | Zentrierbohrer | WFT-2-2004 p. 120 | high | NC-Anbohrer |

Both readers think that these words are wrong too, but the rows stay as they are:

- view, *vereinfachte Ansicht*: no other word with two publishers
- through, *Durchgangsbohrung*: no other word with two publishers
- through, *Durchgangsloch*: no other word with two publishers
- counterbore, *Flachsenker*: no other word with two publishers
- countersink, *Kegelsenker*: two sources of its own: DE-FACHKUNDE-2014, DE-SCHOENHERR-2002

Every new word is in `de-web.tsv`.

## The hints of the second model

39 hints: 13 right, 23 partly right, 0 wrong, 3 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Open*: no usable page. The verdict is that of the second reader.
In the last column "I" is the first reader, who may name a page that was dropped later (see the notes).

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| setup | Einrichtung | Aufspannung (high) | Two publishers use Aufspannung for one clamping with its operations; no page was read that shows the sense of Einrichtung. |
| work offset | Werkstückversatz | Nullpunktverschiebung (medium) | Beckhoff and Siemens both call the shift Nullpunktverschiebung, and Siemens calls the point Werkstücknullpunkt; Werkstückversatz was not met. **Second reader:** Better words are proved, but "wrong" rests only on not meeting it; our own Haas manual row uses it for the stored values. |
| flute | Bohrernut | Spannut (high) | Gühring says Spannuten for the drill and a trade article says Spannut for the milling cutter; Bohrernut was not met. **Second reader:** Spannut is proved for drill and cutter; that Bohrernut is rare rests only on not meeting it. |
| infeed | Beistellung | Zustellung (low) | Sandvik and Beckhoff say Zustellung for the step of the tool; the claimed sense of Beistellung (supplied material) was not read. |
| feature | Merkmal | Feature (low), KE (low) | Onshape says Feature and Creo KE for a modelling step; Bauteilmerkmale was read only for part characteristics in inspection, and Formelement was not found. |
| weld | Schweisse | Schweißnaht (high), Naht (medium), Schweißverbindung (low) | A trade magazine and TRUMPF say Schweißnaht, another page Naht; Schweisse was not met anywhere. **Second reader:** Schweißnaht is well proved; against Schweisse there is only that it was not met. |
| probe | Meßkopf | Messtaster (high), Tastkopf (medium) | Three publishers say Messtaster and one also Tastkopf; Messkopf was not met on these pages, but that does not prove it wrong. |
| blind | Sacklochbohrung | Sackloch (high), Blind (low), Nicht durchgehend (low) | BAER and BASS say Sackloch for the hole and Creo Nicht durchgehend for the condition; Sacklochbohrung itself was not met. |
| leader | Bezugslinie | Hinweislinie (high), Bezugslinie (low), Führungslinie (low) | A drawing textbook, Onshape and Creo say Hinweislinie, but the German Solid Edge course says Bezugslinie for exactly this line. |
| weldment | geschweißtes Werkstück | Schweißbaugruppe (high), Schweißkonstruktion (high) | Two publishers use Schweißkonstruktion and Schweißbaugruppe for the welded structure. **Second reader:** The better words are proved; no page shows the phrase to be wrong, it was only not met. |
| dovetail | Schwalbenschwanzführung | Schwalbenschwanz (high) | Clamping pages use Schwalbenschwanz for the form that grips the work; no page on Schwalbenschwanzführung was read. |
| callout | Bohrungsangabe | Bezugshinweis (low), Bohrungsbeschreibung (low), Bohrungslegende (low), Legende (low) | It names only the hole callout, for which Onshape has Bohrungsbeschreibung and Solid Edge Bohrungslegende; the makers do not agree on a general word. |
| cosmetic thread | kosmetisches Gewinde | Gewindedarstellung (low), kosmetisches Gewinde (low) | Creo and Onshape both use it, so it is real CAD German; TUM and Solid Edge say Gewindedarstellung, but for the way a thread is shown. |
| chamfer mill | Winkelfräser | Fasenfräser (high), Fasfräser (low) | Gühring and Hoffmann say Fasenfräser and Sandvik Fasfräser; no page on Winkelfräser was read. |
| flute length | Span-Nutlänge | Schneidenlänge (high), Spannutlänge (low) | Gühring and Hoffmann write Schneidenlänge, and Gühring Spannutlänge for the groove; the hyphenated form was not met. **Second reader:** Schneidenlänge is proved by two publishers; against the hyphenated form there is only that it was not met (Gühring writes Spannutlänge). |
| cut-off | trennen | Abstechen (high) | Two publishers call parting off Abstechen; no page was read that shows trennen in its wider sense. |
| cutting | Schneiden | Zerspanung (high), Spanen (medium) | Zerspanung and Spanen are the words for the process, but the BAER lexicon says the material is removed durch Schneiden, so Schneiden is not wrong for the edge. |
| inch | inch | Zoll (high) | Beckhoff writes Eingaben in Zoll for the unit mode and Sandvik writes sizes in Zoll. **Second reader:** Zoll is proved, but our own Siemens row shows that a German control manual keeps inch. |
| lollipop cutter | Kugelkopffräser mit abgesetztem Hals | Kugelfräser Lollipop (medium), Lollipop-Kugelfräser (medium), Lollipopfräser (medium), Kugelfräser „Lollipop“ (low) | The makers and shops read say Lollipopfräser, Lollipop-Kugelfräser or Kugelfräser Lollipop; the long description was not met. **Second reader:** Lollipop words are proved; that the description means another cutter was not read. |
| finding | Befund | Befund (low), Meldung (low) | A trade article does use Befunde for part inspection, so it is not only medical, but a CNC check reports a Meldung. |
| driven dimension | getriebene Bemaßung | gesteuerte Bemaßung (low), getriebene Bemaßung (low), Referenzbemaßung (low) | It is a command name in an Inventor course, so it is real CAD German; Onshape says gesteuerte Bemaßung and Creo Referenzbemaßung. **Second reader:** Agreed, but the only proof is a line in a table of contents. |
| colour map | Farbkarte | Falschfarbendarstellung (medium), Falschfarbenvergleich (medium), Farbkarte (medium), Falschfarbenanalyse (low) | One measuring service uses Farbkarte in exactly this sense, but three others use a word with Falschfarben-. |
| floating plate | schwimmende Platte | Zwischenplatte (medium) | A mould maker calls the middle plate of the three-plate mould bewegliche Zwischenplatte. **Second reader:** One full source for Zwischenplatte; schwimmende Platte was only not met. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| drawing | Zeichnung, technische | Zeichnung (high), technische Zeichnung (low) | The pages write technische Zeichnung or Zeichnung in running text; the inverted form is only an index form. |
| mate | Passend | Verknüpfung (high), Abhängigkeit (medium), Baugruppenbeziehung (low) | In the Inventor course Passend is only the name of one kind of Abhängigkeit; the general word is Verknüpfung, Abhängigkeit or Baugruppenbeziehung, by CAD system. |
| view | vereinfachte Ansicht | Ansicht (low) | Creo and Dassault pages call a projection on a drawing simply Ansicht. |
| skim | Nachschnitttechnologie | Nachschnitt (high) | Three publishers call the finishing pass itself Nachschnitt. |
| through | Durchgangsbohrung | Durchgangsloch (high), Durch alle (low), Durch alles (low), Durchgangsbohrung (low) | Sandvik uses it only for a drilled through hole; the CAD helps say Durch alles or Durch alle for the condition. |
| through | Durchgangsloch | Durchgangsloch (high), Durch alle (low), Durch alles (low), Durchgangsbohrung (low) | The BAER lexicon defines it as a hole drilled right through, so it is only the hole. |
| wall | Wanddicke | Wand (low) | Sandvik and Protolabs use Wand for the wall and a separate word, Wandstärke, for its thickness. |
| spot drill | Zentrierbohrer | NC-Anbohrer (high) | Gühring describes Zentrierbohrer and NC-Anbohrer as two different tools, and the NC-Anbohrer is the one used before drilling. |
| counterbore | Flachsenker | Zylindersenkung (medium), Senkbohrung (low), Senkung (low), Stirnsenkung (low), zylindrische Senkung (low) | Gühring and RUKO use Flachsenker for the tool; the recess is Senkung, and Blexon says Zylindersenkung. |
| cosmetic thread | vereinfachte Darstellung | Gewindedarstellung (low), kosmetisches Gewinde (low) | The CAD helps name the thread in the term (kosmetisches Gewinde); the general phrase does not. |
| mill-turn | Komplettbearbeitung | Dreh-Fräszentrum (high), Dreh-/Fräszentrum (medium), Dreh-Bohr-Fräszentrum (medium) | The articles use Dreh-Fräszentrum for the machine and Komplettbearbeitung for what is done on it. |
| countersink | Kegelsenker | Senkung (high), Formsenkung (low), Kegelsenkung (low) | Gühring and RUKO describe the Kegelsenker as a tool with a conical head. **Second reader:** Agreed for shop German; but note that the cited Creo help names the hole profile Kegelsenker (Countersink), a loose translation. |
| countersink | versenken | Senkung (high), Formsenkung (low), Kegelsenkung (low) | RUKO uses Versenken for sinking the screw head; the recess is Senkung or Kegelsenkung. |

### Open

overcut (*Überschnitt*), verdict (*Gesamturteil*), overburn (*Überbrennen*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/de`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| through | Durchgangsbohrung | Durchgangsloch | 12 | guide/check-and-post/order-of-operations, guide/getting-started/first-router-part, guide/operations/operations-2d, guide/reference/refusals, guide/set-up/tools, solidcraft-camcraft-mcp |
| mill-turn | Komplettbearbeitung | Dreh-Fräszentrum / Dreh-/Fräszentrum / Dreh-Bohr-Fräszentrum | 2 | guide/multi-axis/operations-multiaxis, guide/set-up/workholding |

## Nothing found

burn, skin, overburn.

This says that the readers found no usable page, not that no word exists.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- PDF files over 10 MB, encrypted files, and sites that refuse automated readers or answered 403 were not read.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second publisher beside a page written in the language.
- One set of slides of a control maker was dropped because it is marked as internal.
- *leader*: Solid Edge uses `Bezugslinie`, so the word is not simply wrong. *driven dimension*: an Inventor course lists `Getriebene Bemaßung`.
- *through*: `Durchgangsloch` and `Durchgangsbohrung` name the hole. For a cut that goes through, the CAD helps say `Durch alles` or `Durch alle`.
