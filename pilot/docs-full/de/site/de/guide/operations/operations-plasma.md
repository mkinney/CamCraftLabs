+++
title = "Plasmaschneiden"
description = "Der Arbeitsgang Plasma Profile: Schnittfuge, Schnittrichtung, Anfahrwege und Abfahrwege, kleine Löcher, der benötigte Plasma-Maschinentisch und Postprozessor und die Ablehnungen, die Ihnen am ehesten begegnen."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für **Plasma Profile** und **Center Punch** in der Gruppe **Plasma** im Menüband [Arbeitsgänge](@/guide/operations/_index.md). Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (in Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min).

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

## Die Maschine, das Werkzeug und der Postprozessor

**Ein Plasma-Maschinentisch.** Plasma Profile benötigt eine Aufspannung, deren Maschine ein Plasma-Maschinentisch ist, etwa der integrierte **Tormach 1300PL**; eine Fräsmaschine, eine Drehmaschine oder eine Dreh-Fräsmaschine (angetriebene Werkzeuge) wird abgelehnt ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Ein Plasma-Maschinentisch nimmt umgekehrt keine andere Art an ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Ein Brenner.** Das Werkzeug ist ein Plasmabrenner, und sein Durchmesser ist die Schnittfugenbreite. Alles andere wird abgelehnt ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); ein Brenner gibt keine Drehzahl an ("a plasma torch turns no spindle - its rpm must be 0 ..." (ein Plasmabrenner dreht keine Arbeitsspindel)).

**Ein Plasma-Postprozessor.** Der Postprozessor **Tormach PathPilot Plasma** bedient Plasma-Maschinentische, und nur diese. Die Maschinenprüfung bewertet den Verfahrweg in X/Y und den Vorschub gegen den Maschinentisch und lehnt ein Spindelwort, eine gekippte oder gedrehte Bewegung oder mehr Werkzeuge ab, als der Maschinentisch führt. Z ist der Brennerheber: Die CNC-Steuerung legt die Höhe für das Lochstechen und die Schnitthöhe fest, daher werden Schnitttiefe und Verfahrweg in Z nicht bewertet, und die 3D-Rohteilsimulation läuft für einen Brenner nicht. Der durchgehende Schnitt wird stattdessen durch die Plasma-Regeln an der Postprozessor-Schranke (unten) bewertet.

## Plasma Profile

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Ansicht von oben: Verfahrweg des Brenners von einem Punkt zum Lochstechen entlang des Anfahrwegs und der äußeren Kontur der Platte.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile verwendet einen Startpunkt und einen Werkzeugaustrittspunkt. Das Lochstechen erfolgt an dem Anfahrweg, der auf dem Startpunkt ankommt. Der Abfahrweg und das Ausschalten des Brenners liegen am Werkzeugaustrittspunkt. Eine Auswahl, für die eine Plasma-Regel nicht eingehalten werden kann, wird abgelehnt, und die Meldung nennt sie beim Namen.

<a id="stored-torch-recipes"></a>

### Gespeicherte Brennerrezepte

Ein Plasmabrenner kann Rezepte mit Schnittdaten nach Werkstoff und exakter Dicke der Platte speichern. Jedes Rezept gibt seinen Schnittvorschub und seine Schnittfuge an. Es kann außerdem Schnitthöhe, Höhe für das Lochstechen und Transferhöhe, Verzögerung beim Lochstechen, Puddle-Jump-Prozentsatz und -Verweilzeit, Stromstärke, Lichtbogenspannung, Leistungsgrenze für das Lochstechen und eine Kennzeichnung für den Kantenstart enthalten. Leere optionale Werte bedeuten die eigene Tabelle der Steuerung; es werden keine Werte aus Schneidtabellen mitgeliefert oder abgeleitet.

Rezepte werden über ein Projekt, eine Werkzeugbibliothek oder eine MCP-Werkzeugdefinition eingegeben. Der Werkzeugeditor behält sie bei, hat aber noch keinen Rezepteditor. **Gespeicherte Rezepte legen noch keine Parameter des Arbeitsgangs, keine Werkzeugbahnen und keine Postprozessor-Ausgabe fest.** Stellen Sie den Arbeitsgang oder die Tabelle der Steuerung weiterhin ausdrücklich ein.

Ein fehlerhaftes Rezept wird mit Nennung des Werkzeugnamens abgelehnt. Dicke, Schnittfugenbreite und Vorschub müssen positiv sein. Doppelte Einträge für dieselbe Kombination aus Werkstoff und Dicke werden abgelehnt. Eine Platte, die dicker als die angegebene Lochstechleistung ist, erfordert einen Start von der Kante. Der Werkstoff allein wählt nie ein Dickenrezept aus, und es wird keine nächstliegende Dicke verwendet.

