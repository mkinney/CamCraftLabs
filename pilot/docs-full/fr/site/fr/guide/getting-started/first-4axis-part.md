+++
title = "Votre première pièce 4 axes"
description = "Coupez quatre méplats et une rainure transversale sur une barre ronde avec le Tormach 770MX et la microARC 4, une face indexée à la fois (3+1)."
weight = 6
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Ce guide réalise une petite pièce du début à la fin sur un **Tormach 770MX** avec une table rotative **microARC 4** : une barre ronde avec un méplat sur chacune de quatre faces et une rainure transversale sur l'une d'elles. L'usinage est *indexé*, aussi appelé 3+1 : l'axe A tourne la barre à un angle et s'arrête, puis une coupe 3 axes ordinaire s'exécute. L'axe A ne tourne jamais pendant une coupe.

Vous avez besoin du fichier machine `tormach-770mx-microarc4.mch` et du post-processeur `tormach.cps`. Les deux sont fournis avec CamCraft, sous la forme de la machine `Tormach 770MX + microARC 4` et du post-processeur `Tormach PathPilot`.

Fichiers d'accompagnement dans le dépôt :

- `examples/first-4axis-part.camproj` : le projet terminé.
- `examples/models/first-4axis-part.obj` : le modèle de la pièce finie.
- `examples/first-4axis-part.nc` : le programme que le projet génère au post-traitement. Chaque extrait de code G de cette page est copié depuis ce fichier.

Ouvrez le projet dans l'application avec **Open**, ou post-traitez-le depuis la [ligne de commande](@/guide/automate/cli.md) :

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

