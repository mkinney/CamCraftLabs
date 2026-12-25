+++
title = "Découpe plasma"
description = "L'opération Plasma Profile : saignée, sens de coupe, approches et sorties du contour, petits trous, la table plasma et le post-processeur requis, et les refus que vous avez le plus de chances de rencontrer."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence de **Plasma Profile** et de **Center Punch** dans le groupe **Plasma** du ruban des [opérations](@/guide/operations/_index.md). Pour les onglets eux-mêmes et ce qu'un clic sélectionne, voir la page des opérations ; pour la signification générale d'un refus, voir [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min).

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

## La machine, l'outil et le post-processeur

**Une table plasma.** Plasma Profile exige un réglage dont la machine est une table plasma, comme la **Tormach 1300PL** intégrée ; une fraiseuse, un tour ou un centre de tournage-fraisage (outil motorisé) est refusé ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). À son tour, une table plasma n'accepte aucun autre type d'opération ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Une torche.** L'outil est une torche plasma, et son diamètre est la largeur de la saignée. Tout autre outil est refusé ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width") ; une torche n'indique aucune vitesse en rpm ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Un post-processeur plasma.** Le post-processeur **Tormach PathPilot Plasma** dessert les tables plasma, et elles seules. La vérification machine contrôle la course X/Y et l'avance par rapport à la table, et refuse un mot de broche, un déplacement incliné ou pivoté, ou plus d'outils que la table n'en porte. Z est le lève-torche : la commande règle la hauteur de perçage et la hauteur de coupe ; la profondeur de coupe et la course Z ne sont donc pas contrôlées, et la simulation 3D du brut ne s'exécute pas pour une torche. La coupe débouchante est contrôlée à la place par les lois plasma, au contrôle du post-processeur (ci-dessous).

## Plasma Profile

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vue de dessus de la course de la torche depuis un point de perçage, le long de l'approche du contour et du profil extérieur de la plaque.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile accepte un point de départ et un point de sortie. Le perçage se fait à l'approche du contour qui aboutit au point de départ. La sortie du contour et l'extinction de la torche se font au point de sortie. Une sélection qu'une loi plasma ne peut pas respecter est refusée, avec un message qui la nomme.

<a id="stored-torch-recipes"></a>

### Recettes de torche enregistrées

Une torche plasma peut enregistrer des recettes de paramètres de coupe par matériau et par épaisseur exacte de plaque. Chaque recette indique son avance de coupe et sa saignée. Elle peut aussi contenir les hauteurs de coupe, de perçage et de transfert, la temporisation de perçage, le pourcentage et la temporisation du saut de bain de fusion, l'intensité, la tension d'arc, la capacité de perçage et un indicateur de départ au bord. Une valeur facultative laissée vide signifie que la table de la commande elle-même s'applique ; aucune valeur d'abaque de coupe n'est fournie ni déduite.

Les recettes s'introduisent par un projet, une bibliothèque d'outils ou une définition d'outil MCP. L'éditeur d'outils les conserve, mais n'a pas encore d'éditeur de recettes. **Les recettes enregistrées ne définissent pas encore les paramètres d'opération, les trajectoires d'outil ni la sortie du post-processeur.** Continuez à régler explicitement l'opération ou la table de la commande.

Une recette incorrecte est refusée avec un message qui nomme l'outil. L'épaisseur, la saignée et l'avance doivent être positives. Les doublons de matériau et d'épaisseur sont refusés. Une plaque plus épaisse que la capacité de perçage indiquée exige un départ au bord. Le matériau seul ne sélectionne jamais une recette d'épaisseur, et aucune épaisseur la plus proche n'est utilisée.

### Paramètres de l'opération

**Usage :** découper des pièces dans une plaque plane : une coupe débouchante par contour, avec la saignée décalée du côté chute, des approches et sorties en arc, les trous avant le contour qui libère la pièce, et une coupe plus lente, avec perçage au centre, pour les petits trous.