### Einstellungen des Arbeitsgangs

**Zweck:** Bauteile aus flacher Platte ausschneiden: ein durchgehender Schnitt je Kontur, mit dem Schnittfugenversatz zur Abfallseite, bogenförmigen Anfahrwegen und Abfahrwegen, den Löchern vor dem Umriss, der das Bauteil freischneidet, und einem langsameren, in der Mitte angestochenen Schnitt für kleine Löcher.

**Auswahl:** die zu schneidenden geschlossenen Konturen und offenen Linienzüge, auf der Registerkarte Geometry. Ohne Auswahl wird die durchgehende Silhouette des Modells geschnitten. Eine geschlossene Kontur wird mit der Schnittfuge auf der Abfallseite geschnitten; ein offener Linienzug wird auf seiner Mittellinie geschnitten, ohne Schnittfugenseite und ohne Anfahrwege und Abfahrwege.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Kerf width (Schnittfugenbreite) | Brenner: der Durchmesser des Brenners |
| Geometrie | Compensation (Korrektur) | In computer (im Computer, Werkzeugbahn mit Versatz); oder In control (in der CNC-Steuerung, G41/G42) |
| Geometrie | Direction (Richtung) | Outer CW, holes CCW (außen CW, Löcher CCW); oder Reversed (umgekehrt): außen CCW, Löcher CW |
| Höhen | Clearance (Sicherheitshöhe, Brenner aus) | 25 über der Oberseite des Rohteils |
| Höhen | Top of plate (Oberseite der Platte) / Bottom of plate (Unterseite der Platte) | Modelloberseite / Modellunterseite |
| Höhen | Pierce height / Cut height (Lochstechhöhe / Schnitthöhe) | Steuerung (leer) |
| Durchgänge | Small hole below (kleines Loch unter) | 32 |
| Durchgänge | Small hole feed (Vorschub für kleine Löcher) | 65 % |
| Durchgänge | Overburn (Überbrennen) | 0 |
| Durchgänge | Hold with tabs (mit Stegen halten) | aus |
| Anfahrweg / Abfahrweg | Lead-in length / Lead-out length (Länge des Anfahrwegs / Länge des Abfahrwegs) | 5 / 3 |
| Feeds (Vorschübe) | Cut feed (Schnittvorschub) / Pierce delay (Lochstechverzögerung) | AutoFS (leer: die Werkstofftabelle der Steuerung) |

**Schnittfuge.** Die Werkzeugbahn ist die Brennermitte: Jede Bewegung mit gezündetem Brenner verläuft um die halbe Schnittfugenbreite neben dem Bauteil auf der Abfallseite. Bei **In control** gibt der Postprozessor den Umriss des Bauteils mit G41/G42 aus und überlässt der CNC-Steuerung den Versatz; dafür sind gerade Anfahrwege und Abfahrwege nötig, die mindestens so lang wie der Schnittfugenradius sind.

**Richtung.** Standardmäßig laufen Außenkonturen im Uhrzeigersinn und Löcher gegen den Uhrzeigersinn, sodass die senkrechte Kante des Lichtbogens auf das Bauteil und die abgeschrägte Kante auf den Abfall fällt. **Reversed** vertauscht beide, und die Werkzeugbahn weist darauf hin.

**Anfahrwege und Abfahrwege.** Bögen auf der Abfallseite. Ein Anfahrweg oder Abfahrweg, für den neben dem Bauteil kein Platz ist, wird gekürzt, und die Werkzeugbahn meldet dies ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Der Platz wird entlang des gesamten Weges Sehne für Sehne geprüft, sodass ein dünnes Nachbarbauteil zwischen zwei Punkten des Weges nie gekreuzt wird: Der Weg wird gekürzt oder, wenn keine Länge passt, mit Namensnennung abgelehnt. Dieselbe Prüfung gilt für die Anfahrwege und Abfahrwege beim Wasserstrahl- und Laserschneiden, für den Anfahrweg bei kleinen Löchern und für die Lochstechlinie.

**Kleine Löcher.** Ein Loch mit einem Durchmesser unter **Small hole below** oder unter 1.5x der Plattendicke wird von nahe seiner Mitte aus angefahren, erhält keinen Abfahrweg (stattdessen läuft **Overburn** über den Start hinaus) und wird mit **Small hole feed** des Schnittvorschubs geschnitten.

