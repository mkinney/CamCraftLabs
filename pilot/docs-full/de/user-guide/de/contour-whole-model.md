> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour an einem ganzen Modell

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Eine **2D Contour** ohne gewählte Flächen oder Kanten legt ihren Schnitt rund um das ganze Bauteil. Wenn das Bauteil unterhalb von Top Z nach außen wächst (eine Schulter, eine Stufe, eine Fase), folgt die Kontur jedem tieferen, breiteren Umriss bis zu Bottom Z.

## Ein neuer Umriss wird ab Top Z stufenweise abgesenkt

Die Kontur kennt den Rohteilumriss nicht. Sie nimmt an, dass das Material außerhalb des Bauteils bis Top Z reicht, oder bis zur Rohteiloberseite, wenn das Rohteil über Top Z hinausragt. Ein Umriss, der außerhalb jedes zuvor geschnittenen Durchgangs liegt, wird von Top Z abwärts geschnitten, jeweils um eine Schnitttiefe. Der erste Durchgang des neuen Umrisses wird nie auf der Ebene vergraben, auf der dieser Umriss erscheint.

## Der dünne Streifen einer sehr steilen Fase

Ein Umriss, der weniger als 0.05 mm außerhalb der zuvor geschnittenen Durchgänge liegt, wird nicht von Top Z aus abgestuft. Er wird nur auf seiner eigenen Ebene geschnitten. Dieser Durchgang schneidet auch den dünnen Streifen außerhalb der früheren Durchgänge, in voller Höhe von Top Z bis zu diesem Durchgang, in einem Schnitt.

Das passiert bei einer sehr steilen Fase oder einer leichten Formschräge: Jedes Tiefenband wächst dann um weniger als 0.05 mm. Ein gemessener Fall: Eine kreisförmige Fase, die je mm Tiefe um 0.02 mm wächst, hinterlässt bei einer Schnitttiefe von 2 mm Streifen von 0.04 mm Breite. Der Schnitt des letzten Bandes erfasst seinen Streifen auf 20 mm Höhe, von Top Z bis Bottom Z.

Der radiale Eingriff eines solchen Schnitts ist kleiner als 0.05 mm, wie bei einem leichten Durchgang beim Schlichten, aber über die gesamte Span-Nutlänge, die im Eingriff ist. Wenn Ihr Werkzeug oder Werkstoff das nicht aushält, verwenden Sie eine kleinere Schnitttiefe oder bearbeiten Sie die Fase in einem eigenen Arbeitsgang.

## Hinweise, die die Kontur ausgibt

- "the outline changes between Z a and Z b but has no floor level there" (der Umriss ändert sich zwischen Z a und Z b, hat dort aber keine Bodenfläche): Eine Wand zwischen zwei Tiefenbändern hat keine Ebene, auf der das Werkzeug frei vom Bauteil stehen kann. Diese Wand wird nicht geschnitten. Verwenden Sie eine kleinere Schnitttiefe.
- "the ring at (x, y) has no floor level between Z a and Z b" (der Ring bei (x, y) hat zwischen Z a und Z b keine Bodenfläche): dasselbe gilt für einen Umriss eines Bandes, dessen Schnitt andere Umrisse erfasst.
- "stock stays near (x, y) between the sweeps of two outlines" (Rohteil bleibt bei (x, y) zwischen den Überstreichungen zweier Umrisse stehen): Die Kontur räumt das Rohteil zwischen den Durchgängen um zwei Umrisse nicht ab.
- "levels below skipped" (darunterliegende Ebenen übersprungen): Ein Umriss endet auf massivem Bauteilmaterial, und kein späteres Band erzeugt Schnitte auf den Ebenen darunter. Wo sich vom Bauteil kein Querschnitt bilden lässt, bleibt die Kontur dort stattdessen mit Namensangabe stehen. Eine Bohrung, die sich nach unten verengt, gibt keinen solchen Hinweis: Die engere Bohrung wird im nächsten Band geschnitten.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
