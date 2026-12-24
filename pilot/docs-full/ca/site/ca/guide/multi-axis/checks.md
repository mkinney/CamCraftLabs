+++
title = "Comprovacions del treball multieix"
description = "Abast i cursa, la tolerància d'inclinació, la col·lisió de l'eina i del portaeines, el gir d'indexació, i què es rebutja o només genera un avís."
weight = 5
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Tot allò que una comprovació marca com a no segur bloqueja el postprocessador. Les comprovacions següents s'executen per al treball multieix. Cadascuna diu què cobreix i què no.

## Comprovació de la màquina: abast i cursa per eix

Abans que un programa passi pel postprocessador, la comprovació de la màquina avalua els moviments desats a la memòria cau de cada operació respecte del fitxer de la màquina muntada, amb una frase per problema. Per als moviments inclinats i rotatius diu:

- el moviment inclina l'eina però la màquina no declara cap eix rotatiu d'inclinació;
- el moviment ordena una lletra d'eix rotatiu per a la qual la màquina no declara cap eix;
- l'angle ordenat és fora de la cursa d'aquest eix rotatiu (n'imprimeix l'interval);
- un únic eix rotatiu al voltant d'X no pot assolir la postura, avaluat a partir de l'eix de l'eina;
- un gir C del capçal en una màquina sense eix C, o fora de la seva cursa.

Si una màquina no declara cap recorregut per a un eix, aquest eix no es comprova ("the unstated-limit law" (la regla del límit no declarat)). Compareu els valors del vostre fitxer de màquina amb el manual de la màquina. Si el nombre de problemes supera el màxim de l'informe, la resta només es compta.

Un rebuig per recorregut en una màquina AC indica el moviment original del programa, de manera que el podeu trobar a la trajectòria de l'eina.

## Tolerància d'inclinació

Les regles d'abast consideren que una eina està vertical quan la seva inclinació respecte de +Z és d'1e-9 radians com a màxim (`UPRIGHT_TILT_RAD`); per tant, un moviment inclinat només pel soroll de coma flotant (uns 1e-10 graus, com els que pot produir una estacada girada) s'avalua com a vertical i no genera una falsa col·lisió del portaeines. Una inclinació real més gran que aquesta segueix la trajectòria de càlcul per a eina inclinada.

## Col·lisió del mànec, del portaeines i de l'utillatge

Al llarg dels moviments inclinats, el verificador comprova el mànec de l'eina i el portaeines contra el material sense mecanitzar i la peça, i les bandes de l'utillatge contra l'eina, en la postura de cada moviment. Un impacte s'informa com a impacte del mànec (una vegada per moviment). La funció Shank avoid (evitar el mànec) de les operacions de 5 eixos aparta la postura d'un impacte així, dins del con d'inclinació màxima (Max tilt), abans que se n'informi.

Una operació Rotary Flow en un eix A que gira ja no rep un rebuig fals "spindle housing strikes a fixture" (la carcassa del capçal xoca amb un utillatge) quan la postura radial travessa l'equador de la línia A.

## Reproducció amb un eix rotatiu que gira la peça

En una màquina amb un eix rotatiu que gira la peça (per exemple, una taula A), la reproducció de la simulació dibuixa la cinemàtica real. La peça, el material en brut i la subjecció de la peça giren al voltant de la línia declarada de l'eix rotatiu. L'eina es manté vertical. Les versions anteriors dibuixaven l'eina girada al voltant de la seva pròpia punta. Això és només un canvi de visualització: cap comprovació no el llegeix. El material en brut traçat que la reproducció mostra en lloc de la simple caixa de material en brut també gira amb la peça, de manera que la caixa, la peça i el material en brut traçat amb els talls es troben en un mateix sistema de referència, en lloc que el material en brut es quedi on era mentre la peça gira.

## Reproducció en una màquina amb capçal inclinable

En una màquina amb capçal inclinable en què un eix rotatiu porta l'altre, els angles articulars que resol la cadena d'inclinació són els que escriu el postprocessador i els que avalua la comprovació de recorregut. La reproducció de la simulació llegeix la mateixa solució: la banda rotativa i els temps dels trams fan servir els angles articulars, i l'indicador dels controls de reproducció mostra aquests angles, no les lletres A i B del flux de moviments. Una màquina sense cadena d'inclinació no canvia. Això només afecta la visualització i l'estimació del temps; les paraules que escriu el postprocessador no canvien.

<a id="index-swing"></a>

## Gir d'indexació

