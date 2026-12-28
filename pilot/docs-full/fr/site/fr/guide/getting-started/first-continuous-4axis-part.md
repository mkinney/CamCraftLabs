+++
title = "Votre premier programme 4 axes continu"
description = "Préparez, postez et exécutez en passe à vide un programme Rotary Parallel sur la Tormach 770MX et le microARC 4, avec l'axe A en rotation pendant les mouvements d'avance."
weight = 7
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Ce guide mène un petit travail du début à la fin sur une **Tormach 770MX** avec une table rotative **microARC 4** : une passe Rotary Parallel le long d'une barre ronde. L'usinage est en 4 axes *continu* : l'axe A tourne à l'intérieur de l'opération, et sur certains mouvements d'avance il tourne en même temps que X, Y et Z. Pour l'usinage *indexé*, où A s'arrête avant chaque coupe, voir [Votre première pièce 4 axes](@/guide/getting-started/first-4axis-part.md).

**Exécutez ce programme en passe à vide avant de couper une barre avec.** Le guide passe par un essai dans le simulateur PathPilot et une passe à vide sans barre dans le mandrin, et seulement ensuite une coupe. Ces deux essais prouvent ce qu'un programme continu doit prouver en premier : que la commande numérique lit les mots A, les avances `G93` et le retour à `G94` tels que le post-processeur les a écrits.

