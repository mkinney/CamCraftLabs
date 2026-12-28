+++
title = "Eigenheiten von Postprozessor und Maschine"
description = "Der Startsatz, Einheiten, die Ausgabe des Werkzeugmittelpunkts und die Prüfung des ersten Programms auf einer neuen Maschine."
weight = 8
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Ein Postprozessor ist ein Dialekt.** Dieselbe Werkzeugbahn wird für verschiedene CNC-Steuerungen unterschiedlich geschrieben: wie ein Werkzeugwechsel aufgerufen wird, wie ein fester Bearbeitungszyklus geschrieben wird, welche Wörter eine CNC-Steuerung in einer Zeile akzeptiert.

**Ein sicherer Startsatz.** Ein Programm sollte nicht davon abhängen, was das vorherige hinterlassen hat. Der erste NC-Satz gibt die Modi ausdrücklich an: Absolutmaß-Programmierung (G90), Fräserradiuskorrektur aus (G40), Werkzeuglängenkorrektur aufgehoben (G49), feste Bearbeitungszyklen aufgehoben (G80), den Werkstücknullpunkt (G54 und seine Verwandten) und die Ebene. Danach folgen der Werkzeugwechsel und die Werkzeuglängenkorrektur.

**Zoll oder Millimeter.** Eine CNC-Steuerung, die das letzte Programm in Zoll zurückgelassen hat, liest Millimeterwerte als Zoll, ein Fehler um den Faktor 25. Die Einheit wird nach RS-274 mit G20 (Zoll) oder G21 (Millimeter) in einem eigenen NC-Satz vor jeder Bewegung angegeben.

**Werkzeugmittelpunkt (TCP) oder nicht.** Bei einer Maschine mit Schwenkachsen kann entweder die CNC-Steuerung die Werkzeugspitze am programmierten Punkt halten, während die Achsen schwenken (TCP, auch RTCP oder TCPM genannt, mit einem Wort wie G43.4), oder das Programm kann in Achspositionen geschrieben werden. Eine Dreiachsmaschine hat weder das eine noch das andere.

**Das erste Programm einer neuen Maschine.** Fahren Sie zuerst einen Luftschnitt. Prüfen Sie die Einheiten, die Werte für Werkstücknullpunkt und Werkzeuglänge gegen das, was in der Maschine hinterlegt ist, die Drehrichtung der Hauptspindel und wie die Maschine einen Werkzeugwechsel ausführt. Fahren Sie dann mit dem [Einfahren](@/guide/fundamentals/proving-out.md) fort.

## Was CamCraft tut

- **Eingebaute Postprozessoren** sind Skripte. Beispiele sind Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera und Fanuc Lathe. Sie können auch eigene laden. Die Aufspannung wählt ihren Postprozessor und ihre Maschine; siehe [Aufspannungen](@/guide/set-up/setups.md) und [Maschinentypen](@/guide/check-and-post/machines.md).
- **Startsätze.** Bei jedem Arbeitsgang schreibt der Postprozessor der Fanuc-Familie den Absolutmaß-Modus, den Werkstücknullpunkt, Fräserradiuskorrektur aus, Werkzeuglängenkorrektur aufgehoben und feste Bearbeitungszyklen aufgehoben, danach den Werkzeugwechsel und die Werkzeuglängenkorrektur. Sowohl der Fanuc- als auch der Haas-Postprozessor geben die XY-Ebene an.
- **Einheiten.** Die Einstellung **Program units** des Dokuments wählt Millimeter oder Zoll für die Anzeige und das ausgegebene Programm. Die Maschinendatei wählt sie nicht. Der Fanuc- und der Haas-Postprozessor schreiben G21 (Millimeter) oder G20 (Zoll) in einem eigenen NC-Satz vor jeder Bewegung. Der Carvera-Postprozessor lehnt ein Zoll-Dokument ab, weil seine Firmware nur Millimeter akzeptiert. Prüfen Sie den ersten NC-Satz gegen die Einheiten, die Ihre CNC-Steuerung erwartet.
- **Geschwenkte Ausgabe.** Der Fanuc-Postprozessor aktiviert seinen Werkzeugmittelpunkt-Modus (G43.4), wenn die Werkzeugbahn ein Schwenken des Werkzeugs enthält. Der Zwischendatenstrom ist so spezifiziert, dass ein Postprozessor, der die Maschine prismatisch hält, einen geschwenkten Datensatz ablehnt, statt ihn umzudeuten ([die Spezifikation des Datenstroms](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Siehe [Maschinentypen](@/guide/check-and-post/machines.md) und [Mehrachsige Arbeitsgänge](@/guide/multi-axis/operations-multiaxis.md).
- **Maschinendateien** geben Fakten an (Verfahrweg der Achsen, Drehzahlbereich der Hauptspindel, Werkzeugwechsler, Gewindebohren ohne Ausgleichsfutter, Kühlmittelcodes), und das Programm wird gegen die angegebenen Fakten geprüft. Eine Maschinendatei ist keine Garantie dafür, dass eine reale Maschine sicher ist: Prüfen Sie ihre Werte anhand des Handbuchs. Wie eine neue Maschine dokumentiert wird, beschreibt die [Anleitung zur Aufnahme neuer Maschinen](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Die Ausgabe des Postprozessors ist immer ein erster Entwurf. Lesen Sie das erste Programm vor dem Ausführen Zeile für Zeile anhand des Handbuchs Ihrer CNC-Steuerung. Siehe [NC-Ausgabe](@/guide/check-and-post/posting.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
