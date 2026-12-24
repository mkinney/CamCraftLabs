+++
title = "Multieix"
description = "Treball multieix indexat i simultani: què fa CamCraft per a cada tipus, com configurar-lo i què es comprova."
sort_by = "weight"
weight = 5
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

El mecanitzat multieix afegeix eixos rotatius als tres eixos lineals. Aquesta secció tracta els quatre tipus de treball multieix, què fa CamCraft per a cadascun, què configureu vosaltres i què comprova abans que un programa passi pel postprocessador. Descriu el programa a `main` i diu clarament on una funció encara no existeix.

| Tipus | Els eixos rotatius | Com l'anomena CamCraft | Pàgina |
|---|---|---|---|
| 4 eixos indexat (3+1) | Un eix rotatiu gira fins a un angle fix, i després es talla amb 3 eixos | Un pla inclinat (3+2) només amb l'angle A | [Treball indexat](@/guide/multi-axis/indexed.md) |
| 5 eixos indexat (3+2) | Dos eixos rotatius mantenen una orientació fixa, i després es talla amb 3 eixos | Un pla inclinat (3+2) amb A i B | [Treball indexat](@/guide/multi-axis/indexed.md) |
| 4 eixos continu | Un eix rotatiu gira mentre es talla | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 eixos continu](@/guide/multi-axis/continuous-4-axis.md) |
| 5 eixos simultanis | Tots els eixos es mouen alhora | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 eixos simultanis](@/guide/multi-axis/simultaneous-5-axis.md) |

Llegiu primer [Màquines, cinemàtica i TCP](@/guide/multi-axis/machines-and-tcp.md): el fitxer de màquina que munteu decideix què es permet, i el postprocessador que trieu decideix si els moviments inclinats es postprocessen o no. La llista de [comprovacions](@/guide/multi-axis/checks.md) diu què es rebutja i què només genera un avís.

## Màquines subministrades amb un eix rotatiu

Dels fitxers de màquina de `assets/machines/`, sis declaren un eix rotatiu. Totes les altres màquines subministrades són de 3 eixos (o un torn).

| Fitxer de màquina | Eixos rotatius | Notes |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + taula rotativa) | A al voltant d'X, cursa de -360000 a 360000 graus, sense `nose_to_axis` | Taula A. S'aparella amb `doosan-dnm.cps`. El catàleg no dona cap xifra de distància del nas del capçal a l'eix rotatiu, de manera que totes les operacions es rebutgen fins que l'estacada declara la seva pròpia (`SetSetupNoseToAxis`). La màquina simple de 3 eixos és `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A al voltant d'X, sense límit de cursa d'A declarat, `nose_to_axis` 10.6 polzades | Taula A. S'aparella amb el postprocessador `tormach.cps`, que indexa A i escriu una A que gira dins d'una operació (`G93`). El fitxer declara una velocitat d'A de 360 graus per minut. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A al voltant d'X (`table_rh`), sense límit de cursa d'A declarat, `nose_to_axis` 457.6 mm | Taula A. S'aparella amb el postprocessador `haas.cps`, que indexa A i escriu una A que gira dins d'una operació (`G93`). El fitxer declara una velocitat d'A de 4500 graus per minut. La màquina simple de 3 eixos és `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 eixos amb capçal inclinable) | A al voltant d'X i B al voltant d'Y, cadascun de -120 a 120 graus, que porten el capçal | Inclinació capçal-capçal. La màquina de 5 eixos del conjunt. |
| `ac-trunnion-mach4.mch` (taula basculant AC de 5 eixos (Mach4, exemple)) | A al voltant d'X, de -120 a 30 graus, que porta C al voltant de Z, de -720 a 720 graus | Taula basculant amb suport a banda i banda, de tipus taula-taula, per a `mach4.cps`, sense control de la punta de l'eina. És un exemple: tots els números són inventats, així que substituïu les curses, el pivot d'A i el desplaçament de C pels valors mesurats de la vostra màquina. |
| `millturn.mch` (multitasca de 5 eixos) | C al voltant de Z, de -360 a 360 graus | Tornejat i fresat (eines motoritzades); un eix C no inclina res. |

Per afegir un eix rotatiu al vostre propi fitxer de màquina, seguiu [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): declareu el component rotatiu amb la seva direcció `axis`, el seu `travel` en graus i (per a una taula que fa girar la peça) el seu `nose_to_axis`.

## Pàgines relacionades

- Una tasca indexada completa a la Tormach 770MX amb la microARC 4, des del model fins al programa postprocessat, és a [La vostra primera peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).
- Una tasca contínua a la mateixa màquina, des del model fins al programa postprocessat i un tall en buit, és a [El vostre primer programa continu de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md).
- La referència de cada operació multieix és a [Operacions multieix](@/guide/multi-axis/operations-multiaxis.md).
- Què implica cada tipus de màquina per a les estacades i les operacions s'explica a [Tipus de màquina](@/guide/check-and-post/machines.md).
- Si es rebutja el postprocessament d'un programa, vegeu [Com interpretar un rebuig](@/guide/reference/refusals.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