**Sélections :** les contours fermés et les tracés ouverts à couper, sur l'onglet Geometry. Sans sélection, l'opération coupe la silhouette débouchante du modèle. Un contour fermé est coupé avec la saignée du côté chute ; un tracé ouvert est coupé sur sa ligne d'axe, sans côté de saignée et sans approches ni sorties.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Largeur de la saignée | Torche : le diamètre de la torche |
| Géométrie | Compensation du rayon de l'outil | In computer (trajectoire avec décalage) ; ou In control, dans la commande (G41/G42) |
| Géométrie | Sens | Extérieur en sens horaire, trous en sens antihoraire ; ou Reversed (inversé) : extérieur en sens antihoraire, trous en sens horaire |
| Hauteurs | Dégagement (torche éteinte) | 25 au-dessus du dessus du brut |
| Hauteurs | Dessus de la plaque / Dessous de la plaque | haut du modèle / bas du modèle |
| Hauteurs | Hauteur de perçage / Hauteur de coupe | Commande (vide) |
| Passes | Petit trou en dessous de | 32 |
| Passes | Avance des petits trous | 65 % |
| Passes | Surcoupe | 0 |
| Passes | Maintien par pattes | désactivé |
| Approche du contour / Sortie du contour | Longueur d'approche du contour / Longueur de sortie du contour | 5 / 3 |
| Avances | Avance de coupe / Temporisation de perçage | AutoFS (vide : la table des matériaux de la commande) |

**Saignée.** La trajectoire est celle du centre de la torche : chaque déplacement torche allumée se tient à une demi-saignée de la pièce, du côté chute. **In control** sort le contour de la pièce avec G41/G42 et laisse la commande le décaler ; il faut des approches et sorties rectilignes d'une longueur au moins égale au rayon de la saignée.

**Sens.** Par défaut, les contours extérieurs sont parcourus dans le sens horaire et les trous dans le sens antihoraire, de sorte que le bord d'équerre de l'arc tombe sur la pièce et le bord en biseau sur la chute. **Reversed** inverse les deux, et la trajectoire l'indique.

**Approches et sorties.** Des arcs du côté chute. Une approche ou sortie qui n'a pas de place à côté de la pièce est raccourcie, et la trajectoire la nomme ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). La place est vérifiée sur toute la longueur de l'approche ou de la sortie, corde par corde, de sorte qu'une pièce voisine étroite située entre deux de ses points n'est jamais traversée : l'approche ou la sortie est raccourcie, ou refusée avec un message qui la nomme lorsqu'aucune longueur ne convient. La même vérification s'applique aux approches et sorties au jet d'eau et au laser, à l'approche du contour des petits trous et à la ligne de perçage.

**Petits trous.** Un trou dont la largeur est inférieure à **Small hole below**, ou à 1.5x l'épaisseur de la plaque, a son approche du contour partant près de son centre, n'a pas de sortie du contour (la **Overburn** dépasse le point de départ à la place) et est coupé à **Small hole feed** de l'avance de coupe.

**Pattes.** **Hold with tabs** laisse des interruptions non coupées de **Tab width** qui retiennent une pièce dans la plaque, pour qu'elle ne puisse pas basculer contre la torche. **Automatic tabs** répartit un nombre de pattes, ou une patte à chaque espacement, régulièrement autour de chaque contour extérieur, à l'écart des angles vifs. Avec un espacement, aucune coupe entre deux pattes n'est plus longue que l'espacement : si une patte doit s'écarter d'un angle, CamCraft ajoute une patte de plus. Une position de patte s'applique au contour le plus proche de ses X, Y. Un réglage propre à un contour donne au contour le plus proche de son point ses propres pattes automatiques, ou aucune. Un contour à pattes est coupé par tronçons : la torche s'éteint à chaque patte et est réamorcée après elle, avec des approches et sorties rectilignes. Une patte sur un petit trou, ou sur un contour avec un point de départ ou de sortie, est refusée avec un message qui la nomme. Chaque tronçon reprend les longueurs d'approche et de sortie de son contour, y compris leur réglage propre ; un style d'approche ou de sortie qui passerait sur la patte est placé d'équerre par rapport à la coupe. Avec un départ au bord, chaque tronçon démarre séparément depuis le bord de la plaque, et un tronçon qu'aucune trajectoire rectiligne partant du bord de la plaque n'atteint est refusé avec un message qui le nomme.

**Supprimer une patte automatique.** Les lignes de pattes de l'onglet Passes affichent **Suppress an automatic tab** tant qu'un contour a des pattes automatiques. Donnez-lui un point : la patte automatique dont le milieu de l'interruption est le plus proche de ce point, dans la limite de la largeur de patte plus le rayon de la saignée, est omise, et les autres pattes gardent leur place. **Remove suppressed tab** retire ensuite ce point. Un point qui ne désigne aucune patte automatique, deux points qui désignent la même patte, un point dont une coordonnée n'est pas un nombre fini et une suppression sur une opération sans pattes automatiques sont refusés avec un message qui les nomme. La commande MCP `edit_operation` définit la liste avec `{"tabs": {"suppress": [[x, y]]}}` et l'efface avec une liste vide.

