+++
title = "Vorschübe und Drehzahlen"
description = "Schnittgeschwindigkeit, Zahnvorschub, Eingriff und Spanverdünnung sowie wo CamCraft diese Werte speichert und begrenzt."
weight = 1
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Vorschub und Drehzahl sind die zwei Zahlen, die darüber entscheiden, ob ein Schnitt schnell, sauber und ohne Schaden verläuft: wie schnell sich das Werkzeug dreht und wie schnell es sich bewegt.

## Die Grundlagen

Die **Surface speed** gibt an, wie schnell sich die Schneide am Außendurchmesser des Werkzeugs durch das Material bewegt. Sie hängt vom Werkstoff des Werkstücks und vom Werkstoff des Werkzeugs ab, nicht von der Werkzeuggröße. Der **Zahnvorschub** (Vorschub je Zahn, `fz`) gibt an, wie viel Material jede Schneide je Umdrehung abnimmt. Bei zu wenig reibt die Schneide, statt zu schneiden, und es entsteht Verschleiß an ihr; zu viel überlastet sie.

Die zwei Formeln, die daraus Maschineneinstellungen machen:

- Drehzahl: `n = Vc x 1000 / (pi x D)`, mit `Vc` in m/min, `D` in mm und `n` in rpm (in Zoll-Einheiten `n = Vc x 12 / (pi x D)` mit `Vc` in Fuß pro Minute und `D` in Zoll);
- Vorschubgeschwindigkeit: `vf = fz x z x n`, wobei `z` die Schneidenzahl ist.

**Eingriff.** Der radiale Eingriff (`ae`, die seitliche Zustellung) gibt an, wie viel vom Durchmesser seitlich im Schnitt ist; der axiale Eingriff (`ap`, die Schnitttiefe) gibt an, wie tief. Eine große axiale Tiefe bei geringem radialem Eingriff ist der übliche Weg, die volle Span-Nutlänge zu nutzen.

**Spanverdünnung.** Wenn der radiale Eingriff kleiner als der halbe Durchmesser ist, verlässt jede Schneide den Schnitt, bevor sie einen Span in voller Dicke abgenommen hat. Der tatsächliche Span ist dünner als `fz`. Bei einem Schnitt mit senkrechter Schulter ist das Verhältnis `2 x sqrt(r - r^2)`, mit `r = ae / D`. Um bei geringer seitlicher Zustellung die beabsichtigte Spandicke einzuhalten, erhöhen Sie den programmierten Vorschub mit dem Kehrwert dieses Verhältnisses. Die Korrektur hat eine Grenze: Bei sehr geringer seitlicher Zustellung wächst der Faktor ins Uferlose, daher wird er festgehalten.

**Vorschübe beim Eintauchen und auf Rampen.** Beim Eintauchen wird das Werkzeug axial belastet, wo ein Schaftfräser am schwächsten ist und die Späne nicht entweichen können. Deshalb ist der Vorschub beim Eintauchen viel niedriger als der Schnittvorschub. Ein Eintauchen über eine Rampe oder Helix verteilt das Absenken auf eine längere Werkzeugbahn.

**Den Schnitt beurteilen.** Ein gleichmäßiges, ruhiges Geräusch ist richtig. Kreischen oder Rattern bedeutet, dass die Drehzahl oder der Eingriff falsch ist. Die Späne sollten als saubere, gleichmäßig gefärbte Locken abgehen. Blaue oder dunkle Späne bei Stahl oder geschmolzene, verschweißte Späne bei Aluminium bedeuten zu viel Wärme für den Vorschub. Das sind Anhaltspunkte für die ersten Schnitte, keine Zahlenwerte.

**Eine weniger steife Maschine** braucht zuerst weniger Eingriff und einen niedrigeren Vorschub, bevor sie eine niedrigere Drehzahl braucht. Meist ändert man als Erstes den radialen Eingriff und verringert ihn.

## Was CamCraft tut

Auf der Registerkarte **Feeds** eines Arbeitsgangs:

