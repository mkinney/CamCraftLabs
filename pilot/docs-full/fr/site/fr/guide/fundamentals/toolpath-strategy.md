+++
title = "Stratégie de trajectoire d'outil"
description = "Dégrossissage adaptatif et conventionnel, fraisage en avalant et fraisage en opposition, stratégies de finition et reprise d'usinage."
weight = 3
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**Le dégrossissage conventionnel** vide une poche en anneaux par décalage ou par balayage. Dans les angles et à la fermeture d'un anneau, l'outil engage soudain plus de matière, ce qui provoque un pic de charge. L'avance et la profondeur doivent être réglées pour le point le plus défavorable.

**Le dégrossissage adaptatif (à engagement constant)** façonne la trajectoire pour que l'engagement de l'outil reste partout proche d'une limite fixée, avec des arcs au lieu de virages brusques. Comme la charge est régulière, il permet une coupe axiale plus profonde et une avance plus élevée, et répartit l'usure sur toute la longueur taillée.

**Fraisage en avalant ou fraisage en opposition.** En fraisage en avalant, l'outil tourne dans le sens de l'avance au point de contact : le copeau commence épais et finit mince. Ce mode donne généralement une meilleure finition et moins de frottement, et tire l'outil dans la coupe ; il exige donc une machine sans jeu. Le fraisage en opposition commence mince et finit épais, et repousse l'outil. Le dégrossissage d'une surface recouverte d'une croûte dure le favorise parfois. Le fraisage en avalant est le choix habituel par défaut.

**Choisir une stratégie de finition selon la surface.** Les parois raides conviennent aux passes qui suivent des niveaux Z constants (waterline). Les zones peu inclinées et plates conviennent aux passes qui suivent la surface par balayage, car avec une passe waterline l'espacement augmente à mesure que la surface s'aplatit. Les fonds conviennent à une seule passe plane. La plupart des pièces 3D ont besoin des deux : séparez selon la pente, pour que chaque stratégie coupe les surfaces auxquelles elle est bien adaptée.

**Reprise d'usinage.** Après un grand outil, de la matière reste dans les angles et les zones étroites. Une opération ultérieure avec un outil plus petit peut être limitée à ces seules zones au lieu de tout réusiner.

## Ce que fait CamCraft

- **Adaptive** est un type d'opération (2D). Son réglage **Method** permet de choisir **Spiral** ou **Trochoidal**, avec **Optimal load** et **Stock to leave** sur l'onglet Passes. La méthode trochoïdale propose aussi **Max engagement**, **Loop width** et **Return** (**Auto**, **Microlift** ou **Retract**). **Forward step** appartient à l'opération distincte Trochoidal Slot. La poche 3D dispose aussi d'une stratégie adaptative par niveau.
- **Climb milling** est une case à cocher sur l'onglet Feeds des types de fraisage.
- **3D Finish** propose Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph et Flow. **Steep and shallow** divise la surface selon la pente, avec un réglage pour chaque côté.
- **Rest roughing** est une case à cocher sur la poche 3D : une série finale de niveaux coupe ce que les niveaux laissent en place. D'un réglage à l'autre, le brut peut être reporté depuis le réglage précédent, pour que les contrôles suivants voient ce que le précédent a laissé.
- La finition Pencil suit les angles concaves qu'une fraise boule de référence plus grande laisse en place.

La liste complète des types et de leurs réglages se trouve sur la page [Opérations](@/guide/operations/_index.md) ; l'ordre dans lequel les enchaîner est traité dans [Ordre des opérations](@/guide/check-and-post/order-of-operations.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