**Déplacer les pattes automatiques.** **Automatic tabs start offset** (onglet Passes, affiché tant qu'un contour a des pattes automatiques) déplace la première patte automatique de chaque contour de cette distance le long de sa coupe, dans le sens antihoraire, à partir du milieu de l'arête la plus longue du contour. Les autres pattes suivent au même pas, et leur nombre ne change pas. Le décalage fait le tour du contour, et chaque patte s'écarte toujours d'un angle vif ou d'une patte manuelle comme auparavant. 0 (la valeur par défaut) place les pattes là où elles ont toujours été. Une valeur qui n'est pas un nombre, une valeur négative, une valeur supérieure à 100000 mm et un décalage sans pattes automatiques sont refusés avec un message qui les nomme. La commande MCP `edit_operation` le définit avec `{"tabs": {"start_offset": 10}}`.

**Boucles de coin et dépassement de coupe.** Chaque angle extérieur qui fait tourner la coupe d'un angle indiqué ou plus peut recevoir une boucle dans la chute, en triangle ou en arc : la coupe continue tout droit au-delà de l'angle, tourne dans la chute et revient sur l'arête suivante, pour que la torche ne ralentisse pas et ne marque pas de temps d'arrêt sur la pièce à l'angle. **Le dépassement de coupe** prolonge la coupe de chaque contour fermé au-delà de son point de départ ; la sortie du contour part de la fin du dépassement. Les deux se règlent par MCP (`corner_loops` avec `min_angle`, `size` et `shape`, et `overcut` en mm) ; l'onglet Passes ne les affiche pas. Chaque boucle est vérifiée par rapport à la pièce et à ses voisines agrandies du rayon de la saignée. Une boucle qui n'a pas de place est raccourcie (quatre essais en tout, la taille indiquée d'abord), et les notes de la trajectoire le signalent ; si aucun essai ne convient, l'opération est refusée avec un message qui la nomme. La note de la trajectoire donne la plus grande portée des boucles placées : vérifiez-la par rapport au bord de la plaque et aux brides de serrage. Les deux sont refusés avec la compensation du rayon de l'outil **In control**. Un contour à pattes ne reçoit ni boucle ni dépassement, et un petit trou ne reçoit pas de boucle (un petit trou conserve **Overburn**). Un point de sortie plasma doit se trouver à la fin du dépassement ou au-delà.

**Règles de trajectoire et points d'action.** Des lignes sur l'onglet Passes et l'onglet Lead in / Lead out affichent et modifient des règles qui changent l'avance le long de la coupe. Chaque règle est une ligne à interrupteur ; ses lignes ne s'affichent que lorsqu'elle est activée, et un facteur d'avance s'affiche en pourcentage de l'avance de coupe.

- **Lock THC on small holes** bloque la commande de hauteur de la torche sur les petits trous.
- **Corner rule:** un coin inférieur à **Corner under angle** est coupé à l'avance **Corner feed**, depuis **Corner before** en amont du coin jusqu'à **Corner after** au-delà, avec un **Corner THC lock** facultatif. **Corner dwell** (désactivé par défaut) arrête la torche allumée à chacun de ces coins pendant **Corner dwell time**, de 0.001 à 60 s. Le post-processeur plasma Tormach PathPilot y écrit `G4 P<seconds>` ; un post-processeur qui ne peut pas écrire de temporisation la refuse en la nommant. Une temporisation en coin ne se combine pas avec les boucles de coin.
- **Cut end rule:** la dernière longueur **Cut end distance** d'une coupe est parcourue à l'avance **Cut end feed**, avec un verrouillage facultatif.
- **Lead-in rule** (onglet Lead in / Lead out) : l'approche du contour est parcourue à **Lead-in feed**, avec un verrouillage facultatif.
- **Action points:** **Add action point** donne un point (X, Y), une longueur, un facteur d'avance, un verrouillage THC et un nom de signal facultatif (A-Z, 0-9, `_`). Le point agit sur le tronçon de la coupe le plus proche de sa position, sur sa longueur. Au maximum 256 points sont conservés ; **Remove action point** en supprime un.

Les règles exigent le décalage de saignée calculé par l'ordinateur, et non G41/G42. Apply les valide en une seule modification annulable.

**Hauteurs et avances.** Une seule coupe débouchante, au niveau de la face supérieure de la plaque ; il n'y a pas de passes en profondeur. Les hauteurs, l'avance et le délai de perçage laissés vides sont gérés par la commande (AutoFS) ; une valeur indiquée doit être positive ("a stated feed must be positive - leave it blank for the controller's" (une avance indiquée doit être positive - laissez-la vide pour utiliser celle de la commande)).

