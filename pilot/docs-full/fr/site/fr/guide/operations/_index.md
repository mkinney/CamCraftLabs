+++
title = "Opérations"
description = "Les types d'opérations, leurs onglets de paramètres et la génération des trajectoires d'outil."
sort_by = "weight"
weight = 3
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Une opération est une étape d'usinage : un outil, une zone à couper et la manière de la couper. Le ruban affiche les groupes d'opérations que la machine montée peut exécuter ; un document de fraiseuse n'a donc pas d'opérations de tournage, et un document de tour pas de fraisage 3D. Un tour-fraiseuse (un tour avec outil motorisé) affiche les deux.

## Types d'opérations

| Groupe | Opérations |
|---|---|
| Fraisage 2D | Dresser, Contournage, Poche, Rainure, Rainure trochoïdale, Rainure en contre-dépouille, Tracé, Adaptatif, Décalage, Graver, Gravure en V, Chanfrein, Circulaire, Filetage |
| Fraisage 3D | Poche 3D, Finition 3D, Ébavurage |
| Perçage | Perçage, Alésage, Palpage |
| Multiaxe | Contournage 5 axes, Passes parallèles 5 axes, Swarf, Swarf av., Contournage sur table rotative, Passes parallèles sur table rotative, Décalage sur table rotative, Flux sur table rotative, Guidé sur table rotative, Ébauche multiaxe, Flux 5 axes, Contournage multiaxe, Ébavurage multiaxe |
| Tournage | Dressage, Ébauche de profil, Finition de profil, Ébauche de gorge, Finition de gorge, Tronçonnage, Filetage, Chanfrein, Conicité, Multipasse, Forme, Alésage |
| Plasma | Profil plasma, Pointage au centre |
| Électro-érosion à fil | Contournage au fil |
| Électro-érosion par enfonçage | Enfonçage, Enfonçage latéral |
| Jet d'eau | Profil jet d'eau |
| Laser | Profil laser |

Chaque type de fraisage 3D a sa propre section, avec ses paramètres, ses valeurs par défaut et ses refus courants, dans [Opérations de fraisage 3D](@/guide/operations/operations-3d.md).

Certains types proposent plusieurs stratégies. Les types 3D couvrent le dégrossissage adaptatif par niveau et les finitions waterline, à passes parallèles, scallop, radiale, en spirale, morph, flux, crayon et zones raides/peu inclinées. Le type Perçage couvre les cycles fixes de pointage, de perçage au foret, de débourrage, de perçage profond, de taraudage au taraud et d'alésage, et **Detect holes** trouve pour vous les trous du modèle. Les opérations de fraisage peuvent aussi être indexées (usinage 3+2) sur un plan incliné sur une machine qui peut s'incliner.

Chaque type de fraisage 2D et de perçage a sa propre section, avec ses paramètres, ses valeurs par défaut et ses refus courants, dans [Opérations de fraisage 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Les onglets de paramètres

La page d'une opération regroupe ses paramètres dans des onglets. Un type n'affiche que les onglets pour lesquels il a des paramètres. Le contournage 2D fait exception : sa page est une seule colonne de groupes repliables avec un bandeau d'état en haut (voir [Contournage 2D](@/guide/operations/operations-2d.md#2d-contour)).

Les onglets sont :

- **Geometry:** l'outil et ce qu'il faut couper. Sélectionnez des faces, des arêtes ou des boucles dans la fenêtre graphique, puis définissez le confinement, le décalage, le prolongement et les limites supplémentaires ou ouvertes lorsque le type comporte une zone. Lorsque **Source** est réglé sur Selection, le bouton **Align WCS (3-2-1)** n'apparaît que pour les types qui acceptent des sélections de référence (une face de référence plane, une chaîne d'arêtes rectiligne servant de ligne de référence et un sommet ou un alésage). Flux sur table rotative, Guidé sur table rotative, Contournage multiaxe, Contournage au fil, Enfonçage et Enfonçage latéral n'acceptent pas de telles sélections ; ils n'affichent donc aucun bouton.
- **Heights:** les hauteurs de dégagement, de retrait, supérieure et inférieure, et à partir d'où chacune est mesurée.
- **Passes:** la prise de passe latérale, la profondeur de passe, la surépaisseur de matière et les paramètres de stratégie propres au type.
- **Lead in / Lead out:** l'approche du contour et la sortie du contour, c'est-à-dire comment l'outil entre dans la coupe, passe d'un niveau à l'autre et quitte la coupe, ainsi que les liens entre les coupes.
- **Feeds:** la vitesse de broche et les vitesses d'avance.
- **Machine:** uniquement sur les quelques types qui pilotent une fonction machine qui leur est propre.

