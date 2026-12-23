+++
title = "Découpe au jet d'eau"
description = "L'opération Waterjet Profile : saignée, sens de coupe, entrées et sorties, pattes, la machine à jet d'eau et le post-processeur qu'elle exige, et les refus que vous avez le plus de chances de rencontrer."
weight = 7
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence de **Profil jet d'eau**, le seul type du groupe **Waterjet** dans le ruban des [opérations](@/guide/operations/_index.md). Pour les onglets eux-mêmes et ce que sélectionne un clic, consultez la page des opérations ; pour ce que signifie un refus en général, consultez [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min), les temps en secondes.

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

## La machine, l'outil et le post-processeur

**Une machine à jet d'eau.** Waterjet Profile exige un réglage dont la machine est une machine à jet d'eau (voir [Machines](@/guide/check-and-post/machines.md)).

**Une buse.** L'outil est une **Waterjet nozzle**, et son diamètre est la largeur de la saignée. Un autre type d'outil est refusé ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width").

**Un post-processeur jet d'eau.** Le post-processeur ISO générique pour jet d'eau abrasif (`waterjet-iso.cps`) ne sert qu'aux machines à jet d'eau. Il ouvre et ferme le jet pour chaque contour, et il peut émettre les arcs sous forme de lignes droites pour une commande sans G2/G3. Lorsqu'un post-processeur dépourvu des fonctions de commande du jet rencontre une section jet d'eau, les avertissements du post-traitement nomment ce post-processeur ("... does not define onJetOn / onJetOff - use a waterjet post").

## Profil jet d'eau

{{ <icon name="op-waterjet-profile" /> }} ![Vue de dessus de la course du jet depuis un point de perçage dans la chute, le long d'une entrée en arc puis autour du profil extérieur de la tôle.](../../../operation-paths.svg#WaterjetProfile)

**Pour :** découper des pièces dans de la tôle plane : une coupe débouchante par contour, avec le décalage de la saignée du côté de la chute, des entrées qui commencent dans la chute, et les trous coupés avant le contour extérieur qui libère la pièce.

**Sélections :** les contours fermés et les tracés ouverts à couper, dans l'onglet Geometry. Sans sélection, l'opération coupe la silhouette débouchante du modèle.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Largeur de la saignée | Buse : le diamètre de la buse |
| Géométrie | Compensation du rayon de l'outil | In computer (trajectoire avec décalage) ; ou In control, dans la commande (G41/G42) |
| Géométrie | Sens | Extérieur en sens horaire, trous en sens antihoraire ; ou Reversed (inversé) : extérieur en sens antihoraire, trous en sens horaire |
| Géométrie | Côté des parcours ouverts | Sur la ligne médiane |
| Géométrie | Émettre les arcs sous forme de droites | désactivé (tolérance des droites 0.01 quand activé) |
| Hauteurs | Dégagement (jet arrêté) / Haut de la tôle / Bas de la tôle | issu du réglage |
| Passes | Maintien par pattes | désactivé |
| Approche du contour / Sortie du contour | Forme d'approche et de sortie | Arc |
| Approche du contour / Sortie du contour | Longueur d'approche du contour / Longueur de sortie du contour | 3 / 2 |
| Avances | Avance de coupe | 100 |
| Avances | Temps de perçage / Retard de l'abrasif | 1 / 0 |

**Saignée.** La trajectoire est celle du centre du jet : chaque mouvement de coupe se tient à une demi-saignée de la pièce, du côté de la chute. Une seule coupe débouchante est faite au sommet de la tôle ; il n'y a pas de paliers en profondeur.

**Pattes.** **Hold with tabs** laisse des interruptions non coupées de **Tab width** qui retiennent une pièce dans la tôle. **Automatic tabs** répartit un nombre donné de pattes, ou une patte à chaque intervalle, régulièrement autour de chaque contour extérieur, à l'écart des angles vifs. Avec un intervalle, aucune coupe entre deux pattes n'est plus longue que l'intervalle : si une patte doit être écartée d'un angle, CamCraft ajoute une patte supplémentaire. Une position de patte s'applique au contour le plus proche de ses X, Y. Un réglage propre à un contour (override) donne au contour le plus proche de son point ses propres pattes automatiques, ou aucune. **Suppress an automatic tab** (onglet Passes) omet la patte automatique la plus proche d'un point que vous indiquez, dans la limite de la largeur de patte plus le rayon de la saignée ; les autres pattes restent à leur place. Un point qui ne désigne aucune patte automatique, ou deux points qui désignent la même, sont refusés, et le message les nomme. La commande MCP `edit_operation` définit la liste avec `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (onglet Passes) déplace la première patte automatique de chaque contour de cette distance le long de sa coupe, à partir du milieu de son arête la plus longue ; les autres suivent, le nombre reste le même et le décalage boucle autour du contour. 0 (la valeur par défaut) place les pattes là où elles ont toujours été. La commande MCP `edit_operation` le définit avec `{"tabs": {"start_offset": 10}}`.

**Boucles d'angle et dépassement.** Comme pour [Plasma Profile](@/guide/operations/operations-plasma.md), un angle extérieur qui fait tourner la coupe d'un angle indiqué ou davantage peut recevoir une boucle en triangle ou en arc dans la chute, et **overcut** prolonge la coupe de chaque contour fermé au-delà de son point de départ. Ces options se règlent par MCP (`corner_loops` et `overcut`), sont refusées avec la compensation du rayon de l'outil **In control**, et sont vérifiées par rapport à la pièce et à ses voisines en tenant compte de la saignée. Une boucle qui manque de place est raccourcie, ou refusée avec un message qui la nomme.

**Entrées et sorties.** Le perçage est fait dans la chute. Une entrée ou une sortie qui n'a pas de place à côté de la pièce est raccourcie, et un trou étroit est percé en son centre.

**Avances.** Indiquez les données de coupe pour la matière et l'épaisseur de la tôle d'après la recette de la buse. L'avance et le temps de perçage par défaut ne sont qu'un point de départ prudent.

**Refus fréquents :** "waterjet profile: no contour to cut" (profil au jet d'eau : aucun contour à couper) ; "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil au jet d'eau : le bas de la tôle est au-dessus de son haut) ; "the kerf width must be a positive number (it is ...)" (la largeur de la saignée doit être un nombre positif) ; "the cut feed must be a positive number (it is ...)" (l'avance de coupe doit être un nombre positif).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
