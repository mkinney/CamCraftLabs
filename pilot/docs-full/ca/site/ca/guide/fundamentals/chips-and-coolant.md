+++
title = "Evacuació de ferritges i refrigerant"
description = "Com treure les ferritges dels talls profunds, i els paràmetres de refrigerant que escriu CamCraft."
weight = 5
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**Les ferritges han de sortir del tall.** Una ferritja que es queda en una caixera o ranura profunda es torna a tallar. Això escalfa l'aresta de tall, marca la superfície i pot encallar l'eina. El risc augmenta amb la profunditat, amb les ranures estretes (on les ferritges no tenen on anar) i amb els materials enganxosos.

**Caixeres i ranures profundes.** Talleu en passos de profunditat limitada en lloc d'utilitzar tota la longitud de la part tallant. En una ranura, les ferritges només poden sortir pel canal dels llavis, així que feu un tall més lleuger, reduïu la profunditat de passada o utilitzeu una eina amb menys llavis.

**Trepat profund amb retirades.** En un forat profund, la broca es retira parcialment, o del tot, entre passos perquè s'evacuïn les ferritges i el refrigerant pugui arribar a la punta. Un forat amb una profunditat superior a uns quants diàmetres normalment ho necessita.

**Aire, boira o inundació.** El refrigerant per inundació refreda i arrossega les ferritges, i és adequat per a l'acer i els talls profunds. La boira és més suau. Un raig d'aire retira les ferritges i evita el xoc tèrmic que un refrigerant intermitent provoca al metall dur, i és una opció habitual per a l'alumini i els plàstics. El refrigerant a través de l'eina fa arribar el fluid a la punta en un forat profund.

## Què fa CamCraft

- **Trepatge per passos.** El **Cycle** de l'operació de trepatge ofereix **Peck** per trencar la ferritja i **Deep peck (full retract)** per retirar l'eina completament entre passos, a més dels cicles de trepatge, roscatge amb mascle i mandrinat. **Peck depth** defineix l'increment. **Dwell at bottom** s'aplica als cicles que l'admeten.
- **Stepdown** limita la profunditat per nivell en les caixeres i les ranures.
- **Coolant** es tria per a cada operació: **Off**, **Flood**, **Mist**, **Air** o **Through tool**. El postprocessador activa el codi propi de la màquina per a l'operació. **Air** és un raig d'aire que retira les ferritges sense cap líquid. Una opció per a la qual la màquina no declara cap codi, com ara aire en una màquina sense entrada d'aire, o refrigerant a través de l'eina en una màquina que no en té, bloqueja el postprocessament amb un missatge que l'anomena, en lloc d'escriure-la per suposició. Els modes de refrigerant els declara el fitxer de descripció de la màquina; vegeu [Tipus de màquines](@/guide/check-and-post/machines.md). Una màquina que només té aire com a refrigerant comença les operacions noves amb **Air**.
- **El valor per defecte ve de la màquina.** Una operació nova comença amb el refrigerant que el seu fitxer de descripció de la màquina declara per defecte. Les fresadores CNC Grbl, grblHAL, TinyG i Sienci AltMill comencen les operacions noves amb **Off**: la majoria de fresadores CNC d'afició no tenen refrigerant per inundació, i el seu pin M8 sovint no està cablejat o acciona una altra cosa. Flood i Mist continuen disponibles per a les fresadores que en tenen. Un fitxer de descripció de la màquina que no declara cap valor per defecte comença les operacions noves amb **Flood**, o amb el seu primer refrigerant si no declara inundació. Una operació conserva el refrigerant que té desat, de manera que un document existent es postprocessa com abans.
- **Un document conserva la seva pròpia còpia de la màquina.** Un document desat abans que existís aquest valor per defecte encara comença les operacions noves amb **Flood**. Torneu a triar la màquina al selector de màquines per obtenir-ne el valor per defecte.

CamCraft no modela les ferritges, de manera que no us pot avisar que una ranura s'embussarà. Observeu el primer tall.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
