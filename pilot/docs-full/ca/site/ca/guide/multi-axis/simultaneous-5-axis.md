+++
title = "5 eixos simultanis"
description = "Swarf, flux, contornejat i desbast amb l'eix de l'eina en moviment: angle d'avanç, inclinació lateral i límit d'inclinació."
weight = 4
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

En el treball simultani de 5 eixos, l'**eix de l'eina es mou respecte a la peça** mentre els eixos lineals el segueixen. La màquina pot girar el capçal, la peça o tots dos. CamCraft té vuit operacions per a això: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf, Advanced Swarf (swarf avançat), Multi-Axis Rough (desbast multieix), Multi-Axis Contour (contornejat multieix) i Multi-Axis Deburr (desbarbat multieix), totes al grup **Multi-axis**. La configuració de cada operació, els valors per defecte, l'angle d'avanç, la inclinació lateral, la inclinació màxima, l'evitació del mànec i els rebuigs són a la referència [Operacions multieix](@/guide/multi-axis/operations-multiaxis.md). Aquesta pàgina tracta el que aquella referència no inclou: el que han d'oferir la màquina i el postprocessador, les comprovacions i una recepta.

## Què cal

- Una màquina que s'inclini en dues direccions: `tilthead.mch` és l'únic fitxer inclòs amb dos eixos rotatius basculants. La taula basculant amb suport a banda i banda d'exemple `ac-trunnion-mach4.mch` s'inclina amb A i gira la peça amb C, però el seu postprocessador `mach4.cps` rebutja els moviments simultanis. Els fitxers Doosan i microARC 4 tenen una sola taula A, que només pot assolir una posició en el pla transversal a A; la comprovació de màquina rebutja una posició que no pot assolir.
- Un postprocessador que escrigui TCP: `fanuc.cps` o `doosan-dnm.cps`. Tots els altres postprocessadors inclosos no tenen aquest mode simultani de 5 eixos. Els postprocessadors Tormach i Haas admeten el treball continu amb A al voltant de X, que és un mode diferent. El postprocessador Mach4 només admet el treball AC indexat. El postprocessador Haas també escriu una secció simultània en una taula basculant A B sense TCP: calcula ell mateix les posicions de les articulacions i les escriu en temps invers G93 (vegeu [Postprocessament](@/guide/check-and-post/posting.md)).

## Checks

Vegeu [Comprovacions](@/guide/multi-axis/checks.md). En resum: la comprovació de màquina avalua els moviments amb l'eina orientada respecte a la cursa dels eixos rotatius, les regles d'abast de l'eina inclinada avaluen el mànec i el portaeines respecte a la peça i els utillatges, i la simulació del material en brut no avalua els programes amb l'eina orientada.

## Recepta: acabat d'una paret reglada amb Swarf

1. Munteu `tilthead.mch` amb `fanuc.cps` o `doosan-dnm.cps`.
2. Importeu una peça amb una paret reglada (una paret lateral d'àlep o amb inclinació).
3. Afegiu **Swarf** amb una eina de punta de mitja bola. Deixeu l'angle d'avanç i la inclinació lateral a zero, poseu Max tilt a 90 i deixeu **Stepover** buit perquè el determini Cusp height.
4. Executeu-la. Si el model té doble curvatura, el missatge de rebuig ho indica; feu servir **5-Axis Parallel** en lloc seu.
5. Executeu el postprocessador i, després, llegiu la comprovació de màquina i tots els avisos abans de tallar.

## No implementat

- Evitació general de singularitats per a configuracions de màquina arbitràries. El resolutor d'articulacions A/B admès conserva el seu estat anterior i rebutja els canvis de branca durant el tall, però no modela la dinàmica rotativa de tots els controls numèrics.
- Una simulació completa de col·lisions del cos de la màquina. Un cos de fusell declarat participa en les comprovacions d'utillatge; això no demostra que quedi espai lliure per a cada capçal de màquina, taula, cable o altre component.
- L'avaluació d'un programa amb l'eina orientada en la simulació del material en brut.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
