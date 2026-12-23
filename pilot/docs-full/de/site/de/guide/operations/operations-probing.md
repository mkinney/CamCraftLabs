+++
title = "Antasten"
description = "Der Arbeitsgang Probe (Messtaster): was er findet, seine Einstellungen und Standardwerte, was er in das Programm schreibt und die Schutzprüfungen rund um den Taststift."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für **Probe** in der Gruppe **Drilling** des Menübands der [Arbeitsgänge](@/guide/operations/_index.md). Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, steht unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (in Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min).

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

## Messtaster (Probe)

<!-- catalog:examples:start -->
**Beispielfälle**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Ansicht eines Messtasters, der eine Fläche anfährt, misst und zurückzieht.](../../../operation-paths.svg#Probe)

**Zweck:** das Bauteil auf der Maschine mit einem schaltenden Messtaster in der Arbeitsspindel messen und entweder aus dem Gefundenen einen Werkstücknullpunkt setzen oder das Bauteil gegen das Modell prüfen. Es wird kein Schnitt ausgeführt und kein Rohteil abgetragen.

**Das Werkzeug.** Ein schaltender Messtaster; alles andere wird abgelehnt: "a probe operation mounts a touch probe, not a ..." (ein Messtaster-Arbeitsgang verwendet einen schaltenden Messtaster, kein anderes Werkzeug). Der Durchmesser der Tastkugel ist der Durchmesser des Werkzeugs.

**Auswahl.** Ein Feature auf der Registerkarte Geometry liefert die Ausgangswerte für den Arbeitsgang; die Auswahl schreibt den Modus, die Richtungen und den erwarteten Kontakt, und ein einziges Rückgängig nimmt dies zurück:

- eine ebene Fläche: eine **Face**-Antastung entgegen ihrer nach außen gerichteten Normalen;
- eine gerade Kante: eine **Edge**-Antastung an der Seitenfläche darunter;
- eine Ecke: ein **Outside corner**, eine Antastung in X und eine Antastung in Y;
- eine runde senkrechte Wand oder ein runder Rand: ein **Bore centre** oder **Boss centre**.

Was der Messtaster nicht zuverlässig antasten kann, wird abgelehnt: "the picked face is not planar - a face touch needs a flat face" (die gewählte Fläche ist nicht eben - eine Flächenantastung braucht eine ebene Fläche); "the picked face looks down - the stylus only descends in Z; probe it from a side" (die gewählte Fläche zeigt nach unten - der Taststift fährt in Z nur abwärts; tasten Sie sie von einer Seite an); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (die gewählte Fläche steht schräg zu X, Y und Z - ein Messtaster tastet entlang einer Achse an); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (die gewählte Wand ist nicht senkrecht (ein Kegel, eine Verrundung oder eine geneigte Wand) - die Mitte einer Bohrung oder eines Zapfens wird an einer senkrechten runden Wand ermittelt).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Find (Suchen) | Face (Edge, Outside corner, Bore centre, Boss centre, Rectangular boss / web, Rectangular pocket / slot): Fläche (Kante, Außenecke, Bohrungsmitte, Zapfenmitte, Rechteckzapfen / Rippe, Rechtecktasche / Nut) |
| Geometrie | Touch toward (Antasten in Richtung) | -Z (Ecke: Antastrichtungen in X und Y, +Y für Y) |
| Geometrie | Radius (Bohrung / Zapfen) | 10 |
| Geometrie | Length in X / Width in Y: Länge in X / Breite in Y (Rechteck) | 0 / 0 (0 überspringt diese Achse) |
| Geometrie | Expected contact X / Y / Z: Erwarteter Kontakt X / Y / Z | 0, 0, 0 (die Auswahl setzt ihn) |
| Höhen | Clearance (safe plane): Sicherheitshöhe (sichere Ebene) | 25 über der Oberseite des Rohteils |
| Durchgänge | Approach clearance (Sicherheitsabstand beim Anfahren) | 5 |
| Durchgänge | Probe distance (Messtasterweg) | 1 |
| Durchgänge | Back-off (Rückzug) | 1 |
| Durchgänge | Depth below edge / Corner inset (Tiefe unter der Kante / Einrückung von der Ecke) | 3 / 5 |
| Feeds (Vorschübe) | Seek feed / Measure feed (Suchvorschub / Messvorschub) | 300 / 30 |
| Maschine | Ergebnis | Set G54 (Report and stop, Set G54 bis G59) |
| Maschine | Tolerance (Toleranz) | 0.5 |

Jede Antastung besteht aus einer schnellen Suchfahrt, einem Rückzug und einem erneuten, langsamen Antasten zum Messen; eine Mitte ist der Mittelwert der Antastungen an gegenüberliegenden Wänden. Ein **rechteckiger Zapfen** (oder eine Rippe) wird von außen nach innen angetastet, mit zwei Antastungen in X und zwei in Y; eine **rechteckige Tasche** (oder eine Nut) wird in ihrer Mitte angefahren und nach außen angetastet. Ein Maß von 0 überspringt seine Achse, sodass eine Rippe oder eine Nut nur in einer Achse angetastet wird. Ein Rechteck liefert außerdem den Maßfehler in jeder angetasteten Achse: den Abstand zwischen den beiden Schaltpunkten abzüglich des Nennabstands (die Tastkugel hebt sich heraus). Ein positiver Wert bedeutet ein größeres Merkmal. Der Maßfehler wird nur gemeldet; **Tolerance** gilt für die Mitte. **Probe distance** ist eine Suchgrenze hinter dem erwarteten Kontakt, kein Ziel: Der Messtaster hält dort an, wo er berührt, und löst einen Alarm aus, wenn bis dahin nichts schaltet.

**Was geschrieben wird.** Der Postprozessor schreibt jede Antastung als Antastbewegung (Skip), den Rückzug als inkrementale Bewegung von dort aus, wo der Taststift geschaltet hat, und die Bewegungen zwischen den Antastungen als geschützte Bewegungen, die bei einem unerwarteten Kontakt anhalten. Dann folgt das Ergebnis: Mit **Set G54..G59** wird die gefundene Position in diesen Werkstücknullpunkt geschrieben; mit **Report and stop** wird nichts gesetzt. In beiden Fällen hält eine gefundene Position, die weiter als **Tolerance** vom Modell entfernt ist, das Programm mit einer Meldung an, und eine Antastung, die nichts findet, löst einen Alarm aus.

**Die Werte, die ein Tormach-Programm (PathPilot) meldet.** Alle Werte stehen in der Einheit des Programms (Zoll in einem G20-Programm, mm in einem G21-Programm). Jeder Wert hat in der Statusanzeige eine `DEBUG`-Zeile, die die Einheit nennt; das Programm hält dafür nicht an.

| Parameter | Find (Suchen) | Wert |
|---|---|---|
| `#190`, `#191` | jeder Modus | die Abweichung jeder gefundenen Achse, in der Reihenfolge X, Y, Z: die gefundene Position minus die erwartete Position. Eine Bohrung oder ein Zapfen liefert den Mittenfehler in X (`#190`) und in Y (`#191`) |
| `#192` | Bore centre (Bohrungsmitte), Boss centre (Zapfenmitte), ein in X und Y angetastetes Rechteck | der Durchmesserfehler (oder Maßfehler) in X: der über die Antastungen in X gemessene Durchmesser minus das Doppelte von **Radius**, oder bei einem Rechteck die gemessene Länge minus **Length in X** |
| `#193` | Bore centre (Bohrungsmitte), Boss centre (Zapfenmitte), ein in X und Y angetastetes Rechteck | der Durchmesserfehler (oder Maßfehler) in Y, ebenso über die Antastungen in Y |

Ein positiver Durchmesserfehler bedeutet eine Bohrung oder einen Zapfen, die bzw. der größer als das Nennmaß ist. Der Durchmesser ist der Abstand zwischen den beiden gegenüberliegenden Schaltpunkten plus den Durchmesser der Tastkugel (Bohrung) oder minus diesen (Zapfen). Der Kugeldurchmesser ist der Durchmesser des Messtaster-Werkzeugs. Der Durchmesserfehler wird nur gemeldet: Für ihn gilt keine Toleranz, und er ändert nie einen Werkstücknullpunkt. Der Maßfehler eines Rechtecks ist derselbe Wert über seine beiden gegenüberliegenden Antastungen, und seine `DEBUG`-Zeile lautet ebenfalls `DIA ERROR`. Ein nur in einer Achse angetastetes Rechteck (eine Rippe oder eine Nut) hat eine gefundene Achse: Seine Abweichung ist `#190` und sein Maßfehler ist `#191`.

Die Postprozessoren für Fanuc, Haas, Sinumerik, Mazak, Doosan DNM und Tormach schreiben das Antasten. Die Postprozessoren für Heidenhain und Carvera lehnen das Antasten ab. Ein Postprozessorskript, das keine Antastbewegung schreiben kann, wird abgelehnt, und die Meldung nennt es beim Namen ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (Antasten: Dieses Postprozessorskript definiert onProbeMove nicht - es kann keine Antastbewegung (Skip) schreiben, daher wird der Messtaster-Arbeitsgang abgelehnt)). Der Postprozessor für Tormach meldet die Maßfehler einer Bohrung, eines Zapfens und eines Rechtecks. Die anderen Postprozessoren setzen oder prüfen nur die Mitte.