**Stege.** **Hold with tabs** lässt ungeschnittene Lücken mit der Breite **Tab width** stehen, die ein Bauteil in der Platte halten, sodass es nicht in den Brenner hochkippen kann. **Automatic tabs** verteilt eine Anzahl von Stegen oder je Abstandsmaß einen Steg gleichmäßig um jede Außenkontur, mit Abstand zu scharfen Ecken. Bei Vorgabe eines Abstands ist kein Schnitt zwischen zwei Stegen länger als dieser Abstand: Wenn ein Steg von einer Ecke wegrücken muss, fügt CamCraft einen weiteren Steg hinzu. Eine Stegposition hält die Kontur, die ihrem X, Y am nächsten liegt. Eine Konturüberschreibung gibt der Kontur, die ihrem Punkt am nächsten liegt, eigene automatische Stege oder keine. Eine Kontur mit Stegen wird in Abschnitten geschnitten: Der Brenner erlischt an jedem Steg und wird danach erneut gezündet, mit geraden Anfahrwegen und Abfahrwegen. Ein Steg an einem kleinen Loch oder an einer Kontur mit einem Startpunkt oder Werkzeugaustrittspunkt wird mit Namensnennung abgelehnt. Jeder Abschnitt übernimmt die Längen der Anfahrwege und Abfahrwege seiner Kontur, einschließlich der dafür gesetzten Überschreibung; eine Art des Anfahrwegs oder Abfahrwegs, die über den Steg laufen würde, wird senkrecht zum Schnitt gelegt. Bei einem Start von der Kante beginnt jeder Abschnitt für sich außerhalb der Plattenkante, und ein Abschnitt, den keine gerade Werkzeugbahn von der Plattenkante aus erreicht, wird mit Namensnennung abgelehnt.

**Unterdrücken eines automatischen Stegs.** Die Stegzeilen der Registerkarte Passes zeigen **Suppress an automatic tab**, solange eine Kontur automatische Stege hat. Geben Sie dort einen Punkt an: Der automatische Steg, dessen Lückenmitte diesem Punkt am nächsten liegt, und zwar innerhalb der Stegbreite plus Schnittfugenradius, wird weggelassen, und die anderen Stege behalten ihre Plätze. **Remove suppressed tab** entfernt den Punkt wieder. Ein Punkt, der keinen automatischen Steg bezeichnet, zwei Punkte, die denselben Steg bezeichnen, ein Punkt, der nicht endlich ist, und eine Unterdrückung bei einem Arbeitsgang ohne automatische Stege werden mit Namensnennung abgelehnt. MCP `edit_operation` setzt die Liste mit `{"tabs": {"suppress": [[x, y]]}}` und löscht sie mit einer leeren Liste.

**Verschieben der automatischen Stege.** **Automatic tabs start offset** (Registerkarte Passes, angezeigt, solange eine Kontur automatische Stege hat) verschiebt den ersten automatischen Steg jeder Kontur um diese Strecke entlang ihres Schnitts, gegen den Uhrzeigersinn, von der Mitte der längsten Kante der Kontur aus. Die anderen Stege folgen mit derselben Teilung, und die Anzahl ändert sich nicht. Der Versatz läuft rund um die Kontur weiter, und jeder Steg rückt weiterhin wie bisher von einer scharfen Ecke oder einem manuellen Steg weg. 0 (der Standardwert) setzt die Stege dorthin, wo sie schon immer lagen. Ein Wert, der keine Zahl ist, ein negativer Wert, ein Wert über 100000 mm und ein Versatz ohne automatische Stege werden mit Namensnennung abgelehnt. MCP `edit_operation` setzt ihn mit `{"tabs": {"start_offset": 10}}`.

**Eckschleifen und Überschnitt.** Jede Außenecke, an der der Schnitt um einen angegebenen Winkel oder mehr die Richtung ändert, kann eine Schleife im Abfall erhalten, als Dreieck oder als Bogen: Der Schnitt läuft geradeaus über die Ecke hinaus, wendet im Abfall und kommt auf die nächste Kante zurück, sodass der Brenner an der Ecke nicht langsamer wird und keine Verweilzeit auf dem Bauteil hat. **Überschnitt** führt den Schnitt jeder geschlossenen Kontur über ihren Start hinaus weiter; der Abfahrweg beginnt am Ende des Überschnitts. Beides wird über MCP eingestellt (`corner_loops` mit `min_angle`, `size` und `shape` sowie `overcut` in mm); die Registerkarte Passes zeigt diese Einstellungen nicht. Jede Schleife wird gegen das Bauteil und seine Nachbarn geprüft, die um den Schnittfugenradius vergrößert sind. Eine Schleife ohne Platz wird gekürzt (insgesamt vier Versuche, zuerst mit der angegebenen Größe), und die Hinweise zur Werkzeugbahn melden dies; wenn kein Versuch passt, wird der Arbeitsgang mit Namensnennung abgelehnt. Der Hinweis zur Werkzeugbahn nennt die größte Reichweite der gelegten Schleifen: Prüfen Sie sie gegen die Plattenkante und die Spannpratzen. Beides wird bei der Korrektur **In control** abgelehnt. Eine Kontur mit Stegen erhält keine Schleife und keinen Überschnitt, und ein kleines Loch erhält keine Schleife (ein kleines Loch behält **Overburn**). Ein Werkzeugaustrittspunkt beim Plasma muss am Ende des Überschnitts oder dahinter liegen.

