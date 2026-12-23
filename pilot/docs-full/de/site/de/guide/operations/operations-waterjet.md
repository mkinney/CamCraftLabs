+++
title = "Wasserstrahlschneiden"
description = "Der Arbeitsgang Waterjet Profile: Schnittfuge, Schnittrichtung, An- und Abfahrwege, Stege, die dafür nötige Wasserstrahlmaschine und der nötige Postprozessor sowie die Ablehnungen, die Ihnen am ehesten begegnen."
weight = 7
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für **Wasserstrahl-Kontur**, die einzige Arbeitsgangart in der Gruppe **Waterjet** des Menübands [Arbeitsgänge](@/guide/operations/_index.md). Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, steht unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min), Zeiten in Sekunden.

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

## Die Maschine, das Werkzeug und der Postprozessor

**Eine Wasserstrahlmaschine.** Waterjet Profile benötigt eine Aufspannung, deren Maschine eine Wasserstrahlmaschine ist (siehe [Maschinen](@/guide/check-and-post/machines.md)).

**Eine Düse.** Das Werkzeug ist eine **Waterjet nozzle**, und ihr Durchmesser ist die Schnittfugenbreite. Eine andere Werkzeugart wird abgelehnt ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (ein Wasserstrahl-Konturschnitt verwendet eine Wasserstrahldüse, nicht ... – ihr Durchmesser ist die Schnittfugenbreite)).

**Ein Wasserstrahl-Postprozessor.** Der generische ISO-Postprozessor für das Abrasiv-Wasserstrahlschneiden (`waterjet-iso.cps`) ist nur für Wasserstrahlmaschinen bestimmt. Er schaltet den Strahl für jede Kontur ein und aus, und er kann Bögen für eine CNC-Steuerung ohne G2/G3 als gerade Linien ausgeben. Trifft ein Postprozessor ohne die Hooks für den Strahl auf einen Wasserstrahl-Abschnitt, nennen ihn die Warnungen des Postprozessors ("... does not define onJetOn / onJetOff - use a waterjet post" (... definiert onJetOn / onJetOff nicht – verwenden Sie einen Wasserstrahl-Postprozessor)).

## Wasserstrahl-Kontur

