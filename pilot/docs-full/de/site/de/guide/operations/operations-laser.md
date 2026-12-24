+++
title = "Laserschneiden"
description = "Der Arbeitsgang Laser Profile: Schnittfuge, Schnittrichtung, Anfahrwege und Abfahrwege, Stege, Leistung, die benötigte Laserschneidmaschine und die Ablehnungen, die Ihnen am ehesten begegnen."
weight = 8
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für **Laser-Kontur**, die einzige Art in der Gruppe **Laser** im Menüband [Arbeitsgänge](@/guide/operations/_index.md). Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (in Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min), Zeiten in Sekunden, die Leistung in Prozent des Maximums der Laserquelle.

Blau zeigt den Verfahrweg des Arbeitsgangs; Grau zeigt das Werkstück. Das Schema ist keine erzeugte NC-Werkzeugbahn und hat keinen Maßstab.

## Die Maschine, das Werkzeug und der Postprozessor

**Eine Laserschneidmaschine.** Laser Profile benötigt eine Aufspannung, deren Maschine eine Laserschneidmaschine ist (Maschinenart `laser`, siehe [Maschinen](@/guide/check-and-post/machines.md)).

**Ein Laserkopf.** Das Werkzeug ist ein **Laser head**, und sein Durchmesser ist die Schnittfugenbreite. Der Startkatalog enthält `LZ-KERF-020` (0.2 mm Schnittfuge). Eine andere Werkzeugart wird abgelehnt ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Der Postprozessor Grbl 1.1 Laser.** Die mitgelieferte Maschinenvorlage `Grbl laser cutter (template)` (der Maschinenmodus **Laser cutting**) nennt den Postprozessor `Grbl 1.1 Laser`, und dieser ist der einzige Postprozessor, den eine Laserschneidmaschine erhält. Für jeden Schnitt schreibt er einen Eilgang zum Punkt für das Lochstechen, ein Lochstechen mit konstanter Leistung (`M3` mit einer Verweilzeit `G4` in Höhe der Zeit für das Lochstechen, keine, wenn diese Zeit 0 ist), dann den Schnitt mit dynamischer Leistung (`M4`) und `M5` vor dem nächsten Eilgang. Das S-Wort ist die Leistung: Die volle Leistung ist S1000, sofern Sie die Postprozessor-Option `maxPower` nicht ändern. Der Programmkopf weist Sie an, vor dem Lauf an der CNC-Steuerung `$32=1` (Lasermodus) und `$30` auf diesen Wert zu setzen.

Der Postprozessor lehnt Folgendes ab und nennt es dabei beim Namen: einen Schnitt-Abschnitt ohne Laserleistung (eine Werkzeugbahn zum Fräsen, Plasma- oder Wasserstrahlschneiden), eine Maschine, die keine Laserschneidmaschine ist, eine Spindeldrehzahl, Kühlschmierstoff, die Korrektur **In control** (G41/G42), einen Schnitt, der Z ändert, einen Bearbeitungszyklus und einen Schnitt außerhalb des angegebenen Verfahrwegs. Ein anderer Postprozessor an einer Laserschneidmaschine wird abgelehnt, und die Meldung nennt ihn beim Namen. Die Rohteilsimulation bewertet den Abtrag durch den Laser nicht.

## Laser-Kontur

