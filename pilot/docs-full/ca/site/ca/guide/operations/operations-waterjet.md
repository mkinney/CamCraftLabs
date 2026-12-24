+++
title = "Tall per raig d'aigua"
description = "L'operació de perfil per raig d'aigua (Waterjet Profile): solc de tall, sentit del tall, entrades i sortides, ponts de subjecció, la màquina de raig d'aigua i el postprocessador que necessita, i els rebuigs que és més probable que trobeu."
weight = 7
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència de l'operació de perfil **Waterjet Profile (perfil per raig d'aigua)**, l'únic tipus del grup **Waterjet** de la cinta d'[operacions](@/guide/operations/_index.md). Per a les pestanyes i per saber què selecciona un clic, consulteu aquella pàgina; per saber què significa un rebuig en general, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades), els avanços en mm/min (in/min) i els temps en segons.

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

## La màquina, l'eina i el postprocessador

**Una màquina de raig d'aigua.** El perfil per raig d'aigua (Waterjet Profile) necessita una estacada amb una màquina de raig d'aigua (vegeu [Màquines](@/guide/check-and-post/machines.md)).

**Un broquet.** L'eina és un **Waterjet nozzle**, i el seu diàmetre és l'amplada del solc de tall. Qualsevol altre tipus d'eina es rebutja ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width": un perfil per raig d'aigua munta un broquet de raig d'aigua, no una altra eina; el seu diàmetre és l'amplada del solc de tall).

**Un postprocessador de raig d'aigua.** El postprocessador ISO genèric per a raig d'aigua abrasiu (`waterjet-iso.cps`) només serveix per a màquines de raig d'aigua. Obre i tanca el raig per a cada contorn, i pot enviar els arcs com a línies rectes a un control sense G2/G3. Quan un postprocessador sense les funcions d'enllaç (hooks) del raig es troba amb una secció de raig d'aigua, els avisos del postprocessador n'indiquen el nom ("... does not define onJetOn / onJetOff - use a waterjet post": no defineix onJetOn / onJetOff; feu servir un postprocessador de raig d'aigua).

## Waterjet Profile (perfil per raig d'aigua)

{{ <icon name="op-waterjet-profile" /> }} ![Vista superior del recorregut del raig des d'un punt de perforació al retall, al llarg d'una entrada en arc i al voltant del perfil exterior de la xapa.](../../../operation-paths.svg#WaterjetProfile)

**Per a:** tallar peces de xapa plana: un tall passant per contorn, amb el solc de tall desplaçat cap al costat sobrant, entrades que comencen al retall i els forats tallats abans del contorn exterior que allibera la peça.

**Seleccions:** els contorns tancats i els trajectes oberts que cal tallar, a la pestanya Geometry. Sense seleccions, talla la silueta passant del model.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Amplada del solc de tall | Broquet: el diàmetre del broquet |
| Geometry | Compensació | A l'ordinador (trajectòria desplaçada); o al control numèric (G41/G42) |
| Geometry | Sentit | Exterior CW, forats CCW; o invertit: exterior CCW, forats CW |
| Geometry | Costat del tram obert | Sobre la línia central |
| Geometry | Envia els arcs com a línies | desactivat (tolerància de línia 0.01 quan està activat) |
| Alçades | Alçada de seguretat (raig apagat) / Part superior de la xapa / Part inferior de la xapa | de l'estacada |
| Passades | Subjecta amb ponts | desactivat |
| Lead in / Lead out | Forma de l'entrada i la sortida | Arc |
| Lead in / Lead out | Longitud d'entrada / Longitud de sortida | 3 / 2 |
| Avanços | Avanç de tall | 100 |
| Avanços | Temps de perforació / Retard de l'abrasiu | 1 / 0 |

**Amplada del solc de tall.** La trajectòria és el centre del raig: cada moviment de tall queda separat de la peça, cap al costat del sobrant, a una distància de la meitat de l'amplada del solc de tall. Es fa un sol tall passant a la part superior de la xapa; no hi ha passades successives en profunditat.

**Ponts de subjecció.** **Hold with tabs** deixa interrupcions sense tallar de **Tab width** que subjecten una peça a la xapa. **Automatic tabs** distribueix un nombre de ponts, o un pont a cada separació, de manera uniforme al voltant de cada contorn exterior, lluny de les cantonades vives. Amb una separació, cap tall entre dos ponts no és més llarg que la separació: si un pont s'ha d'apartar d'una cantonada, CamCraft n'afegeix un més. Una posició de pont s'aplica al contorn més proper al seu X, Y. Un ajust específic de contorn dona al contorn més proper al seu punt els seus propis ponts automàtics, o cap. **Suppress an automatic tab** (pestanya Passes) omet el pont automàtic més proper a un punt que indiqueu, dins de l'amplada del pont més el radi del solc de tall; els altres ponts conserven el seu lloc. Un punt que no designa cap pont automàtic, o dos punts que designen el mateix, es rebutgen indicant-ne el nom. L'eina MCP `edit_operation` defineix la llista amb `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (pestanya Passes) mou el primer pont automàtic de cada contorn aquesta distància al llarg del seu tall des del punt mitjà de la seva aresta més llarga; els altres el segueixen, el nombre no canvia i el desplaçament fa la volta al contorn. 0 (el valor per defecte) col·loca els ponts on han estat sempre. L'eina MCP `edit_operation` el defineix amb `{"tabs": {"start_offset": 10}}`.

**Llaços de cantonada i sobretall.** Com a [Plasma Profile](@/guide/operations/operations-plasma.md), una cantonada exterior que fa girar el tall un angle indicat o més pot tenir un llaç triangular o en arc al retall, i el **sobretall** allarga el tall de cada contorn tancat més enllà del seu inici. Es defineixen mitjançant MCP (`corner_loops` i `overcut`), es rebutgen amb la compensació **In control** i es comproven respecte de la peça i les peces veïnes tenint en compte el solc de tall. Un llaç que no té espai s'escurça, o es rebutja indicant-ne el nom.

**Entrades i sortides.** La perforació es fa al sobrant. Una entrada o sortida que no té espai al costat de la peça s'escurça, i un forat estret es perfora al seu centre.

**Avanços.** Indiqueu les dades de tall per al material i el gruix de la xapa a partir de la recepta del broquet. L'avanç i el temps de perforació per defecte només són un punt de partida segur.

**Rebuigs habituals:** "waterjet profile: no contour to cut" (perfil per raig d'aigua: no hi ha cap contorn per tallar); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (perfil per raig d'aigua: la part inferior de la xapa queda per sobre de la superior); "the kerf width must be a positive number (it is ...)" (l'amplada del solc de tall ha de ser un nombre positiu); "the cut feed must be a positive number (it is ...)" (l'avanç de tall ha de ser un nombre positiu).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