Les modifications d'une page restent en attente jusqu'à ce que vous cliquiez sur **Apply** ou sur {{ <icon name="act-generate" /> }} **Generate**. **Close** et le passage à une autre page les appliquent aussi ; **Discard edits**, dans le menu d'options supplémentaires de la page, les abandonne. Les modifications appliquées peuvent être annulées avec Ctrl+Z (Cmd+Z sur macOS).

Chaque type de tournage a sa propre section, avec ses paramètres, ses valeurs par défaut et ses refus courants, dans [Opérations de tournage](@/guide/operations/operations-turning.md).

## Ce qu'un clic sélectionne

Les boutons **Pick** ont une légère teinte de sélection au repos. Un bouton armé prend la couleur de sélection pleine et un contour. Cela indique la cible de sélection active. Survolez une face, une arête ou un coin sélectionné dans la fenêtre graphique pour mettre en évidence sa ligne dans l'onglet Geometry.

Chaque page qui prend une sélection dans la fenêtre graphique (géométrie d'opération, limites, alignement du réglage, contraintes de montage, origine pièce) suit la même règle :

- **Une face est la face entière.** Un clic n'importe où sur une face plane, ou sur une paroi courbe lisse, la sélectionne en entier, jamais l'un des triangles avec lesquels le modèle est dessiné.
- **Un clic prend une face ; un double-clic prend les faces tangentes.** Un simple clic sélectionne la seule face située sous le curseur. Un double-clic ajoute les faces qui la prolongent sans arête vive (un congé de raccordement et les parois qu'il raccorde), dans la même étape d'annulation que le premier clic. L'indication du mode Face le dit : "Click: one face · Double-click: tangent faces" (clic : une face ; double-clic : faces tangentes). Une sélection par rectangle prend un élément pour chaque face plane ou courbe. **Do not touch** suit la même règle : un clic protège une face, et un double-clic protège la bande tangente.
- **Une arête est une véritable arête du modèle :** là où deux faces se rejoignent en formant un pli, ou le bord libre d'un corps surfacique. Les lignes entre les triangles à l'intérieur d'une face, ou autour d'une paroi lisse, ne sont jamais sélectionnables.
- **Un point est un coin** où des arêtes du modèle se rejoignent, ou l'extrémité d'une arête ouverte. Un sommet situé à l'intérieur d'une face ou le long d'une arête arrondie n'est pas un point.
- **Seulement ce que vous voyez.** Un clic prend la surface située devant, et une arête ou un coin uniquement lorsqu'il y est visible. Rien de ce qui se trouve derrière la pièce n'est sélectionné à travers elle ; tournez la vue pour le mettre à portée.
- **Seulement ce que la page demande.** Près d'un détail de la géométrie, un coin l'emporte sur une arête et une arête sur une face, mais uniquement parmi les types que la page accepte : un plan se sélectionne par une face, la sélection ne s'accroche donc jamais à une arête.

Le mode Edge sélectionne la face située entre les arêtes quand aucune arête n'est sous le curseur ; Alt+clic (Option+clic sous macOS) sélectionne un seul segment d'arête au lieu de la chaîne entière. La même règle vaut pour les sélections qu'un agent IA effectue via MCP par identifiant de fonction : un identifiant qu'un clic n'aurait pas pu sélectionner est refusé, et le refus le désigne par son nom.

## Ordre

Les opérations sont post-traitées dans l'ordre dans lequel le navigateur les liste. Le choix de l'ordre, et ses raisons, sont traités dans [Ordre des opérations](@/guide/check-and-post/order-of-operations.md).

## Recettes de coupe

Une recette de coupe conserve les réglages d'une opération qui a bien coupé, pour que vous puissiez les réutiliser sur une autre géométrie. Elle contient le type de l'opération, son outil, tous les paramètres (profondeurs, profondeur de passe, avances, pattes, approches et dégagements, rampes) et la matière de la pièce à usiner en vigueur. Les recettes sont conservées dans votre propre bibliothèque de recettes, et non dans le document.

- **Enregistrer :** faites un clic droit sur une opération dans le navigateur et choisissez **Save as Cut Recipe**. Saisissez un **Recipe name** et cliquez sur **Save**. Si le nom figure déjà dans la bibliothèque, une confirmation est demandée avant de remplacer cette recette.
- **Appliquer :** faites un clic droit sur la ligne **Operations** et choisissez **Apply Cut Recipe…**. Choisissez une recette, puis cliquez sur **Apply to Current Pick** pour ajouter l'opération sur le modèle ou la géométrie que vous avez sélectionnés avant d'ouvrir la liste, ou sur **Apply to Stock**. La nouvelle opération constitue une seule étape d'annulation et n'est pas générée tant que vous ne la générez pas.

Une recette est refusée, et le refus la désigne par son nom, lorsque son outil n'est plus dans le document, ou lorsque sa matière n'est pas la matière en vigueur ; toutes les vérifications d'une nouvelle opération s'appliquent également. Via MCP, `save_cut_recipe`, `list_cut_recipes` et `apply_cut_recipe` font la même chose. Dans la fenêtre ouverte, les commandes `save_cut_recipe`, `rename_cut_recipe` ou `delete_cut_recipe` d'un agent attendent que vous autorisiez l'écriture du fichier.

Cette recette n'est pas la même chose que les données de coupe d'un outil jet d'eau ou laser (par matière et par épaisseur) de la page [Machines](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Génération

{{ <icon name="act-generate" /> }} **Generate** calcule la trajectoire d'outil et la vérifie. Une opération peut se trouver dans l'un de trois états (indiqué par son icône dans le navigateur) :

- {{ <icon name="badge-never" /> }} **Never generated** (jamais générée) : elle n'a jamais été générée.
- {{ <icon name="badge-stale" /> }} **Needs regenerate** (à régénérer) : un élément dont elle dépend (le modèle, le brut, l'outil, le décalage d'origine ou ses propres réglages) a changé depuis sa génération. Générez-la à nouveau.
- {{ <icon name="badge-ok" /> }} **Up to date** (à jour) : la trajectoire d'outil en cache correspond à ses données d'entrée.

Dans l'application de bureau, une trajectoire d'outil se génère en arrière-plan. Pendant le calcul, une carte en haut au centre de la fenêtre graphique affiche **Génération** avec le nom de l'opération, "(2 of 5)" lorsque d'autres opérations attendent leur tour, le nombre de secondes écoulées, une barre de progression et un bouton **Cancel generation**. La carte disparaît quand la trajectoire d'outil est prête, quand la génération est refusée (le motif reste dans la carte **Issues**) ou quand vous annulez. L'annulation conserve l'ancienne trajectoire d'outil et abandonne les opérations en attente.

La fenêtre reste utilisable pendant ce temps : vous pouvez tourner la vue, sélectionner et modifier. Si vous modifiez l'opération, la supprimez ou revenez en arrière (Undo) pendant sa génération, son résultat est écarté et un message vous demande de la générer à nouveau, de sorte qu'un ancien résultat n'écrase jamais des réglages plus récents. **Regenerate all stale** utilise le même processus d'arrière-plan et la même carte de progression. Le lot est appliqué en une seule étape annulable. **Cancel generation** arrête le lot sans remplacer les anciennes trajectoires d'outil. Un Generate isolé que vous lancez entre-temps attend la fin du lot.

Lorsque CamCraft ne peut pas calculer une trajectoire sûre pour une portion d'une opération {{ <icon name="badge-warning" /> }}, il ne vous en fournit pas une partielle ou devinée : la génération s'arrête avec un message qui nomme le réglage ou la géométrie en cause. Les mouvements que les vérifications signalent comme dangereux sont marqués dans la fenêtre graphique, et vous pouvez cliquer sur un message qui désigne un endroit pour le cadrer.

### État d'échec, progression et annulation

Une génération refusée donne un quatrième état, **Failed** : l'opération enregistre le motif et l'endroit, affiche le motif là où elle affiche l'état de l'opération, et n'est jamais post-traitée. Consultez [Lire un refus](@/guide/reference/refusals.md) pour savoir ce qui l'efface.

Pendant l'exécution d'une tâche, la page de l'opération et la carte de progression indiquent son avancement. Une opération 3D affiche un pourcentage, ou "step 7" (étape) lorsque seules les étapes sont comptées. Une opération 2D n'affiche aucun pourcentage : la carte en haut de la vue affiche l'opération, le nombre de secondes écoulées et une barre vide, et la ligne d'état de la page de l'opération indique seulement "Generating" (génération en cours). La barre se remplit, et un pourcentage s'affiche, uniquement lorsque le générateur connaît son total. Le pourcentage ne recule jamais, et il n'indique 100 % que lorsque la trajectoire d'outil est prête.

**Cancel generation** dans la surimpression arrête le processus de calcul à sa prochaine vérification. Une tâche annulée n'écrit aucune trajectoire d'outil ni aucune entrée dans l'historique : une opération qui n'a jamais été générée le reste donc, et une ancienne trajectoire d'outil conserve son propre état, à jour ou périmé. L'annulation vide aussi les tâches qui attendent dans la file et une série Regenerate All. Un générateur 2D n'est arrêté qu'à ses deux points de vérification : une annulation après le second écarte le résultat, mais le calcul peut se terminer en arrière-plan. Les problèmes en cours d'une opération, y compris d'une opération en échec, s'affichent aussi dans [La carte Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Vérification

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} lorsqu'elles sont masquées) affiche en une fois toutes les trajectoires d'outil en cache.
- {{ <icon name="act-simulate" /> }} **Simulate** exécute le programme sur le brut. La carte de lecture en bas de la vue comporte les boutons pour reculer, lire ou mettre en pause et avancer, une chronologie avec un segment nommé pour chaque opération, le temps, la vitesse et **Stop**, qui quitte la simulation. Cliquez ou faites glisser sur la chronologie pour déplacer la tête de lecture ; cliquez sur le nom d'une opération pour aller à son début. Maintenez la souris sur la partie de la chronologie correspondant à une opération pour lire son nom, sa durée, ainsi que son début et sa fin. Les durées de toutes les opérations s'additionnent pour donner la durée totale. La chronologie ne compte pas les changements d'outil, les pauses ni les changements de réglage machine (setup). Ce sont des temps de simulation : ils utilisent les vitesses de la machine, et le mouvement rapide vers une opération est compté dans cette opération. Ils diffèrent des estimations de la liste d'outils, de la page de l'opération, de la fiche de réglage et de MCP, qui comptent la trajectoire propre à chaque opération avec une avance rapide de 100 mm/s et ajoutent 20 s pour chaque changement d'outil. Dans une fenêtre trop peu haute pour la carte, Pause et Stop restent dans une petite bande en bas à droite de la vue. **Next op** (Page Down) et **Previous op** (Page Up) mettent la lecture en pause au début d'une opération, avec le brut que laissent les opérations précédentes. L'affichage indique l'opération et l'outil qui coupe, avec son numéro T. Un fin repère sur la chronologie signale chaque changement d'outil, et l'infobulle de chaque segment donne le numéro T de son opération. Lorsque la fenêtre est trop peu haute pour les commandes de lecture, une petite bande en bas à droite de la vue conserve **Pause** (ou **Play**) et **Stop**, de sorte que vous pouvez toujours arrêter la lecture.
- {{ <icon name="tree-stock" /> }} **Deviate** compare le brut usiné avec le modèle et colore les endroits où il reste de la matière ou ceux où le programme a coupé dans la pièce. **Frame rest** et **Frame gouge** amènent la vue sur le pire endroit de chaque cas.

Les types multiaxe, Probe, Plasma Profile, Waterjet Profile, Laser Profile et les types d'électroérosion (Wire Contour, Sinker Burn, Sinker Side Burn) ont chacun leur propre page de référence, avec les réglages, les valeurs par défaut et les refus courants : [Opérations multiaxes](@/guide/multi-axis/operations-multiaxis.md), [Palpage](@/guide/operations/operations-probing.md), [Découpe plasma](@/guide/operations/operations-plasma.md), [Découpe au jet d'eau](@/guide/operations/operations-waterjet.md), [Découpe laser](@/guide/operations/operations-laser.md) et [Électroérosion à fil et par enfonçage](@/guide/operations/operations-edm.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
