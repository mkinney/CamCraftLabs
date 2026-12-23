+++
title = "Découpe laser"
description = "L'opération Laser Profile : saignée, sens de coupe, approches et sorties du contour, pattes, puissance, la machine de découpe laser requise et les refus que vous avez le plus de chances de rencontrer."
weight = 8
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence de **Profil laser**, le seul type du groupe **Laser** du ruban des [opérations](@/guide/operations/_index.md). Pour les onglets eux-mêmes et ce qu'un clic sélectionne, voir la page des opérations ; pour la signification générale d'un refus, voir [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min), les durées en secondes et la puissance en pourcentage du maximum de la source laser.

Le bleu montre la course de l'opération ; le gris montre la pièce à usiner. Le schéma n'est pas une trajectoire CN générée et n'est pas à l'échelle.

## La machine, l'outil et le post-processeur

**Une machine de découpe laser.** Laser Profile nécessite un réglage dont la machine est une machine de découpe laser (type de machine `laser`, voir [Machines](@/guide/check-and-post/machines.md)).

**Une tête laser.** L'outil est une **Laser head**, et son diamètre est la largeur de la saignée. Le catalogue de départ contient `LZ-KERF-020` (saignée de 0.2 mm). Un autre type d'outil est refusé ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (un profil laser monte une tête laser, et non un autre outil : son diamètre est la largeur de la saignée)).

**Le post-processeur Grbl 1.1 Laser.** Le modèle de machine livré `Grbl laser cutter (template)` (le mode machine **Laser cutting**) désigne le post-processeur `Grbl 1.1 Laser`, et c'est le seul post-processeur qu'une machine de découpe laser reçoit. Pour chaque coupe, il écrit une avance rapide jusqu'au point de perçage, un perçage à puissance constante (`M3` avec une temporisation `G4` égale à la durée de perçage, aucune quand la durée de perçage est 0), puis la coupe à puissance dynamique (`M4`), et `M5` avant l'avance rapide suivante. Le mot S est la puissance : la pleine puissance est S1000, sauf si vous modifiez l'option du post-processeur `maxPower`. L'en-tête du programme vous demande de régler `$32=1` (mode laser) et `$30` sur cette valeur dans la commande avant l'exécution.

Le post-processeur refuse, en nommant l'élément en cause : une section sans puissance laser (une trajectoire de fraisage, plasma ou jet d'eau), une machine qui n'est pas une machine de découpe laser, une vitesse de broche, le liquide de coupe, la compensation du rayon de l'outil **In control** (G41/G42), une coupe qui change de Z, un cycle fixe et une coupe hors de la course indiquée. Un autre post-processeur sur une machine de découpe laser est refusé, et le message le nomme. La simulation du brut n'évalue pas l'enlèvement de matière au laser.

## Profil laser

