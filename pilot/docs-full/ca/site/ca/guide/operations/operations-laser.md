+++
title = "Tall per làser"
description = "L'operació de perfil Laser Profile: solc de tall, sentit de tall, entrades i sortides, ponts de subjecció, potència, la talladora làser que necessita i els rebuigs que és més probable que trobeu."
weight = 8
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència de l'operació de perfil **Laser Profile (perfil làser)**, l'únic tipus del grup **Laser** de la cinta d'[operacions](@/guide/operations/_index.md). Per a les pestanyes i el que se selecciona amb un clic, consulteu aquella pàgina; per saber què significa un rebuig en general, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades), els avanços en mm/min (in/min), els temps en segons i la potència en percentatge del màxim de la font làser.

El blau mostra el recorregut de l'operació; el gris mostra la peça. L'esquema no és una trajectòria NC generada i no té escala.

## La màquina, l'eina i el postprocessador

**Una talladora làser.** L'operació de perfil Laser Profile necessita una estacada amb una màquina que sigui una talladora làser (tipus de màquina `laser`, consulteu [Màquines](@/guide/check-and-post/machines.md)).

**Un capçal làser.** L'eina és un **Laser head**, i el seu diàmetre és l'amplada del solc de tall. El catàleg inicial té `LZ-KERF-020` (solc de tall de 0.2 mm). Qualsevol altre tipus d'eina es rebutja ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (un perfil làser munta un capçal làser, no una altra eina: el seu diàmetre és l'amplada del solc de tall)).

**El postprocessador Grbl 1.1 Laser.** La plantilla de màquina inclosa `Grbl laser cutter (template)` (el mode de màquina **Laser cutting**) indica el postprocessador `Grbl 1.1 Laser`, i és l'únic postprocessador que rep una talladora làser. Per a cada tall escriu un moviment ràpid fins al punt de perforació, una perforació a potència constant (`M3` amb una parada temporitzada `G4` de la durada del temps de perforació, cap si el temps de perforació és 0), després el tall a potència dinàmica (`M4`), i `M5` abans del moviment ràpid següent. La paraula S és la potència: la potència màxima és S1000 tret que canvieu l'opció del postprocessador `maxPower`. La capçalera del programa us indica que, abans de l'execució, configureu al control numèric `$32=1` (mode làser) i `$30` amb aquest valor.