**Regeln für die Werkzeugbahn und Aktionspunkte.** Zeilen auf der Registerkarte Passes und der Registerkarte Lead in / Lead out zeigen und bearbeiten Regeln, die den Vorschub entlang des Schnitts ändern. Jede Regel ist eine Schalterzeile; ihre Zeilen werden nur angezeigt, solange sie eingeschaltet ist, und ein Vorschubfaktor wird als Prozentwert des Schnittvorschubs angezeigt.

- **Lock THC on small holes** hält die Höhenregelung des Brenners bei kleinen Löchern fest.
- **Corner rule:** Eine Ecke unter **Corner under angle** wird mit dem Vorschub **Corner feed** geschnitten, ab **Corner before** vor der Ecke bis **Corner after** dahinter, mit optionaler Sperre **Corner THC lock**. **Corner dwell** (standardmäßig aus) hält den gezündeten Brenner an jeder solchen Ecke für die Verweilzeit **Corner dwell time** an, 0.001 bis 60 s. Der Plasma-Postprozessor Tormach PathPilot schreibt dort `G4 P<seconds>`; ein Postprozessor, der keine Verweilzeit schreiben kann, lehnt sie mit Namensnennung ab. Eine Verweilzeit an Ecken lässt sich nicht mit Eckschleifen kombinieren.
- **Cut end rule:** Die letzte Strecke **Cut end distance** eines Schnitts läuft mit dem Vorschub **Cut end feed**, mit optionaler Sperre.
- **Lead-in rule** (Registerkarte Lead in / Lead out): Der Anfahrweg läuft mit **Lead-in feed**, mit optionaler Sperre.
- **Action points:** **Add action point** gibt einen Punkt (X, Y), eine Länge, einen Vorschubfaktor, eine THC-Sperre und einen optionalen Signalnamen (A-Z, 0-9, `_`) an. Der Punkt wirkt über seine Länge auf den Abschnitt des Schnitts, der seiner Position am nächsten liegt. Höchstens 256 Punkte bleiben erhalten; **Remove action point** löscht einen.

Die Regeln benötigen den vom Computer berechneten Schnittfugenversatz, nicht G41/G42. Apply übernimmt sie als eine einzige Änderung, die rückgängig gemacht werden kann.

**Höhen und Vorschübe.** Ein durchgehender Schnitt an der Oberseite der Platte; es gibt keine Tiefenzustellungen. Leere Höhen, Vorschübe und Lochstechverzögerungen bleiben der Steuerung überlassen (AutoFS); ein angegebener Wert muss positiv sein ("a stated feed must be positive - leave it blank for the controller's").

**Die Plasmaregeln.** Die Generierung lehnt jede Bewegung mit gezündetem Brenner ab, deren Schnittfuge in das Bauteil reichen würde, und jede Kante, die die Schnittfuge nie erreichen kann. Bei der Prüfung vor der Ausgabe durch den Postprozessor führen Schnittreihenfolge und Schnittkreuzung zur Ablehnung; eine Schnittfugenkreuzung und ein Hochkippen führen zu einer Warnung, jeweils in der Zeile benannt:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (Kontur C...: Die Bewegung ... würde die Schnittfuge nahe X... Y... in das Bauteil führen – abgelehnt);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (Kontur C...: Der Brenner kommt nahe X... Y... nie bis auf eine Schnittfugenbreite an die Kante des Bauteils heran – ein Schlitz, eine Kerbe oder eine Passfedernut, die schmaler als die Schnittfuge (... mm) ist, wird durch den Versatz überbrückt und nicht geschnitten; verbreitern Sie sie über die Schnittfugenbreite hinaus oder verwenden Sie eine schmalere Schnittfuge);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (Schnittreihenfolge: Kontur C... wird nach Kontur C... geschnitten, die sie umschließt – ein Loch nach seinem Umriss (oder eine Insel nach ihrem Loch) schneidet in ein bereits freigeschnittenes Bauteil);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (Schnittkreuzung: Der Schnitt der Kontur C... kreuzt den der Kontur C... - die Schnittfuge verläuft durch ein bereits ausgeschnittenes Teil);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (Schnittfugenkreuzung: Die Kontur C... kommt dem Schnitt der Kontur C... näher als eine Schnittfugenbreite - die Brennerhöhenregelung kann in die offene Schnittfuge eintauchen).

