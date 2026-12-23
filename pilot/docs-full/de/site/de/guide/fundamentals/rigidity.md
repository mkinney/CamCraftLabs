+++
title = "Steifigkeit, Rattern und Durchbiegung"
description = "Warum lange Werkzeuge, dünne Wände und lose Aufspannungen schlechte Schnitte ergeben und was Sie ändern können."
weight = 4
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Werkzeuglänge im Verhältnis zum Durchmesser.** Ein Werkzeug biegt sich wie ein Kragbalken: Die Durchbiegung wächst mit der dritten Potenz der Auskraglänge und fällt mit der vierten Potenz des Durchmessers. Ab einer Auskraglänge von etwa dem Vierfachen des Durchmessers braucht ein Werkzeug leichtere Schnitte, ab etwa dem Sechsfachen deutlich leichtere. Ein durchgebogenes Werkzeug erzeugt eine schräge Wand: Das Teil wird unten breiter als oben.

**Dünne Wände und Bodenflächen.** Eine dünne Wand weicht vor dem Werkzeug aus, federt zurück und wird dann noch einmal geschnitten. Das führt zu Rattern, schlechter Maßhaltigkeit und einer rauen Oberfläche. Eine dünne Bodenfläche verhält sich unter axialer Last genauso.

**Aufmaß für die Steifigkeit stehen lassen und zuletzt schlichten.** Schruppen Sie, solange das Teil noch ein dicker, steifer Block ist. Lassen Sie ein Schlichtaufmaß stehen und bringen Sie die dünnen Merkmale in einem letzten leichten Durchgang auf Maß, am besten in mehreren flachen Durchgängen, damit Material unter dem Werkzeug, das noch nicht abgetragen ist, die Wand stützt.

**Verzug des Teils.** Das Zerspanen setzt Spannungen im Material frei, und das Spannen kann ein dünnes Teil verformen. Üblich ist es, beide Seiten zu schruppen, bevor eine davon geschlichtet wird, und das Teil vor einem Schlichtdurchgang zu lösen und leicht neu zu spannen, damit es sich setzen kann.

**Wenn es rattert.** Rattern ist eine selbsterregte Schwingung: ein gleichmäßiger Abstand der Marken und eine wellige Oberfläche. Ändern Sie immer nur eine Sache: Verringern Sie den radialen Eingriff, verkürzen Sie die Auskraglänge, prüfen Sie die Spannmittel und ändern Sie dann die Spindeldrehzahl ein wenig nach oben oder unten (die Drehzahl, die eine Resonanz vermeidet, findet man durch Probieren). Weniger Vorschub bei gleicher Drehzahl macht es meist schlimmer, weil der Span zu dünn wird.

## Was CamCraft tut

- **Stock to leave** auf der Registerkarte „Passes“ ist das Schlichtaufmaß: Das Schruppen endet um diesen Betrag vor dem Modell, und ein späterer Arbeitsgang schlichtet den Rest. Legen Sie das Schlichten in der Reihenfolge an das Ende; siehe [Reihenfolge der Arbeitsgänge](@/guide/check-and-post/order-of-operations.md).
- **Haltestege an der Kontur** (Anzahl, Breite und Höhe der Stege) halten ein Teil am Rohteil fest, während sein Umriss geschnitten wird.
- **Seitliche Zustellung, Schnitttiefe und Eingriff** gelten je Arbeitsgang. Ein leichter Schlichtdurchgang an einer dünnen Wand ist deshalb ein eigener Arbeitsgang mit eigenen Einstellungen.
- **Werkzeughalter und Auskraglänge** werden beim Werkzeug gespeichert, und Kollisionen mit ihnen werden geprüft ([Werkzeugauswahl](@/guide/fundamentals/tool-selection.md)).
- **Workholding** und Vorrichtungen gehören zur Aufspannung, und Kollisionen mit Vorrichtungen werden geprüft; siehe [Spannmittel](@/guide/set-up/workholding.md).

CamCraft berechnet weder die Durchbiegung des Werkzeugs noch das Nachgeben des Teils noch das Rattern. Es kann Sie nicht warnen, dass eine Wand zu dünn oder ein Werkzeug für einen Schnitt zu lang ist. Diese Beurteilung und die Kontrolle beim ersten Schnitt liegen bei Ihnen.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
