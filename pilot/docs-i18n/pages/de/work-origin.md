> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Wo der Werkstück-Nullpunkt liegt und wie Sie ihn ändern

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Jede Aufspannung hat einen Werkstück-Nullpunkt (Werkstückkoordinatensystem). Das ist der Punkt, den das Programm X0 Y0 Z0 nennt, und der Punkt, den Sie an der Maschine antasten. Sind der Nullpunkt der Maschine und der Nullpunkt von CamCraft nicht derselbe Punkt, schneidet das Programm an der falschen Stelle, zum Beispiel im Luftschnitt über dem Bauteil. Prüfen Sie ihn vor dem ersten Schnitt.

## Wo CamCraft den Nullpunkt angibt

- **Die Seite WCS** (klicken Sie im Browser auf die Zeile **WCS** der Aufspannung). Die Zeile unter der Überschrift nennt in Worten, wo der Nullpunkt liegt, zum Beispiel `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Der Aufspannplan** hat dieselben Worte in seiner Zeile `origin:`, unter den Nummern des Werkstückkoordinatensystems.
- **Der Viewport** zeichnet den Nullpunkt als Achsentriade des Werkstückkoordinatensystems.

Die Worte beziehen den Nullpunkt auf den Rohteilquader oder, wenn es kein Rohteil gibt, auf die Grenzen des Modells. Links und rechts verlaufen entlang X, vorne und hinten entlang Y (Sie stehen vorne, bei -Y), und unten und oben entlang Z. Ein Nullpunkt, der nicht auf einer Ecke, einer Kantenmitte oder der Mitte des Quaders liegt, wird stattdessen als Abstände von der linken Seite, der Vorderseite und der Oberseite des Quaders angegeben.

Die Worte nennen das Rohteil immer so, wie es auf dem Maschinentisch liegt, von der Maschinenvorderseite gesehen. Das gilt bei einer Aufspannung, deren Bauteil ausgerichtet oder umgespannt (gewendet oder gedreht) ist, und bei einem gedrehten Werkstück-Nullpunkt: Der Rohteilquader wird auf den Tisch gestellt, und die Drehung des Nullpunkts ändert die Achsen des Programms, nicht die Ecke, auf der der Nullpunkt liegt.

Der Nullpunkt einer neuen Aufspannung liegt im Weltursprung, bis Sie ihn platzieren.

## So ändern Sie ihn

Auf der Seite WCS entweder:

- klicken Sie auf einen der neun Punkte **Anchor on** (nachdem Sie seine Z-Ebene gewählt haben), wodurch der Nullpunkt sofort platziert wird; oder
- geben Sie **X / Y / Z origin** und die Winkel ein und klicken Sie dann am Fuß der Seite neben **Close** auf **Set origin**. Die Schaltfläche ist ausgegraut, solange keine eingegebenen Werte darauf warten, angewendet zu werden.

Solange eingegebene Werte noch nicht angewendet sind, zeigt die Fußzeile **Origin not applied**. Das Schließen der Seite wendet sie nicht an. Die Vierteldrehungen und **Level** wirken sofort.

Das Dropdown für den Werkstücknullpunkt (G54-G59) unter der Seite wählt nur das Wort, das der Postprozessor schreibt. Es verschiebt den Nullpunkt nicht.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=de&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=de&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