Die beiden Warnungen halten den Postprozessor nicht an. Verify führt jede als Befund der Art `plasma_kerf_crossing` oder `plasma_tip_up` auf, mit `blocks_post: false`. Derselbe Text steht in den Warnungen des Arbeitsgangs. Lesen Sie sie, bevor Sie den Postprozessor ausführen: Ein fehlerfreies Verify-Ergebnis bedeutet nicht, dass es keine Plasmawarnungen gibt.

**Häufige Ablehnungen:** "plasma profile: no contour to cut" (Plasmaprofil: keine Kontur zu schneiden); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (die gewählte Kontur kreuzt sich selbst - eine Werkzeugbahn für den Schnitt kann ihre eigene Schnittfuge nicht kreuzen); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (die gewählte Kontur hat keine Fläche (ein Ring mit der Länge null oder mit kollinearen Punkten) - es gibt nichts zu umschneiden); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (die Korrektur in der CNC-Steuerung braucht einen geraden Anfahrweg von mindestens dem Schnittfugenradius - die CNC-Steuerung baut den Versatz darauf auf; der Anfahrweg ist kürzer); "the clearance plane (...) must stand above the cut plane (...)" (die Sicherheitsebene muss über der Schnittebene liegen); "plasma profile: the plate's bottom (...) stands above its top (...)" (Plasmaprofil: Die Unterseite der Platte liegt über ihrer Oberseite).

## Center Punch

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Ansicht von oben auf den Kopf in der Mitte jedes kleinen Kreises, mit einer Markierung in jeder Mitte und keiner Markierung im großen Kreis.](../../../operation-paths.svg#CenterPunch)

Center Punch markiert die Mitte jedes Lochs, das für ein sauberes Lochstechen zu klein ist. Ein Bohrer folgt der Markierung später. Der Arbeitsgang führt keinen Schnitt aus.

- **Geometry.** Wählen Sie die Kreise aus oder verwenden Sie das Modell: Jeder geschlossene Kreis im Umriss des Modells ist ein Kandidat. **Minimum diameter** und **Maximum diameter** bilden einen Bereich. Ein Kreis mit einem Durchmesser in diesem Bereich erhält eine Markierung in seiner Mitte. Andere Kreise und andere Konturen erhalten keine Markierung. Liegt kein Kreis im Bereich, wird der Arbeitsgang abgelehnt, und die Meldung nennt ihn beim Namen.
- **Dwell.** Die Verweilzeit jeder Markierung, von 0.001 s bis 60 s.
- **Mark with.** **Torch** zündet den Brenner für die Verweilzeit: Der Postprozessor schreibt `M200`, `M209 P<dwell>`, `G15`, `G16` und `M205`, ohne Schnittbewegung. **Marking head** verwendet den zweiten Kopf der Maschine. Die Maschinendatei gibt diesen Kopf an (siehe [Maschinen](../../check-and-post/machines/)). Der Postprozessor fährt den Brenner zur Markierung abzüglich des Versatzes des Kopfs und schreibt den Einschaltcode des Kopfs, `G4 P<dwell>` und dessen Ausschaltcode. Der Brenner zündet nicht.

Setzen Sie Center Punch vor die Schnitte seiner Aufspannung. Das Programm wird vom Postprozessor in der Reihenfolge des Baums ausgegeben. Ein Center Punch, der nach einem Plasma Profile steht, wird an der Freigabe des Postprozessors abgelehnt, und die Meldung nennt ihn beim Namen: Der Schnitt hat das Teil freigeschnitten, daher ist eine spätere Markierung nicht sicher.

Die Maschinenprüfung beurteilt für jede Markierung, wohin der Brenner fährt, wobei der Versatz des Kopfs berücksichtigt ist. Eine Markierung, bei der der Brenner außerhalb des Verfahrwegs in X oder Y liegt, wird abgelehnt, und die Meldung nennt sie beim Namen. Ein Markierkopf, den die Maschinendatei nicht angibt, wird ebenfalls abgelehnt, und die Meldung nennt ihn beim Namen.

Aufspannungen für Wasserstrahl und Laser haben diesen Arbeitsgang noch nicht.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
