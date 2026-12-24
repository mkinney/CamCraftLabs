+++
title = "4 axes en continu : opérations sur table rotative"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow et Rotary Guided : travaux de finition et de dégrossissage sur une table rotative."
weight = 3
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

En usinage 4 axes en continu, la table rotative tourne pendant que l'outil coupe. Dans CamCraft, cela comprend cinq opérations **Rotary** : Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow et Rotary Guided. Les trois premières usinent une forme de révolution, telle qu'un arbre ou une ébauche de came. Rotary Flow usine la bande comprise entre des chaînes guides sélectionnées ; Rotary Guided exécute des passes sur la longueur de la pièce, orientées par des chaînes guides sélectionnées. Leurs paramètres, valeurs par défaut et refus figurent dans la référence [Opérations multiaxes](@/guide/multi-axis/operations-multiaxis.md) ; cette page traite de ce que la référence n'aborde pas : la relation entre l'axe et la machine, l'avance, les post-processeurs et un exemple détaillé.

## Comment l'axe est déterminé

Dans l'onglet Passes, **Rotation axis** déclare la direction de l'axe de l'opération. Sans axe d'opération, CamCraft utilise l'axe de la table rotative de la machine montée, passant par le décalage d'origine. Si aucun des deux n'est déclaré, il ajuste l'axe à partir du maillage. Le modèle doit concorder avec l'axe retenu. Une discordance est refusée avec un message qui la nomme.

Placez le décalage d'origine sur l'axe de la table rotative. Sur une table A autour de X, l'axe est orienté suivant X. La lettre écrite par le post-processeur dépend de la machine montée : A sur la Doosan DNM, la microARC 4 ou la HRT210, et C sur `millturn.mch`. Le contrôle machine au post-traitement évalue toujours la portée et la course.

## Avance d'un mouvement de table rotative

`tormach.cps` utilise l'avance en temps inverse (`G93`) pour les mouvements simultanés avec A autour de X. La durée d'un tel mouvement est la plus longue des deux suivantes : le temps nécessaire à l'outil pour parcourir la trajectoire écrite par le post-processeur à l'avance de l'opération, et le temps nécessaire à A pour tourner à la vitesse que déclare le fichier machine. Un mouvement qui ne fait tourner que A reste en `G94` avec F en degrés par minute. `G94` est rétabli avant chaque mouvement qui n'est pas une avance `G93` et à la fin de la section. Le fichier machine doit déclarer la vitesse de A (`max_normal_speed`), sinon le post-processeur refuse. [Votre premier programme 4 axes en continu](@/guide/getting-started/first-continuous-4axis-part.md) lit un tel programme ligne par ligne.

`haas.cps` utilise la même loi de temps pour un axe A autour de X, avec trois différences issues des manuels Haas. Un mouvement qui ne fait tourner que A est lui aussi un mouvement `G93` : en `G94`, la commande convertit F en une vitesse de A au moyen de Setting 34 (le diamètre de la pièce), que le post-processeur ne peut pas voir. Une avance rapide qui fait tourner A est un `G93 G1` à l'avance linéaire la plus élevée déclarée pour la machine, et non un `G0` : en avance rapide, les axes Haas arrivent à des instants différents. Le mot F vaut au plus 45000, la plus grande valeur de F en `G93` que le manuel Haas NGC autorise. Avec l'option **Use rotary brake codes**, M11 précède le premier mouvement `G93` et M10 suit le `G94`.

Les autres post-processeurs fournis écrivent un mot F simple, sans conversion en temps inverse ni en degrés par minute pour un mouvement avec rotation. Lorsque le fichier machine déclare la vitesse d'une table rotative, le contrôle machine évalue le mouvement par rapport à elle, et `fanuc-lathe.cps` refuse une avance rapide sur l'axe C quand la machine ne déclare aucune vitesse de C. Pour ces post-processeurs, une commande qui exige l'avance en temps inverse pour les mouvements simultanés ne peut pas utiliser le programme produit tel quel.