{{ <icon name="op-laser-profile" /> }} ![Ansicht von oben: Der Strahl schneidet zuerst das Loch ab einem Lochstechen innerhalb des Lochs, dann den Umriss der Platte ab einem Lochstechen im Abfall.](../../../operation-paths.svg#LaserProfile)

**Zweck:** Teile mit einem Laserstrahl aus flachem Blech ausschneiden: ein durchgehender Schnitt je Kontur, mit dem Schnittfugenversatz zur Abfallseite, Anfahrwegen und Abfahrwegen, die im Abfall beginnen, und Löchern, die vor dem Umriss geschnitten werden, der das Teil freischneidet. Der Schnitt folgt denselben Regeln wie [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Auswahl:** die zu schneidenden geschlossenen Konturen und offenen Linienzüge, auf der Registerkarte Geometry. Ohne Auswahl wird die durchgehende Silhouette des Modells geschnitten. Auch ein ganzes platziertes DXF-Profil dient als Quelle: Jede Kette der Skizze wird über ihre Platzierung gelesen, die Schnittfuge liegt auf der Abfallseite (außerhalb des Umrisses, innerhalb eines Lochs), und die Löcher werden zuerst geschnitten. Ein ungültiger Ring wird abgelehnt, und die Meldung nennt ihn beim Namen. Ausgewählte Ketten eines DXF-Profils werden weiterhin abgelehnt, und die Meldung nennt sie beim Namen.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Kerf width (Schnittfugenbreite) | Laserkopf: der Durchmesser des Laserkopfs |
| Geometrie | Compensation (Korrektur) | In computer (im Computer, Werkzeugbahn mit Versatz); oder In control (in der CNC-Steuerung, G41/G42) |
| Geometrie | Direction (Richtung) | Outer CW, holes CCW (außen CW, Löcher CCW); oder Reversed (umgekehrt): außen CCW, Löcher CW |
| Geometrie | Open run side (Seite bei offenem Linienzug) | Auf der Mittellinie |
| Geometrie | Send arcs as lines (Bögen als Linien ausgeben) | aus (Linientoleranz 0.01, wenn eingeschaltet) |
| Höhen | Clearance (Sicherheitshöhe, Strahl aus) / Top of sheet (Oberseite des Blechs) / Bottom of sheet (Unterseite des Blechs) | aus der Aufspannung |
| Durchgänge | Hold with tabs (mit Stegen halten) | aus |
| Anfahrweg / Abfahrweg | Lead shape (Form von Anfahrweg und Abfahrweg) | Bogen |
| Anfahrweg / Abfahrweg | Lead-in length / Lead-out length (Länge des Anfahrwegs / Länge des Abfahrwegs) | 2 / 1 |
| Feeds (Vorschübe) | Cut feed (Schnittvorschub) | 600 |
| Feeds (Vorschübe) | Power (Leistung) | 50 % |
| Feeds (Vorschübe) | Pierce time (Zeit für das Lochstechen) | 0.5 |

**Schnittfuge.** Die Werkzeugbahn ist die Strahlmitte: Jede Schnittbewegung liegt um die halbe Schnittfuge vom Teil entfernt auf der Abfallseite. Es wird ein durchgehender Schnitt an der Oberseite des Blechs ausgeführt; es gibt keine Tiefenzustellungen.

**Stege.** **Hold with tabs** lässt ungeschnittene Lücken der Größe **Tab width**, die ein Teil im Blech halten. **Automatic tabs** verteilt eine Anzahl von Stegen, oder einen Steg je Abstand, gleichmäßig um jede Außenkontur, mit Abstand zu scharfen Ecken. Bei Angabe eines Abstands ist kein Schnitt zwischen zwei Stegen länger als dieser Abstand: Muss ein Steg von einer Ecke weg verschoben werden, fügt CamCraft einen weiteren Steg hinzu. Eine Stegposition gilt für die Kontur, die ihrem X, Y am nächsten liegt. Eine Konturüberschreibung gibt der Kontur, die ihrem Punkt am nächsten liegt, eigene automatische Stege oder keine. **Suppress an automatic tab** (Registerkarte Passes) lässt den automatischen Steg weg, der einem von Ihnen angegebenen Punkt am nächsten liegt, innerhalb der Stegbreite plus dem Schnittfugenradius; die anderen Stege behalten ihre Plätze. Ein Punkt, der keinen automatischen Steg bezeichnet, oder zwei Punkte, die denselben bezeichnen, werden abgelehnt, und die Meldung nennt sie beim Namen. MCP `edit_operation` setzt die Liste mit `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (Registerkarte Passes) verschiebt den ersten automatischen Steg jeder Kontur um diese Strecke entlang ihres Schnitts, ausgehend von der Mitte ihrer längsten Kante; die übrigen folgen, die Anzahl bleibt gleich, und der Versatz läuft um die Kontur herum. 0 (die Voreinstellung) legt die Stege dorthin, wo sie schon immer lagen. MCP `edit_operation` setzt ihn mit `{"tabs": {"start_offset": 10}}`.

**Eckschleifen und Überschneiden.** Wie bei [Plasma Profile](@/guide/operations/operations-plasma.md) kann eine Außenecke, die den Schnitt um einen angegebenen Winkel oder mehr umlenkt, eine dreieckige oder bogenförmige Schleife im Abfall erhalten, und **overcut** schneidet jede geschlossene Kontur über ihren Anfang hinaus weiter. Sie werden über MCP eingestellt (`corner_loops` und `overcut`), werden bei der Korrektur **In control** abgelehnt und werden mit der Schnittfuge gegen das Teil und seine Nachbarn geprüft. Eine Schleife ohne Platz wird verkürzt oder abgelehnt, wobei die Meldung sie beim Namen nennt.

**Leistung.** Die Leistung ist ein Prozentwert des Maximums der Quelle: mehr als 0 und höchstens 100. Die Seite meldet eine Leistung außerhalb dieses Bereichs, und der Befehl lehnt sie ab.

**Vorschübe.** Geben Sie die Leistung und den Vorschub für den Werkstoff und die Dicke des Blechs aus den Schnittdaten der Quelle an. Die Voreinstellungen sind nur ein Ausgangspunkt.

**Häufige Ablehnungen:** "laser profile: no contour to cut" (keine Kontur zum Schneiden); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (die Leistung liegt außerhalb des zulässigen Bereichs der Quelle); "laser profile: the kerf width must be a positive number (it is ...)" (die Schnittfugenbreite muss eine positive Zahl sein); "laser profile: the sheet's bottom (...) stands above its top (...)" (die Unterseite des Blechs liegt über seiner Oberseite).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
