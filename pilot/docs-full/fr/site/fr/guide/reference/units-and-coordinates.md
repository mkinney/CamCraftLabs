+++
title = "Unités et coordonnées"
description = "Dans quelle unité est chaque nombre, et à partir de quel repère chaque coordonnée est mesurée."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

La plupart des erreurs d'unités et de coordonnées viennent de ce que l'on suppose que deux nombres partagent une unité ou une origine alors que ce n'est pas le cas. Cette page indique, pour chaque type de nombre dans CamCraft, en quoi il est mesuré et à partir d'où.

## Unité du document et unité du programme

Dans CamCraft, toute longueur est en millimètres, toujours. L'**unité du document** (millimètres ou pouces, choisie avec le réglage **Units** de la page Setup > Stock) n'est qu'un filtre d'affichage : elle change la façon dont les longueurs et les avances sont affichées et saisies, et la façon dont les messages les citent. Une valeur saisie en pouces est convertie en millimètres à la saisie, et la géométrie et les paramètres enregistrés ne changent pas quand vous revenez à l'autre unité d'affichage.

L'**unité du programme** est celle qu'écrit le post-processeur, et c'est l'unité du document : chaque post-processeur reçoit ce choix, jamais celui du fichier machine.

- La plupart des post-processeurs écrivent des programmes en millimètres ou en pouces. Réglez le document sur les pouces et générez le programme en pouces.
- Les post-processeurs Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM et Sodick LN2W écrivent uniquement en millimètres, et refusent un document en pouces avec un message qui le nomme.
- Le choix des unités de fin sur la page **Post** ("Program's unit" (unité du programme), "Inch (G20)", "mm (G21)") définit seulement le mot d'unité qu'un post-processeur qui le prend en charge écrit avant la fin du programme, afin que la commande numérique ne reste pas dans l'autre unité. Le choix par défaut laisse en vigueur l'unité propre au programme.

Vérifiez le mot d'unité et quelques coordonnées de votre premier programme avant de l'exécuter.

<a id="imported-models"></a>

## Modèles importés

- **STEP** déclare son unité de longueur dans le fichier. CamCraft la lit avant de construire la moindre géométrie : les millimètres, les mètres et les autres préfixes SI, ainsi que les unités définies par conversion comme le pouce, sont mis à l'échelle en millimètres à l'importation. Le résumé d'importation sur la ligne d'état nomme l'unité, par exemple `length unit: in (stated by the file)`. Un fichier dont les contextes se contredisent, ou dont CamCraft ne peut pas convertir l'unité, est refusé avec un message qui le nomme, au lieu que l'unité soit devinée.
- **Un fichier STEP qui n'indique aucune unité de longueur** n'est jamais lu avec une unité devinée. L'application de bureau demande l'unité dans laquelle le modèle a été dessiné : **Millimeters (mm)** ou **Inches (in)**. Elle importe alors le fichier dans cette unité, et le résumé indique `stated at import`. **Cancel** n'importe rien. La question est de nouveau posée à la prochaine importation de ce fichier. Un script ou un client MCP indique l'unité avec `units` (`"mm"` ou `"in"`) ; sans cela, l'importation est refusée. Un porte-outil ou un montage provenant d'un tel fichier est refusé : réexportez le fichier avec son unité.
- **STL** et **OBJ** ne contiennent aucune unité. Les lecteurs n'appliquent aucune échelle : leurs nombres sont donc pris tels quels, c'est-à-dire comme des millimètres. Un modèle exporté en pouces arrive par conséquent 25.4 fois trop petit.
- **Les profils DXF et SVG** sont des dessins 2D placés sur la face supérieure du brut d'un réglage (`import_dxf` et `import_svg` via MCP, `cam.importDxf` et `cam.importSvg` dans les scripts). Un DXF indique son unité dans `$INSUNITS`. Un SVG indique sa taille dans les attributs `width` et `height` de l'élément `<svg>` : mm, cm, in, pt, pc ou px (96 px par pouce), avec `viewBox` pour les unités du dessin. Un dessin qui n'indique ni l'un ni l'autre est refusé avec un message qui le nomme, tant que vous n'avez pas donné l'unité d'une unité de dessin (mm ou in) ; elle n'est jamais devinée. L'axe Y du SVG est orienté vers le bas, CamCraft le retourne donc : le dessin a le même aspect que dans Inkscape ou Illustrator. Les arcs de cercle restent des arcs ; les courbes de Bézier et les autres ellipses deviennent de courts segments de droite, à 0.005 mm près. L'importation applique les transformations de groupe et utilise les libellés ou les identifiants des groupes de premier niveau comme calques d'esquisse. Le suffixe d'unité d'une taille telle que `10MM` est lu sans tenir compte de la casse. Pour un SVG sans taille physique, indiquez `units: "mm"` ou `units: "in"` dans les options d'importation. Pour un SVG avec une taille, omettez `units`. L'importation ignore le texte, les images, les chemins de détourage, les masques et les marqueurs, et les compte dans la réponse. Convertissez le texte en tracés dans l'éditeur avant d'exporter. Le remplissage et le trait ne sont pas lus : une forme avec un trait est importée comme sa ligne médiane, et non comme le contour du trait. Pour couper le contour, convertissez le trait en tracé dans l'éditeur. Une feuille de style ne peut contenir que des règles de peinture et de texte. Un fichier qui contient une règle qui masque, déplace ou redimensionne une forme, ou qui contient un élément d'animation, ou qui contient une référence à une entité DOCTYPE, est refusé avec un message qui le nomme : l'importation ne coupe jamais une forme que l'éditeur affiche à une autre taille ou n'affiche pas.
- **Vérifiez la taille après chaque importation.** La page Stock indique la taille et l'encombrement des modèles. Comparez une cote que vous connaissez, par exemple une plaque de 2 in qui doit indiquer 50.8 mm (ou 2.0000 in avec le document en pouces). Un résultat faux d'un facteur 25.4 signifie que l'unité du fichier n'était pas celle que l'on avait supposée.
- Le **STEP facet budget** (budget de facettes STEP) est le nombre maximal de triangles qu'une importation STEP peut produire lors de la tessellation (champ sur la page du modèle ; l'argument `facetBudget` de `cam.import` dans les scripts). C'est une limite de qualité, et non une unité, mais un budget trop bas donne un modèle grossier. Une valeur hors de la plage autorisée est refusée avec un message qui la nomme, et le budget n'est enregistré avec le modèle que s'il diffère de la valeur par défaut.