## Post-processeurs pour les mouvements continus de table rotative

Les post-processeurs avec sortie TCP écrivent une table rotative qui change de position pendant la coupe : `fanuc.cps` et `doosan-dnm.cps`. `tormach.cps` écrit sans TCP un axe A autour de X qui varie au sein d'une opération : il convertit lui-même chaque point dans le repère de la table, continue à compter A au-delà de 360 (PathPilot ne remet pas A à zéro après un tour) et écrit les mouvements qui font tourner A en temps inverse (`G93`), en respectant l'avance et la vitesse de A déclarée pour la machine. `haas.cps` écrit aussi sans TCP les mouvements continus avec A autour de X, selon les règles d'avance ci-dessus. Les post-processeurs qui ne prennent pas en charge ce mode le refusent. Voir [Machines, cinématique et TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Les opérations sur table rotative effectuent un contrôle de champ radial : la bande de la fraise par rapport à la peau ajustée, au brut et à la pièce, pour détecter les entailles non voulues dans la pièce. L'excédent d'un maillage importé plus grossier qu'annoncé est repris sur la surépaisseur, et au-delà, l'opération est refusée. Le brut est le solide de brut du réglage.

## Faces d'extrémité et mandrin

Rotary Parallel réalise la finition de tout le modèle, ce qui comprend ses deux faces d'extrémité, jusqu'à l'axe. Une barre sur une table rotative est tenue à une extrémité. Si le modèle se termine là où la barre se prolonge dans le mandrin, une passe sur cette face d'extrémité est une coupe à travers la barre. Rotary Parallel lit donc le brut. Lorsque le brut dépasse une extrémité du modèle de plus d'un diamètre d'outil, le centre de la boule ne va pas au-delà de cette extrémité : la face d'extrémité est laissée, et une note sur l'opération nomme cette extrémité. Lorsque le brut se termine avec le modèle, ou le dépasse d'un diamètre d'outil ou moins, la face d'extrémité est coupée jusqu'à l'axe. Donnez au brut la longueur de la barre réelle, afin que CamCraft voie la matière qui est présente, et validez un programme par une passe à vide. Aucun paramètre ne modifie cette règle.

Rotary Offset fait faire deux tours à la table rotative pour chaque niveau qui coupe. Le fichier microARC 4 fourni ne déclare aucune limite de course pour A et autorise un comptage continu de A. L'ancien refus lié à la course -360..360 ne s'applique plus. Un fichier machine personnalisé peut déclarer la course de A ; le post-processeur refuse un comptage au-delà de cette limite. Cela ne vérifie pas les réglages de la commande, les câbles ni les montages d'une machine réelle.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Une table rotative du côté droit de la table de la machine

Les tutoriels ([indexé](@/guide/getting-started/first-4axis-part.md) et [continu](@/guide/getting-started/first-continuous-4axis-part.md)) placent le mandrin à l'extrémité -X : X0 se trouve sur la face d'extrémité libre de la barre et la barre s'étend vers -X. Une microARC 4 peut aussi être placée du côté droit de la table. Le mandrin est alors à l'extrémité +X et la barre s'étend vers +X à partir de X0. Ce qui change :

