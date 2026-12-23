+++
title = "Multiaxe"
description = "Usinage multiaxe indexé et simultané : ce que CamCraft fait pour chaque type, comment le configurer et ce qui est vérifié."
sort_by = "weight"
weight = 5
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

L'usinage multiaxe ajoute des axes rotatifs aux trois axes linéaires. Cette section présente les quatre types de travaux multiaxes, ce que CamCraft fait pour chacun, ce que vous configurez et ce qu'il vérifie avant le post-traitement d'un programme. Elle décrit le programme sur `main` et dit clairement quand une fonction n'existe pas encore.

| Type | Les axes rotatifs | Nom dans CamCraft | Page |
|---|---|---|---|
| 4 axes indexés (3+1) | Une table rotative tourne jusqu'à un angle fixe, puis la coupe se fait sur 3 axes | Un plan incliné (3+2) avec l'angle A seulement | [Usinage indexé](@/guide/multi-axis/indexed.md) |
| 5 axes indexés (3+2) | Deux axes rotatifs maintiennent une orientation fixe, puis la coupe se fait sur 3 axes | Un plan incliné (3+2) avec A et B | [Usinage indexé](@/guide/multi-axis/indexed.md) |
| 4 axes en continu | Une table rotative tourne pendant la coupe | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 axes en continu](@/guide/multi-axis/continuous-4-axis.md) |
| 5 axes simultanés | Tous les axes se déplacent ensemble | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 axes simultanés](@/guide/multi-axis/simultaneous-5-axis.md) |

Lisez d'abord [Machines, cinématique et TCP](@/guide/multi-axis/machines-and-tcp.md) : le fichier machine que vous montez détermine ce qui est autorisé, et le post-processeur que vous choisissez détermine si les mouvements inclinés peuvent être post-traités. La liste des [vérifications](@/guide/multi-axis/checks.md) indique ce qui est refusé et ce qui donne seulement un avertissement.

## Machines livrées avec un axe rotatif

Parmi les fichiers machine de `assets/machines/`, six déclarent un axe rotatif. Toutes les autres machines livrées sont à 3 axes (ou sont des tours).

| Fichier machine | Axes rotatifs | Remarques |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + table rotative) | A autour de X, course de -360000 à 360000 degrés, sans `nose_to_axis` | Table A. Va avec `doosan-dnm.cps`. Le catalogue ne donne aucune valeur de distance entre le nez et l'axe ; chaque opération est donc refusée tant que le réglage n'indique pas la sienne (`SetSetupNoseToAxis`). La machine simple à 3 axes est `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A autour de X, aucune limite de course indiquée pour A, `nose_to_axis` 10.6 pouces | Table A. Va avec `tormach.cps`, qui indexe A et sort au post-traitement un A qui tourne à l'intérieur d'une opération (`G93`). Le fichier indique une vitesse de A de 360 degrés par minute. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A autour de X (`table_rh`), aucune limite de course indiquée pour A, `nose_to_axis` 457.6 mm | Table A. Va avec `haas.cps`, qui indexe A et sort au post-traitement un A qui tourne à l'intérieur d'une opération (`G93`). Le fichier indique une vitesse de A de 4500 degrés par minute. La machine simple à 3 axes est `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 axes à tête inclinable) | A autour de X et B autour de Y, chacun de -120 à 120 degrés, portant la tête | Inclinaison tête-tête. La machine 5 axes de l'ensemble. |
| `ac-trunnion-mach4.mch` (5 axes à tourillon AC (Mach4, exemple)) | A autour de X, de -120 à 30 degrés, portant C autour de Z, de -720 à 720 degrés | Tourillon table-table pour `mach4.cps`, sans commande en pointe d'outil. Un exemple : chaque valeur est inventée ; remplacez donc les courses, le pivot de A et le décalage de C par les valeurs mesurées sur votre machine. |
| `millturn.mch` (5 axes multitâche) | C autour de Z, de -360 à 360 degrés | Fraisage-tournage (outil motorisé) ; un axe C n'incline rien. |

Pour ajouter un axe rotatif à votre propre fichier machine, suivez [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) : déclarez l'élément rotatif avec sa direction `axis`, sa valeur `travel` en degrés et (pour une table qui fait tourner la pièce) sa valeur `nose_to_axis`.

## Pages liées

- Une tâche d'usinage indexée complète sur la Tormach 770MX et le microARC 4, du modèle au programme post-traité, se trouve dans [Votre première pièce 4 axes](@/guide/getting-started/first-4axis-part.md).
- Une tâche d'usinage en continu sur la même machine, du modèle au programme post-traité et à une coupe à vide, se trouve dans [Votre premier programme 4 axes en continu](@/guide/getting-started/first-continuous-4axis-part.md).
- La référence par opération pour les opérations multiaxes se trouve dans [Opérations multiaxes](@/guide/multi-axis/operations-multiaxis.md).
- Ce que chaque type de machine implique pour les réglages et les opérations est expliqué dans [Types de machines](@/guide/check-and-post/machines.md).
- Si un post-traitement est refusé, consultez [Lire un refus](@/guide/reference/refusals.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
