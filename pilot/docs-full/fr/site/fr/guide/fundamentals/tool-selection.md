+++
title = "Choix et portée de l'outil"
description = "Choisir l'outil le plus court ayant la portée nécessaire, et comment CamCraft vérifie la portée et les porte-outils."
weight = 2
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**L'outil le plus court ayant la portée nécessaire.** La rigidité d'un outil diminue avec le cube de sa longueur non soutenue. Utilisez l'outil le plus court et le plus petit porte-à-faux (la longueur entre la face du porte-outil et la pointe) qui permettent d'atteindre l'élément le plus profond avec un dégagement pour le porte-outil. Voir [Rigidité](@/guide/fundamentals/rigidity.md).

**Le diamètre par rapport à la pièce.** Un outil ne peut pas couper un angle intérieur plus vif que son propre rayon ; le plus petit rayon d'angle intérieur limite donc le diamètre du plus grand outil pour la finition de cet angle. Le dégrossissage peut utiliser un outil plus grand ; un outil plus petit enlève ensuite ce qui reste (reprise d'usinage, voir [Stratégie de trajectoire d'outil](@/guide/fundamentals/toolpath-strategy.md)). Dans une poche étroite, l'outil doit aussi passer dans la largeur la plus faible avec assez de place pour se déplacer.

**Goujures et matière.** Moins de goujures laissent plus de place aux copeaux, ce qui convient aux matières tendres et collantes et aux rainures profondes. Plus de goujures permettent une avance plus élevée à la même avance par dent et donnent une finition plus fine dans une matière plus dure. Le carbure travaille plus vite et il est plus rigide que le HSS, mais il s'ébrèche plus facilement sous les chocs.

**Dégagement du porte-outil.** Le porte-outil est plus large que l'outil de coupe. Lorsque l'outil descend le long d'une paroi ou dans une poche, le porte-outil ou la queue peut heurter la pièce ou une bride avant que la pointe ne le fasse.

## Ce que fait CamCraft

Un outil enregistre son diamètre, sa longueur taillée, le diamètre et la longueur de la queue, le diamètre et la longueur du porte-outil, le nombre de goujures, la matière de l'arête et s'il coupe au centre. Un porte-outil peut aussi être un corps modélisé, un maillage ou un profil dessiné ; les contrôles lisent alors ce corps au lieu d'un simple cylindre.

- **La portée est vérifiée à la génération pour le perçage.** Un foret ne doit pas pénétrer dans la matière plus profondément que sa longueur de goujure utile, et son porte-outil doit rester à l'écart du brut pendant chaque mouvement. Dans les deux cas, le refus désigne nommément l'élément en cause, avant que la trajectoire ne puisse atteindre le post-processeur.
- **Les notes de portée en fraisage** désignent une poche, une opération Adaptive, Offset ou un contour 2D qui coupe plus profond que la longueur taillée de l'outil. La note ne bloque pas à elle seule le post-traitement ; ce sont les contrôles de collision de la queue et du porte-outil qui en décident.
- **Les collisions sont vérifiées sur le programme simulé.** La simulation signale les mouvements où la queue ou le porte-outil traverse la matière, ceux où l'outil passe à travers un montage et ceux où un mouvement rapide traverse le brut. Les mouvements signalés sont marqués dans la fenêtre graphique, et un programme signalé n'est pas post-traité. Un mouvement est évalué à la hauteur de chacun de ses points, arcs et hélices compris : un retrait hélicoïdal ou une fraise à fileter qui remonte depuis le fond d'un trou est désigné nommément là où sa queue ou son porte-outil passe devant une paroi plus bas que le haut de celle-ci, et un arc qui ne descend au-delà d'une paroi qu'après l'avoir entièrement franchie n'est pas désigné.
- **Les limites de la machine pour les outils** (longueur et diamètre d'outil que le magasin accepte) sont vérifiées par rapport à la machine montée lorsqu'elle les indique.

Ce que CamCraft n'a pas, c'est un rapport distinct indiquant « le plus petit rayon intérieur de cette pièce par rapport à votre outil ». Un outil trop grand pour un angle y laisse simplement de la matière ; **Deviate** montre la matière restante, et une reprise d'usinage avec un outil plus petit peut l'enlever.

Voir [Opérations](@/guide/operations/_index.md) et le [glossaire](@/guide/reference/glossary.md) pour les termes relatifs au porte-outil et au porte-à-faux.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
