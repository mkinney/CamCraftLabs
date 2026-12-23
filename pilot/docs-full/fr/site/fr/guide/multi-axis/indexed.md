+++
title = "Usinage indexé : 3+1 et 3+2"
description = "Tournez la table rotative à un angle fixe, puis coupez avec des opérations 3 axes ordinaires."
weight = 2
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

L'usinage indexé maintient les axes rotatifs immobiles pendant que l'outil coupe. L'outil ou la pièce est maintenu dans une même orientation pendant toute l'opération ; la coupe elle-même est donc un usinage 3 axes ordinaire. Utilisez-le pour plusieurs faces d'une même pièce en un seul réglage, pour atteindre une face inclinée et pour employer des outils plus courts sur des fonctions profondes.

CamCraft propose une seule option pour les deux types : le groupe **Tilted plane (3+2)** d'une opération plane. Ce n'est pas un mode machine distinct.

## Mise en œuvre

1. Montez un fichier machine avec la table rotative dont vous avez besoin (voir la [liste des fichiers fournis](@/guide/multi-axis/_index.md)).
2. Ajoutez une opération plane. Les suivantes acceptent l'inclinaison : Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer et Circular. Le perçage, les opérations 3D et multiaxe, le tournage, Trochoidal Slot, Probe et Plasma n'en ont pas.
3. Dans ses propriétés, cochez **Tilted plane (3+2)**. Réglez **Tool axis A** et **Tool axis B** (en degrés) ainsi que **Plane origin** X, Y et Z (le point d'ancrage du plan de coupe, en mm dans le repère global). A est limité à -90..90 et B à -180..180 à la création de la commande ; toute autre valeur est refusée. C est laissé à la machine.
4. Chaque mouvement de l'opération conserve cette unique pose. Les sélections, les décalages et les limites de l'opération sont lus dans le plan incliné, avec les X et Y propres au plan.

Chaque opération porte sa propre inclinaison, un même réglage peut donc contenir plusieurs indexages : réglez une inclinaison différente sur chaque opération. Changer l'inclinaison est une modification de paramètre ordinaire et annulable.

**3+1** est une inclinaison avec A réglé et B à zéro sur une machine à une seule table A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** règle à la fois A et B sur une machine à deux axes rotatifs (`tilthead.mch`).

## Le décalage d'origine à chaque indexage

Sur une machine à table rotative, le décalage d'origine est placé dans le repère du réglage, et le post-processeur indexé fait tourner la table autour de la ligne d'axe de la table rotative. `tormach.cps` et `haas.cps` écrivent leur trajectoire inclinée dans le repère indexé ; les Y0 et Z0 du décalage d'origine doivent donc se trouver sur la ligne d'axe A ; chacun le signale dans une note au premier indexage. La vérification du balayage à l'indexage fait la même hypothèse : l'origine du système de coordonnées pièce (WCS) se trouve sur la ligne de la table rotative. Un réglage dont l'origine WCS est ailleurs (un premier côté avec son point zéro sur le dessus du brut) indique à quelle distance du pivot se trouve l'origine, et la vérification mesure à partir de là ([Balayage à l'indexage](@/guide/multi-axis/checks.md#index-swing)).

La façon dont un indexage est post-traité dépend du post-processeur :

- `tormach.cps` écrit A seul, sous la forme `G0 A..` après un retrait au Z de sécurité de la machine, au début d'une section. Sur une face indexée, il n'écrit aucun mot A sur un mouvement de coupe. Il refuse une inclinaison B ou C, un A au-delà de la course indiquée, un arc sous une inclinaison (une trajectoire inclinée est faite de cordes), un mouvement autre qu'un `G0` / `G1` en ligne droite qui fait tourner A, et une inclinaison sur une machine sans A autour de X. Un A qui tourne à l'intérieur d'une opération est écrit en `G93` (voir [4 axes continu](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` écrit A de la même façon, sous la forme `G53 G0 Z` jusqu'au Z de sécurité de la machine puis `G0 A..` seul, au début d'une section, avec `M11` avant et `M10` après lorsque l'option **Use rotary brake codes** est activée. Il ramène A à 0 à la fin du programme. Il refuse une inclinaison B ou C, un A au-delà de la course indiquée, un arc, un cycle fixe ou un mouvement de palpeur sur un A indexé ou un mouvement de ce type qui fait tourner A, un A qui tourne à l'intérieur d'une opération sur une machine qui n'indique aucune vitesse pour A, et une inclinaison sur une machine sans A autour de X. Un A qui tourne à l'intérieur d'une opération est écrit en `G93` (voir [4 axes continu](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` et `doosan-dnm.cps`, lorsque `machine.rtcp` vaut true, activent `G43.4` et écrivent les angles (voir [Machines, cinématique et TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` prend en charge le travail indexé AC table-table avec des données de pivot mesurées. Il refuse tout mouvement rotatif simultané. N'utilisez le tourillon d'exemple qu'après avoir remplacé ses cotes inventées par des valeurs mesurées.
- Les autres post-processeurs refusent l'inclinaison.

## Un DXF dans un réglage 3+2

Lorsqu'un deuxième réglage reprend le brut du modèle et le tourne avec un alignement de pièce (par exemple A -90), l'ancienne face supérieure du brut se trouve sur le côté. `import_dxf` dans ce réglage pose le profil sur le plan supérieur propre au réglage : la hauteur est le Z le plus haut du brut tourné dans le repère du réglage, c'est-à-dire le dessus du brut que `get_job` affiche. Le plan doit être horizontal dans le repère du réglage, la rotation se fait donc autour de Z uniquement. L'origine XY et la rotation autour de Z sont celles du brut avant l'alignement, l'alignement ne déplace donc pas le profil. Un brut de modèle incliné sans alignement qui explique l'inclinaison, ainsi qu'un brut dont la hauteur du dessus n'est pas une valeur finie, sont refusés, et le message les nomme. `import_svg`, `insert_text` et `insert_outline_text` indiquent la même raison lorsque le brut n'a pas de dessus plat. Un brut droit et chaque réglage 3 axes ordinaire conservent leur placement.

## Ce qui est vérifié

- La vérification machine au post-traitement : une inclinaison sur une machine qui ne déclare aucun axe rotatif inclinant, un angle hors de la course d'un axe rotatif et une pose hors de portée du seul axe rotatif de la machine sont chacun nommés et bloquent le post-traitement.
- La compensation de fraise côté commande ne s'applique pas à un 2D Contour incliné : choisissez **In computer**.
- La queue de l'outil et le porte-outil par rapport à la pièce et aux montages le long des mouvements inclinés.
- Le débattement à l'indexage : voir [Vérifications](@/guide/multi-axis/checks.md).

![Exemple CamCraft non sûr de surfaçage indexé avec des avertissements d'entaille sur une pièce à usiner rectangulaire](../../../images/guide/op-indexed-3plus2.png)

**Exemple non sûr. Ne pas post-traiter ni usiner.** La capture d'écran montre une ancienne trajectoire pour `Indexed Face1` dans `examples/guide-multiaxis.camproj`. Elle affiche **30 avertissements d'entaille** là où la fraise pénètre dans la surface de finition protégée et **1 avertissement de premier déplacement rapide trop bas**. Après un changement d'outil, le premier déplacement rapide peut traverser n'importe quelle partie du brut. Sur la capture d'écran, le coin le plus haut se trouve à 11.114 mm de l'origine du plan le long de l'axe d'outil incliné, et la hauteur de dégagement n'est que de 10 mm le long de cet axe.

L'opération enregistrée règle désormais la hauteur de dégagement à 34 mm et Top Z à 30 mm, avec une profondeur de passe de 1.5 mm. Dans la référence de hauteur de l'opération, le coin le plus haut du brut est à 31.114 mm. La première coupe enlève au plus 1.114 mm de brut, et la hauteur de dégagement est au-dessus de ce coin. La trajectoire régénérée présente encore **51 avertissements d'entaille** là où elle traverse la surface de finition protégée. Post refuse le projet tant que ces avertissements subsistent.

Pour un réglage d'usinage, placez la hauteur de dégagement au-dessus du brut et de tous les montages. Alignez le plan incliné et son origine avec la face voulue, puis corrigez la profondeur de coupe et la limite de coupe pour que la fraise passe à distance du modèle fini protégé. Régénérez la trajectoire d'outil et vérifiez qu'il n'y a aucun avertissement d'entaille ni de collision avant de post-traiter ou d'usiner. Un programme avec une pose que la simulation du brut signale comme "not judged" (non évalué) n'a pas été validé par un contrôle de sécurité. Voir [Vérifications](@/guide/multi-axis/checks.md).

## Recette : un bloc à trois faces, 3+1

Sur une machine avec une table A (par exemple le fichier Tormach microARC 4).

1. Bridez le bloc sur la table rotative et placez le décalage d'origine sur son axe.
2. Op 1 : 2D Pocket ou Face sur le dessus, sans inclinaison (A0).
3. Op 2 : copiez-la, cochez **Tilted plane (3+2)**, A = 90, B = 0, et placez le Plane origin au point situé sur cette face.
4. Op 3 : la même chose avec A = -90.
5. Exécutez chaque opération, puis Post.

Sur une table à un seul axe A, la portée de cette option de plan incliné couvre les angles A de -90 à 90 degrés. Pour mettre la face opposée à portée, utilisez un deuxième réglage avec l'alignement de pièce **Flip over X**. Dans ce réglage aligné, utilisez des opérations planes sans plan incliné ; la combinaison d'un alignement de réglage avec un plan incliné est refusée.

## Recette : un trou en angle, 3+2

L'opération Drill de CamCraft n'a pas d'inclinaison ; un trou qui n'est pas vertical se coupe donc comme un cercle : sur une machine à tête inclinable, ajoutez une opération **Circular** (une poche circulaire autour d'un centre et d'un rayon indiqués), cochez **Tilted plane (3+2)**, réglez A et B pour que l'axe d'outil suive le trou, placez le Plane origin sur le point d'entrée du trou et réglez la profondeur. Un cycle fixe de perçage en angle n'est pas implémenté.

## Non implémenté

- Les cycles fixes de perçage inclinés.
- L'évaluation d'un programme incliné dans la simulation du brut : un programme avec une pose est explicitement signalé comme "not judged" (non évalué) au lieu d'être évalué comme si l'outil était vertical. Les vérifications de portée et de queue ci-dessus sont tout de même effectuées.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