{{ <icon name="op-laser-profile" /> }} ![Vue de dessus du faisceau coupant d'abord le trou depuis un perçage à l'intérieur de celui-ci, puis le contour de la plaque depuis un perçage dans la chute.](../../../operation-paths.svg#LaserProfile)

**Usage :** découper des pièces dans une tôle plane avec un faisceau laser : une coupe débouchante par contour, avec la saignée en décalage du côté chute, des approches et sorties du contour qui commencent dans la chute, et les trous coupés avant le contour qui libère la pièce. La coupe suit les mêmes règles que le [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Sélections :** les contours fermés et les parcours ouverts à couper, dans l'onglet Geometry. Sans sélection, l'opération coupe la silhouette débouchante du modèle. Un profil DXF entier placé peut aussi servir de source : chaque chaîne de l'esquisse est lue à travers son placement, la saignée se trouve du côté chute (à l'extérieur du contour, à l'intérieur d'un trou), et les trous sont coupés en premier. Un anneau non valide est refusé, et le message le nomme. Les chaînes sélectionnées d'un profil DXF sont toujours refusées, et le message les nomme.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Largeur de la saignée | Tête laser : le diamètre de la tête laser |
| Géométrie | Compensation du rayon de l'outil | In computer (trajectoire avec décalage) ; ou In control, dans la commande (G41/G42) |
| Géométrie | Sens | Extérieur en sens horaire, trous en sens antihoraire ; ou Reversed (inversé) : extérieur en sens antihoraire, trous en sens horaire |
| Géométrie | Côté des parcours ouverts | Sur la ligne médiane |
| Géométrie | Émettre les arcs sous forme de droites | désactivé (tolérance des droites 0.01 quand activé) |
| Hauteurs | Dégagement (faisceau éteint) / Dessus de la tôle / Dessous de la tôle | issu du réglage |
| Passes | Maintien par pattes | désactivé |
| Approche du contour / Sortie du contour | Forme d'approche et de sortie | Arc |
| Approche du contour / Sortie du contour | Longueur d'approche du contour / Longueur de sortie du contour | 2 / 1 |
| Avances | Avance de coupe | 600 |
| Avances | Puissance | 50 % |
| Avances | Durée de perçage | 0.5 |

**Saignée.** La trajectoire est le centre du faisceau : chaque mouvement de coupe se tient à une demi-saignée de la pièce, du côté chute. Une seule coupe débouchante est faite au niveau du dessus de la tôle ; il n'y a pas de passes en profondeur.

**Pattes.** **Hold with tabs** laisse des interruptions non coupées de **Tab width** qui retiennent une pièce dans la tôle. **Automatic tabs** répartit un nombre donné de pattes, ou une patte à chaque intervalle, régulièrement autour de chaque contour extérieur, à l'écart des angles vifs. Avec un intervalle, aucune coupe entre deux pattes n'est plus longue que l'intervalle : si une patte doit être écartée d'un angle, CamCraft ajoute une patte supplémentaire. Une position de patte s'applique au contour le plus proche de ses X, Y. Un réglage propre à un contour (override) donne au contour le plus proche de son point ses propres pattes automatiques, ou aucune. **Suppress an automatic tab** (onglet Passes) omet la patte automatique la plus proche d'un point que vous indiquez, dans la limite de la largeur de patte plus le rayon de la saignée ; les autres pattes restent à leur place. Un point qui ne désigne aucune patte automatique, ou deux points qui désignent la même, sont refusés, et le message les nomme. La commande MCP `edit_operation` définit la liste avec `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (onglet Passes) déplace la première patte automatique de chaque contour de cette distance le long de sa coupe, à partir du milieu de son arête la plus longue ; les autres suivent, le nombre reste le même et le décalage boucle autour du contour. 0 (la valeur par défaut) place les pattes là où elles ont toujours été. La commande MCP `edit_operation` le définit avec `{"tabs": {"start_offset": 10}}`.

**Boucles d'angle et dépassement.** Comme pour [Plasma Profile](@/guide/operations/operations-plasma.md), un angle extérieur qui fait tourner la coupe d'un angle indiqué ou davantage peut recevoir une boucle en triangle ou en arc dans la chute, et **overcut** prolonge la coupe de chaque contour fermé au-delà de son point de départ. Ces options se règlent par MCP (`corner_loops` et `overcut`), sont refusées avec la compensation du rayon de l'outil **In control**, et sont vérifiées par rapport à la pièce et à ses voisines en tenant compte de la saignée. Une boucle qui manque de place est raccourcie, ou refusée avec un message qui la nomme.

**Puissance.** La puissance est un pourcentage du maximum de la source : supérieure à 0 et au plus égale à 100. La page signale une puissance hors de cette plage, et la commande de CamCraft (et non la commande numérique) la refuse.

**Avances.** Indiquez la puissance et l'avance pour le matériau et l'épaisseur de la tôle d'après les données de coupe de la source. Les valeurs par défaut ne sont qu'un point de départ.

**Refus courants :** "laser profile: no contour to cut" (profil laser : aucun contour à couper) ; "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (profil laser : la puissance doit être supérieure à zéro et au plus égale à cent pour cent du maximum de la source) ; "laser profile: the kerf width must be a positive number (it is ...)" (profil laser : la largeur de la saignée doit être un nombre positif) ; "laser profile: the sheet's bottom (...) stands above its top (...)" (profil laser : le dessous de la tôle se trouve au-dessus de son dessus).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