**Die Schutzprüfungen.**

- Jede Bewegung des Taststifts wird gegen das Modell geprüft: Eine Kugel, die irgendwo vor oder nach dem erwarteten Kontakt dem Bauteil näher als ihr Radius kommt, ist ein Taststift, der durch Werkstoff gefahren wird; dies wird als Konturverletzung markiert, und der Postprozessor wird angehalten. Ein modellierter Körper des Messtasters wird oberhalb des Taststifts ebenfalls geprüft.
- Ein Messtasterweg über 2 mm wird markiert ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (Messtasterweg bei der genannten Bewegung: Die Suche kann so weit über den erwarteten Kontakt hinauslaufen, mehr als der Überlauf, der einem Taststift zugetraut wird (der Postprozessor wird nicht angehalten))).

**Häufige Ablehnungen:** "the back-off must not exceed the approach clearance" (der Rückzug darf den Sicherheitsabstand beim Anfahren nicht überschreiten); "probe feeds must be positive and the measuring feed no faster than the seek" (die Vorschübe des Messtasters müssen positiv sein, und der Messvorschub darf nicht schneller als der Suchvorschub sein); "an edge is probed along X or Y, not Z" (eine Kante wird entlang X oder Y angetastet, nicht entlang Z); "a corner takes one X touch and one Y touch" (eine Ecke braucht eine Antastung in X und eine in Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (eine Bohrung mit diesem Radius bietet keinen Platz für die Tastkugel und ihren Rückzug); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (ein rechteckiger Zapfen oder eine rechteckige Tasche braucht ein Maß in X oder in Y; der Wert Null überspringt eine Achse); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (eine Tasche mit dieser Breite in X bietet keinen Platz für die Tastkugel und ihren Rückzug); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (die sichere Ebene in Z liegt nicht um die Tastkugel und den Anfahrweg über dem angetasteten Feature); "the probe tolerance must be positive" (die Toleranz beim Antasten muss positiv sein); "the work offset to set must be one of G54..G59" (der zu setzende Werkstücknullpunkt muss einer der genannten sein).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