La barre se prolonge au-delà du modèle jusque dans les mors du mandrin. Rotary Parallel laisse donc la face d'extrémité du modèle côté mandrin : une passe descendant sur cette face serait une coupe à travers la barre. Voir [La face d'extrémité côté mandrin](#the-chuck-side-end-face).

La sortie continue de `tormach.cps` a été écrite à partir de quatre mouvements d'essai dans le simulateur PathPilot. Aucun programme complet n'a encore été exécuté dans le simulateur ni sur une machine.

Vous avez besoin du fichier machine `tormach-770mx-microarc4.mch` et du post-processeur `tormach.cps`. Les deux sont fournis avec CamCraft, sous la forme de la machine `Tormach 770MX + microARC 4` et du post-processeur `Tormach PathPilot`.

Fichiers d'accompagnement dans le dépôt :

- `examples/first-continuous-4axis-part.camproj` : le projet terminé.
- `examples/models/first-continuous-4axis-part.obj` : le modèle.
- `examples/first-continuous-4axis-part.nc` : le programme que le projet poste. Chaque extrait de G-code de cette page est copié de ce fichier.

Ouvrez le projet dans l'application avec **Open**, ou post-traitez-le depuis la [ligne de commande](@/guide/automate/cli.md) :

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

La procédure place le mandrin du côté gauche de la table. Pour une table rotative du côté droit, voir [Une table rotative du côté droit de la table de la machine](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Le travail et le maintien de la barre

Le brut est une barre ronde de 3/4 in dans le mandrin du microARC 4, avec 2 in hors des mors. Le modèle est un simple cylindre, de 0.680 in de diamètre et 1.25 in de long, à l'extrémité libre de la barre. Une seule opération, une passe Rotary Parallel avec une fraise en bout à bout sphérique de 1/8 in, assure la finition du modèle.

![Vues de côté et d'extrémité de la barre dans le mandrin : G54 X0 sur la face d'extrémité libre, Y0 et Z0 sur l'axe A, et le modèle en contour tireté.](../../../guide-pictures/first-continuous-4axis-setup.svg)

L'axe de la barre est l'axe X, car le microARC 4 tourne autour de X. Le décalage d'origine G54 est à l'extrémité libre de la barre, sur l'axe A.

## Machine, post-processeur et unité

1. **Montez la machine.** Dans le navigateur, cliquez sur la ligne **Machine**. Dans la liste **Library**, choisissez `Tormach 770MX + microARC 4`.
2. **Choisissez le post-processeur.** Dans le navigateur, cliquez sur la ligne **Post** et choisissez `Tormach PathPilot` dans la liste.
3. **Réglez l'unité.** Sur la même page, à la ligne **Program units**, choisissez **Inches**. Ce programme commence par `G20`.

Le fichier machine indique quatre choses au sujet de l'axe A. Comparez chacune d'elles avec votre machine avant de vous fier à un programme :

| Dans le fichier machine | Valeur | Ce qui l'utilise |
|---|---|---|
| Table rotative A autour de X | `axis` 1, 0, 0 | L'axe ajusté par l'opération doit être sur cette droite. La lettre postée est A. |
| Course de A | Non indiquée | Le fichier fourni permet un comptage continu de A. Il ne donne aucune limite de position de A pour la vérification machine ni pour le post-processeur. |
| `nose_to_axis` | 10.6 (pouces) | Le [contrôle du balayage à l'indexage](@/guide/multi-axis/checks.md). C'est la distance catalogue entre le nez de broche et l'axe A, avec Z en haut. |
| A `max_normal_speed` | 360 (degrés par minute) | Le post-processeur limite chaque rotation de A à cette vitesse. Un fichier machine sans vitesse pour A est refusé. |

La vitesse de A de 360 degrés par minute est celle à laquelle le simulateur PathPilot a exécuté les mouvements d'essai. Ce n'est pas une valeur de Tormach. La course de A n'est indiquée ni dans le fichier fourni ni dans ce projet d'exemple. Cela ne vérifie ni les réglages de PathPilot ni les câbles et les montages de la machine. Si votre machine a d'autres valeurs, modifiez une copie du fichier machine : voir [Types de machines](@/guide/check-and-post/machines.md).

## Modèle, brut et décalage d'origine

1. **Importez le modèle.** Choisissez **File** > **Import model…** et sélectionnez `examples/models/first-continuous-4axis-part.obj`. Un fichier OBJ n'a pas d'unité et CamCraft lit ses nombres comme des millimètres. L'axe du modèle est l'axe X. Son extrémité libre est à X 0 et l'axe passe par Y 0, Z 0.
2. **Définissez le brut.** Ouvrez le menu du groupe **Setup** (cliquez sur son nom sous les boutons) et choisissez {{ <icon name="tree-stock" /> }} **Stock**. Choisissez **Box** et **Fixed size**. Saisissez **Length (X)** 2, **Width (Y)** 0.75 et **Height (Z)** 0.75, puis, sous **Position and rotation**, **X center** -1, **Y center** 0 et **Z bottom** -0.375. Chaque valeur s'applique quand vous quittez son champ. La boîte correspond aux 2 in de barre qui dépassent des mors. Un brut Cylinder est toujours orienté suivant Z, il ne peut donc pas représenter une barre suivant X.
3. **Vérifiez le décalage d'origine.** Cliquez sur {{ <icon name="tree-wcs" /> }} **Origin**. Laissez **X origin**, **Y origin** et **Z origin** à 0.

Vous n'indiquez pas à CamCraft où se trouve la table rotative. Une opération sur table rotative ajuste l'axe de révolution d'après le modèle, et cet axe doit être sur la ligne de l'axe A de la machine. Le post-processeur fait ensuite tourner chaque point autour du décalage d'origine. Par conséquent, G54 Y0 et Z0 doivent être sur la ligne autour de laquelle tourne la table. Sur la machine :

- Réglez G54 X0 sur la face de l'extrémité libre de la barre.
- Trouvez la ligne d'axe A en Y : mesurez au comparateur les deux côtés d'une barre ronde serrée dans le mandrin et prenez le milieu. Réglez-y G54 Y0.
- Trouvez la ligne d'axe A en Z : affleurez le dessus de la barre et soustrayez son rayon, 0.375 in. Réglez-y G54 Z0. Z0 est le centre de la barre, et non son dessus.
- Vérifiez-la : faites tourner A de 180 degrés et mesurez de nouveau la barre au comparateur. Si les deux lectures sont différentes, la barre ne tourne pas rond dans le mandrin, et la moitié de la différence est l'erreur de votre ligne d'axe.
- Réglez A sur 0 à la position de votre choix. Cette tâche d'usinage n'a aucune fonction qui exige un angle particulier, mais le premier mouvement de A du programme est absolu.

## L'outil

Utilisez une fraise en bout à bout sphérique de 1/8 in. Son bout arrondi suit les points de contact radiaux de la passe. Rotary Parallel calcule aussi des trajectoires avec une fraise en bout plate ou une fraise torique, mais un tel programme ne peut pas encore être post-traité : le brut qu'il laisse n'est pas mesuré. Pour une pièce que vous voulez couper, utilisez l'outil à bout sphérique.

Cliquez sur {{ <icon name="tools" /> }} **Tools**, puis sur **New...** et **New tool…**. Réglez **Type** sur **Ball nose** et saisissez ces valeurs :

| Champ | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avance (in/min) | 8 |

Choisissez **Add tool**. La vitesse et les avances de ce projet sont les valeurs de l'exemple. Elles ne constituent pas une recommandation pour votre machine, votre outil ou votre matière.

La goujure est plus longue que le rayon de la barre, 0.375 in, parce que l'outil descend le long de la face de l'extrémité libre jusqu'à la ligne d'axe A. Voir [Vérification](#check-it).

## L'opération

Ajoutez une opération {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** depuis le groupe **Multi-axis** du ruban. Réglez son champ **Tool** sur `BN 1/8`, la fraise en bout à bout hémisphérique, et son champ **Source** sur le modèle, `first-continuous-4axis-part`. Cliquez sur **Rename**, saisissez `Journal` et choisissez **Apply name**. Réglez ensuite ces valeurs :

| Onglet | Réglage | Valeur |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (désactivez **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | activé |

Cliquez sur {{ <icon name="act-generate" /> }} **Generate**.

Ces points expliquent les valeurs :

- **Le dégagement est un rayon.** Rotary Parallel interprète **Clearance Z** comme une distance à partir de l'axe de la barre. 0.875 in se situe à 1/2 in à l'extérieur de la peau de la barre. L'outil sort jusqu'à ce rayon avant que A ne tourne entre deux passes.
- **Le haut et le bas conservent toute la barre.** **Bottom Z** est le point le plus bas où l'outil touche la barre dans sa position. À -0.375, les passes font tout le tour de la barre. Un Bottom Z au-dessus de l'axe limite la coupe à l'arc supérieur de la barre.
- **La tolérance et la prise de passe latérale sont grossières.** Elles gardent le programme court (2871 lignes) pour un premier essai. Elles ne donnent pas une bonne surface.

Ces points distinguent les autres opérations en continu :

- **Rotary Contour** coupe des anneaux autour d'une barre qui se tient debout sur son axe. Elle refuse une barre couchée suivant X et renvoie à Rotary Parallel.
- **Rotary Offset** réalise l'ébauche en anneaux autour de la barre. Chaque niveau qui coupe demande deux tours de A. Le fichier machine fourni autorise désormais un comptage continu de A, de sorte que l'ancien refus pour la course -360..360 ne s'applique plus. Ce guide utilise Rotary Parallel pour sa passe de finition. Aucune exécution de Rotary Offset sur machine n'est établie ici.
- Aucune opération n'enroule un dessin (du texte ou un motif de rainures) autour d'un cylindre. Voir [4 axes en continu](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Vérifiez le résultat

Cliquez sur {{ <icon name="act-show-paths" /> }} **Paths** et examinez la trajectoire d'outil. L'image ci-dessous montre chaque mouvement du programme post-traité, avec X le long de la barre et l'angle A vers le haut de la page.

![Chaque mouvement du programme, déroulé : des passes en avance qui longent la barre à un angle A donné, font tourner A en travers de la face de l'extrémité libre et reviennent à un autre angle, avec des déplacements rapides à l'extrémité côté mandrin.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Les mouvements en avance forment des passes le long de la barre. Une passe longe la barre à un angle A donné. À l'extrémité libre, elle dépasse le bout du modèle, fait tourner A en travers de la face d'extrémité et revient à un autre angle. À l'extrémité côté mandrin, l'outil s'arrête à X-1.25, sort jusqu'au rayon de dégagement, y fait tourner A par petits pas en déplacements rapides, puis revient.

**La face de l'extrémité libre.** À l'extrémité libre, les passes dépassent le modèle de 1/16 in (le rayon de l'outil), et l'outil y descend le long de la face d'extrémité jusqu'à la ligne d'axe A : le programme comporte des mouvements en avance à X0.0625 avec Z inférieur à 0. C'est une passe à vide, car le brut s'arrête à X0.

<a id="the-chuck-side-end-face"></a>

### La face d'extrémité côté mandrin

Côté mandrin, le brut se prolonge de 3/4 in au-delà du modèle, jusque dans les mors. Une passe descendant le long de cette face d'extrémité créerait une gorge de 1/8 in de large, de la peau de la barre jusqu'à son centre, et la pièce se détacherait de la barre. Rotary Parallel tient compte du brut et n'usine pas cette face d'extrémité. Le programme n'a aucun mouvement en avance au-delà de X-1.25, et à X-1.25 l'outil reste au rayon du modèle. L'opération le signale dans une note, en millimètres :

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

La règle est la suivante. Lorsque le brut se prolonge au-delà d'une extrémité du modèle de plus d'un diamètre d'outil, le centre de la sphère ne dépasse pas cette extrémité du modèle. La moitié de la sphère la dépasse, et à cet endroit elle ne coupe pas plus profond que la surface du modèle. Lorsque le brut s'arrête avec le modèle, ou se prolonge d'un diamètre d'outil ou moins, la face d'extrémité est coupée jusqu'à la ligne d'axe, comme à l'extrémité libre.

L'opération a une seconde note. Elle indique que les passes font tout le tour de la barre ; la machine doit donc faire faire à la pièce un tour complet de A :

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft ne connaît que le brut que vous définissez. Donnez au brut la même longueur que la barre qui dépasse des mors. Si le brut s'arrête là où le modèle s'arrête, CamCraft y voit une passe à vide et le programme coupe à travers la barre.

Lorsque vous lancez le post-traitement, CamCraft effectue aussi ces vérifications :

- **La vérification machine.** Si un fichier machine indique une course de A, chaque angle A doit être dans cette course. Le fichier fourni et cet exemple n'indiquent aucune course de A ; cette vérification ne fournit donc aucune limite de position pour A.
- **La vérification radiale.** La fraise est comparée au modèle pour détecter les entailles lorsque l'opération est générée.

L'affichage du brut peut montrer l'enlèvement de matière pendant que la pièce tourne. Le verdict sur le brut n'évalue pas un programme avec table rotative. Une image issue de {{ <icon name="act-simulate" /> }} **Simulate** n'est pas une vérification des entailles. **Deviate** et le résultat du post-traitement signalent que le brut n'a pas été évalué. Le résultat du post-traitement commence ainsi :

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

C'est une indication que le brut n'a pas été évalué. Ce n'est pas une validation. Le programme est tout de même post-traité. Voir [Vérifications](@/guide/multi-axis/checks.md).

## Poster le programme

Cliquez sur {{ <icon name="act-post" /> }} **Post** et enregistrez `first-continuous-4axis-part.nc`. Le programme commence comme un programme indexé : Z monte en haut de sa course, et A va à son premier angle sur sa propre ligne.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Après le premier mouvement de A, Z est la distance à partir de la ligne d'axe A. La première passe est à Z0.3399, le rayon du modèle. Un mouvement qui ne fait pas tourner A est un mouvement `G94` ordinaire : son mot F est en pouces par minute.

### Un mouvement qui fait tourner A avec X, Y et Z : G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Le post-processeur écrit `G93` sur le premier mouvement en avance qui fait tourner A en même temps que X, Y ou Z. `G93` est l'avance en temps inverse : le mot F n'est pas une vitesse. C'est 1 divisé par la durée du mouvement en minutes, et chaque ligne `G93` a son propre mot F.

- `F7.347` correspond à 1/7.347 minute, soit environ 8.2 secondes, pour un mouvement de 1.089 in. C'est l'avance de 8 in/min de l'opération.
- Un mouvement court a un grand mot F. `F812.641` est un mouvement de 0.07 seconde. Un grand mot F en `G93` n'est pas une vitesse élevée.

Le post-processeur utilise `G93` à cause de ce que le simulateur PathPilot a fait avec l'autre mode. En `G94`, `G1 X4 A180 F20` a pris 12 secondes : la commande a appliqué F à la seule distance X, Y, Z, et A a suivi dans le même temps (relevé Hub 2). Un mouvement avec une petite distance X, Y, Z et une grande rotation de A ferait alors tourner A aussi vite que la courte distance le permet. Avec `G93`, le post-processeur indique la durée de chaque mouvement. Le simulateur a accepté `G93` et a exécuté `G93 G1 X4 A180 F5` en 12 secondes, soit 1/5 minute (relevé Hub 3).

### La limite de vitesse de A, et un mouvement qui ne fait tourner que A

Le post-processeur donne à chaque mouvement la plus longue de deux durées : le temps que met l'outil à parcourir sa trajectoire à l'avance de l'opération, et le temps que met A à tourner à la vitesse de A du fichier machine. La borne de longueur de trajectoire inclut la trajectoire courbe par rapport à la pièce entre les mots XYZ et A arrondis. L'arrondi rend un mouvement plus lent, et non plus rapide.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Ces mouvements sont sur la face d'extrémité libre, où la trajectoire est courte et la rotation de A est grande. La vitesse de A fixe la durée : de A186.086 à A183.75, il y a 2.336 degrés, et 2.336 x 154.109 font 360 degrés par minute.
- `G94` est seul sur sa ligne avant un mouvement qui n'est pas une avance `G93`.
- `G1 A182.334 F360` ne fait tourner que A. Il reste en `G94`, et son mot F est en degrés par minute : dans le simulateur, `G1 A180 F360` a pris 30 secondes (relevé Hub 4).
- `G93` est sur le mouvement suivant qui fait tourner A avec X, Y ou Z.

### A continue de compter

Le même extrait passe par 180 degrés : A182.334, A180, A178.582. Le post-processeur n'écrit pas A-177.666 pour l'angle qui précède 180. Dans le simulateur, depuis A350, le mouvement `G1 A10 F360` a fait revenir A en arrière de 340 degrés et s'est arrêté à 10 (relevé Hub 1) : PathPilot lit A comme un simple nombre de degrés. Il ne repart pas à zéro à 360 et il ne prend pas le plus court chemin. Chaque mot A est donc l'angle le plus proche du précédent, et le compte continue au-delà de 180 et au-delà de 360.

![Le mot A de chaque ligne du programme : il reste entre -85.741 et 265.687 degrés ; l'échelle du graphique n'est pas une limite de la machine, et les lignes en G93 sont marquées en dessous.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Dans ce programme, A reste entre -85.741 et 265.687 degrés. Un programme qui tourne au-delà d'une limite d'un fichier machine personnalisé est refusé. Le fichier fourni n'a pas de telle limite pour A. Le post-processeur n'écrit pas de déroulement à l'intérieur d'une opération.

### La fin de l'opération

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` revient avant la dernière avance rapide, donc aucune opération ne se termine en `G93`. Le programme se termine avec Z en haut de course et A à son dernier angle, 265.686. L'opération suivante d'un programme plus long relève Z et indique son propre premier A entre -180 et 180.

<a id="what-the-post-refuses"></a>

## Ce que le post-processeur refuse

`tormach.cps` refuse les cas suivants en les nommant et n'écrit aucun fichier :

| Cas | Le message de refus contient |
|---|---|
| A change à l'intérieur d'une opération, mais le fichier machine n'indique aucune vitesse pour A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A tourne au-delà de la course de A indiquée dans un fichier machine personnalisé | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arc, un cycle fixe ou un mouvement de palpeur qui ferait tourner A | `the post writes a turning A on straight G0 / G1 moves only` |
| Un mouvement qui fait tourner A depuis un point de départ que le post-processeur ne connaît pas | `its path and time cannot be judged` |
| Un mouvement qui fait tourner A et ne peut pas être découpé assez finement pour rester sur sa trajectoire | `still bows` |
| Une inclinaison qu'un axe A autour de X ne peut pas réaliser (un basculement en B ou en C) | `the A axis about X cannot reach it` |

L'avant-dernière ligne concerne la trajectoire entre deux points. La machine déplace X, Y et Z en ligne droite pendant que A tourne, de sorte que l'outil ne traverse pas la pièce en ligne droite. Le post-processeur découpe chaque mouvement de ce type en mouvements plus courts jusqu'à ce que l'erreur soit inférieure à 0.0002 in. C'est pourquoi le programme contient de nombreuses lignes `G93` courtes.

Un refus n'est pas une erreur dans votre projet. Il indique que le post-processeur ne peut pas écrire un programme sûr pour ce cas. Voir [Lire un refus](@/guide/reference/refusals.md).

## Validez-le dans le simulateur PathPilot

Exécutez le programme dans un simulateur PathPilot avant de l'exécuter sur la machine. Le PathPilot HUB de Tormach propose un simulateur 770MX.

1. Démarrez un simulateur 770MX. Dans les réglages de PathPilot, activez le 4e axe. Les quatre mouvements d'essai ont été exécutés avec PathPilot v2.14.4 et le type de 4e axe `4" 4th Axis`. Les documents de Tormach sur le microARC 4 donnent les étapes pour la machine.
2. Saisissez T1 dans la table des outils, avec une longueur.
3. Réglez G54 de façon que le programme ait de la place : Z0 est l'axe de rotation de A, et l'outil descend de Z0.875 jusqu'à un peu en dessous de Z0.
4. Chargez `first-continuous-4axis-part.nc` et exécutez-le.

Vérifiez les points suivants. Pour signaler un résultat, ouvrez un nouveau ticket (issue) avec les versions de CamCraft et de PathPilot, le programme utilisé et ce que vous avez observé :

- Le programme se charge sans erreur sur une ligne `G93` ou `G94`, et s'exécute jusqu'à `M30`.
- À la ligne 2686, la position de A est 180. Sur les lignes qui la précèdent, A vaut 183.75 et 182.334. Sur les lignes suivantes, il descend à 178.582 et 176.25. Il ne passe pas par 0.
- La position de A reste entre -85.741 et 265.687.
- La ligne 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, prend environ 8 secondes.
- Après le programme, la commande est en `G94`.

## Sur la machine : bloc par bloc, puis une passe à vide

Le simulateur ne montre pas votre mandrin, la longueur de votre outil ni le sens dans lequel tourne votre table. Réglez le décalage d'origine avec la barre dans le mandrin, comme ci-dessus. Retirez ensuite la barre et effectuez les étapes suivantes dans l'ordre.

1. **Vérifiez le sens de A.** Mettez une barre ou un index (repère visuel) dans le mandrin pour cette étape seulement. En MDI, avec l'outil bien dégagé, exécutez `G0 A90` depuis A0. Le côté qui vous faisait face (l'avant) doit venir en haut. Si c'est l'arrière qui monte, arrêtez : le sens est inversé pour ce post-processeur. N'exécutez pas le programme.
2. **Videz le mandrin.** Le programme va à X-1.25, et les mors sont à X-2. Assurez-vous que l'écrou de la pince passe sans toucher le corps du mandrin ni les mors à cette position X, avec l'outil au rayon de la barre.
3. **Connaissez votre position G30.** Le changement d'outil se fait à la position G30 mémorisée, et A peut y tourner. Gardez le Z de G30 mémorisé en haut de course.
4. **Exécutez le début bloc par bloc.** Réglez à une valeur basse les correcteurs d'avance et d'avance rapide. Avancez ligne par ligne jusqu'à la première ligne `G93` (ligne 255). Vérifiez que `G53 G0 Z0` relève Z avant `G0 A44.604`, et que chaque avance rapide entre deux passes est à Z0.875.
5. **Exécutez tout le programme en passe à vide.** Gardez le mandrin vide et les correcteurs à une valeur basse, avec une main sur l'arrêt d'avance. Vérifiez que la position de A passe par 180 sans saut près de la ligne 2686.
6. **Ne coupez qu'après une passe à vide réussie.** Si l'une des étapes ci-dessus ne s'est pas déroulée comme décrit, arrêtez : ne mettez pas de barre dans le mandrin pour ce programme.

Si chaque étape se déroule comme décrit, votre machine lit le A continu, `G93` et `G94` tels que le post-processeur les écrit. Veuillez consigner la version de PathPilot et le résultat dans un nouveau ticket (issue), avec la version de CamCraft et le programme utilisé.

## Avant de couper la barre

Le programme laisse la face d'extrémité côté mandrin, il ne coupe donc pas la barre de part en part. Aucun programme continu complet n'a encore été usiné sur une machine. Les points suivants restent à votre charge :

- Le brut du projet doit être la barre qui se trouve dans le mandrin : 3/4 in de diamètre, 2 in hors des mors, avec son extrémité libre à G54 X0. Avec une barre plus longue ou plus grosse, modifiez le brut et générez à nouveau.
- La passe enlève 0.035 in sur le rayon de la barre en une seule coupe. Une passe qui commence à X-1.25 débute par une plongée dans la peau de la barre.
- La vitesse et les avances sont les valeurs de l'exemple. Ce ne sont pas des recommandations.
- Exécutez la première coupe avec les correcteurs à une valeur basse et une main sur l'arrêt d'avance.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
