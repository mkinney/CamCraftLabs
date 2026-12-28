+++
title = "Opérations multiaxes"
description = "Une section par type multiaxe : à quoi il sert, ses principaux réglages et valeurs par défaut, ce qu'il sélectionne, les vérifications de portée et de collision, et les refus que vous avez le plus de chances de rencontrer."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence des types du groupe **Multi-axis** du ruban des [opérations](@/guide/operations/_index.md) : 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough et Multi-Axis Deburr. Pour les onglets eux-mêmes et ce que sélectionne un clic, voir la page des opérations ; pour la signification d'un refus en général, voir [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min), les angles en degrés. Les valeurs par défaut ci-dessous sont celles avec lesquelles démarre une opération nouvellement créée : avance 1200, avance de plongée 300, fraisage en avalant activé, dégagement 25 au-dessus du haut du brut, haut au sommet du modèle, bas au bas du modèle, profondeur de passe 5, prise de passe latérale 3 et tolérance 0.05. Une opération dont le type a été changé conserve les nombres qu'elle avait déjà ; un changement de type à partir d'une opération indexée (3+2) supprime son inclinaison.

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

## Ce que tous les types multiaxes ont en commun

**L'outil.** Les types de finition et de dégrossissage ci-dessous utilisent une fraise à bout hémisphérique. Rotary Parallel, Rotary Flow et Rotary Guided acceptent aussi une fraise en bout plate ou une fraise torique, mais un programme avec l'une d'elles ne peut pas encore passer par le post-processeur (voir [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) et [Rotary Guided](#rotary-guided)). Multi-Axis Deburr (ébavurage multiaxe) utilise à la place une fraise conique à chanfreiner. Un mauvais outil est refusé avec un message qui le nomme.

**La pose : incidence, inclinaison latérale et inclinaison maximale.** Chaque type comporte les trois mêmes angles sur son onglet Passes. Les valeurs par défaut sont 0 / 0 / 90, sauf pour Multi-Axis Deburr, dont l'inclinaison maximale démarre à 30 degrés :

| Réglage | Ce qu'elle fait |
|---|---|
| Angle d'incidence de l'outil | signé, dans le sens de l'avance : un angle d'incidence positif penche l'outil vers l'avant, dans le sens de l'avance, à partir de la normale à la surface (à partir de la direction radiale pour les types à table rotative). Un angle d'incidence négatif le penche vers l'arrière, en traînant derrière la coupe : c'est ce que les usineurs appellent un retard |
| Angle d'inclinaison latérale | en travers de l'avance : une valeur positive penche l'extrémité côté broche vers la droite du sens d'avance, vu depuis la broche ; une valeur négative la penche vers la gauche |
| Inclinaison max. | le cône dans lequel la broche peut s'écarter de la normale ; là où la surface en demande davantage, l'inclinaison se rabat sur le bord du cône |

Le fichier projet et MCP conservent le nom enregistré `lag_deg` pour l'inclinaison latérale, afin que les anciens projets et scripts gardent leurs valeurs. Multi-Axis Deburr est différent : son angle d'incidence et **Tool lag angle** penchent tous deux dans le sens de la course, et l'outil, en suivant sa trajectoire, penche de l'angle d'incidence moins le retard ([Multi-Axis Deburr](#multi-axis-deburr)).

Le centre de la bille ne bouge pas lorsque l'outil s'incline : la pose détermine la direction dans laquelle pointe la broche, et non l'endroit où se fait la coupe. Les types à outil à bout sphérique vérifient leurs coupes par rapport au modèle comme une bille balayée, dans la tolérance du type. Multi-Axis Deburr vérifie à la place son cône, sa queue et son porte-outil.

**Notes du plan de base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf et Multi-Axis Rough planifient d'abord les points de coupe, puis posent l'outil sur ces points. La trajectoire posée conserve les notes de ce plan, en tête et dans l'ordre, de sorte qu'une note telle qu'un échantillon refusé ou un flanc raide non usiné apparaît sur la ligne d'état et sur l'opération, et n'est pas perdue lorsque l'outil est posé.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour et Multi-Axis Rough ; désactivé par défaut). Là où la queue de l'outil posé toucherait la pièce, la broche s'incline jusqu'à l'angle dégagé le plus proche à l'intérieur du cône d'inclinaison maximale ; les positions ne bougent jamais. Là où aucun angle du cône ne dégage la pièce, la génération s'arrête : "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (la queue de l'outil touche la pièce à un mouvement de la trajectoire posée, et aucune pose dans le cône d'inclinaison maximale ne l'évite : élargissez le cône, raccourcissez l'outil ou désactivez l'évitement de la queue). Lorsque l'option est désactivée, une queue qui touche est tout de même détectée par la vérification à l'étape du post-traitement.

**Les basculements de pose se font en passe à vide.** Un changement de pose de plus de 30 degrés entre des mouvements situés sous le plan de dégagement est refusé ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (basculement de pose refusé : au-delà de la limite, un changement de pose se fait en passe à vide, jamais pendant une coupe)) ; les liens effectuent à la place un retrait, un basculement puis une plongée.

