+++
title = "Werkzeugauswahl und Reichweite"
description = "Die Wahl des kürzesten Werkzeugs, das weit genug reicht, und wie CamCraft Reichweite und Werkzeughalter prüft."
weight = 2
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Das kürzeste Werkzeug, das weit genug reicht.** Die Steifigkeit eines Werkzeugs nimmt mit der dritten Potenz seiner nicht abgestützten Länge ab. Verwenden Sie das kürzeste Werkzeug und die kleinste Auskraglänge (die Länge von der Stirnfläche des Werkzeughalters bis zur Spitze), mit der das tiefste Feature bei ausreichendem Sicherheitsabstand für den Werkzeughalter erreicht wird. Siehe [Steifigkeit](@/guide/fundamentals/rigidity.md).

**Durchmesser im Verhältnis zum Bauteil.** Ein Werkzeug kann keine Innenecke schneiden (Schnitt), die schärfer als sein eigener Radius ist; daher begrenzt der kleinste Eckenradius der Innenecken das größte Werkzeug zum Schlichten dieser Ecke. Zum Schruppen kann ein größeres Werkzeug verwendet werden; ein kleineres bearbeitet dann, was übrig ist (Restmaterialbearbeitung, siehe [Strategie der Werkzeugbahn](@/guide/fundamentals/toolpath-strategy.md)). In einer schmalen Tasche muss das Werkzeug außerdem mit Bewegungsspielraum in die engste Breite passen.

**Schneidenzahl und Werkstoff.** Eine kleinere Schneidenzahl lässt mehr Platz für Späne, was zu weichem, schmierendem Werkstoff und tiefen Nuten passt. Eine größere Schneidenzahl erlaubt bei gleichem Zahnvorschub einen höheren Vorschub und ergibt eine feinere Oberfläche in härterem Werkstoff. Hartmetall läuft schneller und ist steifer als HSS, bricht aber unter Stoßbelastung leichter aus.

**Sicherheitsabstand für den Werkzeughalter.** Der Werkzeughalter ist breiter als das Schneidwerkzeug. Beim Hinabreichen entlang einer Wand oder in eine Tasche kann der Werkzeughalter oder der Schaft das Bauteil oder eine Spannpratze treffen, bevor die Spitze es tut.

## Was CamCraft tut

Zu einem Werkzeug werden Durchmesser, Span-Nutlänge, Schaftdurchmesser und -länge, Durchmesser und Länge des Werkzeughalters, Anzahl der Spannuten, Schneidenmaterial und die Angabe gespeichert, ob es über Mitte schneidet. Ein Werkzeughalter kann auch ein modellierter Körper, ein Netz oder ein gezeichnetes Profil sein, und die Prüfungen lesen dann diesen Körper anstelle eines einfachen Zylinders.

- **Beim Bohren wird die Reichweite während der Generierung geprüft.** Ein Bohrer darf nicht tiefer in Material eindringen als seine nutzbare Spannut, und sein Werkzeughalter muss bei jeder Bewegung frei vom Rohteil bleiben. Beide Prüfungen lehnen ab und nennen dabei den Namen, bevor die Werkzeugbahn den Postprozessor erreichen kann.
- **Hinweise zur Reichweite beim Fräsen** kennzeichnen eine Tasche, einen Adaptive-, Offset- oder 2D-Kontur-Arbeitsgang, dessen Schnitt tiefer reicht als die Span-Nutlänge des Werkzeugs. Der Hinweis allein hält den Postprozessor-Lauf nicht zurück; darüber entscheiden die Prüfungen auf Kollision von Schaft und Werkzeughalter.
- **Kollisionen werden am simulierten Programm geprüft.** Die Simulation markiert Bewegungen, bei denen der Schaft oder die Werkzeugaufnahme durch Material fährt, bei denen eine Bewegung das Werkzeug durch eine Spannvorrichtung führt und bei denen ein Eilgang durch das Rohteil geht. Die markierten Bewegungen werden im Ansichtsfenster hervorgehoben, und ein markiertes Programm wird nicht über den Postprozessor ausgegeben. Eine Bewegung wird auf der Höhe jedes ihrer Punkte ausgewertet, Kreisbögen und Helixbahnen eingeschlossen: Ein helikaler Rückzug oder ein Gewindefräser, der vom Grund einer Bohrung nach oben fährt, wird dort gemeldet, wo sein Schaft oder seine Werkzeugaufnahme unterhalb der Oberkante einer Wand an dieser Wand vorbeifährt, und ein Bogen, der erst dann neben einer Wand nach unten fährt, wenn er sie bereits hinter sich gelassen hat, wird nicht gemeldet.
- **Werkzeuggrenzen der Maschine** (Werkzeuglänge und -durchmesser, die das Magazin aufnimmt) werden gegen die eingebundene Maschine geprüft, wenn diese sie angibt.

Was CamCraft nicht hat, ist ein eigener Bericht über „den kleinsten Innenradius in diesem Bauteil im Vergleich zu Ihrem Werkzeug“. Ein Werkzeug, das für eine Ecke zu groß ist, lässt dort einfach Material stehen; **Deviate** zeigt das stehen gebliebene Material, und eine Restmaterialbearbeitung mit einem kleineren Werkzeug kann es abtragen.

Zu den Begriffen rund um Werkzeugaufnahme und Auskraglänge siehe [Arbeitsgänge](@/guide/operations/_index.md) und das [Glossar](@/guide/reference/glossary.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
