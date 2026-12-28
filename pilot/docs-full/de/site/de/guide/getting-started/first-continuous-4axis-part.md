+++
title = "Ihr erstes kontinuierliches 4-Achs-Programm"
description = "Ein Rotary-Parallel-Programm auf der Tormach 770MX und dem microARC 4 einrichten, mit dem Postprozessor ausgeben und im Luftschnitt fahren, wobei die A-Achse während der Vorschubbewegungen dreht."
weight = 7
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Anleitung führt eine kleine Aufgabe von Anfang bis Ende auf einer **Tormach 770MX** mit einem Rundtisch **microARC 4** durch: einen Rotary-Parallel-Durchgang entlang eines Rundstabs. Die Bearbeitung ist *kontinuierliche* 4-Achs-Bearbeitung: Die A-Achse dreht innerhalb des Arbeitsgangs, und bei manchen Vorschubbewegungen dreht sie gleichzeitig mit X, Y und Z. Zur Bearbeitung mit *Teilen*, bei der A vor jedem Schnitt anhält, siehe [Ihr erstes 4-Achs-Teil](@/guide/getting-started/first-4axis-part.md).

**Fahren Sie dieses Programm im Luftschnitt, bevor Sie damit einen Schnitt an einer Stange ausführen.** Die Anleitung geht einen Lauf im PathPilot-Simulator und einen Luftschnitt ohne Stange im Spannfutter durch und erst danach einen Schnitt. Diese beiden Läufe belegen, was ein kontinuierliches Programm zuerst belegen muss: dass die CNC-Steuerung die A-Wörter, die `G93`-Vorschübe und die Rückkehr zu `G94` so liest, wie der Postprozessor sie geschrieben hat.