**La pose doit être à la portée de la machine.** Un mouvement incliné nécessite une machine à axes rotatifs inclinables. La vérification machine refuse, en le désignant, chaque mouvement que la machine montée ne peut pas tenir : "move ... tilts the tool; <machine> states no tilting rotary" (le mouvement incline l'outil ; la machine ne déclare aucun axe rotatif inclinable), "move ... commands B ... deg; <machine> states no B axis" (le mouvement commande B ; la machine ne déclare aucun axe B), "move ... commands A ... deg, the travel is ..." (le mouvement commande A au-delà de la course). Une machine dont le seul axe rotatif tourne autour de X (une table de 4e axe) est jugée sur ce seul axe : "<machine>'s only rotary, A about X, cannot reach that pose" (le seul axe rotatif de la machine, A autour de X, ne peut pas atteindre cette pose). La machine intégrée **Tilt-head 5-axis** peut tenir les poses ; le VMC simple ne le peut pas ; post-traitez donc les travaux multiaxes avec une machine qui déclare ses axes rotatifs.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vue de passes à niveau constant avec un axe d'outil incliné.](../../../operation-paths.svg#Contour5D)

**Pour :** la finition de parois raides avec des anneaux à niveau constant, l'outil s'inclinant à l'écart de la paroi. Préférez-le à la stratégie waterline de 3D Finish lorsque le porte-outil ou la queue frotterait contre une paroi profonde avec une pose verticale.

**Sélection :** aucune ; les anneaux font le tour du modèle entier.

Il ne parcourt que l'extérieur du modèle. Là où sa bande en Z rencontre une paroi intérieure ouverte par le dessus (une fenêtre débouchante, un trou ou une poche), il laisserait cette paroi non usinée ; il refuse donc le niveau, en le désignant par le Z et les X Y de l'ouverture : "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Déplacez la bande (Z haut et Z bas) hors de l'ouverture, ou usinez la paroi intérieure avec un 2D Contour ou un 2D Pocket. Une ouverture dans laquelle l'outil ne peut pas entrer par le dessus (une poche ouverte uniquement par le dessous) n'est pas refusée.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z haut / Z bas | Le haut est le plan du premier anneau, le bas celui du dernier niveau |
| Hauteurs | Saut sous le dégagement (Z de retrait) | désactivé |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Éviter les collisions de la queue | désactivé |
| Passes | Hauteur de crête | 0.05 : les niveaux descendent de 2 x sqrt(rayon de l'outil x hauteur de crête) |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vue de passes parallèles sur une surface avec un axe d'outil incliné.](../../../operation-paths.svg#Parallel5D)

**Pour :** la finition par balayage de zones ouvertes, de pente faible à modérée, avec un outil incliné. Préférez-le à la stratégie à passes parallèles de 3D Finish lorsqu'un angle d'incidence évite à la bille de travailler sur son point mort en terrain plutôt plat.

**Sélection :** aucune ; il couvre le modèle entier.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Passes | Prise de passe latérale | Auto : à partir de la hauteur de crête et de l'outil selon la loi des crêtes, multiplié par le cosinus de la pente |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Éviter les collisions de la queue | désactivé |
| Passes | Hauteur de crête | 0.05 |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

Une prise de passe latérale indiquée correspond à l'espacement en terrain plat ; sur une pente, elle suit le cosinus du relief.

L'opération Passes parallèles 5 axes accepte un point de départ et un point de sortie. La coupe commence au coin du balayage le plus proche du point de départ. La dernière passe se termine au coin le plus proche du point de sortie. Un point sélectionné dont aucun coin n'est proche est refusé, et le message le nomme.

## Flux 5 axes

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vue de passes sur une surface courbe suivant la direction de la surface.](../../../operation-paths.svg#Flow5D)

**Usage :** les lignes de l'opération Passes parallèles 5 axes, mais suivant la direction de moindre courbure propre à la surface au lieu d'un balayage rectiligne. Choisissez-la sur des zones raccordées et allongées où des lignes droites croisent le flux ; les zones planes sont coupées en passes droites. Les réglages et les valeurs par défaut sont ceux de l'opération Passes parallèles 5 axes ; la direction est lue sur le modèle, elle ne se règle pas.

## Contournage multiaxe

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vue d'un outil incliné suivant une chaîne sélectionnée dans l'espace.](../../../operation-paths.svg#MultiAxisContour)

**Usage :** faire suivre à la boule les arêtes sélectionnées du modèle, où qu'elles se trouvent, avec un outil incliné : un chanfrein ou un tracé le long d'une arête 3D. Choisissez-le plutôt que le Tracé 2D lorsque l'arête n'est pas contenue dans un seul plan.

**Sélections :** une ou plusieurs chaînes d'arêtes dans l'onglet Geometry. Une nouvelle opération ne coupe rien tant qu'aucune chaîne n'est sélectionnée : "multi-axis contour needs at least one picked edge chain of two distinct points" (le contournage multiaxe exige au moins une chaîne d'arêtes sélectionnée comportant deux points distincts).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z haut / Z bas | la fenêtre d'usinage ; une chaîne située en dehors est refusée, jamais tronquée |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Éviter les collisions de la queue | désactivé |
| Passes | Tolérance | 0.05 (uniquement la marge de la vérification ; cette valeur ne crée rien) |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

**Refus fréquents :** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (le contournage multiaxe exige un outil à bout sphérique) ; "picked chain ... stands at z ..., outside the window [..., ...] (la chaîne sélectionnée se trouve hors de la fenêtre)
- widen Top/Bottom of Part Z or re-pick" (élargissez le haut ou le bas de la plage Z de la pièce, ou refaites la sélection) ; "multi-axis contour found no model to ride" (le contournage multiaxe n'a trouvé aucun modèle à suivre).

## Swarf

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vue de passes le long d'un flanc réglé avec un outil incliné.](../../../operation-paths.svg#Swarf)

**Usage :** la finition de flancs réglés (surfaces droites dans une direction, comme une paroi en dépouille) avec des passes le long des génératrices. Choisissez-le sur des parois réglées ; les zones à double courbure relèvent de l'opération Passes parallèles 5 axes.

**Sélections :** aucune ; les génératrices sont lues sur le modèle.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z haut / Z bas | Top est le plan de la première ligne, Bottom celui de la dernière |
| Passes | Prise de passe latérale | Auto : selon la loi des crêtes, en travers des génératrices |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Hauteur de crête | 0.05 |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

![Exemple non sûr de swarf cinq axes dans CamCraft, avec des trajectoires de collision rouges le long d'une pale cylindrique](../../../images/guide/op-multiaxis-swarf.png)

**Exemple non sûr : ne pas post-traiter ni usiner.** Dans `examples/guide-multiaxis.camproj`, `Swarf1` présente **1197 avertissements de choc de la queue** (la queue ou le porte-outil pénètre dans la matière), **19 avertissements de choc au balayage** (l'ensemble outil pénètre dans la matière pendant un changement d'orientation), **9 avertissements d'avance rapide dans le brut** (des mouvements rapides entrent dans la matière restante) et **6 avertissements d'avance rapide dans la pièce** (l'outil rencontre la pièce lors d'un mouvement rapide). Les trajectoires rouges montrent cet état non sûr ; il ne s'agit pas d'une recette de swarf vérifiée. La commande Post refuse le projet et nomme ces collisions. Ce refus est correct. Avant d'utiliser ce réglage, enlevez en ébauche le brut gênant et choisissez un ensemble outil ayant assez de portée pour ne pas heurter la pièce. Corrigez l'angle d'attaque ou l'inclinaison latérale, ou bien divisez et réorientez les passes là où l'ensemble outil ne peut pas dégager le flanc. Réglez les hauteurs de dégagement et de retrait pour que les mouvements rapides et les changements d'orientation aient lieu à l'écart du brut restant, de la pièce et des montages. Régénérez la trajectoire de l'outil et vérifiez que l'opération corrigée ne présente aucun avertissement de choc de la queue, d'avance rapide dans le brut, de choc au balayage ou d'entaille de la pièce avant de post-traiter ou d'usiner. Un programme avec orientations d'outil que la simulation du brut déclare "not judged" (non évalué) n'a pas pour autant réussi un contrôle de sécurité ; voir [Vérifications](@/guide/multi-axis/checks.md).

**Refus fréquents :** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (aucune génératrice à suivre : cette surface se courbe à peu près de la même façon dans toutes les directions ; les zones à double courbure relèvent des passes parallèles à cinq axes ou de Scallop) ; "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (les génératrices suivent Z, les parois sont verticales : ces flancs relèvent des anneaux à niveau du contournage à cinq axes) ; "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (les génératrices tournent à travers la zone et aucune direction unique de passe droite ne les suit : divisez les faces réglées ou faites la finition avec des passes parallèles à cinq axes) ; "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (le maillage est trop grossier pour que les génératrices soient visibles : affinez-le ou faites la finition avec des passes parallèles à cinq axes).

Chaque remontée de sortie sous un outil couché est validée par un calcul exact de la distance au volume balayé par l'outil. Un retrait en avance rapide qui ne peut pas monter tout droit s'écarte d'abord suivant la normale au contact.

## Swarf avancé

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vue de passes successives, grossières puis fines, le long d'un flanc réglé.](../../../operation-paths.svg#AdvancedSwarf)

**Usage :** un Swarf exécuté du grossier au fin. Chaque passe d'ébauche multiplie par quatre la hauteur de crête (Cusp height) admise et double l'espacement ; la dernière passe coupe à la valeur de Cusp height indiquée. Choisissez-le plutôt que Swarf lorsqu'une seule passe enlèverait trop de matière d'un coup.

Mêmes réglages que Swarf, plus **Pass count** dans l'onglet Passes : 2 sur une nouvelle opération, de 1 à 4 (le panneau bride la valeur à ces limites). Mêmes refus que Swarf.

## Contournage rotatif

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vue de passes en anneaux autour de l'axe de rotation ajusté.](../../../operation-paths.svg#RotaryContour)

**Usage :** la finition d'une pièce à usiner tournée, en anneaux autour de son axe, l'orientation de l'outil étant définie par rapport à la direction radiale. L'axe suit le champ **Rotation axis** de l'opération, sinon la machine montée, sinon un ajustement au modèle. Choisissez-le pour une pièce dressée sur son axe ; une barre couchée relève de l'opération Passes parallèles rotatives. Les icônes de la barre d'outils pour Contournage rotatif et Passes parallèles rotatives montrent cette différence : un axe de pièce Z vertical et un axe de pièce X horizontal.

**Sélections :** aucune.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z haut / Z bas | reportés sur des positions le long de l'axe ajusté : Top là où le parcours commence, Bottom là où il se termine |
| Hauteurs | Rayon de dégagement | désactivé ; lorsqu'il est activé, ce rayon de dégagement fixe les déplacements rapides et les liens, et Clearance Z conserve une note. Gardez Clearance Z au-dessus de la pièce à usiner : une valeur située en dessous peut modifier le programme. Top Z et Bottom Z restent : ce sont des positions le long de l'axe |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90, par rapport à la direction radiale |
| Passes | Hauteur de crête | 0.05 : les positions descendent selon la loi des crêtes |
| Approche du contour / Sortie du contour | Lead in/out / Lead arc radius (approche et sortie du contour) | Aucune : une plongée radiale à l'entrée et un dégagement radial vers le haut à la sortie (Tangential initialise un rayon de 2 mm) |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

**Lead in / Lead out (approche du contour / sortie du contour).** Avec **Lead in/out** réglé sur **Tangential**, chaque passe (chaque anneau avec Rotary Contour) dans laquelle entre une plongée radiale rejoint la pièce le long d'un demi-cercle de **Lead arc radius**, tangent à la passe à son début. Chaque passe que quitte un dégagement radial sort le long du demi-cercle symétrique. Le cercle se trouve dans le plan de la passe et du radial, de sorte que la plongée s'arrête à deux rayons de la pièce. L'outil garde la même orientation pendant toute l'approche, l'axe rotatif ne tourne donc pas. Chaque approche ou sortie est vérifiée par rapport à la pièce avec le même contrôle de dégagement de la bille que les passes, et elle doit rester sous le rayon de retrait. Avec **Stock to leave** sur Rotary Parallel, le contrôle lit la bille, la queue et le porte-outil agrandis de cette valeur, de sorte qu'une approche conserve aussi la surépaisseur. Avec des éléments **Do not touch** sur Rotary Parallel, chaque approche doit aussi respecter leur dégagement. Avec un outil sans coupe au centre, une approche qui plongerait dans le brut n'est pas écrite. Une approche ou une sortie qui échoue à un contrôle est omise : cette passe garde sa plongée ou son dégagement, et une note nomme la passe et la raison. Les notes comptent aussi les approches écrites. Un lien qui n'est pas radial ne reçoit pas d'approche, par exemple les liens axiaux d'une pièce debout sans hauteurs radiales. Un rayon qui n'est pas un nombre supérieur à 0 est refusé avec un message qui le nomme. Sur Rotary Parallel, une approche Tangential est aussi refusée, avec un message qui la nomme, avec une fraise en bout plate ou une fraise torique ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (une approche de passe n'est pas encore prouvée pour une fraise plate ou torique : réglez-la sur none)), ainsi qu'avec **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (l'arc d'une approche tangentielle est prouvé par rapport à la pièce, et non par rapport au brut laissé par les niveaux de la profondeur de passe : désactivez l'approche tangentielle, ou laissez la profondeur de passe vide)) : désactivez l'approche pour les niveaux de dégrossissage ou laissez la profondeur de passe vide. **None** donne le programme sans approches, inchangé.

**Axe de rotation retenu.** Dans l'onglet **Passes**, les opérations Contournage rotatif, Passes parallèles rotatives, Décalage rotatif, Flux rotatif et Guidé rotatif affichent **Resolved rotation axis** avec sa source (**Stated by operation**, **Stated by machine** ou **Fitted from model**), l'**Axis point (setup frame)** et l'**Axis direction**. Ces lignes lisent le brouillon en cours et utilisent le même calcul de résolution que la génération. Elles affichent **Unavailable** lorsque ce calcul ne peut pas fournir de droite.

**Refus fréquents :** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (les normales du modèle n'ont aucun axe de rotation commun : une pièce à usiner tournée relève des opérations rotatives ; faites la finition d'une forme libre avec les opérations à cinq axes) ; "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (tous les axes s'ajustent aussi bien à ce modèle, qui se courbe de la même façon tout autour : les zones bombées relèvent du contournage ou des passes parallèles à cinq axes) ; "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (l'axe de la pièce est à plat sur la table : la finition d'une barre couchée se fait avec des passes le long de celle-ci, avec les passes parallèles rotatives).

**Une pièce qui n'est pas une forme de révolution.** Sur un axe rotatif indiqué (l'axe propre à l'opération ou celui de la machine), le Contournage rotatif fait la finition d'une pièce ovale, lobée ou à méplats avec des anneaux. À chaque position axiale, la boule fait une fois le tour de la pièce, abaissée sur elle suivant la direction radiale, et le contrôle par balayage de la boule valide chaque mouvement. Un anneau s'arrête là où la boule en position radiale ne peut pas réaliser la finition : une face à l'équateur de la boule, une partie de la pièce plus mince que la boule, ou la queue ou le porte-outil indiqués à moins de 0.5 mm de la pièce. Une note nomme chaque type d'arrêt, avec ses positions axiales et le brut qui y reste. La vérification ne signale pas une passe manquante ; faites donc la finition de ce brut avec une autre opération. Sur une telle pièce, l'angle d'attaque, l'inclinaison latérale, une plage radiale, les faces sélectionnées et les éléments Do not touch sont refusés, et le message les nomme. Chaque anneau fermé fait faire à l'axe A un tour complet, toujours dans le même sens ; l'angle A s'accumule donc, anneau après anneau, et l'opération suivante le déroule. Cela coûte du temps de cycle : à une vitesse de l'axe A de 360 degrés par minute, chaque anneau prend au moins une minute. La note du programme indique le nombre de tours.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cylindres de hauteur des opérations rotatives

Une hauteur qui est un rayon autour de l'axe de rotation apparaît dans la vue 3D sous la forme d'un cylindre transparent autour de cet axe. Il a la couleur de sa hauteur (dégagement, retrait, haut, bas), un cercle à chaque extrémité, des lignes sur sa longueur, un remplissage léger et une étiquette de nom. Il commence un peu avant le brut et s'arrête un peu après. Sans brut, il couvre toute la longueur du modèle.

