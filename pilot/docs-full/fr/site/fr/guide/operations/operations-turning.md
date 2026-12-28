+++
title = "Opérations de tournage"
description = "Une rubrique par type de tournage : son usage, ses principaux réglages et valeurs par défaut, l'outil qu'il utilise et les refus que vous avez le plus de chances de rencontrer."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence des types du groupe **Turning** du ruban des [opérations](@/guide/operations/_index.md) : Dressage, Ébauche de profil, Finition de profil, Ébauche de gorge, Finition de gorge, Tronçonnage, Filetage, Chanfrein, Conicité, Multi-passes, Forme et Alésage. Le ruban les affiche dans un document de tour ou de tournage-fraisage (outils motorisés). Pour les onglets eux-mêmes, voyez la page des opérations ; pour le sens d'un refus en général, voyez [Lire un refus](@/guide/reference/refusals.md).

> **Deux sens de « mill-turn ».**
>
> - **Tournage-fraisage (outils motorisés)** : un tour, ou un centre de tournage multifonction, qui peut aussi fraiser avec des outils entraînés montés dans sa tourelle, généralement avec un axe C et parfois un axe Y. C'est le type de machine que CamCraft appelle **Mill-turn** : le fichier intégré `millturn.mch` (Multitasking 5-axis) et le type de machine **Mill-turning**.
> - **Tournage sur une fraiseuse** : une fraiseuse utilisée comme un tour. La pièce tourne dans la broche de la fraiseuse, les outils de tour sont fixes sur la table et chaque outil a son propre décalage d'origine. Le mode de réglage est disponible par MCP, à la suite des recherches menées dans #2580. Il autorise le tournage et un perçage au foret dans l'axe (Drill), mais refuse le fraisage et le perçage de trous transversaux. L'interface complète et la chaîne de post-traitement ne sont pas encore disponibles.
>
> Dans ce guide, « mill-turn » désigne toujours le type à outil motorisé.

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min). Les valeurs par défaut ci-dessous sont celles d'une opération nouvellement créée : avance 1200, avance de plongée 300, dégagement 25 au-dessus du haut du brut, haut de la pièce en Z au sommet du modèle, hauteur basse (bas de la pièce en Z ou plan de tronçonnage en Z) au bas du modèle, et tolérance 0.05. Le dressage fait exception : il commence au haut du brut et dresse en descendant jusqu'au sommet du modèle. Une opération dont on change le type conserve les nombres qu'elle avait déjà.

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

## Ce que tous les types de tournage ont en commun

**Points de départ et de sortie.** Un type de tournage travaille à partir du modèle mis en rotation autour de son axe : sa limite est la silhouette même du profil tourné, lue entre les deux hauteurs, et les réglages de limite ne s'appliquent pas. Chaque type, sauf le filetage, accepte un **Start point** et un **Exit point** dans l'onglet Geometry, chacun étant un point du plan (Z, X) du tour (MCP : `picks`, où chaque point sélectionné indique son `z`, le rayon étant lu autour de l'axe de tournage). La première passe commence au point de départ et la dernière passe se termine en sortant au point de sortie. Si aucun point n'est indiqué, la trajectoire est la même qu'auparavant. Le filetage conserve sa propre règle de départ. Un point inutilisable est refusé, et le message nomme l'opération et le point :

- Dressage, Ébauche de profil, Finition de profil, Chanfrein, Conicité et Multi-passes (les types à plaquette à bec) : le point doit être dans le vide (passe à vide), l'avance rapide vers ce point et depuis ce point ne doit pas traverser la barre, et l'avance entre le point et la coupe doit maintenir le bec à l'écart de la pièce. Un point impossible est refusé, et le message le nomme.
- Ébauche de gorge et Finition de gorge : la règle de la lame teste la largeur de la lame, et non un seul cercle. Sont tous refusés : un point à l'intérieur du rayon de la barre ou avant l'extrémité libre de la barre d'une demi-largeur de lame, une avance rapide qui traverse la barre, une avance dont la bande touche la pièce augmentée de la surépaisseur de matière à laisser (de sorte qu'un côté de la lame traverserait une paroi de gorge), une avance qui n'arrive pas dans le sens de la longueur de la lame, et un point sur une trajectoire de lame qui comporte un arc.
- Le tronçonnage conserve le centre de la saignée, les deux flancs de la lame et le morceau sélectionné ; la vérification finale de la saignée porte sur toute la trajectoire. Le tournage de forme conserve le profil bombé et la coupe radiale à chaque creux, et un changement en Z se fait par une passe à vide au rayon sélectionné. L'alésage accepte un rayon sur l'approche ou le retrait radial entre le bec centré et la paroi et, au rayon où le bec est centré, un Z le long du trajet axial. L'alésage vérifie le bec, la tête et la queue par rapport à la pièce, au brut et aux coupes déjà effectuées, et refuse un trajet en diagonale dont il ne peut pas prouver la sûreté. La vérification de la plaquette complète inclut les montages fixes et les mors en rotation, et le post-traitement la répète avec la position actuelle du montage. Un point sélectionné peut être refusé à côté d'un épaulement local, car l'enveloppe de dégagement des types extérieurs est prudente.