1. **Fichier machine.** Le signe du vecteur `axis` de la table rotative correspond au sens de rotation de A (`assets/machines/AGENTS.md`). Du côté droit, l'unité est retournée bout pour bout, de sorte qu'un A positif fait tourner la pièce dans l'autre sens autour de l'axe +X de la machine. Montez **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Il s'agit du fichier du côté gauche `tormach-770mx-microarc4.mch` avec `"axis": [-1.0, 0.0, 0.0]` sur l'élément `arc4`. Le post-processeur Tormach inverse le signe de ses mots A pour ce fichier : une inclinaison de 90 degrés est écrite `G0 A-90` (comportement verrouillé par `a_reversed_a_vector_posts_the_angle_negated` dans `crates/app/tests/tormach_fourth_axis.rs`). Ne décidez pas d'après le seul côté de la table : décidez d'après la vérification en MDI ci-dessous.
2. **Orientation de la pièce.** Placez la face d'extrémité libre de la barre en G54 X0 et l'extrémité côté mandrin vers +X. Y0 et Z0 restent sur la ligne d'axe A comme auparavant. Placez le modèle et le brut de sorte que la barre s'étende de X0 vers +X, comme elle est posée sur la machine. Rotary Parallel laisse la face d'extrémité du modèle côté mandrin, désormais l'extrémité +X, quand le brut la dépasse de plus d'un diamètre d'outil ; la note de l'opération nomme l'extrémité. Donnez au brut la même longueur que la barre réelle.
3. **Vérifiez le sens de A sur la machine.** En MDI, avec l'outil bien dégagé, exécutez `G0 A90` à partir de A0. Si le côté tourné vers l'avant de la machine (-Y) vient sur le dessus, utilisez `tormach-770mx-microarc4.mch`. Si c'est l'arrière (+Y) qui monte, utilisez le fichier du côté droit. Relancez le post-traitement après un changement. N'exécutez pas le programme avant que cette vérification soit réussie.