- Pour Contournage rotatif, Passes parallèles rotatives et Décalage rotatif, le cylindre se trouve là où va la **pointe de l'outil**. Une hauteur sans rayon est une cote Z, et elle apparaît comme un plan. Tant que **Clearance radius** est activé, les mouvements rapides utilisent ce rayon de dégagement et non le Clearance Z situé au-dessus sur la page.
- Pour Passes parallèles rotatives avec **Stock to leave**, les mouvements rapides et les liens se placent plus à l'extérieur que le cylindre, de la valeur de la surépaisseur. Par exemple, avec une surépaisseur à laisser de 0.5 mm, un cylindre de dégagement à 16.2 mm a ses mouvements rapides à 16.7 mm.
- Pour Flux rotatif et Guidé rotatif, le cylindre se trouve là où va le **centre de la boule**. L'étiquette de nom et la légende des hauteurs indiquent "(ball center)" (centre de la boule).
- Les liens sautent à la hauteur du plus petit des deux rayons pour Contournage rotatif et Passes parallèles rotatives. Si vous y réglez la hauteur de retrait (Retract) au-dessus de la hauteur de dégagement (Clearance), son cylindre s'affiche au rayon de dégagement.
- Le cylindre suit une valeur pendant que vous la modifiez. La légende des hauteurs donne la valeur avec un "R".
- Un clic traverse le cylindre jusqu'à la pièce. Le cylindre ne modifie aucune trajectoire d'outil.
- Si la vue n'affiche aucun cylindre, l'axe ou le rayon ne peut pas être lu. Par exemple, "Stock OD" (diamètre extérieur du brut) exige un brut.

<a id="rotary-parallel"></a>

## Passes parallèles rotatives

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vue de passes le long d'une barre à des positions de rotation successives.](../../../operation-paths.svg#RotaryParallel)

**Usage :** la finition d'une barre tournée avec des passes le long de son axe ajusté, espacées angulairement tout autour de la barre. Choisissez-la pour une barre couchée sur la table.

