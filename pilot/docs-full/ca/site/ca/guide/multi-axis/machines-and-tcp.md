+++
title = "Màquines, cinemàtica i TCP"
description = "Màquines taula-taula, capçal-capçal i de capçal inclinable, quins límits d'eix s'apliquen i què fa cada postprocessador amb els moviments inclinats."
weight = 1
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Què indica a CamCraft un fitxer de màquina

L'arbre `parts` del fitxer de màquina declara cada eix en l'ordre en què es mou. Un element rotatiu porta una direcció `axis` (la recta al voltant de la qual gira), una `travel` en graus i els elements que en pengen. D'això se'n deriven tres coses:

- **La màquina inclina l'eina?** CamCraft ho respon geomètricament. Una màquina pot inclinar si algun eix rotatiu declara una direcció que no és la columna Z. Una taula C (eix al llarg de Z) no inclina res. Un eix rotatiu sense direcció declarada compta com si no inclinés res: la capacitat s'ha de declarar, no se suposa mai.
- **L'eix rotatiu gira la peça o l'eina?** Un eix rotatiu que té el capçal per sota en l'arbre gira l'eina; un que no el té gira la peça. La [comprovació del gir d'indexació](@/guide/multi-axis/checks.md) només s'aplica als eixos rotatius que giren la peça.
- **Quins límits s'apliquen?** La cursa de cada eix rotatiu s'avalua a cada moviment, i els eixos lineals s'avaluen respecte de les seves pròpies curses.

## Màquines de taula, de capçal i de capçal inclinable

- **Taula-taula o només taula (un bressol basculant o una taula de 4t eix).** L'eix rotatiu gira la peça. Els fitxers inclosos `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` i `haas-vf2-hrt210.mch` tenen cadascun una taula A al voltant d'X. El bressol basculant d'exemple `ac-trunnion-mach4.mch` té un eix A al voltant d'X que porta un plat C; els seus valors són inventats. La peça va muntada sobre l'eix rotatiu, de manera que el zero peça ha d'estar sobre la línia central de l'eix rotatiu (vegeu [Treball indexat](@/guide/multi-axis/indexed.md)).
- **Capçal-capçal o capçal inclinable.** Els eixos rotatius porten el fusell, de manera que la peça no es mou. `tilthead.mch` és així: A al voltant d'X, després B al voltant d'Y i després el capçal, cadascun limitat a -120..120 graus.
- **Torn-fresadora (eines motoritzades).** `millturn.mch` té un eix C al voltant de Z. És un eix rotatiu de fusell per a treballs amb eines motoritzades i treballs rotatius, no una inclinació.

Per què és important:

- **Abast.** La comprovació de màquina avalua els angles rotatius resolts respecte de les seves curses i els moviments lineals respecte de les curses corresponents.
- **Quins límits s'apliquen.** Una màquina que té com a únic eix rotatiu un eix al voltant d'X s'avalua per mitjà de l'eix de l'eina: una postura indicada com ara A0 B180 s'interpreta com el seu A180. Per a una cadena admesa d'A al voltant d'X i B al voltant d'Y, CamCraft resol els angles de les articulacions en l'ordre que declara el fitxer de màquina. El postprocessador, la comprovació de cursa i la reproducció fan servir aquesta mateixa solució.
- **Singularitats i canvis de branca.** El solucionador A/B admès conserva l'estat anterior de les articulacions i rebutja un moviment de tall que requereixi un salt de branca. Això no és un model de la dinàmica rotativa de tots els controls numèrics. Valideu el programa en la simulació del control numèric i comproveu els límits reals de la màquina.

## TCP, RTCP i sense TCP

El TCP (també anomenat RTCP o TCPM) és el mode del control numèric en què el punt programat és la punta de l'eina, i el control numèric mou els eixos lineals per mantenir la punta sobre la trajectòria mentre giren els eixos rotatius. Sense aquest mode, el programa ha de contenir els moviments lineals de compensació. `tormach.cps` i `haas.cps` els calculen per a una taula A al voltant d'X. `mach4.cps` admet treballs indexats en bressol basculant AC; rebutja el moviment rotatiu simultani.

El postprocessador llegeix `machine.rtcp` del fitxer de màquina (cert quan un eix rotatiu declara una direcció diferent de Z) i fa el següent:

| Postprocessador | Moviments inclinats |
|---|---|
| `fanuc.cps` | Amb `machine.rtcp` cert, activa `G43.4 H<tool>` un cop per eina i escriu les paraules dels eixos rotatius de manera modal. Rebutja (avís comptabilitzat, postprocessador bloquejat) una inclinació en una màquina sense cap eix rotatiu inclinable, una lletra per a la qual la màquina no declara cap eix rotatiu, una inclinació dins d'un grup de cicle fix i un eix rotatiu únic declarat al llarg de -X. |
| `doosan-dnm.cps` | La mateixa via `G43.4` quan `machine.rtcp` és cert. Quan és fals, una via sense TCP només indexa una taula A: necessita codis de bloqueig i desbloqueig de l'eix rotatiu declarats per la màquina o per les opcions del postprocessador, i rebutja les paraules B o C. |
| `tormach.cps` | Sense TCP. Una taula al voltant d'X s'indexa entre operacions; un eix A que gira dins d'una operació s'escriu en `G93` amb els moviments X Y Z que calcula el postprocessador. Vegeu [Treball indexat](@/guide/multi-axis/indexed.md) i [4 eixos continu](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Sense TCP. Una taula A al voltant d'X s'indexa entre operacions; un eix A que gira dins d'una operació s'escriu en `G93` amb els moviments X Y Z que calcula el postprocessador; qualsevol altra inclinació es rebutja. Vegeu [Treball indexat](@/guide/multi-axis/indexed.md) i [4 eixos continu](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Sense TCP. Indexa un bressol basculant AC taula-taula amb dades de pivot mesurades. Rebutja el moviment rotatiu simultani. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Rebutgen qualsevol moviment inclinat: aquests postprocessadors no tenen sortida RTCP. |
| `carvera.cps` | Rebutja qualsevol moviment inclinat: el postprocessador és de 3 eixos. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocessadors de torn; `fanuc-lathe.cps` gestiona les seccions d'eines motoritzades amb eix C i rebutja les paraules A/B. |

Una inclinació rebutjada és un avís comptabilitzat que bloqueja el postprocessador, de manera que no es pot esmunyir en un fitxer sense que se n'informi.

### Quan el vostre control numèric no té TCP

Feu servir un postprocessador que admeti la configuració real de la màquina. Sense TCP, `tormach.cps` i `haas.cps` admeten treballs continus amb A al voltant d'X, mentre que `mach4.cps` només admet treballs AC indexats. No estengueu aquests modes a cap altra disposició d'eixos rotatius.

En la via sense TCP de `doosan-dnm.cps`, la primera indexació és explícita fins i tot quan és A0, també després d'un canvi d'eina. El postprocessador necessita que els codis de bloqueig i desbloqueig de l'eix rotatiu estiguin declarats. Comproveu els requisits del postprocessador seleccionat abans de fer servir la seva sortida.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