Abans que un eix rotatiu que gira la peça (una taula A o B) la giri a un angle fix, el postprocessador recula l'eina fins a la Z segura de la màquina. Després, el filtre del postprocessador comprova que la punta de l'eina a aquesta alçada superi, amb un marge de 5 mm, el radi que el material en brut, les peces i la subjecció de la peça que giren amb l'eix rotatiu escombren al voltant de la línia d'aquest eix. Si la distància lliure és massa petita, es rebutja la sortida del postprocessador amb un missatge que ho anomena.

- Necessita el valor `nose_to_axis` de l'eix rotatiu (la distància des de la punta del capçal fins a la línia de centre a la Z segura) al fitxer de màquina. Un valor no declarat o no vàlid provoca un rebuig, perquè el filtre no pot demostrar que el gir quedi lliure.
- Mesura l'escombrat des del pivot de l'estacada: un punt de la línia de l'eix rotatiu (per a dos eixos rotatius que giren la peça, el punt on es troben les seves línies). Una estacada declara on és el seu origen del WCS respecte d'aquest pivot: l'origen del WCS menys el pivot, en mm al llarg dels eixos del document. `[0, 0, 0]` declara que l'origen és sobre el pivot.
  - **A la pàgina de l'estacada.** Feu clic a la fila **Machine** de l'estacada. Sota les files de la línia de centre rotativa, **WCS origin from the rotary pivot** mostra `not stated` fins que l'estacada declara el valor. Marqueu **This setup states its WCS origin from the rotary pivot**: el valor comença a X 0, Y 0, Z 0 (l'origen sobre el pivot), i la pàgina ho indica. Escriviu una altra X, Y o Z als camps, en la unitat del document. Cada canvi és un pas de desfer, i si desmarqueu la casella s'esborra el valor. Un camp rebutja un text que no sigui un nombre finit, i un valor superior a 100000 mm, i explica per què; el valor es queda com estava.
  - **Mitjançant MCP.** `set_setup_wcs_from_pivot` accepta `[x, y, z]`, i `null` esborra el valor. Es rebutgen una coordenada que no sigui finita o que superi 100000 mm, i una crida que no canvia res. `get_rotary_stack` torna a llegir el valor com a `stated_wcs_from_pivot`.

  La comprovació de la peça escombrada contra la cara de muntatge i els utillatges fixos (més avall) fa servir el mateix pivot. El postprocessador rebutja una estacada que no declara res (`rotary pivot not stated`): una lectura respecte de l'origen del WCS pot ser massa alta o massa baixa quan el zero peça és a la part superior del material en brut o sobre una placa.
- Avalua una línia rotativa horitzontal (A al voltant de X, B al voltant de Y). Una de vertical (C) conserva totes les alçades. Una línia obliqua es rebutja amb un missatge que l'anomena.
- No s'aplica a un eix rotatiu que porta el capçal (un capçal inclinable).

El filtre també comprova la peça escombrada contra la cara de muntatge de l'eix rotatiu i els utillatges fixos. El valor `axis_to_table` de la màquina declara la distància des de la línia de centre rotativa fins a la seva cara de muntatge. Una col·lisió fa que es rebutgi la sortida del postprocessador. Una alçada de la cara de muntatge no declarada, o un element fix d'acer que la comprovació del radi no pot avaluar, dona un resultat "not judged" (no avaluat) que anomena el cas. Comproveu vosaltres mateixos aquestes distàncies lliures; "not judged" no vol dir que la seguretat s'hagi verificat.

## Rebutjat o només amb avís

| Condició | Resultat |
|---|---|
| Inclinació en una màquina sense cap eix rotatiu d'inclinació | Rebutjat per la comprovació de màquina i pel postprocessador |
| Angle rotatiu fora del recorregut de la màquina | Rebutjat |
| Inclinació fora dels modes indexats o simultanis que admet el postprocessador seleccionat | Rebutjat pel postprocessador; un avís comptat bloqueja la sortida del postprocessador |
| Distància lliure massa petita en el gir d'indexació, o `nose_to_axis` no declarat | Rebutjat amb un missatge que ho anomena |
| Mànec o portaeines dins de la peça o del material en brut | Avís que bloqueja la sortida del postprocessador |
| Simulació del material en brut d'un programa amb postures orientades | "Not judged" (no avaluat), indicant-ne el nom: el motor de columnes no pot avaluar una eina inclinada, de manera que no es dona la comprovació per superada |
| Peça escombrada contra una cara de muntatge declarada o un utillatge fix que el filtre pot avaluar | Una col·lisió fa que es rebutgi la sortida del postprocessador; una geometria desconeguda dona "not judged" (no avaluat) |
| Cos del capçal declarat contra la geometria de l'utillatge | Una col·lisió detectada bloqueja la sortida del postprocessador |
| Cos del capçal o de tota la màquina contra la peça i el material en brut | La comprovació entre capçal i utillatge no ho comprova |

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
