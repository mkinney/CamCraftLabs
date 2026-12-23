+++
title = "Indexierte Bearbeitung: 3+1 und 3+2"
description = "Den Rundtisch auf einen festen Winkel drehen und dann den Schnitt mit gewöhnlichen 3-Achs-Arbeitsgängen ausführen."
weight = 2
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Bei der indexierten Bearbeitung stehen die Rundachsen still, während das Werkzeug schneidet. Das Werkzeug oder das Bauteil wird während des gesamten Arbeitsgangs in einer Orientierung gehalten, sodass der Schnitt selbst eine gewöhnliche 3-Achs-Bearbeitung ist. Verwenden Sie sie für mehrere Flächen eines Bauteils in einer Aufspannung, um eine schräge Fläche zu erreichen und für kürzere Werkzeuge bei tiefen Features.

CamCraft hat ein einziges Bedienelement für beide Arten: die Gruppe **Tilted plane (3+2)** in einem ebenen Arbeitsgang. Es ist kein eigener Maschinenmodus.

## Einrichten

1. Laden Sie eine Maschinendatei mit dem benötigten Rundtisch (siehe die [Liste der mitgelieferten Dateien](@/guide/multi-axis/_index.md)).
2. Fügen Sie einen ebenen Arbeitsgang hinzu. Folgende unterstützen das Schwenken: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer und Circular. Bohren, die 3D- und Mehrachsbearbeitungs-Arbeitsgänge, Drehen, Trochoidal Slot, Probe und Plasma bieten es nicht.
3. Aktivieren Sie in seinen Eigenschaften **Tilted plane (3+2)**. Stellen Sie **Tool axis A** und **Tool axis B** (in Grad) sowie **Plane origin** X, Y und Z ein (den Punkt, an dem die Ebene für den Schnitt verankert ist, in Welt-mm). A ist beim Erstellen des Befehls auf -90..90 und B auf -180..180 begrenzt; alles andere wird abgelehnt. C bleibt der Maschine überlassen.
4. Jede Bewegung des Arbeitsgangs behält diese eine Stellung bei. Die Auswahlen, Versätze und Begrenzungen des Arbeitsgangs werden in der geschwenkten Ebene gelesen, mit dem eigenen X und Y der Ebene.

Jeder Arbeitsgang hat sein eigenes Schwenken, sodass eine Aufspannung durch Teilen mehrere Winkelstellungen enthalten kann: Stellen Sie bei jedem Arbeitsgang ein anderes Schwenken ein. Das Ändern des Schwenkens ist eine gewöhnliche Parameteränderung, die sich rückgängig machen lässt.