{{ <icon name="op-waterjet-profile" /> }} ![Ansicht von oben auf den Verfahrweg des Strahls vom Punkt für das Lochstechen im Abfall entlang eines bogenförmigen Anfahrwegs und um die Außenkontur des Blechs.](../../../operation-paths.svg#WaterjetProfile)

**Wofür:** Ausschneiden von Teilen aus ebenem Blech: ein durchgehender Schnitt je Kontur, mit Versatz der Schnittfuge zur Abfallseite hin, mit Anfahrwegen, die im Abfall beginnen, und mit Löchern, die vor dem Umriss geschnitten werden, der das Teil freischneidet.

**Auswahl:** die zu schneidenden geschlossenen Konturen und offenen Linienzüge auf der Registerkarte Geometry. Ohne Auswahl wird die durchgehende Silhouette des Modells geschnitten.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Kerf width (Schnittfugenbreite) | Nozzle: Durchmesser der Düse |
| Geometrie | Compensation (Korrektur) | In computer (im Computer, Werkzeugbahn mit Versatz); oder In control (in der CNC-Steuerung, G41/G42) |
| Geometrie | Direction (Richtung) | Outer CW, holes CCW (außen CW, Löcher CCW); oder Reversed (umgekehrt): außen CCW, Löcher CW |
| Geometrie | Open run side (Seite bei offenem Linienzug) | Auf der Mittellinie |
| Geometrie | Send arcs as lines (Bögen als Linien ausgeben) | aus (Linientoleranz 0.01, wenn eingeschaltet) |
| Höhen | Clearance (jet off) (Sicherheitshöhe, Strahl aus) / Top of sheet (Blechoberseite) / Bottom of sheet (Blechunterseite) | aus der Aufspannung |
| Durchgänge | Hold with tabs (mit Stegen halten) | aus |
| Anfahrweg / Abfahrweg | Lead shape (Form von Anfahrweg und Abfahrweg) | Bogen |
| Anfahrweg / Abfahrweg | Lead-in length / Lead-out length (Länge des Anfahrwegs / Länge des Abfahrwegs) | 3 / 2 |
| Feeds (Vorschübe) | Cut feed (Schnittvorschub) | 100 |
| Feeds (Vorschübe) | Pierce time / Abrasive delay (Zeit für das Lochstechen / Abrasivverzögerung) | 1 / 0 |

**Schnittfuge.** Die Werkzeugbahn ist die Strahlmitte: Jede Schnittbewegung verläuft um die halbe Schnittfugenbreite vom Teil entfernt auf der Abfallseite. An der Blechoberseite wird ein durchgehender Schnitt ausgeführt; es gibt keine Tiefenzustellungen.

**Stege.** **Hold with tabs** lässt ungeschnittene Lücken der Größe **Tab width**, die ein Teil im Blech halten. **Automatic tabs** verteilt eine Anzahl von Stegen, oder einen Steg je Abstand, gleichmäßig um jede Außenkontur, mit Abstand zu scharfen Ecken. Bei Angabe eines Abstands ist kein Schnitt zwischen zwei Stegen länger als dieser Abstand: Muss ein Steg von einer Ecke weg verschoben werden, fügt CamCraft einen weiteren Steg hinzu. Eine Stegposition gilt für die Kontur, die ihrem X, Y am nächsten liegt. Eine Konturüberschreibung gibt der Kontur, die ihrem Punkt am nächsten liegt, eigene automatische Stege oder keine. **Suppress an automatic tab** (Registerkarte Passes) lässt den automatischen Steg weg, der einem von Ihnen angegebenen Punkt am nächsten liegt, innerhalb der Stegbreite plus dem Schnittfugenradius; die anderen Stege behalten ihre Plätze. Ein Punkt, der keinen automatischen Steg bezeichnet, oder zwei Punkte, die denselben bezeichnen, werden abgelehnt, und die Meldung nennt sie beim Namen. MCP `edit_operation` setzt die Liste mit `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (Registerkarte Passes) verschiebt den ersten automatischen Steg jeder Kontur um diese Strecke entlang ihres Schnitts, ausgehend von der Mitte ihrer längsten Kante; die übrigen folgen, die Anzahl bleibt gleich, und der Versatz läuft um die Kontur herum. 0 (die Voreinstellung) legt die Stege dorthin, wo sie schon immer lagen. MCP `edit_operation` setzt ihn mit `{"tabs": {"start_offset": 10}}`.

**Eckschleifen und Überschneiden.** Wie bei [Plasma Profile](@/guide/operations/operations-plasma.md) kann eine Außenecke, die den Schnitt um einen angegebenen Winkel oder mehr umlenkt, eine dreieckige oder bogenförmige Schleife im Abfall erhalten, und **overcut** schneidet jede geschlossene Kontur über ihren Anfang hinaus weiter. Sie werden über MCP eingestellt (`corner_loops` und `overcut`), werden bei der Korrektur **In control** abgelehnt und werden mit der Schnittfuge gegen das Teil und seine Nachbarn geprüft. Eine Schleife ohne Platz wird verkürzt oder abgelehnt, wobei die Meldung sie beim Namen nennt.

**An- und Abfahrwege.** Das Lochstechen erfolgt im Abfall. Ein An- oder Abfahrweg, für den neben dem Teil kein Platz ist, wird gekürzt, und bei einem engen Loch erfolgt das Lochstechen in dessen Mitte.

**Vorschübe.** Geben Sie die Schnittdaten für den Werkstoff und die Blechdicke gemäß den Vorgaben zur Düse an. Der voreingestellte Vorschub und die voreingestellte Zeit für das Lochstechen sind nur ein sicherer Ausgangswert.

**Häufige Ablehnungen:** "waterjet profile: no contour to cut" (Wasserstrahl-Konturschnitt: keine Kontur zu schneiden); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (Wasserstrahl-Konturschnitt: die Unterseite des Blechs (...) liegt über seiner Oberseite (...)); "the kerf width must be a positive number (it is ...)" (die Schnittfugenbreite muss eine positive Zahl sein (sie ist ...)); "the cut feed must be a positive number (it is ...)" (der Vorschub beim Schnitt muss eine positive Zahl sein (er ist ...)).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