El postprocessador rebutja, amb un missatge que ho anomena, una secció sense potència làser (una trajectòria de fresatge, plasma o doll d'aigua), una màquina que no és una talladora làser, una velocitat de gir del capçal, refrigerant, la compensació **In control** (G41/G42), un tall que canvia la Z, un cicle fix i un tall fora del recorregut declarat. Un altre postprocessador en una talladora làser es rebutja amb un missatge que l'anomena. La simulació del material en brut no avalua el material que elimina el làser.

## Laser Profile (perfil làser)

{{ <icon name="op-laser-profile" /> }} ![Vista superior del feix que talla primer el forat des d'una perforació a l'interior d'aquest, i després el contorn de la placa des d'una perforació al retall.](../../../operation-paths.svg#LaserProfile)

**Per a:** tallar peces de xapa plana amb un feix làser: un tall passant per contorn, amb el solc de tall desplaçat cap al costat del retall, entrades que comencen al retall i forats tallats abans del contorn exterior que allibera la peça. El tall segueix les mateixes regles que el [perfil Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Seleccions:** els contorns tancats i els trams oberts que cal tallar, a la pestanya Geometry. Sense seleccions, talla la silueta passant del model. Un perfil DXF sencer col·locat també serveix com a origen: cada cadena de l'esbós es llegeix segons la seva col·locació, el solc de tall queda al costat del retall (fora del contorn exterior, dins d'un forat) i els forats es tallen primer. Un anell que no és vàlid es rebutja amb un missatge que l'anomena. Les cadenes seleccionades d'un perfil DXF encara es rebutgen amb un missatge que les anomena.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Amplada del solc de tall | Capçal làser: el diàmetre del capçal làser |
| Geometry | Compensació | A l'ordinador (trajectòria desplaçada); o al control numèric (G41/G42) |
| Geometry | Sentit | Exterior CW, forats CCW; o invertit: exterior CCW, forats CW |
| Geometry | Costat del tram obert | Sobre la línia central |
| Geometry | Envia els arcs com a línies | desactivat (tolerància de línia 0.01 quan està activat) |
| Alçades | Altura de seguretat (feix apagat) / Part superior de la xapa / Part inferior de la xapa | de l'estacada |
| Passades | Subjecta amb ponts | desactivat |
| Lead in / Lead out | Forma de l'entrada i la sortida | Arc |
| Lead in / Lead out | Longitud d'entrada / Longitud de sortida | 2 / 1 |
| Avanços | Avanç de tall | 600 |
| Avanços | Potència | 50 % |
| Avanços | Temps de perforació | 0.5 |

**Solc de tall.** La trajectòria és el centre del feix: cada moviment de tall queda separat de la peça, cap al costat del retall, la meitat del solc de tall. Es fa un sol tall passant a la part superior de la xapa; no hi ha passos de profunditat.

**Ponts de subjecció.** **Hold with tabs** deixa interrupcions sense tallar de **Tab width** que subjecten una peça a la xapa. **Automatic tabs** distribueix un nombre de ponts, o un pont a cada separació, de manera uniforme al voltant de cada contorn exterior, lluny de les cantonades vives. Amb una separació, cap tall entre dos ponts no és més llarg que la separació: si un pont s'ha d'apartar d'una cantonada, CamCraft n'afegeix un més. Una posició de pont s'aplica al contorn més proper al seu X, Y. Un ajust específic de contorn dona al contorn més proper al seu punt els seus propis ponts automàtics, o cap. **Suppress an automatic tab** (pestanya Passes) omet el pont automàtic més proper a un punt que indiqueu, dins de l'amplada del pont més el radi del solc de tall; els altres ponts conserven el seu lloc. Un punt que no designa cap pont automàtic, o dos punts que designen el mateix, es rebutgen indicant-ne el nom. L'eina MCP `edit_operation` defineix la llista amb `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (pestanya Passes) mou el primer pont automàtic de cada contorn aquesta distància al llarg del seu tall des del punt mitjà de la seva aresta més llarga; els altres el segueixen, el nombre no canvia i el desplaçament fa la volta al contorn. 0 (el valor per defecte) col·loca els ponts on han estat sempre. L'eina MCP `edit_operation` el defineix amb `{"tabs": {"start_offset": 10}}`.

**Llaços de cantonada i sobretall.** Com a [Plasma Profile](@/guide/operations/operations-plasma.md), una cantonada exterior que fa girar el tall un angle indicat o més pot tenir un llaç triangular o en arc al retall, i el **sobretall** allarga el tall de cada contorn tancat més enllà del seu inici. Es defineixen mitjançant MCP (`corner_loops` i `overcut`), es rebutgen amb la compensació **In control** i es comproven respecte de la peça i les peces veïnes tenint en compte el solc de tall. Un llaç que no té espai s'escurça, o es rebutja indicant-ne el nom.

**Potència.** La potència és un percentatge del màxim de la font: més de 0 i com a màxim 100. La pàgina assenyala una potència fora d'aquest interval, i l'ordre la rebutja.

**Avanços.** Indiqueu la potència i l'avanç per al material i el gruix de la xapa a partir de les dades de tall de la font. Els valors per defecte només són un punt de partida.

**Rebuigs habituals:** "laser profile: no contour to cut" (perfil làser: no hi ha cap contorn per tallar); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (perfil làser: la potència és fora de l'interval permès); "laser profile: the kerf width must be a positive number (it is ...)" (perfil làser: l'amplada del solc de tall ha de ser un nombre positiu); "laser profile: the sheet's bottom (...) stands above its top (...)" (perfil làser: la cara inferior de la xapa és per sobre de la superior).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