L'usinage 4 axes continu, où A tourne pendant la coupe, est un travail différent et n'est pas détaillé ici. `tormach.cps` le post-traite. Quatre essais de mouvement écrits à la main dans le simulateur PathPilot confirment le comportement de la commande numérique. Le programme continu post-traité nécessite encore un passage au simulateur et une vérification sur la machine réelle. Voir [Votre premier programme 4 axes continu](@/guide/getting-started/first-continuous-4axis-part.md), [4 axes continu](@/guide/multi-axis/continuous-4-axis.md) et [Ce que le post-processeur refuse](#what-the-post-refuses) ci-dessous.

La procédure place le mandrin du côté gauche de la table. Pour une table rotative du côté droit, voir [Une table rotative du côté droit de la table de la machine](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## La pièce et son maintien

Le brut est une barre ronde de 3/4 in en aluminium 6061, d'une longueur minimale de 2.5 in. Serrez-la dans le mandrin de la microARC 4 en laissant 1.5 in hors des mors. Chaque coupe est peu profonde, le risque d'un premier essai est donc faible.

| Opération | Indexage | Outil | Coupe |
|---|---|---|---|
| Méplat A-90 | `G0 A-90` | T1, fraise en bout plate de 1/4 in | Un méplat à 0.020 in sous la surface de la barre |
| Méplat A0 | `G0 A0` | T1 | Un méplat à 0.015 in sous la surface, sur la face supérieure |
| Méplat A90 | `G0 A90` | T1 | Un méplat à 0.018 in sous la surface, à l'opposé de A-90 |
| Méplat A180 | `G0 A180` | T1 | Un méplat à 0.021 in sous la surface, à l'opposé de A0 |
| Rainure transversale A0 | `G0 A0` | T2, fraise en bout plate de 1/8 in | Une rainure de 1/8 in de large en travers du méplat supérieur, à 1/2 in de l'extrémité libre, à 0.030 in sous la surface de la barre |

La rainure transversale repère la face qui était en haut à A0.

Chaque méplat a des extrémités arrondies, car l'outil de 1/4 in le réalise en une seule passe le long de la barre. Sur la ligne médiane d'un méplat, chaque extrémité dépasse de 0.125 in l'intervalle parcouru par le centre de l'outil. Le modèle `first-4axis-part.obj` inclut ces extrémités arrondies.

CamCraft ne crée pas un réglage pour chaque angle. Un seul réglage contient les cinq opérations, et chaque opération porte son propre indexage. Voir [Usinage indexé](@/guide/multi-axis/indexed.md) pour les règles sur lesquelles repose cette page.

## Machine, post-processeur et unité

1. **Montez la machine.** Dans le navigateur, cliquez sur la ligne **Machine**. Dans la liste **Library**, choisissez `Tormach 770MX + microARC 4`. La machine est montée immédiatement. Le fichier machine déclare une table rotative nommée A autour de X, sans limite de course (PathPilot traite A comme un axe continu, sans limite logicielle). Il déclare aussi `nose_to_axis` 10.6 (en pouces, du nez de broche à l'axe A, avec Z en haut de sa course). Le [contrôle du balayage à l'indexage](@/guide/multi-axis/checks.md) utilise ce nombre.
2. **Choisissez le post-processeur.** Dans le navigateur, cliquez sur la ligne **Post** et choisissez `Tormach PathPilot` dans la liste.
3. **Définissez l'unité.** Sur la même page, à la ligne **Program units**, choisissez **Inches**. L'unité du document est aussi celle du programme post-traité, ce programme commence donc par `G20`.

## Modèle, brut et décalage d'origine

1. **Importez le modèle.** Choisissez **File** > **Import model…** et sélectionnez `examples/models/first-4axis-part.obj`. Un fichier OBJ n'a pas d'unité et CamCraft lit ses nombres en millimètres. La page Stock (brut) affiche les dimensions du modèle : 1.5 x 0.75 x 0.75 in. L'axe de la barre est l'axe X. L'extrémité libre est à X 0 et l'axe passe par Y 0, Z 0.
2. **Ajustez le brut.** Ouvrez le menu du groupe **Setup** (cliquez sur son nom sous les boutons) et choisissez {{ <icon name="tree-stock" /> }} **Stock**. Choisissez **Box** et **Around the model**, et réglez **Add sides**, **Add top** et **Add bottom** sur 0. Chaque valeur s'applique quand vous quittez son champ. Le brut est maintenant la boîte dans laquelle tient la barre ronde : **Length (X)** 1.5, **Width (Y)** 0.75 et **Height (Z)** 0.75, avec (sous **Position and rotation**) **X center** -0.75, **Y center** 0 et **Z bottom** -0.375. Un brut Cylinder est toujours orienté selon Z, il ne peut donc pas être une barre selon X. La boîte touche la barre sur les quatre faces que la tâche d'usinage doit couper.
3. **Vérifiez le décalage d'origine.** Cliquez sur {{ <icon name="tree-wcs" /> }} **Origin**. Laissez **X origin**, **Y origin** et **Z origin** à 0. Le décalage d'origine G54 est alors à l'extrémité libre de la barre, sur l'axe A.

Le décalage d'origine doit être sur l'axe A. `tormach.cps` écrit chaque coupe indexée dans le repère de la pièce après sa rotation autour de A, et cela n'est correct que lorsque G54 Y0 et Z0 sont sur la droite autour de laquelle la pièce tourne. Sur la machine :

- Réglez G54 X0 sur la face de l'extrémité libre de la barre.
- Réglez G54 Y0 sur l'axe : relevez au comparateur les deux côtés de la barre et prenez le milieu.
- Réglez G54 Z0 sur l'axe : touchez le dessus de la barre et soustrayez le rayon, 0.375 in. Z0 est le centre de la barre, et non son dessus.
- Tracez un trait sur le dessus de la barre à A0. La rainure transversale doit couper ce trait.

## Outils

Cliquez sur {{ <icon name="tools" /> }} **Tools**, puis sur **New...** et **New tool…**. L'éditeur s'ouvre sur une fraise en bout. Créez deux outils :

| Champ | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avance (in/min) | 15 | 8 |

T1 est une fraise en bout plate de 1/4 in. Son extrémité plate réalise chaque méplat peu profond en une seule passe. T2 est une fraise en bout plate de 1/8 in. Son diamètre correspond à la largeur de la rainure transversale. Conservez les noms enregistrés `EM 1/4` et `EM 1/8` dans le tableau ci-dessus.

Choisissez **Add tool** pour chacun. Les outils sont postés sous T1 et T2, dans l'ordre de la liste. Si la table d'outils de votre machine utilise d'autres numéros, définissez **Tool number** pour chaque outil (0 prend le prochain numéro libre). Voir [Outils et bibliothèques d'outils](@/guide/set-up/tools.md).

## Les cinq opérations

Chaque opération est un {{ <icon name="op-slot" /> }} **Slot** du groupe **2D** du ruban : une seule passe rectiligne entre deux points saisis. Pour chaque ligne des tableaux ci-dessous :

1. Ajoutez un **Slot**. Définissez son **Tool** et laissez **Source** sur Stock (brut).
2. Cliquez sur **Rename**, saisissez le nom et choisissez **Apply name**.
3. Dans l'onglet **Geometry**, saisissez les deux extrémités dans la section **Manual** (**A X**, **A Y**, **B X**, **B Y**), ainsi que **Slot width**.
4. Dans l'onglet **Heights**, définissez les trois hauteurs et **Stepdown**. Pour chaque hauteur, réglez **From** sur **Top of stock** (dessus du brut) et saisissez **Offset**.
5. Dans l'onglet **Heights**, cochez **Tilted plane (3+2)** pour une face indexée et saisissez **Tool axis A** et **Tool axis B**. Laissez **Plane origin X**, **Plane origin Y** et **Plane origin Z** à 0 : l'origine du plan est alors sur l'axe A. Le méplat à A0 et la rainure transversale ne nécessitent aucune inclinaison.
6. Dans l'onglet **Feeds**, saisissez **Feed** et **Plunge feed**.
7. Cliquez sur {{ <icon name="act-generate" /> }} **Generate**.

L'indexage de chaque opération :

| Opération | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Méplat A-90 | EM 1/4 | activé | -90 | 0 |
| Méplat A0 | EM 1/4 | désactivé | | |
| Méplat A90 | EM 1/4 | activé | 90 | 0 |
| Méplat A180 | EM 1/4 | activé | 0 | 180 |
| Rainure transversale A0 | EM 1/8 | désactivé | | |

La coupe de chaque opération (en pouces) :

| Opération | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Méplat A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Méplat A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Méplat A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Méplat A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Rainure transversale A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Laissez les autres paramètres à leurs valeurs par défaut. Une nouvelle opération a **Coolant** sur Flood, le programme écrit donc `M8`.

Trois faits expliquent ces nombres :

- **Le dessus du brut est le même sur chaque face.** Une opération inclinée mesure ses hauteurs le long de l'axe d'outil à partir de l'origine du plan. L'origine du plan est sur l'axe A et la boîte du brut est centrée sur cet axe, le dessus du brut est donc à 0.375 in de l'axe A sur les quatre faces. Chaque méplat utilise un décalage du fond différent.
- **Les extrémités de la rainure sont saisies dans le plan incliné.** Pour A-90, A90 et A 0 B 180, le X du plan est le X de la machine, le long de la barre. Utilisez l'étendue en X de cette face, avec Y réglé à zéro aux deux extrémités.
- **La face opposée à celle du dessus est A 0, B 180.** La page n'accepte pour **Tool axis A** que les valeurs de -90 à 90 ; un angle hors de `-90..90` est refusé par un message qui le nomme et renvoie à A 0, B 180. Saisissez A 0 et B 180 pour cette face. Le contrôle machine et le post-processeur lisent cette orientation comme A180.

Une opération inclinée accepte une géométrie saisie ou un modèle entier. Elle refuse une face ou une arête sélectionnée : "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un plan incliné ne peut pas encore indexer une sélection ; choisissez plutôt un modèle entier). C'est pourquoi cette pièce utilise des rainures saisies.

<a id="check-it"></a>

## Vérifiez le résultat

Cliquez sur {{ <icon name="act-show-paths" /> }} **Paths** et examinez chaque trajectoire d'outil : une passe le long de chacune des quatre faces, et une passe en travers du dessus.

Lorsque vous postez, CamCraft effectue ces contrôles sur le programme indexé :

- **Le contrôle machine.** Chaque angle A doit être dans la course déclarée par le fichier machine.
- **Le balayage à l'indexage.** Avant chaque indexage, le programme relève Z en haut de la course. Le contrôle s'assure que la pointe de l'outil reste hors du rayon que le brut et la pièce balaient quand A tourne, avec une marge de 5 mm. Il utilise la valeur `nose_to_axis` du fichier machine. Il ne connaît ni votre mandrin ni ses mors. Il doit aussi savoir où se trouve G54 par rapport à l'axe A. Cliquez sur la ligne **Machine** du réglage et cochez **This setup states its WCS origin from the rotary pivot**. X, Y et Z sont à 0 au départ : G54 Y0 Z0 est sur l'axe A dans cette tâche d'usinage, conservez donc ces valeurs. Sans cette option, le post-traitement est refusé (`rotary pivot not stated`).
- **Queue et porte-outil.** La queue de l'outil et le porte-outil sont contrôlés par rapport au brut et à la pièce le long des mouvements inclinés.

L'affichage du brut peut montrer l'enlèvement de matière par l'outil incliné. Le verdict sur le brut n'évalue pas un programme incliné. Une image issue de {{ <icon name="act-simulate" /> }} **Simulate** n'est pas un contrôle des entailles accidentelles dans la pièce. **Deviate** et le résultat du post-traitement signalent que le brut n'a pas été évalué. Le résultat du post-traitement indique :

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Cela signifie que le brut n'a pas été évalué. Ce n'est pas une validation. Le programme est quand même posté. La preuve pour cette pièce est le simulateur PathPilot et une passe à vide, ci-dessous. Voir [Contrôles](@/guide/multi-axis/checks.md).

## Poster le programme

Cliquez sur {{ <icon name="act-post" /> }} **Post** et enregistrez `first-4axis-part.nc`. La ligne d'état indique les cinq opérations et répète l'avertissement "did not judge" (non évalué). Pour obtenir un commentaire sur chaque bloc, cochez d'abord **Explain G-code (add a comment to each block)** sur la page Post.

Le programme commence en pouces, passe à T1 et effectue le premier indexage :

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Lisez-le dans cet ordre :

- **L'indexage.** `G53 G0 Z0` relève Z en haut de la course. Ensuite, `G0 A-90`, seul sur sa ligne, fait tourner la table. Aucun mot A ne figure sur un mouvement de coupe.
- **Les deux notes** avant le premier indexage indiquent à l'opérateur où G54 doit se trouver, et que le programme n'écrit aucun code de blocage de l'axe. La microARC 4 n'a pas de dispositif de blocage.
- **La coupe.** Après l'indexage, Z est la distance à partir de l'axe. À A-90, le centre de l'outil se déplace de X-0.9 à X-0.4 à Z0.355. La surface de la barre à Z0.375 est le dessus du brut.
- La broche reste en marche. Les quatre méplats utilisent T1 à 6000 rpm. Entre eux, le programme n'écrit aucun `M5`, aucun nouveau `S6000 M3` et aucun `M9`. Seul l'indexage relève Z au sommet de la course.

Chaque indexage amène sa face devant l'outil. Comparez les extrémités en X et la hauteur Z dans les deux lignes `G1` de chaque méplat. Y reste à zéro, car chaque passe suit le milieu de sa face. La position A 0, B 180 est postée sous la forme A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

La rainure transversale passe à T2. Le changement d'outil commence par `G30`, et un `G30` sans mot d'axe déplace chaque axe vers la position G30 mémorisée, A compris. L'opération indique donc de nouveau son indexage après le changement d'outil :

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

La rainure descend par pas de 0.010 in jusqu'à Z0.345, et le programme se termine avec Z au sommet de la course. Il n'écrit aucun `G30` et aucun mouvement de A à la fin. La dernière opération est à A0, donc la table reste à A0 :

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Validez-le dans le simulateur PathPilot

La simulation du brut de CamCraft ne juge pas ce programme : exécutez-le donc dans un simulateur PathPilot avant de passer sur la machine. Le PathPilot HUB de Tormach propose un simulateur 770MX.

1. Démarrez un simulateur 770MX. Dans les réglages de PathPilot, sélectionnez le microARC 4 comme 4e axe. Les documents Tormach du microARC 4 donnent les étapes.
2. Saisissez T1 et T2 dans la table d'outils, avec une longueur pour chacun.
3. Réglez G54 de sorte que le programme ait de la place : Z0 est le centre de la barre, et les coupes sont à environ Z0.36.
4. Chargez `first-4axis-part.nc` et exécutez-le.

Vérifiez les points suivants :

- Le programme se charge sans erreur et s'exécute jusqu'à `M30`.
- Il y a cinq lignes d'indexage, dans cet ordre : `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` est la ligne qui précède chaque indexage, et Z est au sommet de la course quand A tourne.
- A ne tourne que sur sa propre ligne. La position de A ne change pas pendant un mouvement `G1`.
- À chaque angle A, le méplat respecte l'étendue en X et la hauteur Z prévues pour cette face.

## Sur la machine

Le simulateur ne montre ni votre mandrin, ni vos longueurs d'outil, ni le sens dans lequel tourne votre table. Effectuez les étapes suivantes dans l'ordre :

1. **Vérifiez le sens de A.** En MDI, avec l'outil bien dégagé, exécutez `G0 A90` à partir de A0. Le côté de la barre qui était tourné vers vous (l'avant) doit venir sur le dessus. Si c'est l'arrière qui monte, arrêtez : le sens est inversé pour ce post-processeur. N'exécutez pas le programme.
2. **Vérifiez l'écrou de pince par rapport au mandrin.** Le méplat A90 est celui qui demande la plus grande portée vers le mandrin. Le centre de l'outil y atteint X-1 à Z0.357. Vérifiez le dégagement de l'écrou à cette position avec 1.5 in de barre hors des mors.
3. **Vérifiez le balayage avec Z en haut.** Déplacez Z en manuel jusqu'en haut (`G53 G0 Z0`) et assurez-vous que la pointe de l'outil et l'écrou ne touchent ni la barre, ni le mandrin, ni les mors pendant un tour complet de A. Le contrôle du balayage à l'indexage ne connaît que le brut et la pièce.
4. **Connaissez votre position G30.** Chaque changement d'outil va à la position G30 mémorisée, et A peut y tourner. Gardez le Z G30 mémorisé au sommet de la course, et assurez-vous que l'outil est dégagé de la pièce à la position A mémorisée.
5. **Faites d'abord une passe à vide.** Remontez G54 Z de 1 in et exécutez le programme avec les correcteurs d'avance et d'avance rapide réglés à une valeur basse, en mode bloc par bloc. Surveillez chaque ligne `G0 A`.
6. **Coupez.** Remettez ensuite G54 Z à sa valeur et coupez la pièce. Gardez une main sur l'arrêt d'avance (feed hold). À X-0.68 in, mesurez 0.712 in entre les méplats A-90 et A90. À X-0.35 in, mesurez 0.714 in entre les méplats A0 et A180.