**Les règles du plasma.** La génération refuse tout déplacement torche allumée dont la saignée atteindrait la pièce, ainsi que tout bord qui reste toujours hors de portée de la saignée. Au contrôle du post-processeur, l'ordre de coupe et le croisement de coupes entraînent un refus ; un croisement de saignée et un basculement de pièce donnent un avertissement, nommé sur la ligne :

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (contour C... : le déplacement ... amènerait la saignée dans la pièce près de X... Y... - refusé) ;
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contour C... : la torche ne s'approche jamais à moins d'une saignée du bord de la pièce près de X... Y... - une rainure, une encoche ou une rainure de clavette plus étroite que la saignée (... mm) est enjambée par le décalage, et non coupée ; élargissez-la au-delà de la saignée ou utilisez une saignée plus étroite) ;
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (ordre de coupe : le contour C... est coupé après le contour C..., qui l'entoure - un trou coupé après son contour extérieur (ou un îlot après son trou) entame une pièce déjà libérée) ;
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (croisement de coupes : la coupe du contour C... croise celle du contour C... - la saignée traverse une pièce déjà coupée) ;
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (croisement de saignée : le contour C... passe à moins d'une saignée de la coupe du contour C... - la commande de hauteur de torche peut plonger dans la saignée ouverte).

Les deux avertissements ne bloquent pas le post-traitement. Verify liste chacun d'eux comme un constat de type `plasma_kerf_crossing` ou `plasma_tip_up`, avec `blocks_post: false`. Le même texte figure dans les avertissements de l'opération. Lisez-les avant de post-traiter : un résultat de vérification sans défaut ne signifie pas qu'il n'y a aucun avertissement plasma.

**Refus courants :** "plasma profile: no contour to cut" (profil plasma : aucun contour à couper) ; "picked contour ... crosses itself - a cut path cannot cross its own kerf" (le contour sélectionné ... se croise lui-même - une trajectoire de coupe ne peut pas croiser sa propre saignée) ; "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (le contour sélectionné ... n'a pas d'aire (boucle de longueur nulle ou colinéaire) - il n'y a rien autour de quoi couper) ; "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (la compensation du rayon de l'outil par la commande exige une approche du contour rectiligne d'au moins le rayon de la saignée (... mm) - la commande établit le décalage sur celle-ci ; l'approche du contour mesure ... mm) ; "the clearance plane (...) must stand above the cut plane (...)" (le plan de dégagement (...) doit se situer au-dessus du plan de coupe (...)) ; "plasma profile: the plate's bottom (...) stands above its top (...)" (profil plasma : le dessous de la plaque (...) se situe au-dessus de son dessus (...)).

## Center Punch

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vue de dessus de la tête au centre de chaque petit cercle, avec une marque à chaque centre et aucune marque dans le grand cercle.](../../../operation-paths.svg#CenterPunch)

Center Punch marque le centre de chaque trou trop petit pour que la torche puisse y faire un perçage plasma propre. Un foret passe ensuite sur la marque. L'opération ne coupe rien.

- **Geometry.** Sélectionnez les cercles, ou utilisez le modèle : chaque cercle fermé du contour du modèle est un candidat. **Minimum diameter** et **Maximum diameter** définissent une plage. Un cercle dont le diamètre est dans la plage reçoit une marque en son centre. Les autres cercles et les autres contours ne reçoivent aucune marque. Si aucun cercle n'est dans la plage, l'opération est refusée avec un message qui la nomme.
- **Dwell.** La durée de la temporisation de chaque marque, de 0.001 s à 60 s.
- **Mark with.** **Torch** allume la torche pendant la temporisation : le post-processeur écrit `M200`, `M209 P<dwell>`, `G15`, `G16` et `M205`, sans aucun déplacement de coupe. **Marking head** utilise la seconde tête de la machine. Le fichier machine déclare cette tête (voir [Machines](../../check-and-post/machines/)). Le post-processeur envoie la torche à la position de la marque moins le décalage de la tête, et écrit le code d'activation de la tête, `G4 P<dwell>` et son code de désactivation. La torche ne s'allume pas.

Placez Center Punch avant les coupes de sa configuration de la pièce. Le programme est post-traité dans l'ordre de l'arborescence. Un Center Punch placé après un Plasma Profile est refusé, avec un message qui le nomme, au contrôle du post-processeur : la coupe a libéré la pièce, un marquage ultérieur n'est donc pas sûr.

La vérification machine juge où va la torche pour chaque marque, en appliquant le décalage de la tête. Une marque qui place la torche hors de la course X ou Y est refusée avec un message qui la nomme. Une tête de marquage que le fichier machine ne déclare pas est elle aussi refusée avec un message qui la nomme.

Les configurations de la pièce pour jet d'eau et laser n'ont pas encore cette opération.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