**L'outil.** Chaque type vérifie son type d'outil : Dressage, Ébauche de profil, Finition de profil, Chanfrein, Conicité et Multi-passes prennent une plaquette de tournage ; Ébauche de gorge, Finition de gorge et Tronçonnage une lame de rainurage ; Filetage une plaquette de filetage ; Forme un calibre de forme ; Alésage une barre d'alésage. Un mauvais outil est refusé, et le message le nomme ("'<tool>' is a <kind>; a <operation> operation cuts with a ...") (l'outil est d'un autre type ; l'opération coupe avec un outil différent). Le rayon de bec de la plaquette, la largeur de la lame, la largeur et l'angle de profil de la plaquette de filetage, ainsi que la largeur de bande et le rayon de bombé du calibre de forme se règlent sur l'outil, et non sur l'opération.

**L'axe de la broche.** Le tour programme chaque diamètre autour de l'axe Z général au moyen du décalage d'origine. Une pièce dont l'axe s'incline par rapport à l'axe Z général, ou est décalé du point origine, au-delà de ce que le post-processeur peut écrire est refusée, avant la génération puis de nouveau au post-traitement : "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (l'axe de révolution de la pièce n'est pas la broche du tour : il est incliné par rapport à l'axe Z général ; alignez l'axe de la pièce sur l'axe Z général et placez le décalage d'origine dessus).

**Vitesse de coupe et avance par tour.** Une plaquette de tournage, une lame de rainurage, un calibre de forme ou une barre d'alésage peuvent indiquer des données de tournage sur la page de l'outil : **Surface speed** (m/min, ft/min dans un document en pouces), **Feed per rev** (mm/rev) et son propre **Max rpm**. Si ces données sont indiquées, chaque type de tournage, sauf le filetage, génère une vitesse de coupe constante (G96) ; sans elles, c'est la vitesse de rotation (rpm) de l'outil qui est générée (G97). Le filetage s'exécute toujours à une vitesse de rotation (rpm) constante : une passe synchronisée l'exige. La suggestion de l'onglet Feeds lit le diamètre de rotation du brut ; une fois appliquée, elle définit les avances en mm/min qui sont sorties par le post-processeur sous la forme de l'avance par tour du tableau.

**Le plafond de régime.** Un réglage peut indiquer la vitesse de rotation maximale nominale de son mandrin ou de sa pince (la ligne du porte-pièce sur la page Setups). La vitesse de coupe constante est bridée à la plus basse de ces limites : celle de la machine, celle de l'outil et celle-ci. Une section à régime constant qui la dépasse est refusée par le post-processeur, jamais plafonnée en silence : "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Le porte-outil.** Le corps d'un outil porté par le tour est contrôlé à chaque mouvement par rapport au brut tel qu'il est à cet instant ; seule l'empreinte de coupe peut toucher la matière.

**Pas sur la broche porte-pièce.** Un post-processeur de tour fait tourner la pièce pour les types de tournage et pour un perçage sur l'axe de la broche. Un type de fraisage envoyé à un post-processeur de tour est refusé ("a <kind> operation would be posted on the work spindle
- ..."), sauf si sa trajectoire indique un angle C : il s'agit alors d'un travail à outil motorisé, avec l'outil en rotation et la pièce maintenue en C.

