+++
title = "Werkzeugbahnstrategie"
description = "Adaptives und konventionelles Schruppen, Gleichlauffräsen und Gegenlauffräsen, Schlichtstrategien und Restmaterialbearbeitung."
weight = 3
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Konventionelles Schruppen** räumt eine Tasche in Ringen mit gleichmäßigem Versatz oder zeilenweise aus. In Ecken und beim Schließen eines Rings kommt das Werkzeug plötzlich mit mehr Material in Eingriff, sodass die Belastung sprunghaft ansteigt. Vorschub und Zustellung müssen für die ungünstigste Stelle eingestellt werden.

**Adaptives Schruppen (mit konstantem Eingriff)** formt die Werkzeugbahn so, dass der Eingriff des Werkzeugs überall nahe an einer vorgegebenen Grenze bleibt, mit Bögen statt scharfer Richtungswechsel. Weil die Belastung gleichmäßig ist, erlaubt es einen tieferen axialen Schnitt und einen höheren Vorschub und verteilt den Verschleiß über die gesamte Span-Nutlänge.

**Gleichlauffräsen im Vergleich zum Gegenlauffräsen.** Beim Gleichlauffräsen dreht sich das Werkzeug am Berührpunkt in Vorschubrichtung: Der Span beginnt dick und endet dünn. Das ergibt meist eine bessere Oberflächengüte und weniger Reiben und zieht das Werkzeug in den Schnitt, deshalb ist eine Maschine ohne Umkehrspiel erforderlich. Das Gegenlauffräsen beginnt dünn und endet dick und drückt das Werkzeug weg. Beim Schruppen einer harten Zunderschicht auf der Oberfläche ist es manchmal günstiger. Gleichlauffräsen ist die übliche Voreinstellung.

**Die Schlichtstrategie nach der Fläche wählen.** Für steile Wände eignen sich Durchgänge auf konstanten Z-Ebenen (Waterline). Für wenig geneigte und ebene Bereiche eignen sich Durchgänge, die der Fläche zeilenweise folgen, weil bei einem Waterline-Durchgang der Bahnabstand wächst, je flacher die Fläche wird. Für Bodenflächen eignet sich ein einzelner ebener Durchgang. Die meisten 3D-Bauteile brauchen beides: nach der Neigung teilen, damit jede Strategie die Flächen bearbeitet, für die sie gut geeignet ist.

**Restmaterialbearbeitung.** Nach einem großen Werkzeug bleibt Material in Ecken und engen Bereichen stehen. Ein späterer Arbeitsgang mit einem kleineren Werkzeug kann auf genau diese Bereiche beschränkt werden, statt alles noch einmal zu bearbeiten.

## Was CamCraft tut

- **Adaptive** ist eine Art von Arbeitsgang (2D). Unter **Method** wählen Sie **Spiral** oder **Trochoidal**, mit **Optimal load** und **Stock to leave** auf der Registerkarte Passes. Die trochoidale Methode bietet außerdem **Max engagement**, **Loop width** und **Return** (**Auto**, **Microlift** oder **Retract**). **Forward step** gehört zum separaten Arbeitsgang Trochoidal Slot. Die 3D-Tasche hat zusätzlich eine adaptive Strategie je Ebene.
- **Climb milling** ist ein Kontrollkästchen auf der Registerkarte Feeds bei den Arten für das Fräsen.
- **3D Finish** bietet Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph und Flow. **Steep and shallow** teilt die Fläche nach der Neigung, mit einer Einstellung für jede Seite.
- **Rest roughing** ist ein Kontrollkästchen bei der 3D-Tasche: Eine abschließende Stufenfolge von Schnitten trägt ab, was die Ebenen stehen lassen. Über Aufspannungen hinweg kann das Rohteil aus der vorherigen Aufspannung übernommen werden, sodass spätere Prüfungen sehen, was die frühere übrig gelassen hat.
- Das Pencil-Schlichten fährt die konkaven Ecken ab, die eine größere Referenzkugel stehen lässt.

Die vollständige Liste der Arten und ihrer Einstellungen steht auf der Seite [Arbeitsgänge](@/guide/operations/_index.md); ihre Anordnung wird unter [Reihenfolge der Arbeitsgänge](@/guide/check-and-post/order-of-operations.md) behandelt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
