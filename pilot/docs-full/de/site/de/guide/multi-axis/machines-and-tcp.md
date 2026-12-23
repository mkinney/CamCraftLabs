+++
title = "Maschinen, Kinematik und TCP"
description = "Maschinen der Bauarten Maschinentisch-Tisch, Kopf-Kopf und Schwenkkopf, welche Achsgrenzen gelten und was jeder Postprozessor mit geschwenkten Bewegungen macht."
weight = 1
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Was eine Maschinendatei CamCraft mitteilt

Der Baum `parts` der Maschinendatei gibt jede Achse in der Reihenfolge an, in der sie sich bewegt. Ein Teil mit Drehachse enthält eine Richtung `axis` (die Linie, um die es sich dreht), eine Angabe `travel` in Grad und die darunterliegenden Teile. Daraus folgen drei Dinge:

- **Schwenkt die Maschine das Werkzeug?** CamCraft beantwortet das geometrisch. Eine Maschine kann schwenken, wenn irgendeine Drehachse eine Richtung angibt, die nicht die Z-Richtung ist. Ein C-Maschinentisch (Achse entlang Z) schwenkt nichts. Eine Drehachse ohne angegebene Richtung gilt als eine, die nichts schwenkt: Eine Fähigkeit muss angegeben sein, sie wird nie angenommen.
- **Dreht die Drehachse das Werkstück oder das Werkzeug?** Eine Drehachse, unter der im Baum der Kopf liegt, dreht das Werkzeug; eine ohne ihn dreht das Werkstück. Die [Prüfung des Ausschwenkens beim Teilen](@/guide/multi-axis/checks.md) gilt nur für Drehachsen, die das Werkstück drehen.
- **Welche Grenzen gelten?** Der Verfahrweg jeder Drehachse wird für jede Bewegung beurteilt, und die Linearachsen werden anhand ihrer eigenen Hübe beurteilt.

## Maschinen der Bauarten Maschinentisch, Kopf und Schwenkkopf

- **Maschinentisch-Tisch oder nur Maschinentisch (ein Dreh-Schwenktisch oder ein Maschinentisch als 4. Achse).** Der Rundtisch dreht das Werkstück. Die mitgelieferten `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` und `haas-vf2-hrt210.mch` haben jeweils einen A-Maschinentisch um X. Beim Beispiel-Dreh-Schwenktisch `ac-trunnion-mach4.mch` trägt die Achse A um X eine C-Planscheibe; seine Zahlen sind erfunden. Das Teil sitzt auf dem Rundtisch, daher muss der Werkstücknullpunkt auf der Mittellinie des Rundtischs liegen (siehe [Indexierte Bearbeitung](@/guide/multi-axis/indexed.md)).
- **Kopf-Kopf oder Schwenkkopf.** Die Drehachsen tragen die Hauptspindel, sodass das Teil stillsteht. `tilthead.mch` ist eine solche Maschine: A um X, dann B um Y, dann der Kopf, jeweils auf -120..120 Grad begrenzt.
- **Drehfräsen (angetriebene Werkzeuge).** `millturn.mch` hat eine C-Achse um Z. Sie ist eine Drehachse der Arbeitsspindel für die Bearbeitung mit angetriebenen Werkzeugen und mit Drehachse, kein Schwenken.

Warum das wichtig ist:

- **Reichweite.** Die Maschinenprüfung beurteilt die berechneten Winkel der Drehachsen anhand ihrer Verfahrwege und die Linearbewegungen anhand ihrer Hübe.
- **Welche Grenzen gelten.** Eine Maschine, deren einzige Drehachse um X dreht, wird über die Werkzeugachse beurteilt: Eine angegebene Stellung wie A0 B180 wird als ihr A180 gelesen. Für eine unterstützte Kette aus A um X und B um Y berechnet CamCraft die Gelenkwinkel in der Reihenfolge, die die Maschinendatei angibt. Der Postprozessor, die Verfahrwegprüfung und die Wiedergabe verwenden dieselbe Lösung.
- **Singularitäten und Zweigwechsel.** Der unterstützte A/B-Löser behält den vorherigen Gelenkzustand bei und lehnt eine Schnittbewegung ab, die einen Wechsel des Lösungszweigs erfordert. Dies ist kein Modell der Dynamik der Drehachsen jeder CNC-Steuerung. Erproben Sie das Programm in der Simulation der CNC-Steuerung und prüfen Sie die tatsächlichen Grenzen der Maschine.

## TCP, RTCP und ohne TCP

