+++
title = "Particularitats del postprocessador i de la màquina"
description = "El bloc inicial, les unitats, la sortida per punt central de l'eina i la comprovació del primer programa en una màquina nova."
weight = 8
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**Un postprocessador és un dialecte.** La mateixa trajectòria de l'eina s'escriu de manera diferent per a cada control numèric: com es demana un canvi d'eina, com s'escriu un cicle fix, quines paraules accepta un control en una mateixa línia.

**Un bloc inicial segur.** Un programa no ha de dependre del que hagi deixat actiu l'anterior. El primer bloc declara els modes explícitament: posicionament absolut (G90), compensació de radi desactivada (G40), compensació de longitud d'eina cancel·lada (G49), cicles fixos cancel·lats (G80), el decalatge d'origen (G54 i els seus equivalents) i el pla. Després, el canvi d'eina i el corrector de longitud.

**Polzada o mil·límetre.** Un control numèric que l'últim programa ha deixat en polzades llegeix els valors en mil·límetres com a polzades, un error de 25 vegades. La unitat es declara amb G20 (polzada) o G21 (mil·límetre), en un bloc propi abans de qualsevol moviment, segons RS-274.

**Amb punt central de l'eina (TCP) o sense.** En una màquina amb eixos basculants, el control numèric pot mantenir la punta de l'eina al punt programat mentre els eixos s'inclinen (TCP, també anomenat RTCP o TCPM, amb una paraula com ara G43.4), o bé el programa es pot escriure en funció de les posicions dels eixos. Una màquina de tres eixos no té ni una cosa ni l'altra.

**El primer programa d'una màquina nova.** Primer, feu una passada en buit. Comproveu les unitats, els valors del decalatge d'origen i de la longitud d'eina comparant-los amb els que té desats la màquina, el sentit de gir del capçal i com gestiona un canvi d'eina. Després, passeu a la [posada a punt del programa](@/guide/fundamentals/proving-out.md).

## Què fa CamCraft

- **Els postprocessadors integrats** són scripts. Alguns exemples són Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. També podeu carregar el vostre. L'estacada tria el seu postprocessador i la seva màquina; vegeu [Estacades](@/guide/set-up/setups.md) i [Tipus de màquina](@/guide/check-and-post/machines.md).
- **Blocs d'inici.** A cada operació, el postprocessador de la família Fanuc escriu el mode absolut, el decalatge d'origen, la compensació de radi de l'eina desactivada, el corrector de longitud cancel·lat i els cicles fixos cancel·lats, i després el canvi d'eina i el corrector de longitud. Els postprocessadors de Fanuc i de Haas indiquen tots dos el pla XY.
- **Unitats.** El paràmetre **Program units** del document tria mil·límetres o polzades per a la visualització i per al programa postprocessat. El fitxer de descripció de la màquina no ho tria. Els postprocessadors de Fanuc i de Haas escriuen G21 (mil·límetres) o G20 (polzades) en un bloc propi abans de qualsevol moviment. El postprocessador de Carvera rebutja un document en polzades perquè el seu microprogramari només accepta mil·límetres. Comproveu que el primer bloc coincideixi amb les unitats que espera el vostre control numèric.
- **Sortida inclinada.** El postprocessador de Fanuc activa el seu mode de punt central de l'eina (G43.4) quan la trajectòria inclina l'eina. El flux intermedi està especificat de manera que un postprocessador que manté la màquina prismàtica rebutgi un registre inclinat en lloc de reinterpretar-lo ([l'especificació del flux](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Vegeu [Tipus de màquina](@/guide/check-and-post/machines.md) i [Operacions multieix](@/guide/multi-axis/operations-multiaxis.md).
- **Els fitxers de descripció de la màquina** declaren dades (cursa dels eixos, rang del capçal, canviador d'eines, roscat rígid, codis de refrigerant), i el programa es comprova amb les dades declarades. Un fitxer de descripció de la màquina no garanteix que una màquina real sigui segura: comproveu els seus valors amb el manual. La manera de documentar una màquina nova s'explica a la [guia d'incorporació de màquines](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

La sortida del postprocessador sempre és un primer esborrany. Llegiu el primer programa línia per línia, contrastant-lo amb el manual del vostre control numèric, abans d'executar-lo. Vegeu [Postprocessament](@/guide/check-and-post/posting.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