## Dressage

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vue de côté de passes radiales pour dresser l'extrémité d'une barre en rotation.](../../../operation-paths.svg#Facing)

**Pour :** dresser l'extrémité de la barre d'équerre par rapport à l'axe, en descendant par paliers du haut de la pièce jusqu'au plan de dressage. Choisissez-le pour nettoyer l'extrémité avant d'usiner le profil ; un type de profil tourne le long de la barre, pas en travers de son extrémité.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du plan de dressage | 25 au-dessus du haut du brut / haut du brut / haut du modèle |
| Hauteurs | Profondeur de passe (pénétration axiale par palier) | 0.5 |
| Passes | Tolérance | 0.05 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

La profondeur de passe doit rester inférieure à deux fois le rayon de bec de la plaquette, sinon la crête entre les paliers subsisterait.

**Refus courants :** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (la profondeur de passe dépasse la portée du bec : réduisez-la) ; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (le dressage est un arc et non une ligne : un tel rayon de bec est un point mathématique, et un point ne peut pas dresser) ; "nothing to face - the facing plane stands at or above the top of both the part and its stock" (rien à dresser : le plan de dressage est au niveau ou au-dessus du haut de la pièce et de son brut) ; "the facing ladder would run ... stations - the stepdown is far too fine ..." (l'échelle de dressage compterait trop de positions : la profondeur de passe est beaucoup trop faible).

## Ébauche de profil

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vue de côté de passes de dégrossissage successives à l'extérieur d'un profil tourné.](../../../operation-paths.svg#ProfileRough)

**Pour :** le dégrossissage du profil extérieur suivant une échelle de paliers radiaux, en laissant une peau pour une passe de finition. Choisissez-le avant Finition de profil ; choisissez Multi-Pass pour le dégrossissage et la finition en une seule opération.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Hauteurs | Profondeur de passe (couche radiale par palier) | 0.5 |
| Hauteurs | Surépaisseur de matière | 0.25 |
| Passes | Tolérance | 0.05 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

L'outil entre en plongée à une extrémité de la fenêtre et ressort en glissant à l'autre.

Ébauche de profil accepte une pièce de révolution comportant un cône et des épaulements d'équerre. Une génération qui refusait un tel modèle parce que ses normales ne partageaient aucun axe de rotation réajuste désormais le point commun des normales des facettes dans la tolérance de distance habituelle, et n'utilise ce réajustement que si chaque contact d'origine reste dans cette tolérance. Les contrôles d'appui et de refus conservent leurs seuils, et une pièce avec une grosse excroissance hors axe est toujours refusée, avec un message qui la nomme.

**Refus courants :** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (la profondeur de passe dépasse la portée du bec : une boule de ce rayon ne dégage qu'une couche d'une certaine épaisseur ; réduisez la profondeur de passe) ; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (cette surépaisseur de matière est du brut à enlever : le profil lui-même revient à la passe de finition) ; "nothing to turn - the height window holds no length of the bar" (rien à tourner : la fenêtre de hauteur ne contient aucune longueur de la barre) ; "the roughing ladder holds no rung" (l'échelle de dégrossissage ne contient aucun palier) ; "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (l'échelle de dégrossissage compterait trop de paliers radiaux : la profondeur de passe est beaucoup trop...).

## Finition de profil

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vue de côté d'une passe de finition le long d'un profil tourné.](../../../operation-paths.svg#ProfileFinish)

**Pour :** un seul parcours du bec de la plaquette le long du profil fini. Choisissez-le après Ébauche de profil (ou après un brut déjà proche de la cote).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

Il n'y a pas de profondeur de passe : le motif se réduit à un seul parcours.

**Refus courants :** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (le suivi de profil est un arc et non une ligne : un tel rayon de bec est un point mathématique, et un point ne peut pas suivre un profil) ; "nothing to turn - the height window holds no length of the bar" (rien à tourner : la fenêtre de hauteur ne contient aucune longueur de la barre) ; "the turned profile has nothing to ride" (le profil tourné n'offre rien à suivre).

## Ébauche de gorge

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vue de côté de plongées successives de la lame sur la largeur d'une gorge.](../../../operation-paths.svg#GrooveRough)

**Pour :** creuser une gorge avec une lame de rainurage, plongée après plongée, en laissant une peau sur les parois et le fond. Choisissez-le plutôt qu'Ébauche de profil là où le profil est en contre-dépouille (une gorge hors de portée d'une plaquette à bec) ; terminez avec Finition de gorge.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Hauteurs | Profondeur de passe | 0.5 |
| Hauteurs | Surépaisseur de matière | 0.25 |
| Passes | Tolérance | 0.05 |
| Avances | Avance de plongée | 300 |

La largeur de la lame est la saignée : la gorge est coupée centre par centre sur toute la largeur de la fenêtre.

**Refus courants :** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (la fenêtre est plus étroite que la lame : une gorge ne peut pas s'ajuster à l'endroit demandé) ; "a blade of width ... cuts no band ..." (une lame de cette largeur ne coupe aucune bande) ; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (cette surépaisseur de matière est du brut à enlever : le fond reste le fond, une surépaisseur négative n'existe pas) ; "grooving needs a positive stepdown" (le rainurage exige une profondeur de passe positive) ; "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (le balayage des centres demanderait trop de passes : la lame est beaucoup trop étroite pour la fenêtre).

## Finition de gorge

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vue de côté de plongées de la lame jusqu'au fond fini de la gorge.](../../../operation-paths.svg#GrooveFinish)

**Pour :** une plongée par centre jusqu'au fond de la gorge, sans surépaisseur. Choisissez-le après Ébauche de gorge.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Avances | Avance de plongée | 300 |

**Refus courants :** les refus d'Ébauche de gorge liés à la fenêtre et à la lame, et "nothing to groove - the height window holds no length of the bar" (aucune gorge à usiner : la fenêtre de hauteur ne contient aucune longueur de la barre).

## Tronçonnage

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vue de côté d'une trajectoire de tronçonnage radiale vers l'axe de la broche.](../../../operation-paths.svg#Part)

**Pour :** séparer la pièce finie de la barre avec une lame de rainurage, au plan de tronçonnage. L'échelle de paliers descend sur toute la hauteur de la barre et le dernier palier amène la pointe sur l'axe. Choisissez-le en dernier.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du plan de tronçonnage | 25 au-dessus du haut du brut / bas du modèle |
| Hauteurs | Profondeur de passe (pénétration radiale par palier) | 0.5 |
| Passes | Tolérance | 0.05 |
| Passes | La pièce est | Morceau tronçonné |
| Passes | Surépaisseur arrière | 0 |
| Avances | Avance de plongée | 300 |
| Ravitailleur de barres | Charger la barre avant la coupe / Avance de la barre | désactivé / Butée du ravitailleur |
| Ravitailleur de barres | Décharger la pièce après la coupe / Transférer vers la broche secondaire | désactivé / désactivé |
| Ravitailleur de barres | Budget du palpeur | Désactivé |

**The part is** détermine quel morceau est la pièce finie. **Cut-off piece** conserve le morceau tronçonné à l'extrémité libre. **Chuck piece** conserve le morceau resté dans le mandrin et coupe une chute à l'extrémité libre. Toute la saignée reste du côté chute du plan de tronçonnage.

**Back stock** éloigne toute la saignée du plan de tronçonnage. La pièce conserve cette épaisseur de matière sur sa face d'extrémité pour une passe de dressage ultérieure. La valeur zéro place le flanc de la lame sur le plan.

L'onglet Ravitailleur de barres ne modifie aucune trajectoire d'outil : il définit ce que le programme post-traité signale autour de la coupe. **Transfer to sub-spindle** est refusé au contrôle d'entrée du programme sur une machine qui ne déclare pas de seconde broche. Un **Probe budget** fait écrire par le post-processeur une mesure de la pièce finie, et bloque le post-traitement lorsque de la matière dépasse du modèle au-delà de ce budget.

**Refus courants :** "nothing to part - the parting plane stands off the end of the bar" (aucune pièce à séparer : le plan de tronçonnage est au-delà de l'extrémité de la barre) ; "nothing to part - the parting plane stands in the air past the bar's top" (aucune pièce à séparer : le plan de tronçonnage est dans le vide, au-delà du haut de la barre, où l'outil ferait une passe à vide) ; "parting needs a positive stepdown" (le tronçonnage exige une profondeur de passe positive).

## Filetage

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vue de passes de filetage hélicoïdales synchronisées sur une barre en rotation.](../../../operation-paths.svg#Threading)

**Pour :** le filetage à pointe unique d'un filet modélisé (une section en V de révolution) avec une plaquette de filetage, en passes de profondeur croissante. Chaque passe se dirige vers le mandrin.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Passes | Pas | 2 |
| Passes | Profondeur | 1.08 |
| Passes | Pénétration | 0.4 |
| Passes | Sens du filet | À droite |
| Avances | Avance / Avance de plongée | 1200 / 300 |

L'angle du V vient de l'outil (son angle de forme), et non de l'opération. Un filet à droite est post-traité avec M03 ; un filet à gauche avec M04, la plaquette étant montée pour la rotation inverse. Le filetage est post-traité à régime constant (G97).

**Repeat each depth**, désactivé par défaut dans Passes, répète chaque passe de dégrossissage à la même profondeur, sur le même flanc et avec la même phase d'hélice. Il ne répète pas les passes de finition ni les passes à vide en fond de filet. La sortie G32/G33 contient ces passes répétées ; les cycles fixes G76 de Fanuc et de Tormach PathPilot refusent l'option, car ces cycles ne coupent qu'une fois à chaque profondeur de dégrossissage.

Avec l'option de post-traitement **G76** Fanuc, la surépaisseur de finition et le nombre de passes à vide décrivent les passes vérifiées. Le filetage métrique par défaut écrit désormais `R0.4`, au lieu de `R0`, pour éviter une passe supplémentaire à pleine profondeur. G32 reste la sortie par défaut. G76 refuse la pénétration alternée, un filetage en une seule passe, ou un angle de flanc doublé autre que 0, 29, 30, 55, 60 ou 80 degrés. Il refuse aussi une répartition en mots arrondis qui ne peut pas correspondre au nombre de passes vérifié. Ce sont des vérifications logicielles ; le comportement du G76 Fanuc en pénétration sur le flanc doit encore être validé par un essai sur la commande. Lisez le programme et confirmez le cycle fixe de la commande avant d'usiner.

Le noyau de filetage refuse, en le nommant, un pas, une profondeur ou une pénétration qui n'est pas un nombre fini et positif, ainsi qu'une avance ou une avance de plongée qui n'est pas un nombre fini. Il n'écrit aucun déplacement pour ces valeurs.

**Refus fréquents :** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (rien à fileter : aucun creux sous la surface de la barre dans la fenêtre ; le filetage coupe un filetage MODÉLISÉ) ; "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (la plaquette ne peut pas s'ajuster au pas : le V est plus large que la gorge à couper) ; "a thread ... deep on a bar of ... crest radius runs past the axis ..." (le filetage, à cette profondeur sur une barre de ce rayon de crête, dépasse l'axe) ; "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (le creux du filetage ne se distingue pas de sa crête dans la tolérance : augmentez la profondeur du filetage ou resserrez la tolérance) ; "the bar's axis stands ... degrees off the spindle ..." (l'axe de la barre est désaligné par rapport à la broche) ; "the thread would run more than ... turns ..." (le filetage dépasserait ce nombre de tours) ; "threading needs a positive pitch" (le filetage exige un pas positif) (ou de même pour la profondeur ou la pénétration par passe).

## Chanfrein

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vue de côté d'une passe de tournage en travers d'un chanfrein modélisé.](../../../operation-paths.svg#Chamfering)

**Pour :** suivre un chanfrein que le modèle possède déjà, à un angle indiqué, avec une plaquette de coupe de tournage. Choisissez cette opération plutôt que Profile Finish pour couper un seul cône modélisé, à l'intérieur d'une fenêtre étroite.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Passes | Angle par rapport au cylindre | 45° |
| Avances | Avance / Avance de plongée | 1200 / 300 |

**Refus fréquents :** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (le modèle n'est pas un chanfrein de cet angle dans cette fenêtre : sa surface s'écarte du cône défini à cette position ; modélisez la face ou réduisez la fenêtre à celle-ci) ; "a chamfer of ... degrees is a face - facing is its own kind" (un chanfrein de cet angle est une face : le dressage est un type à part) ; "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (un chanfrein de cet angle est un cylindre : ce type ne traite qu'un cône).

## Conicité

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vue de côté d'une passe de tournage le long d'une conicité modélisée.](../../../operation-paths.svg#TaperTurning)

**Pour :** suivre une conicité modélisée entre deux diamètres indiqués avec une plaquette de coupe de tournage.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Passes | Diamètre du bas / Diamètre du haut | 20 / 16 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

Les diamètres sont une promesse que le modèle doit tenir dans la tolérance.

**Refus fréquents :** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (le modèle n'est pas le cône défini : sa surface s'écarte de la ligne de conicité à cette position ; faites une ébauche de la barre près de celle-ci ou intégrez le profil du cône au modèle) ; "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (ce diamètre n'est pas une cote : les extrémités de la conicité sont sur l'axe ou ...) ; "a taper that stands on the axis at both ends is a line, not a part ..." (une conicité dont les deux extrémités sont sur l'axe est une ligne, pas une pièce).

## Multipasse

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vue de côté de passes de dégrossissage et de finition le long d'un profil tourné.](../../../operation-paths.svg#MultiPassTurning)

**Pour :** le dégrossissage et la finition du profil extérieur en une seule opération : la série de passes de Profile Rough, puis des passes de finition qui se répartissent la surépaisseur restante. Choisissez cette opération plutôt que la paire Profile Rough et Profile Finish lorsqu'un seul outil fait les deux.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Passes | Profondeur de passe | 0.5 |
| Passes | Surépaisseur de matière | 0.25 |
| Passes | Passes de finition | 3 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

**Refus fréquents :** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (un tournage multipasse sans passe de finition laisse le brut en place : le profil relève de la finition) ; "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (autant de passes de finition forment une séquence de polissage, pas un programme de tournage : ce type plafonne les séries de passes) ; les refus de Profile Rough concernant la profondeur de passe et la surépaisseur de matière.

## Forme

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vue de côté d'un outil de forme plongeant dans une gorge courbe.](../../../operation-paths.svg#FormTurning)

**Pour :** réaliser en plongée une forme modélisée (une gorge de révolution à fond courbe) avec un outil de forme dont le bombé rectifié lui correspond. Choisissez cette opération plutôt que Groove Rough lorsque le fond est un arc que porte l'outil.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

Il n'y a pas de profondeur à régler : le modèle l'indique, et le bombé vient de l'outil.

**Refus fréquents :** "nothing to form - no surface stands ... down from the bar in this window ..." (rien à former : aucune surface à cette distance sous la barre dans cette fenêtre) ; "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (un bombé de ce rayon n'est pas du tout un arc : un fond plat relève d'une lame large) ; "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (la bande est rectifiée au-delà de la portée de son propre bombé : rectifiez moins large ou faites un bombé moins profond) ; "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (la fenêtre contient plus de surfaces de forme que ce noyau n'en programmera en une seule opération ; divisez la fenêtre) ; "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (le bombé qui s'ajuste au creux à cette position atteint ou traverse l'axe : c'est un trou, et les trous relèvent de l'alésage).

## Alésage

<!-- catalog:examples:start -->
**Exemples de cas**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vue de côté d'une barre d'alésage suivant la paroi d'un trou existant.](../../../operation-paths.svg#BoringTurning)

**Pour :** le tournage de la paroi intérieure d'un trou que la pièce possède déjà, avec une barre d'alésage dont le bec suit la paroi. Choisissez cette opération pour un diamètre intérieur présent dans le modèle ; là où le modèle est plein sur l'axe, elle refuse, car l'alésage ne fait pas le travail d'un foret.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Z de dégagement / Z du haut de la pièce / Z du bas de la pièce | 25 au-dessus du haut du brut / haut du modèle / bas du modèle |
| Passes | Tolérance | 0.05 |
| Avances | Avance / Avance de plongée | 1200 / 300 |

La cote que tient l'alésage vient du rayon de bec de la barre, réglé sur l'outil.

**Refus fréquents :** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (rien à aléser : aucun vide de trou n'est ouvert dans la fenêtre ; à cette position, l'axe est en métal plein, et le perçage ne fait pas partie de cette opération) ; "the window's bottom stands within the nose's reach of the hole's floor ..." (le bas de la fenêtre est à portée du bec par rapport au fond du trou) ; "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (le haut de la fenêtre est à portée du bec par rapport à un plafond ; abaissez le Z supérieur au plus à la valeur indiquée) ; "nothing to bore - the window holds no wall off the axis" (rien à aléser : la fenêtre ne contient aucune paroi à l'écart de l'axe).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