**3+1** ist ein Schwenken mit gesetztem A und B auf null an einer Maschine mit einem A-Rundtisch (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** setzt sowohl A als auch B an einer Maschine mit zwei Rundachsen (`tilthead.mch`).

## Der Werkstücknullpunkt bei jedem Teilen

Bei einer Maschine mit einem Rundtisch auf dem Maschinentisch wird der Werkstücknullpunkt im Koordinatensystem der Aufspannung platziert, und der Postprozessor dreht beim Teilen den Rundtisch um dessen Mittellinie. `tormach.cps` und `haas.cps` schreiben ihre geschwenkte Werkzeugbahn im geteilten Koordinatensystem, daher müssen Y0 und Z0 des Werkstücknullpunkts auf der A-Mittellinie liegen; beide weisen beim ersten Teilen in einem Hinweis darauf hin. Die Prüfung des Störkreises beim Teilen geht von derselben Annahme aus: Der Nullpunkt des Werkstückkoordinatensystems (WCS) liegt auf der Linie des Rundtischs. Eine Aufspannung, deren WCS-Nullpunkt anderswo liegt (eine erste Seite mit dem Werkstücknullpunkt auf der Oberseite des Rohteils), gibt an, wie weit der Nullpunkt vom Drehpunkt entfernt ist, und die Prüfung misst von dort aus ([Störkreis beim Teilen](@/guide/multi-axis/checks.md#index-swing)).

Wie ein Teilen ausgegeben wird, hängt vom Postprozessor ab:

- `tormach.cps` schreibt A allein, als `G0 A..` nach einem Rückzug auf das sichere Z der Maschine, am Anfang eines Abschnitts. Auf einer durch Teilen angestellten Fläche schreibt er bei einer Schnittbewegung kein A-Wort. Er lehnt Folgendes ab: ein Schwenken um B oder C, ein A jenseits des angegebenen Verfahrwegs, einen Kreisbogen unter einem Schwenken (eine geschwenkte Werkzeugbahn besteht aus Sehnen), eine Bewegung, die A dreht und kein gerades `G0` / `G1` ist, und ein Schwenken an einer Maschine ohne A um X. Ein A, das sich innerhalb eines Arbeitsgangs dreht, wird in `G93` geschrieben (siehe [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` schreibt A auf dieselbe Weise, als `G53 G0 Z` auf das sichere Z der Maschine und dann `G0 A..` allein, am Anfang eines Abschnitts, mit `M11` davor und `M10` danach, wenn die Option **Use rotary brake codes** aktiviert ist. Am Ende des Programms dreht er A auf 0 zurück. Er lehnt Folgendes ab: ein Schwenken um B oder C, ein A jenseits des angegebenen Verfahrwegs, einen Kreisbogen, einen Bearbeitungszyklus oder eine Messtasterbewegung, wenn A durch Teilen angestellt ist oder wenn die Bewegung selbst A dreht, ein A, das sich innerhalb eines Arbeitsgangs dreht, an einer Maschine, die keine A-Geschwindigkeit angibt, und ein Schwenken an einer Maschine ohne A um X. Ein A, das sich innerhalb eines Arbeitsgangs dreht, wird in `G93` geschrieben (siehe [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` und `doosan-dnm.cps` aktivieren, wenn `machine.rtcp` auf true steht, `G43.4` und schreiben die Winkel (siehe [Maschinen, Kinematik und TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` unterstützt die indexierte AC-Bearbeitung mit zwei Drehachsen am Maschinentisch (Tisch-Tisch) mit gemessenen Drehpunktdaten. Simultane Rundtischbewegungen lehnt er ab. Verwenden Sie den Beispiel-Dreh-Schwenktisch erst, nachdem Sie seine erfundenen Bemaßungen durch gemessene Werte ersetzt haben.
- Andere Postprozessoren lehnen das Schwenken ab.

## Eine DXF in einer 3+2-Aufspannung

Wenn eine zweite Aufspannung das Rohteil aus dem Modell übernimmt und es mit einer Teileausrichtung dreht (zum Beispiel A -90), steht die alte Oberseite des Rohteils seitlich. `import_dxf` in diese Aufspannung legt die Kontur auf die eigene obere Ebene der Aufspannung: Die Höhe ist das höchste Z des gedrehten Rohteils im Koordinatensystem der Aufspannung, also die Oberseite des Rohteils, die `get_job` anzeigt. Die Ebene muss im Koordinatensystem der Aufspannung flach liegen, die Drehung erfolgt also nur um Z. Der XY-Nullpunkt und die Drehung um Z sind die des Rohteils vor der Ausrichtung, sodass die Ausrichtung die Kontur nicht verschiebt. Ein Modell-Rohteil, das geschwenkt ist, ohne dass eine Ausrichtung dieses Schwenken erklärt, und ein Rohteil ohne endliche Oberseite werden abgelehnt, und die Meldung nennt sie beim Namen. `import_svg`, `insert_text` und `insert_outline_text` nennen denselben Grund, wenn das Rohteil keine flache Oberseite hat. Ein aufrecht stehendes Rohteil und jede einfache 3-Achs-Aufspannung behalten ihre Platzierung.

## Was geprüft wird

- Die Maschinenprüfung beim Postprozessor: Ein Schwenken an einer Maschine, die keine schwenkende Rundachse angibt, ein Winkel außerhalb des Verfahrwegs einer Rundachse und eine Stellung, die die einzige Rundachse der Maschine nicht erreichen kann, werden jeweils namentlich gemeldet und sperren die Ausgabe durch den Postprozessor.
- Die Fräserradiuskorrektur an der CNC-Steuerung funktioniert bei einem geschwenkten 2D Contour nicht: Wählen Sie **In computer**.
- Werkzeugschaft und Werkzeughalter gegen das Bauteil und die Spannvorrichtungen entlang geschwenkter Bewegungen.
- Der Störkreis beim Teilen: siehe [Prüfungen](@/guide/multi-axis/checks.md).

![Unsicheres CamCraft-Beispiel für indexiertes Planfräsen mit Warnungen vor Konturverletzungen über einem rechteckigen Werkstück](../../../images/guide/op-indexed-3plus2.png)

**Unsicheres Beispiel. Nicht mit dem Postprozessor ausgeben und nicht bearbeiten.** Der Screenshot zeigt eine frühere Werkzeugbahn für `Indexed Face1` in `examples/guide-multiaxis.camproj`. Er zeigt **30 Warnungen vor Konturverletzungen**, bei denen der Fräser in die geschützte Schlichtfläche eindringt, und **1 Warnung wegen zu niedriger erster Eilgangbewegung**. Nach einem Werkzeugwechsel kann die erste Eilgangbewegung jede Stelle des Rohteils queren. Im Screenshot liegt die höchste Ecke entlang der geschwenkten Werkzeugachse 11.114 mm (etwas mehr als elf Millimeter) vom Nullpunkt der Ebene entfernt, und die Höhe für den Sicherheitsabstand beträgt entlang dieser Achse nur 10 mm.

Der gespeicherte Arbeitsgang setzt jetzt die Höhe des Sicherheitsabstands auf 34 mm und Top Z auf 30 mm, mit einer Schnitttiefe von 1.5 mm. Im Höhenbezug des Arbeitsgangs liegt die höchste Ecke des Rohteils bei 31.114 mm. Der erste Schnitt trägt höchstens 1.114 mm vom Rohteil ab, und die Höhe des Sicherheitsabstands liegt über dieser Ecke. Die neu erzeugte Werkzeugbahn hat dort, wo sie die geschützte Fertigfläche kreuzt, immer noch **51 Warnungen wegen Konturverletzung**. Der Postprozessor lehnt das Projekt ab, solange diese Warnungen bestehen.

Legen Sie für eine Aufspannung zur Bearbeitung die Höhe des Sicherheitsabstands über das Rohteil und alle Spannvorrichtungen. Richten Sie die geschwenkte Ebene und ihren Nullpunkt an der vorgesehenen Fläche aus und korrigieren Sie dann die Schnitttiefe und die Begrenzung des Schnitts, sodass der Fräser das geschützte fertige Modell nicht berührt. Erzeugen Sie die Werkzeugbahn neu und prüfen Sie, dass keine Warnungen wegen Konturverletzung oder Kollision vorliegen, bevor Sie den Postprozessor ausführen oder bearbeiten. Ein Programm mit angestelltem Werkzeug, das die Rohteilsimulation als "not judged" (nicht beurteilt) meldet, hat keine Sicherheitsprüfung bestanden. Siehe [Prüfungen](@/guide/multi-axis/checks.md).

## Anleitung: ein dreiseitiger Block, 3+1

An einer Maschine mit A-Maschinentisch (zum Beispiel mit der Datei Tormach microARC 4).

1. Spannen Sie den Block auf den Rundtisch und legen Sie den Werkstücknullpunkt auf dessen Mittellinie.
2. Arbeitsgang 1: 2D-Tasche oder Planfräsen auf der Oberseite, ohne Schwenken (A0).
3. Arbeitsgang 2: Kopieren Sie ihn, aktivieren Sie **Tilted plane (3+2)**, A = 90, B = 0, und setzen Sie den Nullpunkt der Ebene (Plane origin) auf den Punkt auf dieser Fläche.
4. Arbeitsgang 3: dasselbe mit A = -90.
5. Führen Sie jeden Arbeitsgang aus und dann den Postprozessor (Post).

Auf einem Maschinentisch mit einer A-Achse erreicht diese Einstellung für die geschwenkte Ebene A-Winkel von -90 bis 90 Grad. Um die gegenüberliegende Fläche zu erreichen, verwenden Sie eine zweite Aufspannung mit der Teileausrichtung **Flip over X**. Verwenden Sie in dieser ausgerichteten Aufspannung ebene Arbeitsgänge ohne geschwenkte Ebene; die Kombination aus der Ausrichtung der Aufspannung und einer geschwenkten Ebene wird abgelehnt.

## Anleitung: eine schräge Bohrung, 3+2

Der Arbeitsgang Drill (Bohren) von CamCraft kennt kein Schwenken, daher wird eine von der Senkrechten abweichende Bohrung als Kreis gefräst: Fügen Sie an einer Maschine mit Schwenkkopf einen Arbeitsgang **Circular** hinzu (eine kreisförmige Tasche mit angegebenem Mittelpunkt und Radius), aktivieren Sie **Tilted plane (3+2)**, stellen Sie A und B so ein, dass die Werkzeugachse entlang der Bohrung verläuft, setzen Sie den Nullpunkt der Ebene (Plane origin) auf den Punkt zum Eintauchen in die Bohrung und stellen Sie die Tiefe ein. Ein Bearbeitungszyklus zum Bohren unter einem Winkel ist nicht implementiert.

## Nicht implementiert

- Geschwenkte Bearbeitungszyklen zum Bohren.
- Die Beurteilung eines geschwenkten Programms in der Rohteilsimulation: Ein Programm mit angestelltem Werkzeug wird namentlich als "not judged" (nicht beurteilt) gemeldet, statt so beurteilt zu werden, als stünde das Werkzeug senkrecht. Die oben genannten Prüfungen von Reichweite und Schaft laufen weiterhin.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