Die Stange reicht über das Modell hinaus in die Spannbacken des Spannfutters. Rotary Parallel lässt deshalb die futterseitige Stirnfläche des Modells unbearbeitet: Ein Durchgang diese Fläche hinunter wäre ein Schnitt durch die Stange. Siehe [Die futterseitige Stirnfläche](#the-chuck-side-end-face).

Die kontinuierliche Ausgabe von `tormach.cps` wurde anhand von vier Testbewegungen im PathPilot-Simulator geschrieben. Bisher wurde noch kein vollständiges Programm im Simulator oder auf einer Maschine ausgeführt.

Sie benötigen die Maschinendatei `tormach-770mx-microarc4.mch` und den Postprozessor `tormach.cps`. Beide werden mit CamCraft ausgeliefert, als Maschine `Tormach 770MX + microARC 4` und als Postprozessor `Tormach PathPilot`.

Begleitdateien im Repository:

- `examples/first-continuous-4axis-part.camproj`: das fertige Projekt.
- `examples/models/first-continuous-4axis-part.obj`: das Modell.
- `examples/first-continuous-4axis-part.nc`: das Programm, das das Projekt über den Postprozessor ausgibt. Jeder G-Code-Auszug auf dieser Seite ist aus dieser Datei kopiert.

Öffnen Sie das Projekt in der App mit **Open**, oder geben Sie es über die [Befehlszeile](@/guide/automate/cli.md) mit dem Postprozessor aus:

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

In dieser Anleitung sitzt das Spannfutter auf der linken Seite des Maschinentischs. Zu einem Drehtisch auf der rechten Seite siehe [Ein Drehtisch auf der rechten Seite des Maschinentischs](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Die Aufgabe und die Einspannung der Stange

Das Rohteil ist ein Rundstab mit 3/4 in im Spannfutter des microARC 4, der 2 in aus den Spannbacken herausragt. Das Modell ist ein einfacher Zylinder mit 0.680 in Durchmesser und 1.25 in Länge am freien Ende der Stange. Ein einziger Arbeitsgang, ein Rotary-Parallel-Durchgang mit einem 1/8 in Schaftfräser als Kugelkopffräser, übernimmt das Schlichten des Modells.

![Seiten- und Stirnansicht der Stange im Spannfutter: G54 X0 an der Stirnfläche am freien Ende, Y0 und Z0 auf der A-Mittellinie und das Modell als gestrichelter Umriss.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Die Stangenachse ist die X-Achse, weil der microARC 4 um X dreht. Der Werkstücknullpunkt G54 liegt am freien Ende der Stange auf der A-Mittellinie.

## Maschine, Postprozessor und Einheit

1. **Maschine einrichten.** Klicken Sie im Browser auf die Zeile **Machine**. Wählen Sie in der Liste **Library** den Eintrag `Tormach 770MX + microARC 4`.
2. **Den Postprozessor wählen.** Klicken Sie im Browser auf die Zeile **Post** und wählen Sie in der Liste `Tormach PathPilot`.
3. **Einheit festlegen.** Wählen Sie auf derselben Seite in der Zeile **Program units** die Option **Inches**. Dieses Programm beginnt mit `G20`.

Die Maschinendatei macht vier Angaben zur A-Achse. Vergleichen Sie jede davon mit Ihrer Maschine, bevor Sie einem Programm vertrauen:

| In der Maschinendatei | Wert | Wer die Angabe verwendet |
|---|---|---|
| Ein Rundtisch um X | `axis` 1, 0, 0 | Die vom Arbeitsgang aus dem Modell ermittelte Achse muss auf dieser Linie liegen. Der ausgegebene Buchstabe ist A. |
| A-Verfahrweg | Nicht angegeben | Die mitgelieferte Datei lässt fortlaufende A-Zählwerte zu. Sie liefert weder für die Maschinenprüfung noch für den Postprozessor eine Grenze der A-Position. |
| `nose_to_axis` | 10.6 (Zoll) | Die [Störkreisprüfung beim Teilen](@/guide/multi-axis/checks.md). Es ist der Katalogabstand von der Nase der Arbeitsspindel zur A-Mittellinie am oberen Ende von Z. |
| A `max_normal_speed` | 360 (Grad pro Minute) | Der Postprozessor begrenzt jede Drehung von A auf diese Rate. Eine Maschinendatei ohne A-Vorschubrate wird abgelehnt. |

Die A-Vorschubrate von 360 Grad pro Minute ist die Rate, mit der der PathPilot-Simulator die Testbewegungen ausgeführt hat. Sie ist keine Angabe von Tormach. Der A-Verfahrweg ist sowohl in der mitgelieferten Datei als auch in diesem Beispielprojekt nicht angegeben. Damit sind weder die Einstellungen von PathPilot noch die Kabel und Vorrichtungen der Maschine überprüft. Wenn Ihre Maschine andere Werte hat, bearbeiten Sie eine Kopie der Maschinendatei: siehe [Maschinentypen](@/guide/check-and-post/machines.md).

## Modell, Rohteil und Werkstücknullpunkt

1. **Modell importieren.** Wählen Sie **File** > **Import model…** und dann `examples/models/first-continuous-4axis-part.obj`. Eine OBJ-Datei hat keine Einheit, und CamCraft liest ihre Zahlen als Millimeter. Die Achse des Modells ist die X-Achse. Sein freies Ende liegt bei X 0, und die Achse verläuft durch Y 0, Z 0.
2. **Rohteil festlegen.** Öffnen Sie das Menü der Gruppe **Setup** (klicken Sie auf ihren Namen unter den Schaltflächen) und wählen Sie {{ <icon name="tree-stock" /> }} **Stock**. Wählen Sie **Box** und **Fixed size**. Geben Sie für **Length (X)** 2, für **Width (Y)** 0.75 und für **Height (Z)** 0.75 ein, dann unter **Position and rotation** **X center** -1, **Y center** 0 und **Z bottom** -0.375. Jeder Wert gilt, sobald Sie sein Feld verlassen. Der Quader entspricht dem 2 in langen Stück der Stange, das aus den Spannbacken herausragt. Ein Rohteil vom Typ Cylinder steht immer entlang Z und kann daher keine Stange entlang X sein.
3. **Werkstücknullpunkt prüfen.** Klicken Sie auf {{ <icon name="tree-wcs" /> }} **Origin**. Belassen Sie **X origin**, **Y origin** und **Z origin** auf 0.

Sie teilen CamCraft nicht mit, wo sich der Rundtisch befindet. Ein Arbeitsgang für den Rundtisch ermittelt die Rotationsachse aus dem Modell, und diese Achse muss auf der Linie der A-Achse der Maschine liegen. Der Postprozessor dreht dann jeden Punkt um den Werkstücknullpunkt. Daher müssen G54 Y0 und Z0 auf der Linie liegen, um die sich der Tisch dreht. An der Maschine:

- Setzen Sie G54 X0 auf die freie Stirnfläche der Stange.
- Die A-Mittellinie in Y ermitteln: Tasten Sie mit der Messuhr die beiden Seiten eines Rundstabs im Spannfutter an und nehmen Sie die Mitte. Setzen Sie dort G54 Y0.
- Die A-Mittellinie in Z ermitteln: Tasten Sie die Oberseite der Stange an und ziehen Sie ihren Radius, 0.375 in, ab. Setzen Sie dort G54 Z0. Z0 ist die Mitte der Stange, nicht ihre Oberseite.
- Zur Kontrolle: Drehen Sie A um 180 Grad und messen Sie die Stange erneut mit der Messuhr. Wenn sich die beiden Anzeigen unterscheiden, hat die Stange im Spannfutter keinen genauen Rundlauf, und die Hälfte der Differenz ist der Fehler Ihrer Mittellinie.
- Setzen Sie A dort auf 0, wo Sie es haben möchten. Diese Aufgabe hat kein Merkmal, das einen bestimmten Winkel erfordert, aber die erste A-Bewegung des Programms ist im Absolutmaß.

## Das Werkzeug

Verwenden Sie einen 1/8 in Schaftfräser als Kugelkopffräser. Seine gerundete Spitze folgt den radialen Berührpunkten des Durchgangs. Rotary Parallel plant auch mit einem flachen Schaftfräser oder einem Torusfräser, aber ein solches Programm kann noch nicht über den Postprozessor ausgegeben werden: Was dabei vom Rohteil stehen bleibt, wird nicht gemessen. Für ein Teil, an dem Sie den Schnitt ausführen wollen, verwenden Sie das Werkzeug mit Kugelkopf.

Klicken Sie auf {{ <icon name="tools" /> }} **Tools**, dann auf **New...** und **New tool…**. Stellen Sie **Type** auf **Ball nose** und geben Sie diese Werte ein:

| Feld | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Vorschub (in/min) | 8 |

Wählen Sie **Add tool**. Die Drehzahl und die Vorschübe in diesem Projekt sind die Zahlen des Beispiels. Sie sind keine Empfehlung für Ihre Maschine, Ihr Werkzeug oder Ihren Werkstoff.

Die Schneidenlänge ist größer als der Radius der Stange, 0.375 in, weil das Werkzeug an der Stirnfläche am freien Ende bis zur A-Mittellinie hinunterfährt. Siehe [Prüfen](#check-it).

## Der Arbeitsgang

Fügen Sie aus der Gruppe **Multi-axis** des Menübands einen Arbeitsgang {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** hinzu. Setzen Sie dessen **Tool** auf `BN 1/8`, den Schaftfräser in der Ausführung als Kugelkopffräser, und dessen **Source** auf das Modell, `first-continuous-4axis-part`. Klicken Sie auf **Rename**, geben Sie `Journal` ein und wählen Sie **Apply name**. Stellen Sie dann diese Werte ein:

| Registerkarte | Einstellung | Wert |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (**Auto** ausschalten) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | ein |

Klicken Sie auf {{ <icon name="act-generate" /> }} **Generate**.

Diese Punkte erklären die Zahlen:

- **Die Sicherheitshöhe ist ein Radius.** Rotary Parallel liest **Clearance Z** als Abstand von der Achse der Stange. 0.875 in liegt 1/2 in außerhalb der Mantelfläche der Stange. Das Werkzeug fährt auf diesen Radius hinaus, bevor sich A zwischen zwei Durchgängen dreht.
- **Die obere und die untere Höhe erfassen die ganze Stange.** **Bottom Z** ist der tiefste Punkt, an dem das Werkzeug die Stange in ihrer Lage berührt. Bei -0.375 laufen die Durchgänge ganz um die Stange herum. Ein Bottom Z oberhalb der Achse beschränkt den Schnitt auf den oberen Bogen der Stange.
- **Die Toleranz und der Zeilenabstand sind grob.** Sie halten das Programm für einen ersten Lauf kurz (2871 Zeilen). Sie ergeben keine gute Oberfläche.

Diese Punkte grenzen die anderen kontinuierlichen Arbeitsgänge voneinander ab:

- **Rotary Contour** führt ringförmige Schnitte um eine Stange aus, die auf ihrer Achse steht. Eine Stange, die längs X liegt, lehnt es ab und verweist auf Rotary Parallel.
- **Rotary Offset** dient zum Schruppen in Ringen um die Stange. Jede Ebene, in der ein Schnitt erfolgt, braucht zwei Umdrehungen von A. Die mitgelieferte Maschinendatei erlaubt jetzt fortlaufende A-Werte, daher gilt die frühere Ablehnung wegen des Verfahrwegs von -360..360 nicht mehr. Diese Anleitung verwendet Rotary Parallel für ihren Durchgang zum Schlichten. Ein Maschinenlauf mit Rotary Offset ist hier nicht nachgewiesen.
- Kein Arbeitsgang wickelt eine Zeichnung (Text oder ein Muster aus Nuten) um einen Zylinder. Siehe [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Prüfen

Klicken Sie auf {{ <icon name="act-show-paths" /> }} **Paths** und sehen Sie sich die Werkzeugbahn an. Das Bild unten zeigt jede Bewegung des vom Postprozessor ausgegebenen Programms, mit X entlang der Stange und dem A-Winkel nach oben auf der Seite.

![Jede Bewegung des Programms, abgewickelt: Durchgänge im Vorschub, die bei einem A-Winkel entlang der Stange laufen, A über die freie Stirnfläche drehen und bei einem anderen Winkel zurücklaufen, mit Eilgangbewegungen am futterseitigen Ende.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Die Vorschubbewegungen führen Durchgänge entlang der Stange aus. Ein Durchgang läuft bei einem A-Winkel entlang der Stange. Am freien Ende fährt er über das Ende des Modells hinaus, dreht A über die Stirnfläche und läuft bei einem anderen Winkel zurück. Am futterseitigen Ende hält das Werkzeug bei X-1.25 an, fährt auf den Radius der Sicherheitshöhe hinaus, dreht dort A mit Eilgangbewegungen in kleinen Schritten und fährt wieder hinein.

**Die freie Stirnfläche.** Am freien Ende fahren die Durchgänge 1/16 in (den Werkzeugradius) über das Modell hinaus, und dort fährt das Werkzeug die Stirnfläche hinunter bis zur A-Mittellinie: Das Programm hat Vorschubbewegungen bei X0.0625 mit Z unter 0. Das ist ein Luftschnitt, weil das Rohteil bei X0 endet.

<a id="the-chuck-side-end-face"></a>

### Die futterseitige Stirnfläche

Am Futterende reicht das Rohteil 3/4 in über das Modell hinaus, bis in die Spannbacken. Ein Durchgang diese Stirnfläche hinunter wäre eine 1/8 in breite Nut von der Mantelfläche der Stange bis zu ihrer Mitte, und das Teil würde sich von der Stange lösen. Rotary Parallel liest das Rohteil und lässt diese Stirnfläche stehen. Das Programm hat keine Vorschubbewegung über X-1.25 hinaus, und bei X-1.25 bleibt das Werkzeug auf dem Radius des Modells. Der Arbeitsgang sagt das in einem Hinweis, in Millimetern:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Die Regel lautet so. Wo das Rohteil um mehr als einen Werkzeugdurchmesser über ein Ende des Modells hinausreicht, fährt der Mittelpunkt der Kugel nicht über dieses Ende des Modells hinaus. Die halbe Kugel fährt darüber hinaus, und dort schneidet sie nicht tiefer als die Oberfläche des Modells. Wo das Rohteil mit dem Modell endet oder um einen Werkzeugdurchmesser oder weniger darüber hinausreicht, wird die Stirnfläche wie am freien Ende bis zur Mittellinie geschnitten.

Der Arbeitsgang hat einen zweiten Hinweis. Er besagt, dass die Durchgänge ganz um die Stange herumlaufen, sodass die Maschine das Teil um eine volle Umdrehung von A drehen muss:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft kennt nur das Rohteil, das Sie einstellen. Machen Sie das Rohteil so lang wie das Stück der Stange, das aus den Spannbacken herausragt. Wenn das Rohteil dort endet, wo das Modell endet, nimmt CamCraft dort Luft an, und das Programm schneidet die Stange durch.

Wenn Sie den Postprozessor ausführen, führt CamCraft auch diese Prüfungen durch:

- **Die Maschinenprüfung.** Wenn eine Maschinendatei einen Verfahrweg für A angibt, muss jeder A-Winkel innerhalb dieses Verfahrwegs liegen. Die mitgelieferte Datei und dieses Beispiel geben keinen Verfahrweg für A an, daher liefert diese Prüfung keine Positionsgrenze für A.
- **Die radiale Prüfung.** Der Fräser wird beim Erzeugen des Arbeitsgangs gegen das Modell auf Konturverletzungen geprüft.

Die Anzeige des Rohteils kann den Materialabtrag zeigen, während sich das Teil dreht. Die Bewertung des Rohteils beurteilt kein Rundtischprogramm. Ein Bild aus {{ <icon name="act-simulate" /> }} **Simulate** ist keine Prüfung auf Konturverletzungen. **Deviate** und das Ergebnis des Postprozessors melden, dass das Rohteil nicht beurteilt wurde. Das Ergebnis des Postprozessors beginnt so:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Dies ist eine Aussage, dass das Rohteil nicht beurteilt wurde. Es bedeutet nicht, dass die Prüfung bestanden ist. Der Postprozessor gibt das Programm trotzdem aus. Siehe [Prüfungen](@/guide/multi-axis/checks.md).

## Das Programm mit dem Postprozessor ausgeben

Klicken Sie auf {{ <icon name="act-post" /> }} **Post** und speichern Sie `first-continuous-4axis-part.nc`. Das Programm beginnt wie ein indexiertes Programm: Z fährt an das obere Ende des Verfahrwegs, und A fährt in einer eigenen Zeile auf seinen ersten Winkel.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Nach der ersten A-Bewegung ist Z der Abstand von der A-Mittellinie. Der erste Durchgang liegt bei Z0.3399, dem Radius des Modells. Eine Bewegung, die A nicht dreht, ist eine gewöhnliche `G94`-Bewegung: Ihr F-Wort ist in Zoll pro Minute.

### Eine Bewegung, die A zusammen mit X, Y und Z dreht: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Der Postprozessor schreibt `G93` bei der ersten Vorschubbewegung, die A zusammen mit X, Y oder Z dreht. `G93` ist der zeitreziproke Vorschub: Das F-Wort ist keine Geschwindigkeit. Es ist 1 geteilt durch die Zeit der Bewegung in Minuten, und jede `G93`-Zeile hat ihr eigenes F-Wort.

- `F7.347` bedeutet 1/7.347 Minute, etwa 8.2 Sekunden, für eine Bewegung von 1.089 in. Das ist der Vorschub von 8 in/min des Arbeitsgangs.
- Eine kurze Bewegung hat ein großes F-Wort. `F812.641` ist eine Bewegung von 0.07 Sekunden. Ein großes F-Wort in `G93` bedeutet keine hohe Geschwindigkeit.

Der Postprozessor verwendet `G93` wegen des Verhaltens des PathPilot-Simulators im anderen Modus. In `G94` dauerte `G1 X4 A180 F20` 12 Sekunden: Die CNC-Steuerung wendete F nur auf den Weg in X, Y, Z an, und A lief in derselben Zeit mit (Hub-Ablesung 2). Eine Bewegung mit kleinem Weg in X, Y, Z und großer A-Drehung würde A dann so schnell drehen, wie es der kurze Weg zulässt. Mit `G93` gibt der Postprozessor die Zeit jeder Bewegung an. Der Simulator akzeptierte `G93` und führte `G93 G1 X4 A180 F5` in 12 Sekunden aus, das ist 1/5 Minute (Hub-Ablesung 3).

### Die Obergrenze der A-Geschwindigkeit und eine Bewegung, die nur A dreht

Der Postprozessor gibt jeder Bewegung die längere von zwei Zeiten: die Zeit, die das Werkzeug braucht, um seine Werkzeugbahn mit dem Vorschub des Arbeitsgangs abzufahren, und die Zeit, die A braucht, um sich mit der A-Geschwindigkeit der Maschinendatei zu drehen. Die Schranke für die Bahnlänge schließt die gekrümmte Bahn relativ zum Teil zwischen den gerundeten XYZ- und A-Wörtern ein. Das Runden macht eine Bewegung langsamer, nicht schneller.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Diese Bewegungen liegen auf der freien Stirnfläche, wo die Werkzeugbahn kurz und die Drehung von A groß ist. Die A-Geschwindigkeit bestimmt die Zeit: Von A186.086 bis A183.75 sind es 2.336 Grad, und 2.336 x 154.109 ergibt 360 Grad pro Minute.
- `G94` steht in einer eigenen Zeile vor einer Bewegung, die kein `G93`-Vorschub ist.
- `G1 A182.334 F360` dreht nur A. Der Satz bleibt in `G94`, und sein F-Wort ist in Grad pro Minute: Im Simulator dauerte `G1 A180 F360` 30 Sekunden (Hub-Ablesung 4).
- `G93` steht bei der nächsten Bewegung, die A zusammen mit X, Y oder Z dreht.

### A zählt weiter

Derselbe Ausschnitt geht über 180 Grad hinweg: A182.334, A180, A178.582. Der Postprozessor schreibt für den Winkel vor 180 nicht A-177.666. Im Simulator drehte die Bewegung `G1 A10 F360` von A350 aus A um 340 Grad zurück und hielt bei 10 an (Hub-Ablesung 1): PathPilot liest A als einfache Gradzahl. Es springt bei 360 nicht um und nimmt nicht den kurzen Weg. Daher ist jedes A-Wort der Winkel, der dem vorherigen am nächsten liegt, und die Zählung geht über 180 und über 360 hinaus weiter.

![Das A-Wort jeder Zeile des Programms: Es bleibt zwischen -85.741 und 265.687 Grad; der Maßstab des Diagramms ist keine Maschinengrenze, und die Zeilen in G93 sind unten markiert.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

In diesem Programm bleibt A zwischen -85.741 und 265.687 Grad. Ein Programm, das über eine Grenze in einer eigenen Maschinendatei hinausdreht, wird abgelehnt. Die mitgelieferte Datei hat keine solche Grenze für A. Der Postprozessor schreibt innerhalb eines Arbeitsgangs kein Zurückdrehen.

### Das Ende des Arbeitsgangs

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` kommt vor dem letzten Eilgang zurück, sodass kein Arbeitsgang in `G93` endet. Das Programm endet mit Z am oberen Ende des Verfahrwegs und A auf seinem letzten Winkel, 265.686. Der nächste Arbeitsgang eines längeren Programms hebt Z an und gibt sein eigenes erstes A zwischen -180 und 180 an.

<a id="what-the-post-refuses"></a>

## Was der Postprozessor ablehnt

`tormach.cps` lehnt diese Fälle ab, benennt dabei den jeweiligen Fall und schreibt keine Datei:

| Fall | Die Ablehnung enthält |
|---|---|
| A ändert sich innerhalb eines Arbeitsgangs, aber die Maschinendatei gibt keine A-Vorschubrate an | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A dreht über den Verfahrweg für A hinaus, der in einer eigenen Maschinendatei angegeben ist | `A counts on through 360 (PathPilot does not roll A over)` |
| Ein Kreisbogen, ein fester Bearbeitungszyklus oder eine Bewegung mit dem Messtaster, wenn dadurch A gedreht würde | `the post writes a turning A on straight G0 / G1 moves only` |
| Eine Bewegung, die A von einem Startpunkt aus dreht, den der Postprozessor nicht kennt | `its path and time cannot be judged` |
| Eine Bewegung, die A dreht und sich nicht fein genug teilen lässt, um auf ihrer Werkzeugbahn zu bleiben | `still bows` |
| Ein Schwenken, das eine A-Achse um X nicht ausführen kann (eine Neigung in B oder C) | `the A axis about X cannot reach it` |

Die vorletzte Zeile betrifft die Werkzeugbahn zwischen zwei Punkten. Die Maschine bewegt X, Y und Z in einer geraden Linie, während A dreht, sodass das Werkzeug nicht gerade über das Bauteil fährt. Der Postprozessor teilt jede solche Bewegung in kürzere Bewegungen, bis der Fehler kleiner als 0.0002 in ist. Deshalb hat das Programm viele kurze `G93`-Zeilen.

Eine Ablehnung ist kein Fehler in Ihrem Projekt. Sie besagt, dass der Postprozessor für diesen Fall kein sicheres Programm schreiben kann. Siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

## Im PathPilot-Simulator nachweisen

Lassen Sie das Programm vor der Maschine in einem PathPilot-Simulator laufen. Der PathPilot HUB von Tormach hat einen 770MX-Simulator.

1. Starten Sie einen 770MX-Simulator. Schalten Sie in den Einstellungen von PathPilot die 4. Achse ein. Die vier Testbewegungen wurden mit PathPilot v2.14.4 und dem Typ `4" 4th Axis` für die 4. Achse ausgeführt. Die Dokumente von Tormach zum microARC 4 beschreiben die Schritte für die Maschine.
2. Tragen Sie T1 mit einer Länge in die Werkzeugtabelle ein.
3. Setzen Sie G54 so, dass das Programm Platz hat: Z0 ist die Mittellinie der A-Achse, und das Werkzeug fährt von Z0.875 bis etwas unter Z0 hinab.
4. Laden Sie `first-continuous-4axis-part.nc` und führen Sie es aus.

Prüfen Sie diese Punkte. Um ein Ergebnis zu melden, eröffnen Sie ein neues Issue mit den Versionen von CamCraft und PathPilot, dem verwendeten Programm und Ihren Beobachtungen:

- Das Programm wird ohne Fehler in einer `G93`- oder `G94`-Zeile geladen und läuft bis `M30`.
- In Zeile 2686 ist die A-Position 180. In den Zeilen davor ist A 183.75 und 182.334. In den folgenden Zeilen geht A auf 178.582 und 176.25 hinunter. A läuft nicht durch 0.
- Die A-Position bleibt zwischen -85.741 und 265.687.
- Zeile 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, dauert etwa 8 Sekunden.
- Nach dem Programm ist die CNC-Steuerung in `G94`.

## An der Maschine: Einzelsatz, dann ein Luftschnitt

Der Simulator zeigt weder Ihr Spannfutter noch Ihre Werkzeuglänge noch die Richtung, in die Ihr Drehtisch dreht. Setzen Sie den Werkstücknullpunkt wie oben mit der Stange im Spannfutter. Nehmen Sie dann die Stange heraus und führen Sie diese Schritte der Reihenfolge nach aus.

1. **Die A-Richtung prüfen.** Spannen Sie nur für diesen Schritt eine Stange oder einen Zeiger in das Spannfutter. Führen Sie im MDI, mit dem Werkzeug weit entfernt, `G0 A90` von A0 aus. Die Seite, die zu Ihnen zeigte (die Vorderseite), muss nach oben kommen. Kommt die Rückseite nach oben, stoppen Sie: Die Richtung ist für diesen Postprozessor umgekehrt. Führen Sie das Programm nicht aus.
2. **Das Spannfutter leeren.** Das Programm fährt auf X-1.25, und die Spannbacken liegen bei X-2. Stellen Sie sicher, dass die Spannzangenmutter bei diesem X am Futterkörper und an den Spannbacken frei vorbeigeht, wenn das Werkzeug auf dem Radius der Stange steht.
3. **Ihre G30-Position kennen.** Der Werkzeugwechsel fährt zur gespeicherten G30-Position, und A kann dort drehen. Belassen Sie das gespeicherte G30 Z am oberen Ende des Verfahrwegs.
4. **Den Anfang im Einzelsatz ausführen.** Stellen Sie die Overrides für Vorschub und Eilgang niedrig ein. Gehen Sie die Zeilen einzeln bis zur ersten `G93`-Zeile (Zeile 255) durch. Achten Sie darauf, dass `G53 G0 Z0` Z vor `G0 A44.604` anhebt und dass jeder Eilgang zwischen zwei Durchgängen auf Z0.875 erfolgt.
5. **Das ganze Programm im Luftschnitt fahren.** Lassen Sie das Spannfutter leer und die Overrides niedrig, mit einer Hand am Vorschub-Halt. Beobachten Sie, dass die A-Position nahe Zeile 2686 ohne Sprung durch 180 läuft.
6. **Den Schnitt erst nach einem guten Luftschnitt ausführen.** War einer der obigen Schritte nicht wie beschrieben, stoppen Sie: Spannen Sie für dieses Programm keine Stange in das Spannfutter.

Wenn jeder Schritt wie beschrieben verläuft, liest Ihre Maschine das kontinuierliche A, `G93` und `G94` so, wie der Postprozessor sie schreibt. Bitte halten Sie die PathPilot-Version und das Ergebnis in einem neuen Issue fest, mit der CamCraft-Version und dem verwendeten Programm.

## Vor dem Schnitt in die Stange

Das Programm lässt die futterseitige Stirnfläche stehen, es führt also keinen Schnitt durch die ganze Stange aus. Noch wurde kein vollständiges kontinuierliches Programm an einer Maschine geschnitten. Diese Punkte bleiben in Ihrer Verantwortung:

- Das Rohteil im Projekt muss die Stange sein, die im Spannfutter gespannt ist: 3/4 in Durchmesser, 2 in aus den Spannbacken herausragend, mit dem freien Ende bei G54 X0. Bei einer längeren oder dickeren Stange ändern Sie das Rohteil und generieren erneut.
- Der Durchgang nimmt in einem Schnitt 0.035 in vom Radius der Stange ab. Ein Durchgang, der bei X-1.25 beginnt, beginnt mit einem Eintauchen in die Außenhaut der Stange.
- Die Drehzahl und die Vorschübe sind die Zahlen des Beispiels. Sie sind keine Empfehlung.
- Führen Sie den ersten Schnitt mit niedrigen Overrides und einer Hand am Vorschub-Halt aus.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