<a id="what-the-post-refuses"></a>

## Ce que le post-processeur refuse

`tormach.cps` indexe A entre les opérations. Il poste aussi une opération qui fait tourner A pendant la coupe (4 axes continu, par exemple Rotary Parallel) : A continue de compter au-delà de 360, et les mouvements qui font tourner A s'exécutent en `G93`. Il refuse les cas suivants en les nommant et n'écrit aucun fichier :

| Cas | Le message de refus contient |
|---|---|
| A change à l'intérieur d'une opération, mais le fichier machine n'indique aucune vitesse pour A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continue de tourner dans le même sens au-delà de la course de A (A continue de compter, PathPilot ne le ramène pas à zéro) | `A counts on through 360` |
| Une inclinaison qu'un axe A autour de X ne peut pas réaliser (un basculement en B ou en C) | `the A axis about X cannot reach it` |
| Un angle A hors de la course indiquée dans le fichier machine | `is beyond the A axis travel` |
| Un arc dans une opération indexée | `arc on an indexed A` ... `the indexed frame posts lines only` |

La sortie 4 axes continu pour le microARC 4 est prise en charge. Quatre essais de mouvement écrits à la main dans le simulateur PathPilot confirment le comportement de la commande numérique. Le programme continu posté nécessite encore un passage au simulateur et une vérification sur le matériel. Exécutez lentement un programme continu en passe à vide avant de couper avec.

Autres limitations actuelles du travail indexé :

- L'opération au foret (Drill) n'accepte pas d'inclinaison : un trou sur une face latérale n'est donc pas un cycle fixe de perçage. Voir [Travail indexé](@/guide/multi-axis/indexed.md).
- La simulation du brut ne juge pas un programme incliné (voir ci-dessus).

## Images à ajouter

La capture de l'interface sans affichage (headless) est disponible. Les images suivantes du guide doivent encore être capturées et vérifiées :

- La barre, la boîte du brut et le décalage d'origine sur l'axe A.
- L'onglet Heights avec **Tilted plane (3+2)** coché pour Flat A90.
- Les cinq trajectoires d'outil avec **Paths** activé.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
