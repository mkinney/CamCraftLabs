+++
title = "Estratègia de trajectòria de l'eina"
description = "Desbast adaptatiu i convencional, fresatge en concordança i en oposició, estratègies d'acabat i mecanitzat del material restant."
weight = 3
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**El desbast convencional** buida una caixera amb anells equidistants o amb passades paral·leles d'anada i tornada. A les cantonades i quan es tanca un anell, l'eina agafa de sobte més material, de manera que la càrrega fa un pic. L'avanç i la profunditat s'han d'ajustar per al punt més desfavorable.

**El desbast adaptatiu (de contacte constant)** dona forma a la trajectòria de manera que el contacte de l'eina es mantingui a tot arreu a prop d'un límit fixat, amb arcs en lloc de girs bruscos. Com que la càrrega és estable, permet un tall axial més profund i un avanç més alt, i reparteix el desgast al llarg de tota la longitud de la part tallant.

**Fresatge en concordança o en oposició.** En el fresatge en concordança, l'eina gira en el mateix sentit que l'avanç al punt de contacte: l'encenall comença gruixut i acaba prim. Normalment dona un millor acabat i menys fregament, i estira l'eina cap al tall, de manera que necessita una màquina sense joc (backlash). El fresatge en oposició comença prim i acaba gruixut, i empeny l'eina cap enfora. En desbastar una superfície amb una crosta dura, de vegades és preferible. La concordança és l'opció habitual per defecte.

**Triar l'estratègia d'acabat segons la superfície.** A les parets molt inclinades els convenen les passades que segueixen nivells de Z constant (contornejat a Z constant). A les zones poc inclinades i planes els convenen les passades paral·leles d'anada i tornada que segueixen la superfície, perquè en una passada a Z constant la separació augmenta a mesura que la superfície s'aplana. Als fons els convé una única passada plana. La majoria de peces 3D necessiten totes dues coses: dividiu-les segons el pendent, de manera que cada estratègia talli les superfícies per a les quals és adequada.

**Mecanitzat del material restant.** Després d'una eina gran, queda material a les cantonades i a les zones estretes. Una operació posterior amb una eina més petita es pot limitar només a aquestes zones en lloc de tornar-ho a tallar tot.

## Què fa CamCraft

- **Adaptive** és un tipus d'operació (2D). El seu **Method** permet triar **Spiral** o **Trochoidal**, amb **Optimal load** i **Stock to leave** a la pestanya Passes. El mètode Trochoidal també ofereix **Max engagement**, **Loop width** i **Return** (**Auto**, **Microlift** o **Retract**). **Forward step** pertany a l'operació Trochoidal Slot, que és independent. La caixera 3D també té una estratègia adaptativa per nivell.
- **Climb milling** és una casella de selecció a la pestanya Feeds dels tipus de fresatge.
- **3D Finish** ofereix Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph i Flow. **Steep and shallow** divideix la superfície segons el pendent, amb un paràmetre per a cada costat.
- **Rest roughing** és una casella de selecció de la caixera 3D: una sèrie esglaonada final talla el que els nivells deixen sense tallar. Entre estacades, el material en brut es pot traspassar des de l'estacada anterior, de manera que les comprovacions posteriors veuen el que ha deixat l'anterior.
- L'acabat Pencil recorre els racons còncaus que una bola de referència més gran deixa sense tallar.

La llista completa de tipus i els seus paràmetres és a la pàgina [Operacions](@/guide/operations/_index.md); com ordenar-les s'explica a [Ordre de les operacions](@/guide/check-and-post/order-of-operations.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
