+++
title = "Oberflächengüte und Toleranz"
description = "Zeilenabstand und Rautiefe, Aufmaß zum Schlichten, Toleranzeinstellungen und Maßhaltigkeit über mehrere Aufspannungen."
weight = 6
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Rautiefe.** Ein Kugelfräser oder ein Werkzeug mit Spitzenrundung, das sich seitlich versetzt über eine gekrümmte Oberfläche bewegt, hinterlässt zwischen den Durchgängen einen Grat. Bei einer Kugel mit dem Radius `R` und einem Zeilenabstand `s` beträgt die Grathöhe `h = R - sqrt(R^2 - (s/2)^2)`, ungefähr `s^2 / (8R)`. Um eine Zielhöhe zu erreichen, beträgt der Zeilenabstand ungefähr `sqrt(8 R h)`. Halbiert man den Zeilenabstand, sinkt der Grat auf ein Viertel, bei doppelter Schnittzeit. Auf einer ebenen Bodenfläche hinterlässt der Zeilenabstand mit einem flachen Schaftfräser keinen Grat, dennoch muss eine Überlappung vorhanden sein.

**Aufmaß zum Schlichten.** Lassen Sie eine kleine, gleichmäßige Schicht für den Durchgang zum Schlichten stehen und zerspanen Sie sie mit einem leichten Schnitt bei konstanter Last. Ist es zu wenig, reibt das Werkzeug beim Schlichten auf den Unebenheiten vom Schruppen; ist es zu viel, wird es abgedrängt.

**Toleranz am Modell und an der Werkzeugbahn.** Das Modell hat Maßtoleranzen (was die Zeichnung zulässt). Die Werkzeugbahn hat eine eigene Toleranz: den größten Fehler, der durch die Annäherung von Kurven mit kurzen Bewegungen entsteht. Halten Sie die Toleranz der Werkzeugbahn deutlich innerhalb der Toleranz des Bauteils, etwa bei einem Bruchteil davon. Ein engerer Wert führt zu größeren Programmen und langsamerer Bewegung an der Maschine.

**Toleranz über mehrere Aufspannungen halten.** Jedes Umspannen fügt einen Positionsfehler hinzu. Features, die eine enge Beziehung zueinander einhalten müssen, werden am besten in derselben Aufspannung bearbeitet oder von einem gemeinsamen Bezug aus positioniert, etwa einer aufgebohrten Bohrung oder einer bearbeiteten Fläche.

## Was CamCraft tut

- **Cusp height** (Rautiefe) ist eine Einstellung an den Arbeitsgängen zum Fräsen. Bei den 3D-Arten zum Schlichten ist sie die Vorgabe für das Schlichten: Bahnen und Ebenen werden danach beabstandet, sodass die Grathöhe ungefähr der Rautiefe entspricht (bei einer groben Rautiefe etwas mehr). Wo der Zeilenabstand auf **Auto** steht, berechnet CamCraft ihn aus der Rautiefe und dem Werkzeug nach der Rautiefenformel; ein angegebener Zeilenabstand hat Vorrang.
- **Chord tolerance** (Sehnentoleranz) ist bei den 3D-Mustern zum Schlichten verfügbar, die angepasste Geraden und Bögen anbieten. Sie begrenzt den Sehnenfehler, wenn diese Bewegungen dem Modell folgen. **Auto** verwendet ein Viertel der Rautiefe. Dies steuert die Annäherung der Kurven, unabhängig von der Grathöhe zwischen den Durchgängen.
- **Eine Prüfung der Rautiefe** beim 3D-Schlichten meldet einen Grat, der außerhalb der Toleranz liegt. Er wird am Arbeitsgang angezeigt und benannt, ist aber ein Qualitätshinweis und blockiert den Postprozessor-Lauf nie (er ist weder eine Konturverletzung noch eine Kollision).
- **Stock to leave** ist das Aufmaß zum Schlichten.
- **Setups** übertragen das Rohteil und den Werkstücknullpunkt zwischen Aufspannungen (**Carry stock and WCS over**), und eine spätere Aufspannung kann das Material sehen, das eine frühere übrig gelassen hat. Siehe [Aufspannungen](@/guide/set-up/setups.md).

CamCraft liest keine Toleranzen aus dem Modell und prüft kein programmiertes Maß gegen eine Zeichnung. Das Programm ist eine Werkzeugbahn zur Geometrie des Modells hin; ob das Teil der Zeichnung entspricht, wird durch Messen entschieden. Die Genauigkeit der Aufspannung beim Umspannen hängt von Ihren Spannmitteln und vom Antasten ab und ist nichts, was CamCraft überprüfen kann.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
