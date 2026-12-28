+++
title = "Ihr erstes 4-Achs-Bauteil"
description = "Vier Abflachungen und eine Quernut an einem Rundstab mit der Tormach 770MX und dem microARC 4 fräsen, jeweils eine Fläche pro Teilstellung (3+1)."
weight = 6
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Anleitung fertigt von Anfang bis Ende ein kleines Bauteil auf einer **Tormach 770MX** mit einem Drehtisch **microARC 4**: einen Rundstab mit je einer Abflachung auf vier Flächen und einer Quernut auf einer davon. Die Bearbeitung ist *indexiert*, auch 3+1 genannt: Die A-Achse dreht die Stange auf einen Winkel und hält an, dann läuft ein gewöhnlicher 3-Achs-Schnitt. Die A-Achse dreht sich nie während eines Schnitts.

Sie benötigen die Maschinendatei `tormach-770mx-microarc4.mch` und den Postprozessor `tormach.cps`. Beide werden mit CamCraft ausgeliefert, als Maschine `Tormach 770MX + microARC 4` und als Postprozessor `Tormach PathPilot`.

Begleitdateien im Repository:

- `examples/first-4axis-part.camproj`: das fertige Projekt.
- `examples/models/first-4axis-part.obj`: das Modell des fertigen Bauteils.
- `examples/first-4axis-part.nc`: das Programm, das das Projekt über den Postprozessor ausgibt. Jeder G-Code-Auszug auf dieser Seite ist aus dieser Datei kopiert.

