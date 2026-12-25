+++
title = "Prüfungen bei der Mehrachsbearbeitung"
description = "Erreichbarkeit und Verfahrweg, die Schwenktoleranz, Kollision von Werkzeug und Werkzeughalter, das Ausschwenken beim Teilen und was abgelehnt oder nur mit einer Warnung gemeldet wird."
weight = 5
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Alles, was eine Prüfung als unsicher kennzeichnet, sperrt die Ausgabe durch den Postprozessor. Die folgenden Prüfungen laufen bei der Mehrachsbearbeitung. Jede gibt an, was sie abdeckt und was nicht.

## Maschinenprüfung: Erreichbarkeit und Verfahrweg je Achse

Bevor ein Programm vom Postprozessor ausgegeben wird, beurteilt die Maschinenprüfung die zwischengespeicherten Bewegungen jedes Arbeitsgangs anhand der Datei der eingerichteten Maschine, mit einem Satz pro Problem. Bei geschwenkten Bewegungen und Drehachsenbewegungen meldet sie:

- die Bewegung schwenkt das Werkzeug, aber die Maschine gibt keine schwenkende Drehachse an;
- die Bewegung befiehlt einen Drehachsenbuchstaben, für den die Maschine keine Achse angibt;
- der befohlene Winkel liegt außerhalb des Verfahrwegs dieser Drehachse (der Bereich wird ausgegeben);
- eine einzelne Drehachse um X kann die Stellung nicht erreichen, beurteilt anhand der Werkzeugachse;
- eine C-Drehung der Arbeitsspindel auf einer Maschine ohne C-Achse oder außerhalb ihres Verfahrwegs.

Eine Maschine, die für eine Achse keinen Verfahrweg angibt, wird dafür nicht geprüft ("the unstated-limit law", das Gesetz der nicht angegebenen Grenze). Prüfen Sie die Zahlen Ihrer Maschinendatei anhand des Handbuchs der Maschine. Übersteigt die Anzahl der Probleme die Obergrenze des Berichts, wird der Rest gezählt.

Eine Ablehnung wegen des Verfahrwegs auf einer AC-Maschine nennt die ursprüngliche Bewegung des Programms, sodass Sie sie in der Werkzeugbahn finden können.

## Schwenktoleranz

Die Regeln zur Erreichbarkeit behandeln ein Werkzeug als aufrecht, wenn sein Schwenken aus +Z innerhalb von 1e-9 Radiant liegt (`UPRIGHT_TILT_RAD`). Eine Bewegung, die nur durch Gleitkommarauschen geschwenkt ist (etwa 1e-10 Grad, wie es eine gedrehte Aufspannung erzeugen kann), wird daher als aufrecht beurteilt und löst keine falsche Kollision des Werkzeughalters aus. Ein tatsächliches Schwenken, das größer ist, wird mit dem Prüfverfahren für geschwenkte Werkzeuge beurteilt.

## Kollision von Schaft, Werkzeughalter und Vorrichtung

Entlang geschwenkter Bewegungen prüft der Verifizierer Schaft und Werkzeughalter des Werkzeugs gegen das noch nicht zerspante Rohteil und das Bauteil sowie die Bänder der Vorrichtung gegen das Werkzeug, jeweils in der Stellung jeder Bewegung. Ein Treffer wird als Schafttreffer gemeldet (einmal pro Bewegung). Shank avoid bei den 5-Achs-Arbeitsgängen bewegt die Stellung innerhalb des Schwenkkegels Max tilt von einem solchen Treffer weg, bevor er gemeldet wird.

Ein Rotary Flow auf einer sich drehenden A-Achse erhält keine falsche Ablehnung "spindle housing strikes a fixture" (das Gehäuse der Arbeitsspindel stößt an eine Vorrichtung) mehr, wenn die radiale Stellung den Äquator der A-Linie kreuzt.

## Wiedergabe bei einem Rundtisch, der das Werkstück dreht