- **Spindle speed** wird als U/min angezeigt und ist so editierbar, oder als Schnittgeschwindigkeit über den Durchmesser des Werkzeugs: m/min in einem Millimeter-Dokument, Oberflächen-Fuß pro Minute (SFM) in einem Zoll-Dokument. Die Drehzahl ist am Werkzeug gespeichert.
- **Feed** und **Plunge feed** sind getrennte Werte am Arbeitsgang.
- **Climb milling** ist ein Kontrollkästchen (siehe [Werkzeugbahnstrategie](@/guide/fundamentals/toolpath-strategy.md)).
- Die Gruppe **Cutting data** enthält den Werkstückwerkstoff des Dokuments, den Schneidstoff des Werkzeugs (HSS oder Hartmetall) und die Anzahl der Nuten. Sind alle drei angegeben, zeigt **Suggested** eine Start-Drehzahl und einen Start-Vorschub aus den obigen Formeln. Nichts ändert sich, bis Sie auf **Apply suggestion** klicken, und das Übernehmen ist ein einziger Schritt, der sich rückgängig machen lässt.
- `camcraft-tools speeds` lehnt einen Werkzeugdurchmesser ab, der null, negativ, nicht endlich oder größer als 1000 mm ist, sowie einen Durchmesser, der so klein ist, dass die Drehzahl oder der Vorschub überläuft. Dann wird kein Wert ausgegeben. Die Ablehnung nennt den Werkstoff des Werkzeugs und den Durchmesser. Der Befehl akzeptiert einen Durchmesser über 0 und bis 1000 mm. **Suggest feeds and speeds** in der Werkzeugbibliothek lehnt ebenfalls einen Durchmesser ab, der nicht größer als null ist.
- Die Werte des Vorschlags stammen aus einer kleinen eingebauten Tabelle von Werkstückgruppen, darunter Metalle, Kunststoffe und holzbasierte Werkstoffe für die Oberfräse, mit vorsichtigen Startwerten. Sie sind ein Ausgangspunkt, keine Grenze. Der Vorschlag hält die Grenze der Hauptspindel der Maschine der Aufspannung ein. Ist keine Maschine eingebunden, hält er die Grenze der Standard-Maschinendatei ein. Gegen diese prüft der Postprozessor die Aufspannung, sodass der Postprozessor die vorgeschlagene Drehzahl ausgibt. Die Hinweise sagen das dann ("no machine is mounted on this setup: the post checks it against the default machine file" (auf dieser Aufspannung ist keine Maschine eingebunden: Der Postprozessor prüft sie gegen die Standard-Maschinendatei)). Die Tabelle gilt nicht für jede Werkzeugart: Wenn sie nichts vorschlagen kann, sagt sie das und nennt die Art beim Namen.
- Die Korrektur der Spanausdünnung wird nur angewendet, wo der Arbeitsgang eine optimale Eingriffslast angibt. Beim Adaptive Clearing ist das der Fall.
- Drehwerkzeuge können eine konstante Schnittgeschwindigkeit und einen Vorschub pro Umdrehung angeben; der Postprozessor schreibt dann konstante Schnittgeschwindigkeit mit einer Begrenzung der maximalen Drehzahl.

**Grenzen, die CamCraft durchsetzt.** Der Vorschlag wird auf den angegebenen Drehzahlbereich der Hauptspindel und die Vorschub-Obergrenze der eingebundenen Maschine begrenzt, und jede Begrenzung wird im Vorschlag genannt. Unabhängig davon verweigert die Programmprüfung die Ausgabe durch den Postprozessor für einen Arbeitsgang, dessen Werkzeug über oder unter der für die Maschine angegebenen Drehzahl läuft, und für einen, dessen geschätzte Spindelleistung die angegebene Leistung der Maschine übersteigt (nur wenn Maschine, Werkstoff, Schneidenzahl und Eingriff alle angegeben sind; CamCraft leitet aus einem nicht angegebenen Wert keine Aussage ab).

Eine Aufspannung, die das Werkstück dreht, kann außerdem eine **Drehzahlgrenze der Spannmittel** angeben (die zulässige Drehzahl des Spannfutters oder der Spannzange). Bei konstanter Schnittgeschwindigkeit ist die Drehzahl-Obergrenze dann der niedrigste Wert aus den Grenzen der Maschine, des Werkzeugs und der Spannmittel. Bei konstanter Drehzahl wird ein Arbeitsgang über dieser Grenze unter Nennung seines Namens abgelehnt, nicht gedeckelt, weil der Schnitt mit dieser Drehzahl geplant wurde. Das schließt das Drehen mit dem Bauteil in der Hauptspindel auf einer Fräsmaschine ein, das die zulässige Drehzahl der Spannzange erfordert. Gewöhnliches Fräsen dreht das Werkstück nicht. Siehe [Aufspannungen](@/guide/set-up/setups.md) und [Spannmittel](@/guide/set-up/workholding.md).

CamCraft misst weder Geräusche noch Spanfarbe und bildet die Steifigkeit der Maschine nicht ab. Erst beim ersten Schnitt erfahren Sie, ob die Werte passen.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