Mêmes réglages que Rotary Contour (y compris la remarque sur **Clearance radius** dans l'onglet Heights), plus **Stepover** (Auto : selon la loi de hauteur de crête, autour de la rotation ; une valeur indiquée est l'espacement autour de la rotation). Ses hauteurs sont lues comme des rayons autour de l'axe de la barre. La vue 3D montre un rayon défini sous la forme d'un cylindre transparent (voir [Cylindres de hauteur](#height-cylinders-of-the-rotary-kinds)).

**L'outil.** Une fraise à bout hémisphérique, une fraise en bout plate ou une fraise torique. Les deux dernières suivent les passes de la fraise hémisphérique, chaque point étant déplacé vers l'extérieur jusqu'à ce que la fraise réelle repose sur la pièce.

> Un programme avec une fraise en bout plate ou un outil torique **ne peut pas encore être post-traité**. Le contrôle détecte une surcoupe par la fraise réelle, mais il ne mesure pas la matière que la fraise laisse ; le post-traitement est donc refusé. Utilisez un outil à bout hémisphérique pour une pièce que vous voulez couper.

Avec ces deux outils, l'opération refuse les cas suivants, en nommant le cas en cause :

- une pièce qui n'est pas ronde ;
- une surépaisseur de matière ;
- des éléments **Do not touch** ;
- un angle d'avance ou de retard ;
- des faces sélectionnées ;
- une hauteur supérieure ou inférieure radiale ;
- un brut qui se prolonge au-delà d'une extrémité du modèle ;
- un outil qui ne coupe pas en son centre, dans les cas où il aurait besoin d'une entrée en rampe.

**Stock to leave** dans l'onglet Passes (mm, 0 par défaut) laisse une surépaisseur radiale sur la pièce, comme sur Rotary Flow (voir [Surépaisseur de matière](#stock-to-leave-on-the-rotary-ball-kinds) à cet endroit).

<a id="stepdown-on-rotary-parallel"></a>

### Profondeur de passe sur Rotary Parallel

**Stepdown (radial)** dans l'onglet Passes (mm, vide par défaut) fait l'ébauche de la barre par niveaux avec les mêmes passes que celles de sa finition, comme sur Rotary Flow (voir [Profondeur de passe sur Rotary Flow](#stepdown-on-rotary-flow) pour les niveaux, les passes à vide sautées, les cylindres de lien et **Max passes**). Les différences :

- Les passes sont calculées une seule fois, avec la valeur **Stock to leave** de l'opération. Chaque niveau maintient ces passes à l'extérieur de son propre cylindre autour de l'axe de rotation ; chaque niveau est donc le balayage de finition, relevé là où la pièce se trouve à l'intérieur du cylindre.
- Pour sauter les passes à vide, le brut est lu comme le cylindre qui entoure le brut du réglage, et non position par position. Au-dessus d'une barre étagée, les passes à vide parcourues en avance travail sont donc plus nombreuses que sur Rotary Flow, jamais moins. Avec un angle d'avance ou de retard, les mouvements que le niveau supérieur a déjà coupés sont de nouveau parcourus en avance travail.
- Chaque niveau entre le long du rayon dans chaque tronçon qu'il coupe. Une profondeur de passe exige donc une fraise à bout hémisphérique avec coupe au centre : un outil qui doit entrer en rampe est refusé, et le message le nomme.
- L'échelle des niveaux lit son haut sur le brut du réglage et son bas sur la pièce. Une valeur radiale **Top** ou **Bottom** indiquée dans l'onglet Heights est refusée, et le message la nomme ; la bande Z (Top et Bottom de Part Z) continue de délimiter les passes le long de la barre. Les faces sélectionnées limitent la coupe de chaque niveau à la sélection.
- Les éléments **Do not touch** ne sont évités que par la passe unique. Une profondeur de passe avec un élément quelconque est refusée, et le message le nomme : effacez les éléments, ou laissez la profondeur de passe vide. Une pièce qui n'est pas une forme de révolution (les passes enroulées) n'accepte pas non plus de profondeur de passe.
- Chaque niveau est vérifié par rapport à la pièce avec la fraise à bout hémisphérique prévue. À côté d'une paroi orientée en travers du rayon (le flanc d'une rainure de clavette), un niveau qui devrait reculer jusque dans la paroi est refusé, avec un message qui le nomme, et n'est jamais coupé.
- Un champ vide donne le même programme qu'auparavant, et le fichier de projet n'écrit pas les clés. Via MCP, définissez `stepdown` et `max_passes` dans les `params` de `add_operation` ou de `edit_operation`. Une profondeur de passe qui n'est pas supérieure à 0, un Max passes inférieur à 1, ou un Max passes sans profondeur de passe est refusé quand vous l'appliquez ou quand vous ouvrez le fichier.

**Refus courants :** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (la pièce est debout sur son axe : les passes le long d'une barre debout sont ses anneaux, utilisez Rotary Contour) ; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel lit cette hauteur comme un rayon autour de l'axe de la barre : la valeur ne dégage pas le rayon de la pièce, augmentez-la) ; "Rotary Parallel: a stepdown needs the setup's stock ..." (une profondeur de passe exige le brut du réglage) ; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (une profondeur de passe lit son haut sur le rayon du brut et son bas sur la pièce) ; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (une profondeur de passe entre dans chaque tronçon le long du rayon et exige une fraise hémisphérique avec coupe au centre) ; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (il faut N niveaux, mais le maximum de passes est M : augmentez ce maximum ou la profondeur de passe) ; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (une profondeur de passe ne tient pas compte des éléments Do not touch : effacez-les sur cette opération, ou laissez la profondeur de passe vide) ; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (une profondeur de passe coupe des niveaux radiaux d'une pièce qui tourne autour de son axe, et cette pièce n'est pas une forme de révolution) ; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limite les niveaux de la profondeur de passe : définissez stepdown, ou effacez max_passes) ; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (les mouvements d'une approche de passe sont ajoutés après la pose et prouvés pour une bille ; pas encore pour une fraise plate ou torique : réglez l'approche sur none) (de même avec "a bull-nose tool") ; "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (l'arc d'une approche tangentielle est prouvé par rapport à la pièce, et non par rapport au brut laissé par les niveaux : désactivez l'approche tangentielle, ou laissez la profondeur de passe vide).

**Do not touch** sous **Geometry > Boundary** protège des faces du modèle ou des chaînes d'arêtes, comme sur 3D Finish (voir [Rotary Guided](#rotary-guided) pour la façon dont les passes s'arrêtent contre elles).

## Rotary Offset

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vue de passes de dégrossissage qui s'enroulent autour d'une pièce à usiner tournée.](../../../operation-paths.svg#RotaryOffset)

**Usage :** le dégrossissage d'une barre tournée par enroulement : chaque niveau enlève de la peau une épaisseur radiale égale à une prise de passe, avec les passes réparties autour de la barre. Choisissez-la pour faire l'ébauche avant Rotary Contour ou Rotary Parallel.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z haut / Z bas | positions le long de l'axe ajusté ; l'échelle des niveaux ne fait l'ébauche qu'entre elles |
| Hauteurs | Rayon de dégagement | désactivé ; tant qu'il est activé, la ligne Clearance Z est masquée : Rotary Offset ne lit pas Clearance Z, et sa valeur revient quand le rayon est désactivé. Top Z reste : c'est une position le long de l'axe |
| Hauteurs | Profondeur de passe (radiale) | 5 |
| Passes | Prise de passe latérale | 3, en longueur d'arc développée autour de la barre |
| Passes | Surépaisseur de matière | 0 |
| Passes | Stratégie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Tolérance | 0.05 (le budget de vérification) |
| Approche du contour / Sortie du contour | Entrée | Plongée, en descente radiale (aussi Rampe, Hélice, Arc) |
| Approche du contour / Sortie du contour | Fin de niveau | Relevage droit (aussi Arc) |

**Entrée et fin de niveau.** Quand **Entry** est réglé sur **Plunge**, chaque niveau commence par une plongée radiale dans le brut. **Ramp** et **Helix** descendent dans chaque niveau le long de la coupe ou autour d'un alésage. L'angle de rampe et l'angle d'hélice sont des angles réels à la pointe de l'outil, au rayon de chaque niveau, et non sur la surface déroulée ; aucune portion d'une entrée n'est donc plus raide que l'angle que vous définissez (au centre de la bille, plus à l'extérieur, la pente est plus faible). Une hélice définie par son pas conserve cette descente par tour. Une rampe sans angle propre fait des zigzags selon l'angle de rampe de niveau à niveau. Quand **Entry** est réglé sur **Plunge**, rien n'est converti : un lien entre niveaux Keep down qui descend en rampe le long d'un anneau conserve son angle de rampe de niveau à niveau tel qu'il est mesuré sur la surface déroulée. Quand **Level end** est réglé sur **Arc**, chaque niveau se termine par un quart d'arc qui monte le long de sa dernière coupe, au lieu d'un relevage droit. Son rayon est le rayon d'arc, ou le diamètre de l'outil si aucun rayon d'arc n'est défini.

Chaque entrée et chaque sortie du contour doivent tenir dans la zone que le niveau a dégagée, sous le rayon de dégagement, et rester à l'écart de la pièce dans le programme avec ses poses d'outil. Là où l'une d'elles ne tient pas, ce niveau conserve la plongée ou le relevage droit. La ligne d'état nomme le niveau par son rayon et donne la raison, par exemple "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (la place pour l'arc de sortie du contour est bloquée : relevage droit à la place). Si une entrée ou une sortie du contour passe trop près de la pièce dans le programme avec ses poses d'outil (la bille, ou l'outil au-dessus d'elle selon sa pose, penché par une éventuelle inclinaison d'avance ou latérale : ses goujures, sa queue et son porte-outil à leurs propres diamètres, ou le col dessiné et le corps de porte-outil modélisé de l'outil là où il en a), tous les niveaux utilisent la plongée et le relevage droit, et la ligne d'état indique pourquoi. Ce programme est vérifié de la même façon ; s'il échoue lui aussi, l'opération est refusée avec les deux raisons. **Level end: Arc** est disponible uniquement sur Rotary Offset. Via MCP, c'est le paramètre d'opération `links.approach.level_exit_arc` (`true` pour l'arc). Le fichier de projet n'écrit cette clé que lorsque l'arc est activé.

Quand **Strategy** est réglé sur **Zigzag**, chaque niveau fait la finition de ses parois avec un anneau de fermeture. Cela supprime les crêtes entre les extrémités des rangées sur les méplats et les autres parois perpendiculaires aux rangées. Un anneau qui fait le tour complet saute les arêtes en double de la couture, de sorte qu'il ne coupe pas deux fois la même ligne de couture. Une limite qui ne s'enroule pas à travers la couture se ferme normalement. Examinez la trajectoire générée ; cela ne change rien aux refus de couture d'Adaptive indiqués ci-dessous.

L'enroulement ouvre la pièce le long d'une couture. Lorsqu'aucun angle de couture ne passe à l'écart des fonctions de la pièce, par exemple sur un tambour étagé issu d'un fichier STEP avec une poche enroulée dans sa peau, l'enroulement coupe sa couture tout droit à travers une bande lisse de la peau extérieure ou une face d'extrémité, au milieu de la plus large de ces bandes, à l'écart de toute fonction. La pièce n'est refusée que lorsqu'une fonction fait tout le tour, de sorte que chaque angle la rencontre.

**Refus courants :** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (l'enroulement sur table rotative exige un solide fermé, mais le maillage est ouvert : des arêtes ne bordent qu'une seule facette, donc la peau est trouée) ; "at every angle the seam could take (a feature all the way round), ..." (à tous les angles que la couture pourrait prendre, à cause d'une fonction qui fait tout le tour) ; "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (une fonction non tournée, telle qu'un méplat, une rainure de clavette ou un perçage transversal, traverse la couture de l'enroulement) ; "the wrapped work has no radial extent to rough" (la pièce enroulée n'a aucune étendue radiale pour l'ébauche) ; "the height window leaves no station of the work to rough" (la fenêtre de hauteur ne laisse aucune position de la pièce pour l'ébauche).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vue de passes de flux qui font la transition entre deux arêtes hélicoïdales sélectionnées sur un rotor tourné.](../../../operation-paths.svg#RotaryFlow)

**Usage :** la finition d'une bande hélicoïdale sur une pièce tournée, telle que le flanc d'un rotor à vis ou une gorge en spirale, sur une table rotative 4 axes continue. Les passes font la transition d'une arête guide sélectionnée à la suivante, de sorte que chaque passe suit l'hélice. Choisissez-la quand des anneaux (Rotary Contour) ou des passes droites (Rotary Parallel) croisent la bande sous un mauvais angle.

**Sélections :** une ou plusieurs chaînes d'arêtes dans l'onglet Geometry : les arêtes de la bande. Il n'y a ni Top Z ni Bottom Z : les chaînes sélectionnées délimitent la bande. Les chaînes sélectionnées sont lues comme un seul ensemble ordonné :

- Deux chaînes usinent une bande entre elles.
- Trois chaînes ou plus usinent une bande pour chaque paire adjacente. Une chaîne limite partagée n'est coupée qu'une fois, pas deux.
- Une seule chaîne hélicoïdale usine le tour complet : son deuxième bord est la spire suivante de la même chaîne.
- Une chaîne orientée en sens inverse de l'autre chaîne de sa paire est parcourue à l'envers, et les notes le signalent. Vous n'avez pas à inverser une sélection.

Rotary Flow refuse un jeu de guides dans lequel deux chaînes guides quelconques se touchent ou se croisent, et pas seulement des chaînes adjacentes. Le refus nomme les deux guides et le point de croisement.

**Axe de rotation.** L'axe est déclaré, et pas seulement ajusté : l'axe propre à l'opération, sinon l'axe de la table rotative de la machine, par l'intermédiaire du décalage d'origine. Sans l'un ni l'autre, l'axe est ajusté au modèle comme pour Rotary Contour.

Un axe déclaré n'exige pas une forme de révolution. Un cylindre à coupe d'onglet (une extrémité d'équerre, l'autre coupée en biais), un rotor à vis, une pièce ovale ou à lobes et une pièce à méplat en D prennent la droite déclarée, qu'il s'agisse de l'axe propre à l'opération ou de la droite de la table rotative de la machine. Le test lit la droite déclarée elle-même et jamais un nouvel ajustement. Quand un ajustement fiable de la pièce se trouve sur la même droite, la droite déclarée est acceptée. Quand un ajustement fiable se trouve sur une autre droite, l'opération est refusée avec un message qui nomme l'axe ajusté propre à la pièce et vous demande d'aligner la pièce, et la droite déclarée n'est jamais remplacée sans avertissement. Une pièce sans révolution fiable (une forme libre) prend la première droite déclarée. Sur une pièce qui est une révolution avec quelques fonctions en bout, telles que le plan d'extrémité incliné, le filtre tolère la minorité de faces qui ne concordent pas. Les creux d'une pièce à lobes sont à la portée de la bille, et le contrôle de la bille balayée vérifie toujours chaque mouvement émis par rapport à chaque facette. Les autres types pour table rotative refusent toujours une pièce qui n'est pas une forme de révolution.

**Écartez la coupe de la pointe de l'outil.** À sa pointe, une fraise à bout hémisphérique tourne avec une vitesse de coupe presque nulle, elle frotte donc au lieu de couper. Cette ligne de l'onglet Passes écarte la coupe de la ligne centrale de l'outil, par l'une de deux méthodes qui remplissent la même fonction. Choisissez-en une dans sa liste déroulante ; seules les lignes de cette méthode s'affichent en dessous, avec une ligne qui indique ce qu'elle fait sur la machine :

- **Off** (par défaut) : l'outil se tient au-dessus de l'axe et coupe sur sa ligne centrale.
- **Tilt the tool** (incliner l'outil) : les lignes **Tool lead angle**, **Side tilt angle** et **Max tilt**. L'outil s'écarte du radial selon les angles ; **Max tilt** est le cône que cette inclinaison peut ouvrir, et il ne limite rien d'autre. Sur une machine à deux axes rotatifs, les deux se déplacent pour maintenir l'inclinaison. Sur une machine à un seul axe rotatif (une table 4 axes), l'angle d'attaque fait pivoter l'outil autour de cet axe rotatif, en l'inclinant du côté vers lequel chaque passe tourne autour de l'axe ; une passe qui court le long de l'axe, ou qui tourne dans les deux sens (un guide en courbe en S), est refusée à la génération avec un message qui la nomme, de même qu'une inclinaison latérale, qui incline l'outil vers l'axe rotatif. Sur une machine de tournage-fraisage dont le seul axe rotatif est le C de la broche, la valeur C inscrite sur les mouvements maintient l'outil motorisé sur sa position radiale, de sorte que toute inclinaison est refusée à la génération avec un message qui la nomme. L'outil prend l'orientation inclinée de la passe dans le vide, au-dessus de la pièce, puis plonge plus bas, vers la pièce, avec cette orientation.
- **Shift the tool** (décaler l'outil) : la ligne **Lateral shift**. L'outil reste vertical, sur le radial, et la bille se tient à cette distance à côté de l'axe, de sorte que c'est son côté qui coupe et non sa pointe : une valeur positive correspond à l'avant (-Y machine, sur un axe A autour de +X), une valeur négative à l'arrière. Les hauteurs ne désignent toujours que la distance radiale. Un décalage exige un axe déclaré (celui de l'opération ou l'axe rotatif de la machine) ; avec un axe ajusté, il est refusé, car un axe ajusté n'a ni avant ni arrière. Un décalage trop grand pour que la pièce reste à la portée de la bille est refusé, avec un message qui le nomme.

Changer de méthode dans la liste déroulante ne change aucune valeur : l'ancienne méthode reste dans le programme tant que vous n'avez pas défini une valeur de la nouvelle, puis elle est mise de côté. **Off** met les deux méthodes à 0 ; tant que la page reste sur l'opération, choisir de nouveau une méthode rétablit ses valeurs. Un projet qui déclare à la fois une inclinaison et un décalage (enregistré avant qu'ils ne s'excluent mutuellement, ou défini via MCP) affiche le choix comme devant être corrigé, avec les lignes des deux méthodes ouvertes, et la génération le refuse : "Rotary Flow: lead/side tilt and shift both set; pick one" (inclinaison et décalage tous deux définis : choisissez-en un). Mettez l'un des deux à 0, ou choisissez la méthode à conserver.

**L'outil.** Une fraise à bout hémisphérique, une fraise en bout plate ou une fraise torique. Les deux dernières suivent les passes d'écoulement de la bille : chaque point est décalé le long de l'axe de l'outil jusqu'à ce que la fraise réelle repose sur la pièce. Sur une face plane, l'outil se tient d'équerre par rapport au plat, comme le fait l'orientation de la bille, et le traverse en un seul mouvement.

> Un programme avec une fraise en bout plate ou un outil torique **ne peut pas encore être post-traité**. Le contrôle détecte une surcoupe par la fraise réelle, mais il ne mesure pas la matière que la fraise laisse ; le post-traitement est donc refusé. Utilisez un outil à bout hémisphérique pour une pièce que vous voulez couper.

Avec ces deux outils, l'opération refuse les cas suivants, en nommant le cas en cause :

- une surépaisseur de matière ;
- une profondeur de passe ;
- une approche de passe : "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (les mouvements d'une approche de passe sont planifiés et prouvés pour une bille ; pas encore pour une fraise plate ou torique : réglez l'approche sur none) ;
- un angle d'avance ou de retard ;
- un décalage latéral ;
- les styles de lien **Spiral** et **Spiral lap** (utilisez **Lift**).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Rayon de dégagement | 25 au-dessus du sommet du brut, lu comme un rayon au centre de la bille autour de l'axe ; il s'affiche sous forme de [cylindre](#height-cylinders-of-the-rotary-kinds) |
| Hauteurs | Rayon de retrait | désactivé : liens au rayon de dégagement |
| Passes | Axe de rotation | suit la machine |
| Passes | Écartez la coupe de la pointe de l'outil | Off : la bille se tient au-dessus de l'axe |
| Passes | Surépaisseur de matière | 0 : la bille suit la pièce |
| Passes | Profondeur de passe (radiale) | Une passe : toute la profondeur en un seul niveau (voir [Profondeur de passe sur Rotary Flow](#stepdown-on-rotary-flow)) |
| Passes | Nombre max. de passes | Aucun plafond ; affiché dès qu'une profondeur de passe est définie |
| Passes | Prise de passe latérale | Auto : selon la loi des crêtes ; une valeur déclarée est l'espacement au rayon le plus extérieur de la bande |
| Passes | Style de lien | Lift |
| Passes | Lead / side tilt / max tilt (Tilt, inclinaison avec angle d'attaque) | 0 / 0 / 90 |
| Passes | Lateral shift (Shift, décalage) | 0 |
| Passes | Hauteur de crête | 0.05 : le budget de crête entre les passes |
| Approche du contour / Sortie du contour | Entrée et sortie tangentielles | désactivé : la plongée radiale sur chaque passe et le relevage radial pour la quitter ; activé, un rayon en mm (2 à l'activation) |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Surépaisseur de matière sur les types à bille pour table rotative

**Stock to leave**, dans l'onglet Passes (mm, 0 par défaut), laisse de la matière sur la pièce pour une passe ultérieure. Le réglage est le même sur Rotary Flow, Rotary Guided et Rotary Parallel. Le centre de la bille se tient plus loin de la pièce, de cette même valeur, le long de la normale à la surface : l'opération planifie sur la pièce une bille de rayon `r + stock to leave`. Les arrêts des passes aux extrémités raides, les arrêts des passes aux extrémités minces et les protections de la bille balayée sont calculés pour cette bille plus grande, de sorte que chaque mouvement conserve la surépaisseur. Le programme CN indique toujours la pointe de la bille réelle.

- Utilisez-la pour faire l'ébauche ou la semi-finition avec une grande bille, puis faites la finition avec le même type et une bille plus petite à 0.
- Verify évalue le programme par rapport à la pièce agrandie de la surépaisseur. La surépaisseur n'est pas signalée comme matière restante. Une bille qui pénètre dans la surépaisseur provoque une surcoupe. La crête entre les passes est mesurée pour la bille réelle sur la surface agrandie : la crête est donc celle que laisse la bille réelle.
- La limite de la prise de passe latérale est celle de la bille réelle. Une prise de passe latérale trop grande pour la bille réelle à 0 est aussi refusée avec une surépaisseur.
- 0 donne le même programme qu'auparavant, et le fichier de projet n'écrit pas la clé.
- Une valeur négative est refusée quand vous l'appliquez ou quand vous ouvrez le fichier. Une valeur si grande que la bille agrandie n'a pas de taille finie est refusée à la génération.
- Les Notes indiquent la surépaisseur.
- Les rayons de dégagement et de retrait sont des rayons au centre de la bille, ils ne changent donc pas. Sur Rotary Parallel, ce sont des rayons à la pointe : les mouvements rapides et les liens se tiennent alors plus loin, de la valeur de la surépaisseur.
- Sur Rotary Parallel, une bande radiale déclarée contient la coupe : les passes restent entre le Top R et le Bottom R déclarés, avec la surépaisseur. Si une passe ne peut pas rester dans la bande, l'opération est refusée et le mouvement est nommé. Sur Rotary Guided, la bande est exprimée en rayons au centre de la bille, la surépaisseur ne la change donc pas.
- L'opération suivante est évaluée par rapport au brut déclaré, et non au brut laissé par la passe avec surépaisseur. C'est sans danger, mais l'opération suivante peut signaler un lien ou un porte-outil dans du brut qui est déjà enlevé.

<a id="stepdown-on-rotary-flow"></a>

### Profondeur de passe sur Rotary Flow

**Stepdown (radial)**, dans l'onglet Passes (mm, vide par défaut), réalise l'ébauche de la bande par niveaux, avec le même motif de flux que celui qui en assure la finition. Chaque niveau est le motif de finition, maintenu à l'extérieur d'un cylindre autour de l'axe de rotation :

- Le cylindre du premier niveau se trouve à une profondeur de passe à l'intérieur du rayon extérieur du brut du réglage. Chaque niveau suivant se tient une profondeur de passe plus à l'intérieur. Le dernier niveau est le motif de finition lui-même, à la valeur **Stock to leave** propre à l'opération (ou sur la pièce quand elle vaut 0).
- Là où la pièce se trouve à l'intérieur du cylindre d'un niveau, ce niveau suit le cylindre. Là où la pièce dépasse de ce cylindre, le niveau suit la pièce. Ainsi, à chaque station, aucun niveau ne coupe plus d'une profondeur de passe sous le niveau supérieur, mesurée radialement. Cela vaut aussi bien dans une gorge trop étroite pour les niveaux supérieurs que sur le diamètre dégagé.
- Chaque niveau est contrôlé par rapport à la pièce augmentée de la surépaisseur de matière, selon la même règle que Stock to leave. Verify enlève le brut mouvement par mouvement ; la queue et le porte-outil de chaque niveau sont donc contrôlés par rapport au brut laissé par les niveaux précédents.
- **Les passes à vide sont sautées.** Un mouvement pendant lequel l'outil entier reste hors du brut n'est pas exécuté en avance travail. Un mouvement qu'un niveau supérieur a déjà coupé n'est pas non plus exécuté de nouveau en avance travail. Avec le style de lien **Lift**, la passe est coupée en tronçons qui enlèvent de la matière. Entre deux tronçons, l'outil effectue un retrait jusqu'au cylindre de lien, s'indexe et effectue une plongée, comme entre deux passes. Un niveau qui ne coupe rien est écarté.
  - Le brut est lu autour de l'axe, position par position : une barre étagée, ou une barre dans laquelle une ébauche précédente a laissé une rainure ou un méplat, est lue telle qu'elle est, et non comme le cylindre qui l'entoure. Chaque facette du maillage du brut compte à son sommet le plus extérieur, car le maillage d'une barre ronde est un polygone de cordes et la barre réelle se trouve au niveau des sommets. Ainsi, les méplats d'un flan parallélépipédique ou hexagonal comptent au niveau de leurs angles sur toute leur propre largeur.
  - Le test lit l'outil entier le long du mouvement : la boule, les goujures, la queue et le porte-outil (tels que la bibliothèque d'outils les indique ; rien au-dessus du porte-outil). Avec un angle d'attaque ou une inclinaison latérale, l'outil s'écarte de la direction radiale, et un mouvement au-dessus d'un gradin bas peut encore faire entrer les goujures ou la queue dans un gradin haut voisin. Un tel mouvement est exécuté en coupe.
  - Sans angle d'attaque ni inclinaison latérale, un mouvement est considéré comme celui du niveau supérieur lorsque ses deux centres de boule (au début et à la fin du mouvement) se trouvent hors du cylindre de ce niveau supérieur. Avec un angle d'attaque ou une inclinaison latérale, l'orientation de l'outil dépend du déplacement ; un mouvement n'est donc considéré comme celui du niveau supérieur que si un niveau supérieur a effectué exactement le même mouvement : les mêmes pointes et les mêmes orientations de l'outil.
  - Le maillage du brut doit être fermé. S'il ne l'est pas, la profondeur de passe lit le cylindre qui l'entoure, et les Notes le signalent.
  - La matière enlevée par les opérations de fraisage précédentes du même réglage compte aussi comme passe à vide : une ébauche indexée (3+2), une ébauche sur table rotative ou une ébauche 3 axes, avec une fraise en bout monobloc, une fraise torique ou une fraise à bout hémisphérique. Les Notes indiquent combien d'opérations ont été lues. Seul compte ce que ces outils coupent à coup sûr, quelques centièmes de millimètre à l'intérieur de leurs trajectoires. En cas de doute, le mouvement est exécuté en coupe.
  - Un outil est lu d'après ses valeurs (diamètre, rayon d'angle, longueur taillée), et non d'après une forme de fraise dessinée.
  - Les cycles fixes de perçage, le tournage, les outils à plaquettes indexables, les opérations désactivées, les éléments d'un dossier de motif et les trajectoires avec compensation du rayon de l'outil dans la commande ne sont pas lus. Une opération qui n'est pas encore générée n'est pas lue non plus. Une profondeur de passe placée dans un dossier de motif ne lit aucune opération précédente.
  - Rien n'est lu lorsque le programme laisse la commande lisser ou raccorder la trajectoire : **Smoothing** activé dans les options de post-processeur du réglage actif ou du réglage qui contient la profondeur de passe (quel que soit le type de l'opération précédente) ; Fanuc avec la fonction AI contour control ; LinuxCNC avec le mode de trajectoire G64 P (son mode par défaut) ; Tormach PathPilot, Mach3, Mach4 et TinyG, dont les en-têtes écrivent toujours G64 ; un fichier script de post-processeur, ou un post-processeur non cité ici, ou une copie modifiée d'un post-processeur fourni. Pour que la profondeur de passe lise les coupes précédentes, utilisez LinuxCNC avec le mode de trajectoire G61, ou un post-processeur qui n'écrit aucun mot de raccordement.
  - Un post-processeur ou des options de post-processeur choisis seulement au moment du post-traitement (le `cam.post` d'un script, ou `--cps` et `--post-option` sur la ligne de commande) sont vérifiés à ce moment-là. S'ils raccordent la trajectoire et que la profondeur de passe a lu des coupes précédentes, le post-traitement est refusé et le message nomme la profondeur de passe. Sélectionnez ce post-processeur et ces options pour le réglage, puis générez de nouveau la profondeur de passe : elle coupe alors cette passe à vide.
  - Rien de ce qui a été coupé avant un palpeur qui définit un décalage d'origine n'est lu : le palpeur déplace le repère. Un palpeur désactivé n'est pas post-traité et ne déplace rien.
  - Les corrections de longueur d'outil et d'usure, ainsi que le lissage que la commande applique selon ses propres paramètres, sont considérés comme réglés par l'opérateur, comme pour toute autre opération. Sur une commande qui lisse par défaut (par exemple une Haas avec G187 activé par défaut, ou une Fanuc dont la fonction AI contour control est activée par un paramètre), désactivez ce lissage, ou n'utilisez pas de profondeur de passe à la suite d'opérations précédentes.
  - Les passes à vide situées plus profondément que la portée des goujures de la boule ne sont pas sautées.
  - Lorsqu'une opération précédente change, est déplacée dans le programme ou est désactivée, ou lorsque le post-processeur, ses options ou **Smoothing** changent, la profondeur de passe devient obsolète : générez-la de nouveau.
  - Si les opérations précédentes n'ont rien laissé à couper, la profondeur de passe est planifiée comme si elles n'avaient rien coupé, et les Notes le signalent.
- Les cylindres de lien et de dégagement sont relevés, si nécessaire, pour que la boule passe au-dessus du brut sans le toucher. Les Notes signalent quand c'est le cas.
- **Max passes** plafonne le nombre de niveaux. Un brut qui demande plus de niveaux est refusé, jamais coupé en moins de niveaux. Ce champ ne peut être défini qu'avec une profondeur de passe : revenir à une seule passe pour la profondeur de passe l'efface.
- Les Notes indiquent la profondeur de passe, les niveaux et leurs cylindres, les mouvements sautés à chaque niveau et les éventuels niveaux écartés.
- Un champ vide donne le même programme qu'auparavant, et le fichier de projet n'écrit pas les clés. Via MCP, définissez `stepdown` et `max_passes` dans les `params` de `add_operation` ou de `edit_operation`.
- **Avec un style de lien en spirale**, chaque niveau est la spirale entière, maintenue hors du cylindre du niveau, et l'outil ne se relève pas à l'intérieur d'un niveau. Le dernier niveau est la spirale de finition elle-même. Entre deux niveaux, l'outil sort jusqu'au cylindre de dégagement, s'indexe et effectue une plongée à l'avance de plongée.
  - Les passes à vide ne sont sautées qu'avant la première coupe d'un niveau et après sa dernière coupe. Entre les deux, l'outil reste en bas à l'avance de coupe, même là où le niveau supérieur a déjà fini la surface. Les Notes indiquent combien de mouvements de chaque niveau, et combien de millimètres, sont parcourus en avance travail alors qu'il ne reste plus de brut.
  - **Lift** saute ces passes à vide, mais il effectue un retrait et une plongée à chaque interruption. Sur une barre ronde dans un flan rond, il n'y a que peu ou rien à sauter, et la spirale donne le programme le plus court. Sur un ovale ou un méplat dans un flan rond, les niveaux profonds ne coupent que sur une portion de chaque tour, et la spirale parcourt le reste en avance travail.
  - Chaque niveau fait tourner l'axe de la table rotative dans le même sens ; l'angle de l'axe ne cesse donc d'augmenter d'un niveau à l'autre.
  - Là où la spirale descend radialement le long d'une paroi, comme dans une gorge annulaire, chaque niveau plonge plus profondément que le niveau supérieur au même endroit, et une boule plus profonde balaie un angle plus large. À cet endroit, le flanc de la boule peut rencontrer plus d'une profondeur de passe de brut, sur un mince filet le long de la paroi, et son noyau un peu plus qu'une profondeur de passe. Sur une gorge de 3 mm coupée avec une boule de 2.5 mm à une profondeur de passe de 1 mm, nous avons mesuré jusqu'à 1.06 mm au noyau et 2.56 mm sur le flanc avec **Spiral**, et 1.13 mm et 2.68 mm avec **Spiral lap**. Chaque niveau qui plonge donne un avertissement : l'opération affiche **Review**, sa page et la liste Issues nomment le niveau, et le post-traitement n'est pas bloqué. L'avertissement lit seulement la trajectoire d'outil, et non le brut à côté de la plongée ; il est donc prudent : il peut nommer un niveau dont le flanc reste dans la limite d'une profondeur de passe. Utilisez **Lift** là où cette charge compte : ses passes ne plongent pas ainsi.
- Une profondeur de passe nécessite le brut du réglage. Une profondeur de passe qui n'est pas supérieure à 0, un Max passes inférieur à 1, ou un Max passes sans profondeur de passe est refusé lorsque vous l'appliquez ou ouvrez le fichier.

**Limites de la profondeur de passe.**

- Les niveaux ne coupent que la bande. Le brut situé à côté d'une bande qui n'entoure pas toute la pièce reste à pleine hauteur. La queue ou le porte-outil d'un niveau profond peut rencontrer cette paroi. Verify signale alors une collision de la queue ou du porte-outil et bloque le post-traitement. Utilisez une bande qui couvre le brut, une goujure plus longue, ou faites d'abord l'ébauche du reste.
- La profondeur de passe limite la profondeur radiale de chaque niveau. Sur une paroi inclinée en travers de la passe, la boule coupe aussi latéralement, comme dans toute passe de finition. L'effort de coupe n'est pas vérifié.
- Un angle d'attaque ou une inclinaison latérale que la passe de finition ne peut pas valider est refusé à chaque niveau, avec un message qui le nomme.

**Link style.** **Lift**, la valeur par défaut, rétracte chaque passe sur le cylindre de lien et effectue la prise de passe latérale. **Spiral** maintient l'outil dans la coupe. Sur une bande complète, où les deux bords sont des boucles fermées qui se rejoignent à moins d'une prise de passe latérale, la bande forme une seule spirale continue : elle entre sur le premier bord, tourne dans un seul sens, avance d'une prise de passe latérale à chaque tour et sort sur le second bord. Il n'y a ni raccord, ni mouvement de lien, ni tour par le plus long chemin : aucune lamelle de matière ne reste donc non coupée à un raccord. Sur une paire ouverte, **Spiral** progresse en rampe d'une prise de passe latérale à chaque tour sur la surface de la bande ; là où la surface ne permet pas de prouver que cette traversée est sûre, le saut **Lift** la remplace. **Spiral lap** conserve ce motif de tour puis rampe, même sur une bande complète. Quand la bande tourne sur un axe C dont la course est limitée, les deux styles en spirale sont refusés, avec un message qui les nomme : ils n'ont aucun lien avec retrait où dérouler l'axe C. Utilisez alors **Lift**, ou une machine dont l'axe C tourne sans limite.

**Tangential lead.** L'onglet Lead in / Lead out propose la même approche et la même sortie tangentielles que Rotary Guided. Quand cette option est activée, l'outil ne plonge plus tout droit sur le début de chaque passe et ne se relève plus tout droit à sa fin, là où ces marques resteraient sur la bande finie. Il entre par un demi-cercle du rayon indiqué qui rejoint la passe en se déplaçant dans son sens, et sort par le demi-cercle symétrique. Le cercle se trouve dans le plan formé par la passe et la direction radiale issue de l'axe, et l'outil y conserve son orientation : la table rotative ne tourne pas pendant une approche ou une sortie. Avec un angle d'avance ou de retard, ou un décalage latéral, l'approche et la sortie conservent aussi cette orientation. Une approche ou une sortie est utilisée partout où l'outil se relève : à l'entrée de la première passe, entre les passes avec le lien **Lift**, entre les bandes et à la sortie de la dernière passe. Un lien **Spiral** qui reste dans la coupe n'en reçoit aucune : la spirale reçoit une seule approche du contour à son début et une seule sortie du contour à sa fin. Là où un lien **Spiral** est remplacé par le saut **Lift**, ce saut reçoit la sortie et l'approche. Chaque approche ou sortie est vérifiée avant d'être écrite, comme celles de Rotary Guided : elle doit rester sous le rayon de retrait (ou le rayon de dégagement), et aucune partie de l'outil - la bille, la goujure, la queue et le porte-outil, chacun à son propre diamètre et avec sa propre extrémité plate - ne doit toucher la pièce, en aucun point de la plongée ou du relevage, du demi-cercle, ou de la rotation en l'air d'un outil incliné. Les approches et les sorties sont vérifiées par rapport au modèle, et non au brut. Une approche ou une sortie qui échoue est omise : la passe conserve sa plongée ou son relevage, et les notes indiquent la passe (passe 3 de la bande 1) et la raison. La dernière note compte les approches et les sorties écrites. Un rayon qui n'est pas supérieur à 0 est refusé, avec un message qui le nomme. L'approche et la sortie tangentielles ne peuvent pas encore être combinées avec une **Stepdown** ou une **Stock to leave** supérieure à 0 : chacune est refusée, avec un message qui la nomme, "the tangential lead is not proved on a stepdown level" (l'approche et la sortie tangentielles ne sont pas prouvées sur un niveau de profondeur de passe) ou "... with a stock to leave" (... avec une surépaisseur de matière), car l'approche ou la sortie d'un niveau n'est pas encore vérifiée par rapport au brut que laisse le niveau supérieur, et une approche ou une sortie avec une surépaisseur n'est pas encore prouvée de bout en bout dans l'ensemble de l'opération. Désactivez l'approche et la sortie tangentielles pour ces passes.

**Refus courants :** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (il faut au moins une chaîne guide sélectionnée : sélectionnez une arête hélicoïdale pour un tour complet, ou les deux arêtes qui délimitent la bande) ; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (les bandes avancent dans des sens opposés : sélectionnez les chaînes guides dans l'ordre des bandes le long de la surface) ; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (la hauteur de dégagement est lue comme un rayon au centre de la bille autour de l'élément indiqué : augmentez-la) ; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (il faut une fraise à bout hémisphérique, une fraise en bout plate ou une fraise torique) ; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (ce réglage n'est pas encore prouvé pour une fraise plate ou torique) ; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (le mouvement N fait tourner l'outil sur une trajectoire que les adresses d'axe de la commande ne suivent pas : tournez la pièce autour de X, ou utilisez une fraise à bout hémisphérique) (une fraise plate ou torique sur une pièce tournée autour de Y, où une rotation de l'outil ferait passer `B` par 180 degrés) ; "Rotary Flow: a stepdown needs the setup's stock ..." (une profondeur de passe nécessite le brut du réglage) ; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (il faut N niveaux, mais le nombre maximal de passes est M : augmentez ce nombre ou la profondeur de passe) ; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limite le nombre de niveaux de la profondeur de passe : définissez stepdown ou effacez max_passes) ; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (un niveau ne peut pas maintenir ici la spirale hors de son fond, car la courbe traverse l'axe de rotation : utilisez le style de lien Lift ou laissez la profondeur de passe vide).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Exemples de cas**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vue de passes qui parcourent la longueur d'une barre tournée, chacune courbée comme l'arête guide sélectionnée qui la dirige.](../../../operation-paths.svg#RotaryGuided)

**Utilisation :** la finition d'une pièce torsadée ou cannelée sur une table rotative 4 axes en continu, par exemple une ébauche de foret hélicoïdal, une barre torsadée ou une vis dont le pas change, avec des passes qui parcourent la longueur de la pièce. Chaque passe suit la torsion des guides sélectionnés, de sorte que l'outil coupe le long des cannelures, et non en travers. Choisissez cette opération quand les passes parallèles droites de Rotary Parallel croisent la torsion sous un mauvais angle, ou quand le sens de la torsion s'inverse le long de la pièce.

**Sélections :** une ou plusieurs chaînes d'arêtes dans l'onglet Geometry : les guides. Un guide est une arête qui court le long de la pièce, dans un seul sens le long de l'axe, dans la direction que suivent les passes : une arête de cannelure, un pli ou un raccord le long de la barre. Ne sélectionnez pas une boucle d'extrémité ni un bord qui fait le tour de la pièce. Rotary Flow les accepte comme côtés de sa bande, mais une telle boucle ou un tel bord ne peut pas servir de guide : cette arête revient en arrière le long de l'axe, et Rotary Guided la refuse, avec un message qui la nomme. La première ligne du groupe Selection de l'onglet Geometry l'indique, et son infobulle donne la règle complète.

Les chaînes qui partagent une extrémité se réunissent en un seul guide, et l'onglet Geometry les nomme **Guide 1**, **Guide 2**, et ainsi de suite : Ctrl+clic (Cmd+clic sous macOS) ajoute le tronçon suivant d'un raccord. Une face ou un point est refusé. Un raccord tangent d'un modèle STEP (là où un congé de raccordement rejoint une paroi) ne peut être sélectionné que si le modèle possède sa table de faces B-rep. Si le raccord ne s'allume pas, importez de nouveau le modèle.

**Les guides dirigent ; ils ne délimitent pas.** Contrairement à Rotary Flow, les guides ne marquent pas les bords de la zone. Les passes couvrent toute la pièce, sur tout son pourtour et d'un bout à l'autre le long de l'axe. Entre deux guides, la torsion de chaque passe évolue progressivement d'un guide au suivant. Pour n'usiner qu'une partie de la longueur, indiquez une **Axial window**.

- Chaque passe va dans un seul sens le long de l'axe et coupe toujours en avalant (ou en fraisage en opposition). Entre les passes, l'outil se relève jusqu'au rayon de retrait (ou au rayon de dégagement) et revient du côté du départ.
- Là où le sens de la torsion s'inverse, les passes le suivent et l'axe A change de sens à cet endroit ; les notes indiquent à quelle position.
- Un guide qui revient en arrière le long de l'axe (une boucle d'extrémité, par exemple) est refusé, avec un message qui le nomme : une passe ne peut pas le suivre d'un bout à l'autre. Un guide plus court qu'un diamètre de bille le long de l'axe (le bord d'une extrémité d'équerre ne couvre aucune longueur le long de celui-ci) est également refusé. Les deux refus indiquent quoi sélectionner à la place.

**Rotation axis.** Comme pour Rotary Flow : l'axe indiqué par l'opération elle-même, sinon l'axe de la table rotative de la machine passant par le décalage d'origine, sinon l'axe ajusté au modèle. Un **Lateral shift** nécessite un axe indiqué.

**Écartez la coupe de la pointe de l'outil.** La même ligne que sur [Rotary Flow](#rotary-flow), avec **Tilt the tool** désactivé : ce type n'a pas encore d'inclinaison d'outil, et un angle d'attaque ou une inclinaison latérale déclaré par un projet est refusé à la génération (le choix affiche alors Tilt, avec ses lignes ouvertes pour qu'on puisse les mettre à 0). **Shift the tool** ouvre **Lateral shift**.

**Do not touch.** Dans l'onglet Geometry, sous **Boundary**, choisissez **Pick protected**, sélectionnez les faces ou les chaînes d'arêtes dont l'outil doit rester éloigné (une face finie, une face de référence, l'extrémité serrée), choisissez **Done**, réglez **Clearance**, puis choisissez **Apply**. Une passe qui amènerait la bille, les goujures ou la queue plus près d'un élément protégé que le dégagement s'arrête avant lui, se relève jusqu'au rayon de retrait et reprend après lui. Les notes nomment chaque élément protégé et indiquent combien de tronçons s'y sont arrêtés. Le lien au-dessus de l'élément est vérifié lui aussi : si le rayon de retrait est si faible que le relevage, la traversée ou la plongée passe plus près que le dégagement, l'opération est refusée avec "raise the retract" (augmentez le retrait) ; augmentez **Retract** (et **Clearance**) ou diminuez le dégagement. Chaque mouvement est ensuite vérifié par rapport aux éléments protégés avec l'outil entier, porte-outil compris ; un mouvement qui passe encore trop près est refusé, avec un message qui le nomme, et ne peut pas être post-traité. L'axe de rotation et les guides continuent de prendre en compte le modèle entier. Avec une **Stock to leave**, l'outil reste à une distance d'un élément protégé égale au dégagement plus la surépaisseur de matière, comme pour les autres types. Rotary Parallel fonctionne de la même façon.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Rayon de dégagement | 25 au-dessus du sommet du brut, lu comme un rayon au centre de la bille autour de l'axe ; il s'affiche sous forme de [cylindre](#height-cylinders-of-the-rotary-kinds) |
| Hauteurs | Rayon de retrait | désactivé : liens au rayon de dégagement |
| Passes | Axe de rotation | suit la machine |
| Passes | Écartez la coupe de la pointe de l'outil | Off ; Shift the tool ouvre **Lateral shift** (0). Tilt the tool ne peut pas être choisi : ce type n'a pas encore d'inclinaison d'outil |
| Passes | Surépaisseur de matière | 0 : la bille suit la pièce (comme avec [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passes | Profondeur de passe (radiale) | Une passe : toute la profondeur en un seul niveau (voir [Profondeur de passe avec Rotary Guided](#stepdown-on-rotary-guided)) |
| Passes | Nombre max. de passes | Aucun plafond ; affiché dès qu'une profondeur de passe est définie |
| Passes | Prise de passe latérale | Auto : selon la loi de crête ; une valeur indiquée est la plus grande distance entre les centres de bille de passes voisines, à chaque position (les passes sont espacées de façon irrégulière) |
| Passes | Hauteur de crête | 0.05 : le budget de crête entre les passes |
| Passes | Fenêtre axiale | désactivée : toute la pièce le long de l'axe ; début et fin en mm le long de l'axe depuis le point origine du décalage d'origine |
| Approche du contour / Sortie du contour | Entrée et sortie tangentielles | désactivé : la plongée radiale sur chaque passe et le relevage radial pour la quitter ; activé, un rayon en mm (2 à l'activation) |
| Avances | Avance / Avance de plongée / Fraisage en avalant | 1200 / 300 / activé |

**L'outil.** Une fraise à bout hémisphérique, une fraise en bout plate ou une fraise torique. La fraise en bout plate et la fraise torique suivent les passes de la fraise hémisphérique, chaque point étant décalé vers l'extérieur le long de son radial jusqu'à ce que la fraise réelle (sa face plate, son bord ou son coin) repose sur la pièce. Chaque mouvement entre deux de ces points est vérifié avec la fraise réelle et, là où c'est nécessaire, coupé en morceaux plus courts. Là où une passe traverse un méplat avec l'axe rotatif immobile, les morceaux situés sur une même ligne sont réunis, de sorte que la passe reste un seul long mouvement. Une fraise torique dont la longueur taillée est inférieure à son rayon d'angle est refusée avec un message qui la nomme : le contrôle ne peut pas lire le coin d'un tel outil sur une passe qui tourne.

> Un programme avec une fraise en bout plate ou un outil torique **ne peut pas encore être post-traité**. Le contrôle détecte une surcoupe par la fraise réelle, mais il ne mesure pas la matière que la fraise laisse ; le post-traitement est donc refusé. Utilisez un outil à bout hémisphérique pour une pièce que vous voulez couper.

Avec une fraise en bout plate ou un outil à bout torique, l'opération refuse les éléments suivants en les nommant :

- un décalage latéral ;
- une surépaisseur de matière ;
- une profondeur de passe ou un nombre maximal de passes ;
- le raccord tangentiel ;
- des éléments **Do not touch** ;
- un brut qui se prolonge au-delà d'une extrémité du modèle, sauf si la fenêtre axiale s'arrête avant cette extrémité, à une distance au moins égale au diamètre de l'outil plus la tolérance ;
- un angle d'inclinaison avant ou latérale (refusé pour tout outil avec ce type d'opération).

L'outil se tient sur le radial issu de l'axe. Les inclinaisons avant et latérale ne sont pas encore disponibles pour ce type d'opération ; un projet qui les spécifie est refusé avec leur nom, et l'onglet Passes affiche alors les deux angles pour que vous puissiez les mettre à 0.

**Tangential lead.** Avec ce raccord activé, l'outil n'effectue plus de plongée droit sur le début de chaque passe et ne se relève plus droit à sa fin, là où ces marques resteraient sur la surface finie. Il entre le long d'un demi-cercle du rayon indiqué, qui rejoint la passe en se déplaçant dans sa direction, et sort le long du demi-cercle symétrique. Le cercle se trouve dans le plan formé par la passe et le radial issu de l'axe ; il s'élève donc de la pièce comme le fait la plongée, et l'outil garde son orientation tout du long : la table rotative ne tourne pas pendant un raccord. Un raccord est utilisé partout où l'outil se relève : à l'entrée de la première passe, entre les passes, là où un espace vide divise une passe, et à la sortie de la dernière passe. Chaque raccord est vérifié avant d'être écrit : il doit rester sous le rayon de retrait (ou le rayon de dégagement), et aucune partie de l'outil - la boule, la goujure, la queue et le porte-outil, chacun à son propre diamètre et avec sa propre extrémité plate, agrandi de tous les côtés de l'éventuelle surépaisseur de matière (son extrémité plate aussi) - ne doit toucher la pièce en aucun point de la plongée ou du relevage, du demi-cercle, ou du pivotement en l'air d'un outil incliné. Les raccords sont vérifiés par rapport au modèle, pas au brut : un raccord dans un vide qui est encore du brut le traverse en avance travail, comme le ferait la plongée. Un raccord qui échoue est omis : cette passe conserve sa plongée ou son relevage, et les notes indiquent la passe et la raison. La dernière note compte les raccords écrits. Un rayon qui n'est pas supérieur à 0 est refusé avec son nom.

<a id="stepdown-on-rotary-guided"></a>

### Profondeur de passe dans Rotary Guided

**Stepdown (radial)** dans l'onglet Passes (mm, vide par défaut) réalise l'ébauche de la pièce par niveaux, avec les mêmes passes guidées que celles de sa finition. Les niveaux suivent la loi de [Profondeur de passe dans Rotary Flow](#stepdown-on-rotary-flow) :

- Le premier niveau maintient les passes à l'extérieur d'un cylindre situé une profondeur de passe à l'intérieur du rayon extérieur du brut du réglage ; chaque niveau suivant les maintient une profondeur de passe plus à l'intérieur. Le dernier niveau est la passe de finition elle-même, avec le **Stock to leave** propre à l'opération (ou sur la pièce quand il vaut 0). Ainsi, aucun niveau ne coupe plus d'une profondeur de passe sous le niveau au-dessus de lui, mesurée radialement.
- **Les passes à vide sont ignorées.** Un tronçon de passe situé hors du brut, ou que le niveau au-dessus a déjà coupé, n'est pas parcouru en avance travail. Chaque passe est coupée sur les tronçons qui coupent du brut. Entre deux tronçons, l'outil effectue un retrait le long du radial jusqu'au cylindre de liaison, procède à l'indexage et effectue une plongée le long du radial suivant, comme entre deux passes. Un niveau qui ne coupe rien est supprimé, et les notes le signalent. Cette version considère que le brut est le cylindre qui entoure le brut du réglage, et non le brut enlevé par les opérations précédentes.
- Chaque niveau est vérifié par rapport à la pièce agrandie de la surépaisseur de matière, et le programme entier l'est de nouveau avec la fraise hémisphérique réelle par rapport à la pièce. Verify enlève le brut mouvement par mouvement ; la queue et le porte-outil de chaque niveau sont donc vérifiés par rapport au brut laissé par les niveaux précédents.
- **Do not touch** agit sur chaque niveau comme sur la passe de finition : chaque niveau s'arrête avant un élément protégé et reprend après lui, et chaque liaison et chaque raccordement entre niveaux sont vérifiés par rapport aux éléments. Un niveau auquel les éléments protégés ne laissent rien à couper est supprimé, et les notes le signalent.
- Les cylindres de lien et de dégagement sont relevés, si nécessaire, pour que la boule passe au-dessus du brut sans le toucher. Les Notes signalent quand c'est le cas.
- **Max passes** plafonne le nombre de niveaux. Un brut qui demande plus de niveaux est refusé, jamais coupé en moins de niveaux. Ce champ ne peut être défini qu'avec une profondeur de passe : revenir à une seule passe pour la profondeur de passe l'efface.
- Les Notes indiquent la profondeur de passe, les niveaux et leurs cylindres, ainsi que tout niveau supprimé.
- Un champ vide donne le même programme qu'auparavant, et le fichier de projet n'écrit pas les clés. Via MCP, définissez `stepdown` et `max_passes` dans les `params` de `add_operation` ou de `edit_operation`.
- Une profondeur de passe nécessite le brut du réglage et une fraise hémisphérique à coupe au centre : on entre dans chaque tronçon par une plongée le long du rayon, dans le brut laissé par le niveau au-dessus. Un **Lateral shift** fonctionne avec une profondeur de passe ; les inclinaisons avant et latérale restent refusées pour ce type d'opération, avec ou sans profondeur de passe.
- Une profondeur de passe avec le **Tangential lead** activé est refusée avec son nom. Un raccord est vérifié par rapport à la pièce, et non par rapport au brut laissé par les niveaux au-dessus, et son arc dépasse le début du tronçon : au-delà de l'extrémité de la pièce, il s'agit de brut qu'aucun niveau n'a coupé. Désactivez le raccord pour les niveaux de dégrossissage ; la passe de finition sans profondeur de passe peut le conserver. Une profondeur de passe qui n'est pas supérieure à 0, un Max passes inférieur à 1, ou un Max passes sans profondeur de passe est refusé lorsque vous l'appliquez ou que vous ouvrez le fichier.

**Refus courants :** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided usine des chaînes d'arêtes sélectionnées : sélectionnez-les dans la section Geometry, ...) ; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Guided exige une fraise à bout hémisphérique, une fraise en bout plate ou une fraise torique, ...) ; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (la longueur taillée de la fraise torique est inférieure à son rayon d'angle : utilisez une fraise torique dont la goujure couvre tout le coin, ...) ; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (Rotary Guided avec une fraise en bout plate : une surépaisseur de matière ... n'est pas encore prouvée pour une fraise plate ou une fraise torique - ...) ; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (la chaîne de guidage N revient en arrière le long de l'axe au point ... - une passe ne peut pas la suivre d'un bout à l'autre ; sélectionnez une arête qui s'étend le long de la pièce dans la direction de passe, et non une boucle ou un bord d'extrémité) ; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (la chaîne de guidage N s'étend sur ... mm le long de l'axe, moins d'un diamètre de bille ... - sélectionnez un guide plus long : une arête qui s'étend le long de la pièce dans la direction de passe, et non une boucle ou un bord d'extrémité) ; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (les chaînes de guidage N et M ne concordent pas à la position axiale ... - sélectionnez des guides qui suivent une même goujure, ou des guides à des positions différentes) ; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (la bille traverserait l'axe de rotation à la position axiale ... - utilisez une bille plus petite) ; "Rotary Guided: a lateral shift needs a stated rotation axis ..." (un décalage latéral exige un axe de rotation déclaré ...) ; "Rotary Guided: a stepdown needs the setup's stock ..." (une profondeur de passe exige le brut du réglage ...) ; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (une profondeur de passe entre dans chaque tronçon par une plongée suivant le rayon ... cette fraise à bout hémisphérique n'a pas de coupe au centre ...) ; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (avec une profondeur de passe, chaque niveau n'est prouvé par rapport au brut laissé par les niveaux du dessus que le long de la direction radiale de la plongée ... désactivez l'approche tangentielle, ou laissez la profondeur de passe vide) ; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (... demande N niveaux, mais le nombre maximal de passes est M - augmentez le nombre maximal de passes ou la profondeur de passe) ; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Sur une machine dont la course de la table rotative est limitée, une passe qui tourne au-delà de la course est refusée, et le post-traitement est bloqué avec son nom.

## Ébauche multiaxe

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vue de niveaux de dégrossissage avec des axes d'outil qui s'inclinent près des parois.](../../../operation-paths.svg#MultiAxisRough)

**Pour :** le dégrossissage niveau par niveau de 3D Pocket, mouvement pour mouvement, avec la broche orientée là où une paroi ou un coin l'exige, et verticale là où un fond ne le demande pas. Choisissez cette opération plutôt que 3D Pocket lorsque, avec une orientation verticale, la queue ou le porte-outil toucherait une paroi profonde.

**Sélections :** aucune ; l'ébauche se fait tout autour du modèle entier. Comme une [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) sur le modèle entier, elle évide jusqu'au contour du brut, y compris le brut éloigné de la silhouette, et s'étend à travers les embouchures ouvertes des encoches sans laisser de crête d'un rayon d'outil. Les autres pièces restent protégées par les mêmes vérifications.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Profondeur de passe | 5 |
| Passes | Prise de passe latérale / Surépaisseur de matière | 3 / 0 |
| Passes | Stratégie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Incidence / inclinaison latérale / inclinaison max. | 0 / 0 / 90 |
| Passes | Éviter les collisions de la queue | désactivé |
| Passes | Tolérance | 0.05 (le budget de vérification) |
| Approche du contour / Sortie du contour | Entrée | Plongée |

Ses refus sont ceux de 3D Pocket, plus les vérifications d'orientation ci-dessus.

<a id="multi-axis-deburr"></a>

## Ébavurage multiaxe

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Coupe d'un outil à chanfrein incliné sur un cassage d'arête, avec un flanc sur le plan du chanfrein.](../../../operation-paths.svg#MultiAxisDeburr)

**Pour :** le cassage d'arête de l'opération [Ébavurage](@/guide/operations/operations-3d.md#deburr), avec l'axe d'outil incliné sur chaque cassage. Un flanc du cône repose sur le plan du chanfrein, de sorte que les arêtes hors de portée d'un cône vertical reçoivent le même cassage.

**Picks:** aucune ; comme l'ébavurage, l'opération trouve les arêtes exposées du modèle, avec les mêmes filtres d'arêtes et la même taille de cassure. Le brut doit être le modèle source lui-même. Le réglage peut contenir d'autres pièces. Chaque mouvement est vérifié par rapport à elles avec sa propre inclinaison, et aussi pendant que l'inclinaison change. L'outil ne contourne pas les autres pièces : une trajectoire qui pénètre dans l'une d'elles est quand même créée, mais la vérification la signale et le post-processeur la refuse. La même vérification est refaite au post-traitement ; une pièce que vous ajoutez ou déplacez plus tard est donc aussi détectée.

Une boucle d'arêtes fermée tournée vers l'outil, comme l'ouverture d'une fenêtre ou le bord d'une poche, est coupée sur tout son tour en une seule fois. À chaque coin, l'outil tourne là où les lignes de pointe des deux arêtes se rejoignent (l'onglet), et non au sommet, de sorte que le coin et les deux extrémités de chaque arête rectiligne reçoivent la cassure.

**Tool:** une fraise conique à chanfreiner. Un autre type d'outil est refusé ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (Ébavurage multiaxe pose un flanc du cône sur la cassure - une fraise conique à chanfreiner est nécessaire, ...)).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Largeur de cassure | 0.5 |
| Géométrie | Angle d'arête minimal | 40 |
| Géométrie | Arêtes inaccessibles | Ignorer avec une note (ou Refuser) |
| Passes | Mode d'axe | Inclinaison 5 axes (ou table rotative 4 axes, A autour de X) |
| Passes | Angle d'avance / de retard / inclinaison max. | 0 / 0 / 30 |
| Passes | Protection de la queue et du porte-outil | Toujours active |

La limite d'inclinaison, l'angle d'avance et l'angle de retard sont chacun limités à une plage de 0 à 85 degrés, et 0 est autorisé. Une valeur hors de la plage est refusée avec le nom du champ, la plage et la valeur, par exemple "max_tilt_deg must be from 0 to 85 degrees (got 86)". Un dévers, c'est-à-dire la différence entre l'angle d'avance et l'angle de retard, supérieur à la limite d'inclinaison est refusé avec les trois valeurs. La commande MCP `list_operation_types` indique la plage des trois champs.

**Portée.** Ici, l'inclinaison maximale est mesurée à partir de l'orientation naturelle de l'arête, et l'angle d'avance moins l'angle de retard doit rester dans cette limite. Une arête sans orientation dégagée dans la limite d'inclinaison maximale est hors de portée : **Skip with note** la laisse et casse les autres, **Refuse** arrête l'opération. Le cône, la queue et le porte-outil sont vérifiés par rapport à la pièce pour chaque orientation. Lorsque des arêtes sont exposées mais qu'aucune orientation n'en atteint une seule, l'opération est refusée avec "no pose reaches the picked edges" (aucune orientation n'atteint les arêtes sélectionnées) (ou les arêtes exposées à l'intérieur de la fenêtre programmée). Le message donne l'inclinaison maximale, le nombre de segments hors de cette limite et le nombre de segments bloqués par la queue, le porte-outil ou le cône, avec pour chaque cas son premier emplacement. Augmentez **Max tilt**, utilisez Axis5, utilisez un outil qui dépasse davantage de son porte-outil, ou cassez ces arêtes dans un autre réglage.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