Auf einer Maschine mit einem Rundtisch, der das Werkstück dreht (zum Beispiel ein Rundtisch A), zeichnet die Wiedergabe der Simulation die tatsächliche Kinematik. Das Bauteil, das Rohteil und die Spannmittel drehen sich um die angegebene Linie der Rundtischachse. Das Werkzeug bleibt aufrecht. Frühere Versionen zeichneten das Werkzeug um seine eigene Spitze geschwenkt. Dies ist nur eine Änderung der Darstellung: Keine Prüfung liest sie. Das nachgeführte Rohteil, das die Wiedergabe anstelle des einfachen Rohteilquaders zeigt, dreht sich ebenfalls mit dem Werkstück, sodass der Quader, das Bauteil und das nachgeführte Rohteil mit den Schnitten in einem gemeinsamen Bezugssystem stehen, statt dass das Rohteil an seinem Platz bleibt, während sich das Bauteil dreht.

## Wiedergabe auf einer Maschine mit Schwenkkopf

Auf einer Maschine mit Schwenkkopf, bei der eine Drehachse die andere trägt, schreibt der Postprozessor die Gelenkwinkel, die die Schwenkkette berechnet, und die Prüfung des Verfahrwegs beurteilt sie. Die Wiedergabe der Simulation liest dieselbe Lösung: Das Drehachsenband und die Abschnittszeiten verwenden die Gelenkwinkel, und die Anzeige der Wiedergabeleiste gibt diese Winkel an, nicht die A- und B-Buchstaben des Datenstroms. Eine Maschine ohne Schwenkkette ist unverändert. Dies betrifft nur die Darstellung und die Zeitschätzung; die ausgegebenen Wörter ändern sich nicht.

<a id="index-swing"></a>

## Ausschwenken beim Teilen

Bevor ein Rundtisch, der das Werkstück dreht (ein Rundtisch A oder B), zum Teilen dreht, zieht der Postprozessor das Werkzeug mit einem Rückzug auf die sichere Z-Höhe der Maschine zurück. Die Freigabeprüfung des Postprozessors prüft dann, ob die Werkzeugspitze in dieser Höhe den Radius, den das Rohteil, die Bauteile und die Spannmittel, die sich mit dem Rundtisch drehen, um die Linie des Rundtischs überstreichen, mit einer Reserve von 5 mm freihält. Ist der Sicherheitsabstand zu klein, wird die Ausgabe durch den Postprozessor mit namentlicher Nennung abgelehnt.

- Sie benötigt das `nose_to_axis` des Rundtischs (den Abstand von der Nase der Arbeitsspindel zur Mittellinie bei sicherem Z) in der Maschinendatei. Ein nicht angegebener oder ungültiger Wert führt zur Ablehnung, weil die Freigabeprüfung nicht zeigen kann, dass die Drehung kollisionsfrei ist.
- Sie misst den überstrichenen Bereich vom Drehpunkt der Aufspannung aus: einem Punkt der Linie des Rundtischs (bei zwei Rundtischen, die das Werkstück drehen, dem Punkt, an dem sich ihre Linien treffen). Eine Aufspannung gibt an, wo ihr WCS-Ursprung (Werkstückkoordinatensystem) von diesem Drehpunkt aus liegt: WCS-Ursprung minus Drehpunkt, in mm entlang der Dokumentachsen. `[0, 0, 0]` gibt an, dass der Ursprung auf dem Drehpunkt liegt.
  - **Auf der Seite der Aufspannung.** Klicken Sie auf die Zeile **Machine** der Aufspannung. Unter den Zeilen zur Mittellinie des Rundtischs zeigt **WCS origin from the rotary pivot** den Eintrag `not stated`, bis die Aufspannung den Wert angibt. Setzen Sie den Haken bei **This setup states its WCS origin from the rotary pivot**: Der Wert beginnt bei X 0, Y 0, Z 0 (der Ursprung auf dem Drehpunkt), und die Seite weist darauf hin. Geben Sie in den Feldern ein anderes X, Y oder Z in der Einheit des Dokuments ein. Jede Änderung ist ein Rückgängig-Schritt, und das Entfernen des Hakens löscht den Wert. Ein Feld lehnt Text, der keine endliche Zahl ist, und einen Wert über 100000 mm ab und nennt den Grund; der Wert bleibt unverändert.
  - **Über MCP.** `set_setup_wcs_from_pivot` nimmt `[x, y, z]` entgegen, und `null` löscht den Wert. Eine Koordinate, die nicht endlich ist oder über 100000 mm liegt, und ein Aufruf, der nichts ändert, werden abgelehnt. `get_rotary_stack` liest den Wert als `stated_wcs_from_pivot` zurück.

  Die Prüfung des vom Werkstück überstrichenen Bereichs gegen die Montagefläche und feste Vorrichtungen (unten) verwendet denselben Drehpunkt. Der Postprozessor lehnt eine Aufspannung ab, die nichts angibt (`rotary pivot not stated`): Eine auf den WCS-Ursprung (Werkstückkoordinatensystem) bezogene Ermittlung kann zu hoch oder zu niedrig ausfallen, wenn der Werkstück-Nullpunkt auf der Oberseite des Rohteils oder auf einer Platte liegt.
