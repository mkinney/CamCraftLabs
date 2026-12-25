+++
title = "Rigidesa, vibracions i flexió"
description = "Per què les eines llargues, les parets primes i les estacades poc fermes donen un mal tall, i què cal canviar."
weight = 4
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**Relació entre la longitud i el diàmetre de l'eina.** Una eina flexiona com una biga en voladís: la flexió creix amb el cub del voladís i disminueix amb la quarta potència del diàmetre. Quan el voladís supera aproximadament quatre vegades el diàmetre, l'eina necessita talls més lleugers, i a partir d'unes sis vegades en necessita de molt més lleugers. Una eina flexionada talla una paret cònica i deixa la peça més ampla a baix que a dalt.

**Parets i fons prims.** Una paret prima cedeix i s'aparta de l'eina, torna enrere per efecte elàstic i llavors rep un altre tall, cosa que provoca vibracions, mides incorrectes i un acabat rugós. Un fons prim fa el mateix sota càrrega axial.

**Deixeu material en brut per mantenir la rigidesa i feu-ne l'acabat al final.** Feu el desbast mentre la peça encara és un bloc gruixut i rígid. Deixeu un excedent d'acabat i porteu els elements prims a mida amb el tall d'una passada final lleugera, idealment en diverses passades poc profundes perquè la paret quedi suportada pel material sense mecanitzar de sota l'eina.

**Moviment de la peça.** El tall allibera tensions del material, i la força de subjecció pot deformar una peça prima. Fer el desbast de les dues cares abans de fer l'acabat de cap d'elles, i afluixar i tornar a subjectar suaument abans d'una passada d'acabat, són maneres habituals de deixar que s'assenti.

**Quan hi ha vibració.** La vibració regenerativa és una vibració autoexcitada: un to regular i una superfície ondulada. Canvieu una sola cosa cada vegada: reduïu el contacte radial, escurceu el voladís, comproveu la subjecció de la peça i, després, pugeu o baixeu una mica la velocitat de gir del capçal (la velocitat que evita una ressonància es troba provant). Reduir l'avanç mantenint la mateixa velocitat normalment empitjora la situació, perquè la ferritja queda massa prima.

## Què fa CamCraft

- **Stock to leave** a la pestanya Passes és l'excedent d'acabat: el desbast s'atura aquesta quantitat abans d'arribar al model, i una operació posterior fa l'acabat. Poseu l'acabat al final de la seqüència; vegeu [Ordre de les operacions](@/guide/check-and-post/order-of-operations.md).
- **Contour tabs** (nombre, amplada i alçada dels petits ponts de material) mantenen una peça perfilada unida a la peça en brut mentre se'n talla el contorn.
- **L'amplada de tall, la profunditat de passada i el contacte** es defineixen per operació, de manera que una passada d'acabat lleugera en una paret prima és una operació separada amb els seus propis paràmetres.
- **Els portaeines i el voladís** es desen a l'eina, i les col·lisions amb ells es comproven ([Selecció d'eines](@/guide/fundamentals/tool-selection.md)).
- **Workholding** i els utillatges pertanyen a l'estacada, i les col·lisions amb els utillatges es comproven; vegeu [Subjecció de la peça](@/guide/set-up/workholding.md).

CamCraft no modela la deflexió de l'eina, la flexió de la peça ni la vibració regenerativa. No us pot advertir que una paret és massa prima o que una eina és massa llarga per a un tall. Aquest criteri, i la comprovació del primer tall, són cosa vostra.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