TCP (auch RTCP oder TCPM genannt) ist der Modus der CNC-Steuerung, in dem der programmierte Punkt die Werkzeugspitze ist und die CNC-Steuerung die Linearachsen so bewegt, dass die Spitze auf der Werkzeugbahn bleibt, während sich die Drehachsen drehen. Ohne ihn muss das Programm die ausgleichenden Linearbewegungen enthalten. `tormach.cps` und `haas.cps` berechnen diese für einen A-Maschinentisch um X. `mach4.cps` unterstützt die indexierte Bearbeitung mit einem AC-Dreh-Schwenktisch; gleichzeitige Bewegungen der Drehachsen lehnt er ab.

Der Postprozessor liest `machine.rtcp` aus der Maschinendatei (wahr, wenn eine Drehachse eine von Z abweichende Richtung angibt) und geht wie folgt vor:

| Postprozessor | Geschwenkte Bewegungen |
|---|---|
| `fanuc.cps` | Wenn `machine.rtcp` wahr ist, aktiviert er `G43.4 H<tool>` einmal je Werkzeug und schreibt die Wörter der Drehachsen modal. Er lehnt Folgendes ab (gezählte Warnung, Postprozessor blockiert): ein Schwenken auf einer Maschine ohne schwenkende Drehachse, einen Buchstaben, für den die Maschine keine Drehachse angibt, ein Schwenken innerhalb einer Gruppe fester Zyklen und eine einzelne, entlang -X angegebene Drehachse. |
| `doosan-dnm.cps` | Derselbe Weg über `G43.4`, wenn `machine.rtcp` wahr ist. Wenn der Wert falsch ist, teilt ein Weg ohne TCP nur einen A-Maschinentisch: Er benötigt Codes zum Klemmen und Lösen des Rundtischs, die in der Maschine oder in den Optionen des Postprozessors deklariert sind, und lehnt B- oder C-Wörter ab. |
| `tormach.cps` | Kein TCP. Ein Maschinentisch um X wird zwischen den Arbeitsgängen geteilt; eine A-Achse, die sich innerhalb eines Arbeitsgangs dreht, wird in `G93` mit den X Y Z-Bewegungen geschrieben, die der Postprozessor berechnet. Siehe [Indexierte Bearbeitung](@/guide/multi-axis/indexed.md) und [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Kein TCP. Ein A-Maschinentisch um X wird zwischen den Arbeitsgängen geteilt; eine A-Achse, die sich innerhalb eines Arbeitsgangs dreht, wird in `G93` mit den X Y Z-Bewegungen geschrieben, die der Postprozessor berechnet; jedes andere Schwenken wird abgelehnt. Siehe [Indexierte Bearbeitung](@/guide/multi-axis/indexed.md) und [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Kein TCP. Teilt einen AC-Dreh-Schwenktisch der Bauart Maschinentisch-Tisch mit gemessenen Drehpunktdaten. Lehnt gleichzeitige Bewegungen der Drehachsen ab. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Lehnen jede geschwenkte Bewegung ab: Diese Postprozessoren haben keine RTCP-Ausgabe. |
| `carvera.cps` | Lehnt jede geschwenkte Bewegung ab: Der Postprozessor ist 3-achsig. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprozessoren für Drehmaschinen; `fanuc-lathe.cps` verarbeitet Abschnitte mit angetriebenen Werkzeugen an der C-Achse und lehnt A/B-Wörter ab. |

Ein abgelehntes Schwenken ist eine gezählte Warnung, die den Postprozessor blockiert, sodass es nicht unbemerkt in eine Datei gelangen kann.

### Wenn Ihre CNC-Steuerung kein TCP hat

Verwenden Sie einen Postprozessor, der die tatsächliche Konfiguration der Maschine unterstützt. Ohne TCP unterstützen `tormach.cps` und `haas.cps` die kontinuierliche Bearbeitung mit A um X, während `mach4.cps` nur die indexierte AC-Bearbeitung unterstützt. Übertragen Sie diese Betriebsarten nicht auf eine andere Anordnung der Drehachsen.

Auf dem Weg ohne TCP von `doosan-dnm.cps` wird das erste Teilen ausdrücklich ausgegeben, auch wenn es A0 ist, auch nach einem Werkzeugwechsel. Der Postprozessor benötigt deklarierte Codes zum Klemmen und Lösen des Rundtischs. Prüfen Sie die Anforderungen des gewählten Postprozessors, bevor Sie seine Ausgabe verwenden.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