- Sie beurteilt eine waagerechte Linie des Rundtischs (A um X, B um Y). Eine senkrechte (C) behält jede Höhe bei. Eine geneigte Linie wird mit namentlicher Nennung abgelehnt.
- Sie gilt nicht für eine Drehachse, die den Kopf trägt (einen Schwenkkopf).

Die Freigabeprüfung prüft außerdem den vom Werkstück überstrichenen Bereich gegen die Montagefläche des Rundtischs und feste Vorrichtungen. Das `axis_to_table` der Maschine gibt den Abstand von der Mittellinie des Rundtischs zu seiner Montagefläche an. Bei einer Kollision wird die Ausgabe durch den Postprozessor abgelehnt. Eine nicht angegebene Höhe der Montagefläche oder feststehende Stahlteile, die die Radiusprüfung nicht beurteilen kann, ergeben ein ausdrücklich benanntes Ergebnis "not judged" (nicht beurteilt). Prüfen Sie diese Sicherheitsabstände selbst; "not judged" ist kein Nachweis der Sicherheit.

## Abgelehnt oder nur gewarnt

| Bedingung | Ergebnis |
|---|---|
| Schwenken auf einer Maschine ohne schwenkende Drehachse | Von der Maschinenprüfung und dem Postprozessor abgelehnt |
| Winkel der Drehachse außerhalb des Verfahrwegs der Maschine | Abgelehnt |
| Schwenken außerhalb der vom gewählten Postprozessor unterstützten indexierten oder simultanen Betriebsarten | Vom Postprozessor abgelehnt; eine gezählte Warnung sperrt die Ausgabe durch den Postprozessor |
| Sicherheitsabstand für das Ausschwenken beim Teilen zu klein oder `nose_to_axis` nicht angegeben | Mit namentlicher Nennung abgelehnt |
| Schaft oder Werkzeughalter im Bauteil oder Rohteil | Warnung, die die Ausgabe durch den Postprozessor sperrt |
| Rohteilsimulation eines Programms mit Schwenkstellungen | "Not judged" (nicht beurteilt), ausdrücklich benannt: Die Säulen-Engine kann ein geschwenktes Werkzeug nicht beurteilen, daher wird kein Bestehen der Prüfung behauptet |
| Vom Werkstück überstrichener Bereich gegen eine angegebene Montagefläche oder eine feste Vorrichtung, die die Freigabeprüfung beurteilen kann | Bei einer Kollision wird die Ausgabe durch den Postprozessor abgelehnt; unbekannte Geometrie ergibt "not judged" (nicht beurteilt) |
| Angegebener Körper der Arbeitsspindel gegen die Geometrie der Vorrichtung | Eine erkannte Kollision sperrt die Ausgabe durch den Postprozessor |
| Körper der Arbeitsspindel oder der gesamten Maschine gegen Bauteil und Rohteil | Wird von der Prüfung Arbeitsspindel gegen Vorrichtung nicht geprüft |

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