## Outils, tableaux d'outils, machines et porte-outils

- Un fichier de **tableau d'outils** (`format: camcraft-tools`) possède un champ facultatif `units` au premier niveau. Les lecteurs n'acceptent que `mm` (ou l'absence de `units`) et refusent toute autre valeur ("lengths are mm" (les longueurs sont en mm)). Tous les nombres du fichier sont en millimètres, quelle que soit l'unité du document.
- Un **fichier machine** (`.mch`) indique sa propre unité de longueur dans `kinematics.default.units.length` : `mm`, ou `inch` / `inches`. Lorsqu'il indique inch, le lecteur multiplie par 25.4 au chargement chaque distance et chaque distance par minute ; les courses, le retrait de sécurité et les valeurs similaires sont donc exprimés dans l'unité du fichier et utilisés en millimètres. La feuille des propriétés de la machine affiche les nombres tels que le fichier les indique. `units.angle` est en degrés. Un fichier dont l'unité de longueur n'est ni mm ni inch est refusé.
- **Les porte-outils et les montages** sont des maillages, ils suivent donc la règle des modèles : les nombres du maillage sont des millimètres, sauf si un fichier STEP déclare une autre unité. Un fichier STEP qui ne déclare aucune unité y est refusé. Les longueurs passées aux commandes d'outils et MCP sont en millimètres, et non dans l'unité du document.

## Repères et coordonnées

1. **Repère du modèle.** Les coordonnées de la géométrie importée (en millimètres, après application de l'unité STEP).
2. **Repère du réglage.** Chaque réglage peut tenir la pièce différemment : son alignement de pièce est la transformation rigide du repère du modèle vers le réglage, qui définit quelle face est sur la table ou quelle arête est orientée selon X. Le brut, le système de coordonnées pièce (WCS) et les montages du réglage sont placés dans ce repère.
3. **WCS (système de coordonnées pièce).** Chaque réglage en possède exactement un : une origine et des axes. Les sélections qui le définissent (rôles origine, X, Y, Z à partir d'éléments de la fenêtre d'affichage, ou la grille d'ancrage) ajoutent toutes à la file la même commande annulable. Les hauteurs "from the work offset" (à partir du décalage d'origine) lisent ce même WCS.
4. **Mot de décalage d'origine.** `G54` à `G59` n'est que l'étiquette que le post-processeur écrit pour le système de coordonnées pièce (WCS) du réglage. La modifier ne déplace rien ; elle ne sélectionne aucune origine mémorisée. Un réglage sans étiquette écrit `G54`. Un programme en un seul fichier dans lequel deux réglages écrivent le même mot avec des positions différentes est refusé, car la commande numérique ne contient qu'un registre par mot.
5. **Repère machine.** Les coordonnées propres à la commande numérique. Le programme est exprimé dans le système de coordonnées pièce (WCS) : le post-processeur soustrait l'origine du WCS des coordonnées globales, et la commande rajoute à l'exécution sa valeur `G54` mémorisée. Le point zéro machine est celui que vous définissez dans la commande en prenant l'origine par contact.

Le post-processeur gère la translation, ainsi qu'un décalage d'origine tourné autour de Z pour les post-processeurs et les opérations qui le prennent en charge (intégré dans XY, ou par la rotation propre à la commande). Un décalage d'origine incliné est refusé, et le message le désigne nommément. Une rotation autour de Z est également refusée là où elle n'est pas vérifiée, par exemple le palpage, l'électroérosion, le tournage, le travail sur axe rotatif, le travail multiaxe et le travail incliné 3+2 ; dans ces cas, utilisez l'alignement de pièce du réglage.

**Pourquoi le zéro en Z est important.** Chaque Z écrit par le post-processeur est relatif à l'origine du système de coordonnées pièce (WCS). Si l'origine est sur le dessus du brut, une profondeur de 5 mm est écrite `Z-5` ; si elle est sur la table, la même coupe est écrite avec un Z positif. Prenez l'origine par contact sur la commande à l'endroit où vous placez l'origine du WCS, sinon le programme est décalé de la différence.

## Brut

Le brut est un parallélépipède, un cylindre ou un solide issu du modèle, placé dans le repère du réglage, comme le système de coordonnées pièce (WCS). L'origine du WCS est le point zéro à partir duquel le programme est écrit, et le brut n'est que la matière ; l'un ne définit pas l'autre. Pour un parallélépipède ou un cylindre posé d'équerre par rapport au réglage, faire pivoter la pièce conserve la surépaisseur du brut sur chaque côté, de sorte que le dessus reste le dessus. Un second réglage peut, à la place, reprendre la matière laissée par le réglage précédent.

## Axes rotatifs et tours

- Les angles sont en degrés partout : fichiers machine, courses des axes rotatifs et mots du programme.
- Le vecteur `axis` d'un axe rotatif donne sa direction, et le signe du vecteur donne son sens : `[1, 0, 0]` signifie qu'un A positif fait tourner l'outil dans le sens direct (règle de la main droite) autour de +X par rapport à la pièce. Une machine qui tourne dans l'autre sens indique `[-1, 0, 0]`, et le post-processeur Tormach inverse pour elle le signe de ses mots A.
- Les post-processeurs de tour (Fanuc Lathe, Tormach lathe) utilisent un X au **diamètre** : le mot X vaut deux fois le rayon mesuré depuis l'axe de la broche, dans le plan G18 (ZX).

## Erreurs courantes

- Un schéma ou un script indiquant à un agent une mauvaise unité pour un décalage de porte-outil aurait placé le porte-outil avec une erreur d'un facteur 25.4 : les nombres des outils et de MCP sont des millimètres, quelle que soit l'unité affichée par le document.
- Un STL ou un OBJ en pouces importé sans vérifier la taille (25.4 fois trop petit).
- Mesurer le zéro en Z depuis le mauvais endroit, ou étiqueter un réglage `G55` alors que l'origine `G55` de la commande n'a jamais été prise par contact.
- Lire les nombres d'un fichier machine comme des millimètres alors que le fichier indique `inch`.
- Lire un mot X de tour comme un rayon.
- Lire un nombre d'un message de refus dans la mauvaise unité : vérifiez l'unité indiquée par le message.

Voir aussi [Réglages](@/guide/set-up/setups.md) et [Post-traitement](@/guide/check-and-post/posting.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