**Ce que donne le post-processeur.** La pièce du [tutoriel indexé](@/guide/getting-started/first-4axis-part.md), retournée bout pour bout sur le côté droit avec le fichier du côté droit, donne au post-traitement le programme du côté gauche avec le signe de chaque mot X, Y, I et J changé. Les mots Z ne changent pas. Les mots A du côté gauche sont `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Du côté droit, ils sont identiques, mais la face située sous la barre donne `G0 A-180`. C'est la même position que A180, mais depuis A90 la table rotative tourne de 270 degrés dans l'autre sens, et non de 90 degrés. Z est à `G53 G0 Z0` avant chaque indexage. Le test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) verrouille ce comportement.

Cette page ne dispose pas encore d'un relevé sur simulateur pour un programme du côté droit, ni pour un paramètre PathPilot qui inverse aussi A. Si vous activez un tel paramètre sur la commande, A est inversé deux fois (une fois dans le post-processeur, une fois dans la commande) ; n'utilisez donc que l'un des deux, et validez-le avec la vérification en MDI ci-dessus et une passe à vide.

## Recette : finition d'un arbre sur une table A

1. Montez la machine Doosan DNM ou microARC 4, et son post-processeur.
2. Importez l'arbre avec son axe selon X, et placez le décalage d'origine sur la ligne d'axe de la table rotative.
3. Ajoutez **Rotary Offset** pour l'ébauche : réglez la valeur radiale **Stepdown** et les stations supérieure et inférieure.
4. Ajoutez **Rotary Parallel** avec l'outil boule, une hauteur de crête de 0.05, et les inclinaisons avant et latérale à zéro.
5. Exécutez les deux et lisez les refus, s'il y en a. Post-traitez avec le post-processeur Doosan.

Pour faire l'ébauche avec les mêmes passes que celles de la finition de la pièce, réglez une **Stepdown (radial)** dans l'onglet Passes d'une opération Rotary Parallel à la place de Rotary Offset, avec une valeur **Stock to leave** pour la finition. Elle coupe alors ses passes par niveaux, depuis le rayon extérieur du brut jusqu'à la surépaisseur de matière, et saute les mouvements qui ne feraient qu'une passe à vide. Terminez par la finition avec une seconde opération Rotary Parallel sans profondeur de passe. Voir [Profondeur de passe dans Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Choisissez **Rotary Flow** dans le groupe **Multi-axis** de l'application de bureau, ou créez une opération `rotary_flow` via MCP. Utilisez un outil à bout sphérique et sélectionnez des chaînes guides sur le modèle. Deux chaînes délimitent une bande ; trois ou plus usinent des bandes successives. Une seule chaîne hélicoïdale peut définir un tour complet. L'opération vérifie le balayage de la boule par rapport à la pièce. Ses options d'axe, ses paramètres et ses refus se trouvent dans la [référence de Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Pour faire dans une barre brute l'ébauche d'une pièce qui n'est pas ronde (un ovale, une pièce à lobes, une pale), réglez une **Stepdown (radial)** dans l'onglet Passes. L'opération coupe alors le même motif par niveaux, chacun maintenu à une profondeur de passe à l'intérieur du niveau supérieur, depuis le rayon extérieur du brut jusqu'à la surépaisseur de matière, et saute les mouvements qui ne feraient qu'une passe à vide. Une bande qui ne couvre pas tout le brut laisse à côté d'elle une paroi, que la queue d'outil peut heurter à un niveau profond : la simulation bloque alors le post-traitement. Faites ensuite la finition avec une seconde opération Rotary Flow sans profondeur de passe. Voir [Profondeur de passe dans Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Choisissez **Rotary Guided** dans le groupe **Multi-axis** de l'application de bureau, à côté de Rotary Flow, ou créez une opération `rotary_guided` via MCP. Utilisez un outil à bout sphérique et sélectionnez une ou plusieurs chaînes guides sur le modèle, par exemple une arête de cannelure d'une barre torsadée. Chaque passe parcourt la longueur de la pièce dans un seul sens, courbée comme les guides : les guides orientent les passes et ne délimitent pas la zone. Les passes couvrent tout le tour de la pièce ; une **Axial window** dans l'onglet Passes les restreint le long de l'axe.

Une recette détaillée pour une barre dont la torsion change de sens :

1. Montez la barre sur l'axe A comme pour Rotary Parallel, avec un brut rond qui l'englobe.
2. Ajoutez **Rotary Guided** avec un outil boule (par exemple une boule de 6 mm).
3. Dans l'onglet Geometry, sélectionnez les chaînes d'arêtes d'une seule cannelure : les arêtes qui longent la barre dans la direction des passes, et non les boucles d'extrémité (celles-ci sont pour Rotary Flow). Ctrl+clic ajoute chaque morceau de l'arête de la cannelure, et les étiquettes affichent **Guide 1**. Sélectionnez une seconde chaîne pour **Guide 2** là où la portée de la première le long de l'axe ne suffit pas ; les guides qui se recouvrent le long de l'axe doivent être torsadés de la même façon, sinon l'opération les refuse en les désignant par leur nom.
4. Réglez **Cusp height** (ou une valeur imposée de **Stepover**) et, pour n'usiner qu'une partie de la longueur, **Axial window**.
5. Générez. Les notes indiquent où la torsion change de sens ; l'axe A s'inverse à cet endroit. Post-traitez avec le post-processeur Tormach PathPilot : c'est celui que fixent le programme de référence de ce type d'opération et le cas du catalogue.

Pour faire l'ébauche de la barre avec les mêmes passes avant la finition, réglez une **Stepdown (radial)** dans l'onglet Passes d'une première opération Rotary Guided, avec une valeur **Stock to leave** pour la finition. Elle coupe les passes par niveaux, chacun maintenu à une profondeur de passe à l'intérieur du niveau supérieur, en partant du rayon extérieur du brut, et saute la passe à vide. Elle nécessite le brut du réglage et une fraise boule à coupe au centre. Faites ensuite la finition avec une seconde opération Rotary Guided sans profondeur de passe. Voir [Profondeur de passe dans Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Une boucle d'extrémité ou un autre guide qui revient en arrière le long de l'axe, deux guides en désaccord à une même station, un outil plat et une inclinaison avant ou latérale imposée sont refusés, et chacun est désigné par son nom. Les paramètres et la liste complète se trouvent dans la [référence de Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Non implémenté

- L'enroulement d'un dessin 2D (texte à graver ou motif) autour d'un cylindre. Engrave et Trace coupent dans des plans ; aucune opération ne déroule un dessin sur une table rotative.
- L'avance en temps inverse pour des configurations d'axes rotatifs quelconques. Les modes continus Tormach et Haas couvrent une table A autour de X.
- Un paramètre pour une limite axiale de Rotary Parallel. Seul le brut détermine quelle face d'extrémité est laissée.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