Öffnen Sie das Projekt in der App mit **Open**, oder geben Sie es über die [Befehlszeile](@/guide/automate/cli.md) mit dem Postprozessor aus:

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Die kontinuierliche 4-Achs-Bearbeitung, bei der sich A während des Schnitts dreht, ist eine andere Aufgabe und wird hier nicht durchgegangen. `tormach.cps` gibt sie als Postprozessor aus. Vier von Hand geschriebene Bewegungstests im PathPilot-Simulator bestätigen das Verhalten der CNC-Steuerung. Das ausgegebene kontinuierliche Programm benötigt noch einen Simulatorlauf und eine Prüfung an der Hardware. Siehe [Ihr erstes kontinuierliches 4-Achs-Programm](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md) und [Was der Postprozessor ablehnt](#what-the-post-refuses) weiter unten.

In dieser Anleitung sitzt das Spannfutter auf der linken Seite des Maschinentischs. Zu einem Drehtisch auf der rechten Seite siehe [Ein Drehtisch auf der rechten Seite des Maschinentischs](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Das Bauteil und wie es gespannt wird

Das Rohteil ist ein Rundstab von 3/4 in aus Aluminium 6061, mindestens 2.5 in lang. Spannen Sie ihn so in das Spannfutter des microARC 4, dass er 1.5 in aus den Spannbacken herausragt. Jeder Schnitt ist flach, daher birgt ein erster Lauf nur ein kleines Risiko.

| Arbeitsgang | Teilen | Tool | Schnitt |
|---|---|---|---|
| Abflachung A-90 | `G0 A-90` | T1, flacher Schaftfräser 1/4 in | Eine Abflachung 0.020 in unter der Mantelfläche der Stange |
| Abflachung A0 | `G0 A0` | T1 | Eine Abflachung 0.015 in unter der Mantelfläche auf der oberen Fläche |
| Abflachung A90 | `G0 A90` | T1 | Eine Abflachung 0.018 in unter der Mantelfläche, gegenüber von A-90 |
| Abflachung A180 | `G0 A180` | T1 | Eine Abflachung 0.021 in unter der Mantelfläche, gegenüber von A0 |
| Quernut A0 | `G0 A0` | T2, flacher Schaftfräser 1/8 in | Eine 1/8 in breite Nut quer über die obere Abflachung, 1/2 in vom freien Ende entfernt, 0.030 in unter der Mantelfläche der Stange |

Die Quernut markiert die Fläche, die bei A0 oben lag.

Jede Abflachung hat runde Enden, weil das Werkzeug mit 1/4 in sie in einem Durchgang entlang der Stange fertigt. Auf der Mittellinie einer Abflachung reicht jedes Ende 0.125 in über den Weg der Werkzeugmitte hinaus. Das Modell `first-4axis-part.obj` enthält diese runden Enden.

CamCraft legt nicht für jeden Winkel eine eigene Aufspannung an. Eine Aufspannung enthält alle fünf Arbeitsgänge, und jeder Arbeitsgang hat seine eigene Einstellung für das Teilen. Die Regeln hinter dieser Seite finden Sie unter [Indexierte Bearbeitung](@/guide/multi-axis/indexed.md).

## Maschine, Postprozessor und Einheit

1. **Die Maschine einbinden.** Klicken Sie im Browser auf die Zeile **Machine**. Wählen Sie in der Liste **Library** den Eintrag `Tormach 770MX + microARC 4`. Die Maschine wird sofort eingebunden. Die Maschinendatei gibt einen Drehtisch namens A um X ohne Begrenzung des Verfahrwegs an (PathPilot behandelt A als endlos drehend, ohne Software-Endschalter). Sie gibt außerdem `nose_to_axis` 10.6 an (Zoll, von der Nase der Hauptspindel zur A-Mittellinie am oberen Ende von Z). Die [Prüfung des Schwenkraums beim Teilen](@/guide/multi-axis/checks.md) verwendet diese Zahl.
2. **Den Postprozessor wählen.** Klicken Sie im Browser auf die Zeile **Post** und wählen Sie in der Liste `Tormach PathPilot`.
3. **Die Einheit einstellen.** Wählen Sie auf derselben Seite in der Zeile **Program units** die Option **Inches**. Die Einheit des Dokuments ist auch die Einheit des ausgegebenen Programms, daher beginnt dieses Programm mit `G20`.

## Modell, Rohteil und Werkstücknullpunkt

1. **Das Modell importieren.** Wählen Sie **File** > **Import model…** und dann `examples/models/first-4axis-part.obj`. Eine OBJ-Datei hat keine Einheit, und CamCraft liest ihre Zahlen als Millimeter. Die Seite Stock (Rohteil) zeigt die Modellgröße: 1.5 x 0.75 x 0.75 in. Die Achse der Stange ist die X-Achse. Das freie Ende liegt bei X 0, und die Achse verläuft durch Y 0, Z 0.
2. **Das Rohteil anpassen.** Öffnen Sie das Menü der Gruppe **Setup** (klicken Sie auf ihren Namen unter den Schaltflächen) und wählen Sie {{ <icon name="tree-stock" /> }} **Stock**. Wählen Sie **Box** und **Around the model** und setzen Sie **Add sides**, **Add top** und **Add bottom** auf 0. Jeder Wert gilt, sobald Sie sein Feld verlassen. Das Rohteil ist nun der Quader, in den der Rundstab passt: **Length (X)** 1.5, **Width (Y)** 0.75 und **Height (Z)** 0.75, mit (unter **Position and rotation**) **X center** -0.75, **Y center** 0 und **Z bottom** -0.375. Ein Rohteil vom Typ Cylinder steht immer entlang Z, daher kann es keine Stange entlang X sein. Der Quader berührt die Stange an den vier Flächen, an denen der Auftrag Schnitte ausführt.
3. **Den Werkstücknullpunkt prüfen.** Klicken Sie auf {{ <icon name="tree-wcs" /> }} **Origin**. Lassen Sie **X origin**, **Y origin** und **Z origin** auf 0. Der Werkstücknullpunkt G54 liegt dann am freien Ende der Stange, auf der A-Mittellinie.

Der Werkstücknullpunkt muss auf der A-Mittellinie liegen. `tormach.cps` schreibt jeden Schnitt nach dem Teilen im Koordinatensystem des gedrehten Teils, und das ist nur dann richtig, wenn G54 Y0 und Z0 auf der Linie liegen, um die sich das Teil dreht. An der Maschine:

- Setzen Sie G54 X0 auf die freie Stirnfläche der Stange.
- Setzen Sie G54 Y0 auf die Mittellinie: Tasten Sie die beiden Seiten der Stange mit der Messuhr an und nehmen Sie die Mitte.
- Setzen Sie G54 Z0 auf die Mittellinie: Tasten Sie die Oberseite der Stange an und ziehen Sie den Radius ab, 0.375 in. Z0 ist die Mitte der Stange, nicht ihre Oberseite.
- Markieren Sie bei A0 eine Linie auf der Oberseite der Stange. Die Quernut muss diese Linie schneiden.

## Werkzeuge

Klicken Sie auf {{ <icon name="tools" /> }} **Tools**, dann auf **New...** und **New tool…**. Der Editor beginnt mit einem Schaftfräser. Legen Sie zwei Werkzeuge an:

| Feld | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Vorschub (in/min) | 15 | 8 |

T1 ist ein 1/4 in Schaftfräser mit flacher Stirn. Sein flaches Ende fertigt jede seichte Abflachung in einem Durchgang. T2 ist ein 1/8 in Schaftfräser mit flacher Stirn. Sein Durchmesser entspricht der Breite der Quernut. Behalten Sie die gespeicherten Namen `EM 1/4` und `EM 1/8` aus der Tabelle oben bei.

Wählen Sie für jedes Werkzeug **Add tool**. Der Postprozessor gibt die Werkzeuge in der Reihenfolge der Liste als T1 und T2 aus. Wenn die Werkzeugtabelle Ihrer Maschine andere Nummern verwendet, stellen Sie bei jedem Werkzeug **Tool number** ein (0 nimmt die nächste freie Nummer). Siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md).

## Die fünf Arbeitsgänge

Jeder Arbeitsgang ist ein {{ <icon name="op-slot" /> }} **Slot** aus der Gruppe **2D** des Menübands: ein gerader Durchgang zwischen zwei eingegebenen Punkten. Für jede Zeile der folgenden Tabellen:

1. Fügen Sie einen **Slot** hinzu. Stellen Sie sein **Tool** ein und lassen Sie **Source** auf Stock (Rohteil).
2. Klicken Sie auf **Rename**, geben Sie den Namen ein und wählen Sie **Apply name**.
3. Geben Sie auf der Registerkarte **Geometry** im Abschnitt **Manual** die beiden Enden (**A X**, **A Y**, **B X**, **B Y**) und **Slot width** ein.
4. Stellen Sie auf der Registerkarte **Heights** die drei Höhen und **Stepdown** ein. Stellen Sie für jede Höhe **From** auf **Top of stock** und geben Sie **Offset** ein.
5. Aktivieren Sie auf der Registerkarte **Heights** für eine Fläche, zu der geteilt wird, **Tilted plane (3+2)** und geben Sie **Tool axis A** und **Tool axis B** ein. Lassen Sie **Plane origin X**, **Plane origin Y** und **Plane origin Z** auf 0: Der Nullpunkt der Ebene liegt dann auf der A-Mittellinie. Die Abflachung bei A0 und die Quernut benötigen kein Schwenken.
6. Geben Sie auf der Registerkarte **Feeds** **Feed** und **Plunge feed** ein.
7. Klicken Sie auf {{ <icon name="act-generate" /> }} **Generate**.

Das Teilen für jeden Arbeitsgang:

| Arbeitsgang | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Abflachung A-90 | EM 1/4 | ein | -90 | 0 |
| Abflachung A0 | EM 1/4 | aus | | |
| Abflachung A90 | EM 1/4 | ein | 90 | 0 |
| Abflachung A180 | EM 1/4 | ein | 0 | 180 |
| Quernut A0 | EM 1/8 | aus | | |

Der Schnitt jedes Arbeitsgangs (in Zoll):

| Arbeitsgang | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Abflachung A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Abflachung A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Abflachung A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Abflachung A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Quernut A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Lassen Sie die übrigen Einstellungen auf ihren Standardwerten. Bei einem neuen Arbeitsgang steht **Coolant** auf Flood, daher schreibt das Programm `M8`.

Drei Tatsachen erklären diese Zahlen:

- **Die Rohteiloberseite ist auf jeder Fläche gleich.** Ein geschwenkter Arbeitsgang misst seine Höhen entlang der Werkzeugachse vom Nullpunkt der Ebene aus. Der Nullpunkt der Ebene liegt auf der A-Mittellinie, und der Rohteilquader ist darauf zentriert. Daher liegt die Oberseite des Rohteils auf allen vier Flächen 0.375 in von der Mittellinie entfernt. Jede Abflachung verwendet einen anderen unteren Versatz.
- **Die Nutenden werden in der geschwenkten Ebene eingegeben.** Bei A-90, A90 und A 0 B 180 ist das X der Ebene das X der Maschine, entlang der Stange. Verwenden Sie den X-Bereich für diese Fläche und setzen Sie Y an beiden Enden auf null.
- **Die Fläche gegenüber der Oberseite ist A 0, B 180.** Die Seite akzeptiert **Tool axis A** nur von -90 bis 90; ein Winkel außerhalb von `-90..90` wird mit einer Meldung abgelehnt, die ihn benennt und auf A 0, B 180 verweist. Geben Sie für diese Fläche A 0 und B 180 ein. Die Maschinenprüfung und der Postprozessor lesen diese Lage als A180.

Ein geschwenkter Arbeitsgang akzeptiert eingegebene Geometrie oder ein ganzes Modell. Eine ausgewählte Fläche oder Kante lehnt er ab: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (eine geschwenkte Ebene kann noch nicht zu einer ausgewählten Geometrie teilen – wählen Sie stattdessen ein ganzes Modell). Deshalb verwendet dieses Teil eingegebene Nuten.

<a id="check-it"></a>

## Prüfen

Klicken Sie auf {{ <icon name="act-show-paths" /> }} **Paths** und sehen Sie sich jede Werkzeugbahn an: ein Durchgang entlang jeder der vier Flächen und ein Durchgang quer über die Oberseite.

Wenn Sie den Postprozessor ausführen, führt CamCraft diese Prüfungen am Programm mit Teilen aus:

- **Die Maschinenprüfung.** Jeder A-Winkel muss innerhalb des Verfahrwegs liegen, den die Maschinendatei angibt.
- **Der Schwenkbereich beim Teilen.** Vor jedem Teilen hebt das Programm Z an das obere Ende des Verfahrwegs. Die Prüfung stellt sicher, dass die Werkzeugspitze mit 5 mm Reserve außerhalb des Radius liegt, den das Rohteil und das Teil beim Drehen von A überstreichen. Sie verwendet `nose_to_axis` aus der Maschinendatei. Ihr Spannfutter und dessen Spannbacken kennt sie nicht. Außerdem muss sie wissen, wo G54 bezogen auf die A-Mittellinie liegt. Klicken Sie in der Aufspannung auf die Zeile **Machine** und aktivieren Sie **This setup states its WCS origin from the rotary pivot**. X, Y und Z beginnen bei 0: G54 Y0 Z0 liegt in diesem Auftrag auf der A-Mittellinie, behalten Sie diese Werte also bei. Ohne diese Angabe lehnt der Postprozessor die Ausgabe ab (`rotary pivot not stated`).
- **Schaft und Werkzeugaufnahme.** Schaft und Werkzeugaufnahme des Werkzeugs werden entlang der geschwenkten Bewegungen gegen das Rohteil und das Teil geprüft.

Die Rohteildarstellung kann den Materialabtrag durch das geschwenkte Werkzeug anzeigen. Die Rohteilbewertung beurteilt ein geschwenktes Programm nicht. Ein Bild aus {{ <icon name="act-simulate" /> }} **Simulate** ist keine Prüfung auf Konturverletzungen. **Deviate** und das Ergebnis des Postprozessors melden, dass das Rohteil nicht beurteilt wurde. Das Ergebnis des Postprozessors lautet:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Das ist eine Aussage, dass das Rohteil nicht beurteilt wurde. Es bedeutet nicht, dass die Prüfung bestanden ist. Der Postprozessor gibt das Programm trotzdem aus. Der Nachweis für dieses Teil erfolgt mit dem PathPilot-Simulator und einem Luftschnitt, siehe unten. Siehe [Prüfungen](@/guide/multi-axis/checks.md).

## Das Programm mit dem Postprozessor ausgeben

Klicken Sie auf {{ <icon name="act-post" /> }} **Post** und speichern Sie `first-4axis-part.nc`. Die Statuszeile meldet die fünf Arbeitsgänge und wiederholt die Warnung "did not judge" (nicht beurteilt). Um zu jedem Satz einen Kommentar zu erhalten, aktivieren Sie zuerst auf der Seite Post (Postprozessor) **Explain G-code (add a comment to each block)**.

Das Programm beginnt in Zoll, wechselt auf T1 und führt das erste Teilen aus:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Lesen Sie es in dieser Reihenfolge:

- **Das Teilen.** `G53 G0 Z0` hebt Z an das obere Ende des Verfahrwegs. Dann dreht `G0 A-90` den Rundtisch, allein in seiner Zeile. Keine Schnittbewegung enthält ein A-Wort.
- **Die zwei Hinweise** vor dem ersten Teilen teilen dem Bediener mit, wo G54 liegen muss und dass das Programm keinen Klemmcode schreibt. Der microARC 4 hat keine Klemmung.
- **Der Schnitt.** Nach dem Teilen ist Z der Abstand von der Mittellinie. Bei A-90 verfährt die Werkzeugmitte bei Z0.355 von X-0.9 nach X-0.4. Die Mantelfläche der Stange bei Z0.375 ist die Oberseite des Rohteils.
- Die Hauptspindel bleibt eingeschaltet. Die vier Abflachungen verwenden T1 mit 6000 rpm. Dazwischen schreibt das Programm kein `M5`, kein neues `S6000 M3` und kein `M9`. Nur beim Teilen wird Z an das obere Ende des Verfahrwegs gehoben.

Jedes Teilen bringt die zugehörige Fläche zum Werkzeug. Vergleichen Sie bei jeder Abflachung die X-Endpunkte und die Z-Höhe in den beiden `G1`-Zeilen. Y bleibt null, weil jeder Durchgang entlang der Mitte seiner Fläche verläuft. Der Postprozessor gibt die Lage A 0, B 180 als A180 aus.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Für die Quernut wird auf T2 gewechselt. Der Werkzeugwechsel beginnt mit `G30`, und ein `G30` ohne Achswörter fährt jede Achse auf die gespeicherte G30-Position, auch A. Deshalb gibt der Arbeitsgang sein Teilen nach dem Werkzeugwechsel erneut an:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Die Nut wird in Schritten von 0.010 in bis auf Z0.345 gefräst, und das Programm endet mit Z am oberen Ende des Verfahrwegs. Es schreibt am Ende kein `G30` und keine A-Bewegung. Der letzte Arbeitsgang liegt bei A0, daher bleibt der Rundtisch bei A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Im PathPilot-Simulator nachweisen

Die Rohteilsimulation von CamCraft beurteilt dieses Programm nicht. Führen Sie es daher zuerst in einem PathPilot-Simulator aus, bevor Sie es an der Maschine ausführen. PathPilot HUB von Tormach hat einen 770MX-Simulator.

1. Starten Sie einen 770MX-Simulator. Wählen Sie in den Einstellungen von PathPilot den microARC 4 als 4. Achse aus. Die Dokumente von Tormach zum microARC 4 beschreiben die Schritte.
2. Tragen Sie T1 und T2 in die Werkzeugtabelle ein, jeweils mit einer Länge.
3. Setzen Sie G54 so, dass das Programm Platz hat: Z0 ist die Mitte der Stange, und die Schnitte liegen bei etwa Z0.36.
4. Laden Sie `first-4axis-part.nc` und führen Sie es aus.

Prüfen Sie diese Punkte:

- Das Programm wird ohne Fehler geladen und läuft bis `M30`.
- Es gibt fünf Zeilen zum Teilen, in dieser Reihenfolge: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` ist die Zeile vor jedem Teilen, und Z steht am oberen Ende des Verfahrwegs, wenn A dreht.
- A dreht nur in einer eigenen Zeile. Die A-Position ändert sich während einer `G1`-Bewegung nicht.
- Bei jedem A-Winkel folgt die Abflachung dem X-Bereich und der Z-Höhe für diese Fläche.

## An der Maschine

Der Simulator zeigt weder Ihr Spannfutter noch Ihre Werkzeuglängen noch die Richtung, in die sich Ihr Rundtisch dreht. Führen Sie diese Schritte in dieser Reihenfolge aus:

1. **Die A-Richtung prüfen.** Führen Sie in MDI, mit dem Werkzeug weit genug entfernt, von A0 aus `G0 A90` aus. Die Seite der Stange, die Ihnen zugewandt war (die Vorderseite), muss nach oben kommen. Kommt die Rückseite nach oben, halten Sie an: Die Richtung ist für diesen Postprozessor umgekehrt. Führen Sie das Programm nicht aus.
2. **Die Spannzangenmutter gegen das Spannfutter prüfen.** Die Abflachung A90 reicht am weitesten zum Spannfutter hin. Ihre Werkzeugmitte erreicht X-1 bei Z0.357. Prüfen Sie an dieser Position den Sicherheitsabstand der Mutter, wobei die Stange 1.5 in aus den Spannbacken ragt.
3. **Den Störkreis oben in Z prüfen.** Verfahren Sie Z im Tippbetrieb ganz nach oben (`G53 G0 Z0`) und stellen Sie sicher, dass Werkzeugspitze und Spannmutter bei einer vollen Umdrehung von A an Stange, Spannfutter und Spannbacken frei vorbeigehen. Die Störkreisprüfung beim Teilen kennt nur das Rohteil und das Teil.
4. **Ihre G30-Position kennen.** Jeder Werkzeugwechsel fährt zur gespeicherten G30-Position, und A kann dort drehen. Belassen Sie das gespeicherte G30 Z am oberen Ende des Verfahrwegs und stellen Sie sicher, dass das Werkzeug beim gespeicherten A vom Teil frei ist.
5. **Zuerst ein Luftschnitt.** Verschieben Sie G54 Z um 1 in nach oben und lassen Sie das Programm mit niedrig eingestelltem Vorschub- und Eilgang-Override im Einzelsatz laufen. Beobachten Sie jede `G0 A`-Zeile.
6. **Schnitt.** Setzen Sie dann G54 Z zurück und führen Sie den Schnitt am Teil aus. Halten Sie eine Hand an der Taste für den Vorschub-Halt. Messen Sie bei X-0.68 in über die Flächen A-90 und A90 0.712 in. Messen Sie bei X-0.35 in über die Flächen A0 und A180 0.714 in.

<a id="what-the-post-refuses"></a>

## Was der Postprozessor ablehnt

Beim Teilen dreht der Postprozessor `tormach.cps` die Achse A zwischen den Arbeitsgängen. Er gibt auch einen Arbeitsgang aus, der A während des Schnitts dreht (kontinuierliche 4-Achs-Bearbeitung, zum Beispiel Rotary Parallel): A zählt über 360 hinaus weiter, und die Bewegungen, die A drehen, laufen in `G93`. Die folgenden Fälle lehnt er ab, benennt dabei den jeweiligen Fall und schreibt keine Datei:

| Fall | Die Ablehnung enthält |
|---|---|
| A ändert sich innerhalb eines Arbeitsgangs, aber die Maschinendatei gibt keine A-Vorschubrate an | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A dreht fortlaufend in eine Richtung über den A-Verfahrweg hinaus (A zählt weiter, PathPilot setzt den Zähler nicht zurück) | `A counts on through 360` |
| Ein Schwenken, das eine A-Achse um X nicht ausführen kann (eine Neigung in B oder C) | `the A axis about X cannot reach it` |
| Ein A-Winkel außerhalb des Verfahrwegs der Maschinendatei | `is beyond the A axis travel` |
| Ein Bogen in einem Arbeitsgang mit Teilen | `arc on an indexed A` ... `the indexed frame posts lines only` |

Die kontinuierliche 4-Achs-Ausgabe für den microARC 4 wird unterstützt. Vier von Hand geschriebene Bewegungstests im PathPilot-Simulator bestätigen das Verhalten der CNC-Steuerung. Das vom Postprozessor ausgegebene kontinuierliche Programm braucht noch einen Simulatorlauf und eine Prüfung an der Hardware. Fahren Sie ein kontinuierliches Programm langsam im Luftschnitt, bevor Sie damit einen Schnitt ausführen.

Weitere Grenzen der Bearbeitung mit Teilen zum heutigen Stand:

- Der Arbeitsgang Drill für den Bohrer lässt kein Schwenken zu, daher ist eine Bohrung auf einer Seitenfläche kein Bearbeitungszyklus zum Bohren. Siehe [Bearbeitung mit Teilen](@/guide/multi-axis/indexed.md).
- Die Rohteilsimulation beurteilt ein geschwenktes Programm nicht (siehe oben).

## Noch hinzuzufügende Bilder

Die Aufnahme der Benutzeroberfläche im Headless-Modus ist verfügbar. Diese Bilder für die Anleitung müssen noch aufgenommen und geprüft werden:

- Die Stange, der Rohteilquader und der Werkstücknullpunkt auf der A-Mittellinie.
- Die Registerkarte Heights mit angehaktem **Tilted plane (3+2)** für Flat A90.
- Die fünf Werkzeugbahnen bei eingeschaltetem **Paths**.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
