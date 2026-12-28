+++
title = "Outils et tableaux d'outils"
description = "Créer des outils, définir les porte-outils et les numéros d'outil, et échanger des tableaux d'outils CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

<a id="create-and-edit-a-tool"></a>

## Créer et modifier un outil

Ouvrez {{ <icon name="tools" /> }} **Tools** à gauche du ruban. Choisissez **New...**, puis **New tool…**, donnez à l'outil un nom unique et sélectionnez son type. Saisissez les valeurs de sa partie coupante, de ses goujures, de sa queue, de son porte-outil, de sa vitesse et de son avance. Choisissez **Add tool** pour l'enregistrer.

**Tools** ouvre la fenêtre distincte **Tool library**, et non un volet ancré. Vous pouvez la garder ouverte à côté de la fenêtre graphique pendant que Properties affiche un autre élément. L'ancien onglet ancré Tool library (tableau d'outils) n'existe plus. **View > Tool library…** ouvre aussi la fenêtre. Sur **Cutting tools**, choisissez **Document** pour les outils de la tâche d'usinage ou **Catalog** pour les outils intégrés. Les filtres par type d'outil et par nom s'appliquent aux deux sources. **My library** affiche vos propres composants d'outil (voir [Composants d'outil et empilements](#tool-components-and-stacks)).

La fenêtre comporte un en-tête et un pied de page sur chaque page. L'en-tête contient le chemin de retour, le nom de la page et les onglets **Cutting tools** (outils) et **Holders** (porte-outils). Le pied de page affiche une indication et les boutons de la page : **Close** sur une liste, ou **Duplicate**, **More**, **Revert** et **Apply** sur un outil ouvert. Un nouvel outil y a **Cancel** et **Add tool**.

**Duplicate** est désactivé tant que l'éditeur contient un brouillon que vous n'avez pas appliqué : les champs de l'outil, le choix d'un porte-outil ou un contour de porte-outil Custom, un corps importé ou repositionné, ou un empilement de composants différent de celui qui est enregistré. L'info-bulle nomme chaque brouillon dont les modifications ne sont pas appliquées. **Apply** les applique tous. Un clic sur le bouton désactivé ne fait rien et conserve le brouillon. Après que vous avez appliqué le brouillon, Duplicate fonctionne de nouveau. **Export…** et **Save to My tools** sous **More** attendent pour la même raison : ils écrivent l'outil enregistré, et non les valeurs que vous avez saisies.

La liste des outils comporte une ligne d'en-tête avec une zone de recherche, **Search tools**. La recherche porte sur le nom, le type, le diamètre, le porte-outil, le numéro d'outil, la référence et le fournisseur. L'en-tête affiche "N of M tools" (nombre d'outils affichés sur le total). La barre de gauche montre chaque catégorie d'outils. La liste comporte une colonne **Recipes** et une colonne **in document**.

Cliquez sur un en-tête de colonne pour trier la liste : le premier clic trie de A à Z, le suivant de Z à A, et le troisième revient à l'ordre d'origine de la liste. Les en-têtes de **T** à **Recipes** permettent de trier ; les colonnes du dessin et des repères ne le permettent pas. Le tri ne change que la vue : il ne modifie aucun outil et n'ajoute rien à Undo.

Dans la liste Document, la colonne **Holder** indique de quel porte-outil un outil est muni :

| Porte-outil | L'outil possède | Jauge |
|---|---|---|
| Un nom, par exemple "BT40 ER32 x 115" | un porte-outil de la bibliothèque | la longueur de jauge plus le porte-à-faux |
| **Drawn** | un profil de porte-outil dessiné | **Unknown** |
| **Body** et un nom de fichier | un corps importé | **Unknown**, ou un tiret pour un corps d'outil de tour |
| **Assembly** | un empilement de composants | un tiret : ouvrez l'outil pour voir son empilement |
| **No holder** | aucun porte-outil | un tiret |

Un profil dessiné et un corps importé n'indiquent aucune longueur de jauge, et CamCraft n'en devine pas une à partir du contour. Pointez sur la cellule Holder pour voir ce que les contrôles de collision utilisent. Pour un outil de fraisage avec **No holder**, ils utilisent le cylindre de porte-outil défini par les cotes de l'outil, et le texte donne sa taille.

Pour modifier un outil du document dans cette fenêtre, sélectionnez-le dans la liste Document et choisissez **Edit...**. L'outil occupe toute la fenêtre, avec son dessin à côté des champs ; **‹ List** ramène à la liste. Les champs se trouvent dans les sections **Tool**, **Geometry**, **Holder**, **Cutting data** et **Details** (le groupe de matières et les informations du catalogue). Modifiez les champs et choisissez **Apply** : les nombres, le porte-outil et le nom forment une seule étape d'annulation. Si l'un d'eux est refusé, rien n'est enregistré et chaque valeur saisie est conservée. Quand vous quittez l'outil par **‹ List**, une autre page ou **Close**, vos modifications sont aussi appliquées. **Revert** les abandonne. La fenêtre conserve son propre brouillon ; la saisie dans cette fenêtre n'écrase pas un brouillon séparé de Properties. Sélectionner un outil dans la fenêtre ne change pas la cible de Properties.

Un outil ouvert affiche le nom, le numéro d'outil, les goujures, l'angle d'hélice, la matière de l'outil et la coupe au centre. Il affiche aussi le porte-à-faux et la longueur d'outil qui en découle. Un contrôle de la plage de serrage vous avertit quand la queue est hors de la plage de serrage du porte-outil. Le porte-à-faux suit la longueur de l'outil hors du porte-outil (goujures et queue ensemble) tant que vous n'avez pas saisi votre propre mesure. Il ne peut jamais dépasser cette longueur : la page le signale quand un outil plus court le réduit. La vue par défaut est un dessin de côté de l'outil à l'échelle.

Quand vous ajoutez un outil sur une machine qui a des emplacements réservés, la fenêtre affiche le même prochain numéro d'outil que celui que donne **Add tool**. Une machine dont les emplacements de palpeur sont tous occupés reçoit un refus qui indique quoi faire. Si la vitesse de l'outil est hors de la plage de la broche de la machine montée, la fenêtre et l'outil MCP `add_tool` avertissent immédiatement. Le contrôle de la machine indique la correction : modifiez la vitesse de l'outil ou appliquez des données de coupe.

Vous pouvez toujours sélectionner un outil du document dans le navigateur pour modifier ses réglages dans Properties. **Edit tool shape** ouvre la fenêtre de forme existante ; si Properties affiche un autre outil, il passe d'abord à cet outil pour la modification de la forme. Les modifications et les imports entrent dans l'historique d'annulation. Une modification de la géométrie peut rendre périmées les opérations qui utilisent l'outil. Générez à nouveau ces opérations avant le post-traitement.

La source **Catalog** de la fenêtre Tool library (tableau d'outils) propose des outils intégrés. Choisissez **Add** à côté d'une entrée disponible pour la copier dans le document. La copie peut ensuite être modifiée. La section **Details** de l'éditeur enregistre le groupe de matières, la référence, le fournisseur, le revêtement et les notes ; l'angle d'hélice se trouve dans la section **Geometry**. Ces informations accompagnent l'outil dans un projet et dans une bibliothèque. L'importation fait correspondre les outils par leur nom, et non par leur référence.

Un taraud enregistre son sens (à droite ou à gauche). L'éditeur de taraud comporte une case à cocher **Left-hand tap**. L'indication de la ligne précise qu'un post-processeur qui ne déclare pas `leftHandTapping` refuse ce taraud au post-traitement. Les outils plus anciens sont à droite. Le post-processeur Haas écrit un taraudage rigide à gauche sous la forme G74 sous M04. Aucun des autres post-processeurs intégrés n'écrit de cycle fixe de taraudage à gauche ; CamCraft refuse donc un taraud à gauche avec ces post-processeurs au post-traitement, avant l'écriture de tout fichier NC. Le message nomme l'opération : `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. La sortie à droite est inchangée. Le sens accompagne l'outil dans les projets, les tableaux d'outils et l'annulation.

Un outil coupant enregistre aussi son sens (à droite ou à gauche). Chaque type d'outil qui fait tourner une broche comporte une ligne **Left-hand cutter (M4)**. Un outil coupant à gauche génère `M4` au post-traitement. Un post-processeur qui ne peut pas inverser la broche refuse un outil coupant à gauche, en le désignant par son nom, à la création et au post-traitement. Un changement de sens rend périmées les opérations qui utilisent l'outil. Un projet contenant un outil coupant à gauche nécessite la version 83 ou ultérieure du fichier de projet.

Choisissez **Edit tool shape** pour ouvrir `Tool shape: <name>`. La bibliothèque de porte-outils vient en premier, suivie des onglets **Body** (corps) et **Profile** (profil). Les imports de corps et les profils dessinés y sont modifiés ; Properties conserve les réglages de l'outil. **Close** ferme la fenêtre de forme et conserve l'outil.

L'aperçu de côté dessine les bandes du porte-outil utilisées par le contrôle de collision. Pour un porte-outil par défaut de la machine que vous n'avez pas modifié, il inclut le cylindre minimal prudent, issu des paramètres, que les contrôles utilisent. La vue 3D du corps apparaît tant qu'un bouton Pick est activé pour désigner une pointe ou un axe.

L'aperçu 3D de la fenêtre du tableau d'outils dessine des goujures hélicoïdales sur chaque outil doté d'une partie coupante : les fraises en bout, hémisphériques et toriques, la fraise conique (à chanfrein), les fraises à rainures de clavette, à rainures en T, à queue d'aronde et sucette, la fraise de forme, les fraises à fileter, le foret hélicoïdal et le taraud. Le nombre de goujures et l'angle d'hélice proviennent de l'outil. Les outils de tour, le palpeur, l'électrode et les outils à faisceau et à fil conservent un modèle de révolution simple. Les goujures ne sont qu'une image : les contrôles de collision, de surusinage et de vérification, la simulation et les trajectoires d'outil conservent l'enveloppe de révolution complète de l'outil. Un thème colore le porte-outil, la queue et les goujures avec les clés `tool_model_holder`, `tool_model_shank` et `tool_model_flute`.

Une **Waterjet nozzle** est un type d'outil pour les machines de découpe au jet d'eau (voir [Types de machines](@/guide/check-and-post/machines.md)).

Les **fraises à rainures en T, à rainures de clavette et à queue d'aronde** coupent une contre-dépouille, avec une opération [Contre-dépouille de rainure](@/guide/operations/operations-2d.md#slot-undercut). Le diamètre est celui de la tête, la longueur taillée est la hauteur de la tête, et le diamètre et la longueur de queue sont ceux du col. Une fraise à queue d'aronde possède aussi un **Flank angle**, l'angle entre sa face inférieure et son flanc, et un **Corner radius**, le rayon de son angle en bout. La tête atteint sa plus grande largeur à l'équateur de cet angle, à un rayon d'angle au-dessus de la pointe ; un rayon d'angle de 0 donne un angle vif. La géométrie de la contre-dépouille, les contrôles de surusinage et la simulation du brut lisent le rayon d'angle, et l'éditeur d'outil l'affiche.

Une **Lollipop cutter** a une tête sphérique sur un col plus étroit. Le diamètre est celui de la boule. La longueur taillée indique l'endroit où le col quitte la boule, et non la hauteur de la boule : la boule se prolonge jusqu'à un diamètre au-dessus de la pointe. Une boule de 10 mm avec un col de 4 mm accepte une longueur taillée de 5 mm à environ 9.583 mm ; une longueur taillée de 10 mm est refusée. Le diamètre et la longueur de queue sont ceux du col, et la fraise déclarée doit contenir la boule entière. Les contrôles de surusinage et la simulation du brut évaluent la boule entière.

**Centre cutting** indique si la fraise peut effectuer une plongée dans la matière. Réglez cette option d'après les spécifications de l'outil réel. Les outils de tournage ont aussi des réglages d'orientation ou d'angle palpé. Ceux-ci décrivent le point palpé sur la machine ; voir [Tournage](@/guide/operations/operations-turning.md).

### Outils de tour du catalogue

Les cinq outils de tour du catalogue intégré (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` et `TD-1732-60`) indiquent le carbure comme matériau d'outil, de sorte que les suggestions de données de coupe fonctionnent pour eux. `TN-1600-0R8` démarre à 2500 rpm, ce qui est dans la limite de broche du Tormach 15L Slant-PRO ; une première opération de dressage sur cette machine passe donc au post-traitement.

## Données de coupe pour le bois et les plastiques

Dans l'onglet **Feeds** d'une opération, ouvrez **Cutting data** et sélectionnez **Workpiece material**. Les choix comprennent **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** et **HDPE**. La liste contient aussi le métal **Copper (C11000)**, avec ses propres lignes de données de coupe. Indiquez également les champs **Tool material** et **Flutes** de l'outil. La suggestion affiche la vitesse de coupe, l'avance par dent, le régime de broche et l'avance. **Apply suggestion** écrit le régime de broche et l'avance en une seule modification annulable ; appliquez ou annulez d'abord toute autre modification dans la page de l'opération.

Par exemple, pour une poche dans du contreplaqué avec une fraise en bout en carbure, sélectionnez Plywood, Carbide et le nombre réel de goujures de la fraise. Lisez le régime et l'avance suggérés, ainsi que les éventuelles notes sur les limites de la machine, avant d'appliquer. Les tables de matériaux pour défonceuse utilisent le diamètre de la fraise pour choisir l'avance par dent. Une limite de broche modifie le régime suggéré et recalcule l'avance à ce régime afin de conserver l'avance par dent ; l'affichage l'indique dans ce cas. Ce sont des suggestions de départ : vérifiez-les d'après les spécifications de la fraise et de la machine.

L'absence du matériau, du matériau d'outil ou du nombre de goujures produit **No suggestion** avec la raison. Fournissez la donnée nommée ; CamCraft ne la devine pas. Le groupe **Cutting data** de l'éditeur d'outil propose aussi **Add material row** pour enregistrer votre propre régime et votre propre avance pour chaque matériau. **Apply** enregistre ces lignes. Un matériau en double, ou un régime ou une avance non strictement positifs, sont refusés avec un message qui nomme l'outil. Les lignes et le choix du matériau sont conservés avec le projet.

## Recettes

Dans la fenêtre du tableau d'outils, la section **Cutting data** d'un outil ouvert contient une recette pour chaque matériau usiné. Une recette correspond à la vitesse de broche et à l'avance de l'outil pour ce matériau. La section l'explique en haut. La ligne du matériau du brut porte une étoile. Chaque ligne affiche aussi la vitesse de coupe et l'avance par dent qui découlent de sa vitesse de broche et de son avance.

- **Add material…** ajoute une ligne pour un matériau pour lequel l'outil n'a pas de ligne.
- **Suggest feeds and speeds** remplit une ligne à partir des tables de données de coupe (avances et vitesses).
- **Copy recipes from tool…** copie les lignes d'un autre outil.

Choisissez **Apply** pour conserver les lignes. Vérifiez chaque valeur suggérée d'après les spécifications de la fraise et de la machine.

<a id="holders-and-profiles"></a>

## Porte-outils et profils

Un outil de fraisage sans corps personnalisé utilise le cylindre de porte-outil défini par son diamètre et sa longueur. L'onglet **Profile** de l'éditeur propose **Draw holder** et **Draw cutter**. Un profil de porte-outil personnalisé est une table de positions axiales, de rayons et de rayons d'arc facultatifs. Choisissez **Apply profile** pour l'enregistrer. **Draw cutter** modifie le contour de la fraise, du col et de la queue ; choisissez **Apply cutter** pour enregistrer ce contour.

La **Holder library**, sous le profil du porte-outil, propose des porte-outils intégrés BT30, BT40, CAT40, Tormach TTS et à queue cylindrique. Sélectionnez **Library holder**, réglez la longueur de jauge et le dépassement, puis choisissez **Apply holder**. La longueur de jauge va de la ligne de jauge de la broche au nez du porte-outil. Le dépassement va de la pointe de l'outil au nez du porte-outil. Le sélecteur vérifie que la queue de l'outil convient au serrage choisi. L'outil enregistre le porte-outil appliqué sous son nom dans la bibliothèque, et les propriétés affichent le diamètre et la longueur de porte-outil de cette entrée. La table du profil affiche son contour. Si vous modifiez un point et choisissez **Apply profile**, le porte-outil devient un profil personnalisé.

Le porte-outil de la bibliothèque est une référence : son nom d'entrée, la longueur de jauge et le dépassement sont conservés avec l'outil. Une entrée de bibliothèque corrigée s'applique donc aux outils qui la désignent. Une entrée inconnue ou un ajustement non valide est refusé avec un message qui le nomme ; CamCraft ne le remplace pas par un autre porte-outil. L'application d'un contour inchangé conserve la référence. La modification d'un point le rend personnalisé.

**Changement de format de fichier incompatible :** les références de porte-outil exigent la version 70 ou ultérieure du format de projet, et la version 4 ou ultérieure de `.camtools`. Les anciennes versions du logiciel qui ne prennent en charge que la version de projet 69 ou la version 3 du tableau d'outils refusent ces fichiers plus récents. Une ancienne copie dessinée se charge comme un profil personnalisé avec le même contour. Un ancien cylindre de porte-outil conserve ses propres cotes ; aucun des deux n'est converti silencieusement en référence de bibliothèque.

La bibliothèque de porte-outils compte désormais davantage de cônes et de porte-outils :

- Porte-outils HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 et ISO30 pour défonceuse, chacun avec des mandrins à pince ER et des porte-outils Weldon à blocage latéral. Chaque cône HSK est aussi une interface de broche qu'un fichier machine peut désigner.
- Porte-outils BT50 et CAT50 avec des nez ER et Weldon.
- Porte-outils SK50 (ER16 à ER50, Weldon) et mandrins à pince ER50 sur les cônes BT40, CAT40, SK40, BT50, CAT50 et SK50.
- Mandrins de frettage DIN 69882-8 sur chaque cône, sauf TTS, HSK-A125 et HSK-E25. Le sélecteur les regroupe en une seule entrée "<taper> Shrink", par exemple "HSK-A100 Shrink".
- Mandrins hydrauliques expansibles sur HSK-A63, pour des alésages de 6 à 32 mm. Le sélecteur affiche une seule ligne, "HSK-A63 Hydraulic". Le corps est dessiné comme un seul cylindre droit plus large que le mandrin réel, de sorte que la vérification pèche par excès de prudence.
- Pinces ER intégrées, de ER11 à ER40. Un mandrin ER intégré, une pince et un outil monobloc intégré forment un assemblage d'outil.

L'onglet **Holders** de la fenêtre du tableau d'outils ouvre la page **Holders**. Son champ de recherche, **Search taper, clamp, size or name**, lit le cône, le serrage, une dimension et le nom. Les porte-outils de la bibliothèque sont rangés dans une section repliable pour chaque cône ; vos propres porte-outils figurent dans une liste à part. Cliquez sur un porte-outil, ou appuyez sur Enter ou Space sur la ligne active, pour voir ses caractéristiques et les outils qui l'utilisent. Un porte-outil intégré ne peut pas être modifié. Choisissez **Copy as user holder** pour créer un porte-outil que vous pouvez modifier. Un porte-outil utilisateur s'ouvre dans un formulaire : cône, serrage, plage de serrage, longueur de jauge et diamètres. Un dessin montre le nez de broche et la plage de queues. **Apply** met à jour chaque outil qui utilise le porte-outil en une seule étape d'annulation. CamCraft refuse une modification qui rompt l'ajustement d'un outil, et nomme l'outil.

Dans le formulaire, **Body diameter** est la partie en acier la plus large du corps sous la bride. Seul un porte-outil de frettage permet de la modifier : un corps ER ou Weldon est aussi large que son nez ; modifiez donc **Nose diameter** dans ce cas. **Largest diameter** est en lecture seule et affiche la valeur du dessin : la bride ou le corps, selon le plus large des deux. Un porte-outil de frettage dont la bride recouvre le corps ne peut pas être relu avec un corps plus petit que son acier : le formulaire et l'outil MCP `edit_user_holder` le refusent avec un message qui le nomme, ou bien le porte-outil s'ouvre dans l'éditeur de composants.

**Export…** écrit les porte-outils utilisateur du document dans un fichier de porte-outils (`.camcomponents`). **Import…** lit un tel fichier et ajoute ses porte-outils comme porte-outils utilisateur du document, en une seule étape d'annulation. Les outils MCP `export_holders` et `import_holders` font de même.

Le formulaire d'un porte-outil utilisateur permet aussi de modifier le contour point par point. **Edit outline…** ouvre la grille **Outline points** : une ligne pour chaque point, avec ses valeurs **Height** et **Radius** en mm, et une corbeille pour le supprimer. **Add point** ajoute une ligne, et **Cancel outline** abandonne la modification. Chaque cellule accepte une longueur de 0 à 1000 mm ; une valeur qui n'est pas une longueur, ou qui sort de cette plage, est refusée avec le nom de la cellule (par exemple "Point 3 radius must be from 0 to 1000 mm") et ne change rien. Les deux points situés sur l'axe, ainsi que tout point dont la suppression en laisserait moins de trois, n'ont pas de corbeille. **Apply outline** prend aussi en compte une valeur que vous êtes encore en train de saisir ; il s'agit d'une seule étape d'annulation, qui met à jour chaque outil utilisant le porte-outil. **Import model (STEP)…** tire le contour d'un fichier `.step` ou `.stp`. Pour un porte-outil qui serre l'outil (pince ER, alésage Weldon ou alésage de frettage), le contour doit couvrir le porte-outil depuis la face du nez jusqu'à la ligne de jauge, et sur cette étendue son rayon doit être supérieur au rayon de la plus grosse queue que le porte-outil serre. Un contour ou un corps STEP situé à l'intérieur de l'alésage de serrage est refusé par un message qui le nomme, avec la hauteur et le rayon, et rien n'est appliqué. Les deux boutons sont désactivés tant que les champs contiennent des modifications non appliquées.

Vérifiez les cotes sur l'ensemble réel. Une entrée de la bibliothèque ne mesure pas le porte-outil monté sur votre machine.

<a id="imported-and-modular-tool-bodies"></a>

## Corps d'outil importés et modulaires

Ajoutez l'outil avant d'importer un corps. Dans **Body**, choisissez **Import body…** et sélectionnez un modèle STEP, STL ou OBJ de porte-outil ou d'ensemble. Pour un outil de broche, définissez **Tool axis (model direction, tip to spindle)** et **Tip offset (model origin above the tip)**. **Pick tip** et **Pick axis** permettent de les placer à partir de l'aperçu. Choisissez **Apply body** pour enregistrer le positionnement. L'orbite, le zoom et les sélections modifient l'aperçu jusqu'à l'application.

Un porte-outil de tournage utilise les directions radiale et de broche, ainsi qu'un point de pointe dans le repère de tournage. Une barre d'alésage peut choisir son repère de corps. Vérifiez l'aperçu et les éventuels réglages de zone de plaquette avant d'appliquer le corps.

Un corps importé peut contenir plusieurs pièces modulaires. La section **Assembly** répertorie chaque pièce et ses systèmes de coordonnées nommés. Choisissez **Attach piece…** pour ajouter un adaptateur ou une unité de serrage au format STEP, STL ou OBJ. Si les champs **Target CSYS** et **Piece CSYS** restent vides, une contrainte automatique est demandée entre une paire unique `MCS` et `CSW` selon ISO 13399. Pour lever l'ambiguïté d'une contrainte, choisissez **Target piece** et saisissez les noms des deux systèmes de coordonnées. La liste des pièces utilise des indices qui commencent à zéro. **Remove** retire une pièce, et cette modification peut être annulée ; il ne peut pas retirer la dernière pièce.

Les formats STL et OBJ ne transportent pas de systèmes de coordonnées STEP nommés. Si l'assemblage automatique ne dispose pas de repères adaptés, utilisez des modèles STEP nommés adaptés ou les options de positionnement explicite proposées par [MCP](@/guide/automate/mcp.md). CamCraft refuse les contraintes manquantes ou ambiguës au lieu de deviner. Le corps combiné est enregistré avec le projet et la bibliothèque d'outils.

**Clear body** supprime un corps appliqué. Un outil de fraisage revient alors à son cylindre de porte-outil. Un outil de tournage sans corps n'a pas de porte-outil évalué. Lisez les avertissements de l'opération et les [refus](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Composants d'outil et empilages

Un outil peut être construit à partir de composants : par exemple un porte-outil, une pince et un corps de fraise, ou un porte-outil de tour et une plaquette. La liste des composants qui forment un outil est son empilage de composants. Le document contient un tableau de composants partagés. Une modification d'un composant met à jour, en une seule étape d'annulation, chaque outil qui l'utilise, et les opérations de ces outils passent à l'état Stale. CamCraft refuse, par un message qui nomme l'élément, la suppression d'un composant qu'un outil utilise, ainsi qu'un empilage dont les pièces ne s'ajustent pas.

CamCraft lit les codes de plaquette ISO 1832 et les codes de porte-outil ISO 5608. Il vérifie qu'une plaquette s'ajuste au logement d'un porte-outil et qu'une queue s'ajuste à un accouplement. Chaque incompatibilité a un motif désigné.

Dans la fenêtre de la bibliothèque d'outils :

- L'onglet **Tool** affiche le **Component stack** de l'outil. **Apply stack** l'applique en une seule étape d'annulation. **Detach to standalone tool** conserve l'outil sans ses liens vers les composants.
- L'empilage affiche la longueur d'outil, le diamètre de coupe et le rayon d'angle de l'ensemble de l'empilage. **Swap** remplace une pièce par une pièce qui s'ajuste, en une seule étape d'annulation.
- La source **My library** affiche votre bibliothèque de composants et le tableau des composants du document. **Show compatible parts** n'affiche que les pièces qui s'ajustent à la pièce sélectionnée.
- L'éditeur de composants modifie le nom, le code de plaquette et la longueur de jauge du porte-outil. Son bouton **Apply** met à jour, en une seule étape d'annulation, chaque outil construit à partir de la pièce.

Les fraises à surfacer et les fraises en bout à plaquettes indexables et à plusieurs logements tirent toute leur fiche d'outil des composants du document : goujures, longueur taillée, coupe au centre, matériau de l'outil et lignes de conditions de coupe. Une seule modification de la plaquette partagée met à jour chacun de ces outils.

Une barre d'alésage dans une douille VDI à alésage rond ou Weldon forme aussi un outil de tournage. L'empilage se place sur le poste axial, l'orientation est déduite du sens (droite ou gauche) du logement et de la plaquette, et la barre s'appuie sur la butée d'alésage que la douille indique, ou se place à son porte-à-faux indiqué. Le porte-à-faux est la valeur **Stick-out** de la ligne de la barre : la distance entre la face du nez de l'alésage et le point de coupe. Cela fonctionne aussi dans un alésage débouchant sans butée ; une butée indiquée ne fait alors que limiter la profondeur que la barre peut atteindre. Un porte-à-faux indiqué l'emporte sur la butée d'alésage, et un adaptateur monté dans un alésage peut aussi en indiquer un. Les valeurs de l'empilage affichent le porte-à-faux et son rapport au diamètre de la barre. Les bandes de dégagement sont lues sur les corps de tout l'empilage, douille et barre ensemble, la barre étant à son porte-à-faux indiqué. Un porte-à-faux inférieur ou égal à 0, qui ne laisse aucune partie de la queue dans l'alésage, ou qui pousse la queue au-delà de la butée d'alésage est refusé par un message qui le nomme. Un alésage qui ne suit pas l'axe de la douille, un bloc VDI, et un empilage dans lequel un composant a un corps de tour et un autre n'en a pas sont refusés par un message qui les nomme ; voir [Lire un refus](@/guide/reference/refusals.md).

CamCraft avertit également, sans rien bloquer, lorsqu'une barre ou un adaptateur dans un alésage rond ou Weldon a un porte-à-faux de plus de 4 x le diamètre de sa queue (D), ou lorsque moins de 3 x D de sa queue est serré dans l'alésage. Ce sont les limites recommandées que CamCraft indique pour une barre d'alésage en acier. L'empilage affiche l'avertissement (par exemple "overhang 4.6 x D exceeds 4 x D"), et la réponse MCP `get_tool_assembly` donne une liste `warnings` pour ce logement. Une queue dont le diamètre n'est pas connu ne reçoit aucun avertissement. Vérifiez les limites réelles du fabricant de votre barre.

Un outil de tournage peut être construit à partir d'un porte-outil de tour ou d'une barre d'alésage et d'une plaquette. Le **Component stack** propose les porte-outils de tour et les plaquettes qui s'y ajustent. Il affiche le rayon de bec, l'orientation et le cercle inscrit. L'empilage donne la pointe au centre du bec, l'orientation (1 à 8), le rayon de bec et un seul corps de dégagement pour tout l'empilage. Une modification de la plaquette met à jour chaque outil qui l'utilise.

Le projet enregistre son tableau de composants et l'empilage de composants de chaque outil (version 84 du fichier de projet). Vos propres composants se trouvent dans la bibliothèque de composants utilisateur, `components.camcomponents`, à côté des porte-outils intégrés et des outils de départ. **Save to My library** y ajoute un composant. Une modification dans la bibliothèque n'entre dans un projet que lorsque vous choisissez **Sync from library**, ce qui constitue une seule étape d'annulation. L'ouverture d'un projet n'applique jamais d'elle-même une modification de la bibliothèque.

La bibliothèque de composants conserve aussi, sous forme d'entrées facultatives, les données de fraise de fraisage d'un composant et les conditions de coupe d'une plaquette. **Sync from library** copie dans le document les valeurs que l'entrée de la bibliothèque indique, par la même modification de composant et en une seule étape d'annulation avec les outils qui en dépendent. Une entrée de bibliothèque plus ancienne qui omet un champ conserve la valeur du document. La bibliothèque refuse toujours un corps de tour et un enregistrement de maillage.

**My library** affiche "My library is empty" (Ma bibliothèque est vide) et indique le chemin où le premier enregistrement créera le fichier, tant que ce fichier n'existe pas. **Change location…**, sur cette ligne, ouvre un sélecteur de dossier et déplace **My library** vers un dossier de votre choix ; **Default location** revient à l'emplacement initial. Le choix est conservé après un redémarrage. CamCraft vérifie d'abord le nouveau dossier : un chemin relatif, un dossier absent ou un fichier de bibliothèque illisible qui s'y trouve sont refusés avec "My library location not changed: ..." et l'ancien emplacement reste. Un nouveau dossier sans fichier de bibliothèque reçoit une copie de vos propres entrées ; l'ancien fichier n'est pas touché.

**Body from file…** dans l'éditeur de composant définit le corps d'un composant à partir d'un fichier STEP, STL ou OBJ, en une seule étape d'annulation au cours de laquelle chaque outil construit à partir du composant est recalculé. Choisissez le juge du corps, Broche ou Tour. Un fichier STEP apporte ses propres repères ISO 13399 ; pour un fichier STL ou OBJ, le groupe **Mesh body** (corps en maillage) demande un nom, une origine, un axe Z et un axe X pour chaque repère (**Add frame**, **Remove frame**). Le groupe affiche le nom du fichier et les repères enregistrés sous forme de texte en lecture seule. Un refus s'affiche sur la ligne d'erreur de l'éditeur avec le préfixe "mesh body not set:". Une modification manuelle du corps supprime la trace du fichier. Dans la version navigateur, le bouton est désactivé, tout comme **Attach piece…**.

Les agents utilisent les mêmes commandes au moyen de `list_tool_components` et des autres outils de [MCP](@/guide/automate/mcp.md).

## Recettes de torche plasma

Une torche plasma peut porter des recettes de données de coupe pour une matière et une épaisseur de plaque exacte. Une recette enregistre l'avance de coupe, la saignée et, en option, les données de perçage et de hauteur. Les projets, les bibliothèques d'outils et les définitions d'outil MCP conservent ces lignes. La page de l'outil les conserve, mais ne les affiche pas comme de simples lignes de matière et ne propose pas encore d'éditeur de recettes.

La recette enregistrée ne modifie pas encore l'opération ni le programme post-traité. Voir [Recettes de torche enregistrées](@/guide/operations/operations-plasma.md#stored-torch-recipes) pour les champs, la validation et les limites actuelles.

## Import et export

**Export library…** écrit tous les outils du document dans un fichier `.camtools`, une table d'outils `.csv` Tormach PathPilot ou une bibliothèque `.TCM` Hurco WinMax (le choix se fait par le filtre d'enregistrement ou l'extension). Si le nom de fichier choisi n'a pas d'extension, CamCraft ajoute `.camtools`. Le format natif est du JSON avec `format: "camcraft-tools"`, un champ `version`, `units: "mm"` et un tableau `tools` d'enregistrements `{name, definition}`. L'écriture sélectionne la version qu'exigent les données d'outil enregistrées ; une bibliothèque avec des références de porte-outil exige au moins la version 4. Une bibliothèque avec une fraise à gauche exige la version 7. La version 8 contient les composants d'outil et les empilements d'outil. L'importation ajoute les composants d'outil dans la même étape d'annulation et réutilise un composant dont le contenu est identique. Elle refuse un composant différent qui a le même identifiant. Les longueurs dans `.camtools` restent en millimètres même lorsque l'affichage est en pouces. Les numéros d'outil de la commande appartiennent au document et ne sont pas enregistrés dans les définitions `.camtools`.

**Import library…** accepte les fichiers `.camtools` ou `.json` dans ce format natif, les tables d'outils `.csv` de fraiseuse Tormach PathPilot et les bibliothèques d'outils `.TCM` Hurco WinMax. La fonction accepte aussi un simple tableau JSON d'enregistrements `{name, definition}`, comme les outils listés par la commande MCP `get_job`. Une extension `.json` à elle seule ne rend pas compatible la bibliothèque d'un fournisseur. Les formats de bibliothèque Fusion et HSMWorks ne sont pas pris en charge.

Choisissez le mode d'importation avant d'ouvrir le fichier :

| Mode | Effet |
| --- | --- |
| **Add (rename duplicates)** | Conserve les outils existants. Ignore un outil identique. Renomme un outil différent dont le nom est déjà utilisé en `Name (2)`, puis avec le suffixe libre suivant. |
| **Update same-named** | Met à jour sur place les outils dont les noms correspondent. Conserve leurs numéros d'outil de la commande et les références des opérations. Ajoute les nouveaux noms. |
| **Replace library** | Met à jour les noms correspondants et ajoute les nouveaux noms. Supprime les outils du document absents du fichier, sauf si une opération les utilise. |

**Import tool holders** (dans **Settings > Tools and import** ; le menu **Import…** contient un lien vers cette option) détermine si les corps importés accompagnent les outils. L'option est cochée par défaut et mémorisée comme préférence de l'utilisateur. En mode Add, la décocher ajoute des enregistrements d'outil sans corps. En mode Update ou Replace, la décocher conserve un porte-outil existant du document ; un fichier sans corps conserve aussi ce porte-outil. Le porte-outil conservé doit s'ajuster à l'outil entrant. La modification d'un corps par une importation peut rendre des opérations obsolètes.

La même section de l'application de bureau comporte une ligne **cadmpeg program** : le chemin complet du convertisseur cadmpeg pour les fichiers de CAO natifs. Laissez-la vide pour rechercher dans PATH. Un chemin doit être absolu ; un chemin refusé est indiqué sur la ligne d'état et ne change rien. Aucun format natif n'est encore converti par ce moyen.

L'ensemble du fichier et l'importation prévue sont vérifiés avant toute modification. Une importation constitue une seule étape d'annulation. Le résultat indique quels outils ont été ajoutés, renommés, ignorés, mis à jour, remplacés ou supprimés, et quels porte-outils sont arrivés. Voir [CLI](@/guide/automate/cli.md) et [MCP](@/guide/automate/mcp.md) pour les échanges sans interface graphique.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tables d'outils des machines (Tormach PathPilot et Hurco WinMax)

CamCraft importe et exporte les tables d'outils de la commande pour que les numéros d'outil et les diamètres de votre tâche d'usinage correspondent à votre machine ou à votre simulateur sans ressaisir chaque ligne.

### Tormach PathPilot (.csv)

**Importer des outils de PathPilot dans CamCraft :**

1. Sur la commande PathPilot (ou PathPilot Hub), ouvrez l'onglet **Offsets** et choisissez **Export**.
2. Saisissez un nom de fichier et enregistrez le fichier `.csv`. Sur une machine, copiez le fichier sur une clé USB depuis l'onglet **File**.
3. Dans CamCraft, faites correspondre les unités du document (**mm** ou **Inches**) aux unités de votre machine PathPilot (ou transmettez `"units"` dans les appels MCP ou de script).
4. Ouvrez **Tool library**, choisissez un mode d'importation (utilisez **Replace library** si vous remplacez un jeu d'outils existant qui partage des numéros `T`), puis choisissez **Import library…** pour sélectionner le fichier `.csv`.

Pour chaque ligne remplie, CamCraft lit le numéro d'outil (1–1000), le diamètre, la description et les marqueurs facultatifs (`R:` rayon d'angle, `loc:` longueur taillée, `<n>FL` nombre de goujures, matière et numéro `[part]` Tormach). Il conserve le champ `Description` de PathPilot comme nom d'outil et ignore les emplacements d'outil vides. Les valeurs `Z offset` de PathPilot sont des valeurs de remplissage propres à la machine et ne sont pas traitées comme le porte-à-faux de l'outil ; les valeurs `Max RPM` négatives (comme `-2.0` sur un palpeur) sont des marqueurs, et non des vitesses de broche. Complétez dans CamCraft les champs manquants, tels que les goujures, la longueur taillée, les vitesses et avances et la géométrie du porte-outil, avant de générer les trajectoires d'outil.

**Envoyer des outils CamCraft vers PathPilot Hub ou la machine :**

1. Attribuez à chaque outil le numéro d'outil de la commande que vous voulez faire sortir au post-traitement (`1`–`1000`). Lors du post-traitement, CamCraft écrit ces numéros d'outil de la commande sous la forme `T<n>` (et les corrections de longueur `H<n>`).
2. Dans **Tool library**, choisissez **Export library…** et enregistrez avec une extension `.csv` (avec les unités de document qui correspondent au profil de votre machine PathPilot ou de Hub). CamCraft écrit la ligne d'en-tête obligatoire `Mill Tool Table` et les colonnes `Tool number,Description,Z offset,Diameter,...` avec des corrections mises à zéro.
3. Dans PathPilot ou PathPilot Hub, ouvrez l'onglet **Offsets**, choisissez **Import** et sélectionnez le fichier `.csv` exporté pour que le simulateur ou la machine contienne les mêmes numéros d'outil et les mêmes diamètres que votre programme `.nc` post-traité. Avant de couper, mesurez par affleurement ou saisissez les corrections d'outil en Z sur la commande.

### Hurco WinMax (.TCM)

**Import library…** lit aussi les bibliothèques d'outils XML `.TCM` Hurco WinMax, en conservant les numéros d'outil, les noms, les diamètres, les nombres de goujures, les longueurs de goujure et d'outil, les angles, les rayons de pointe, les pas de filetage, les noms de fabricant et `AbsoluteGaugeLength` (comme longueur de jauge du porte-outil). Les codes `ToolType` de Hurco sont mis en correspondance de façon stricte avec les types d'outil de CamCraft ; tout type d'outil WinMax pour lequel CamCraft n'a pas de type correspondant (comme les fraises pour rainures de clavette, les fraises à queue d'aronde, les fraises à arrondir les angles ou les fraises à lamer en tirant) est refusé, avec indication de son nom, au lieu d'être deviné.

**Export library…** avec une extension `.TCM` écrit un fichier XML en UTF-8 avec BOM et fins de ligne CRLF, qui contient uniquement les champs de géométrie d'outil gérés par CamCraft. L'état de la commande (`UsedTime`, `Flags`, `GeometryFlags` et les index de décalage du palpeur) est omis, afin que l'importation dans WinMax ne réinitialise pas la durée de vie des outils ni les données du palpeur. L'acceptation, par une commande WinMax 9.01, des fichiers `.TCM` partiels exportés depuis CamCraft doit encore être vérifiée sur la machine.

Ce que le fichier indique dans `AbsoluteGaugeLength` dépend du porte-outil de l'outil :

| Porte-outil | `AbsoluteGaugeLength` |
| --- | --- |
| Aucun corps de porte-outil | La longueur du porte-outil de l'outil, telle que saisie sur l'outil |
| Porte-outil de bibliothèque (choisi, ou celui par défaut de la machine) | La longueur de jauge de la bibliothèque |
| Corps de porte-outil de tour (une barre d'alésage) | La longueur du porte-outil de l'outil, telle que saisie sur l'outil |
| Profil de porte-outil dessiné, corps de porte-outil importé, empilement de composants | Aucun fichier : l'exportation refuse l'outil |

Un porte-outil dessiné ou importé, ou un empilement de composants, n'indique pas de longueur d'outil, et on ne sait pas ce que fait une commande WinMax d'un outil auquel cet élément manque. L'exportation refuse un tel outil avec un message qui le nomme et n'écrit aucun fichier. Exportez-le vers `.camtools`, qui conserve le porte-outil entier.

L'exportation refuse aussi un outil dont le fichier ne peut pas transmettre le diamètre de porte-outil : l'importation donne à un outil qui a une longueur de jauge un porte-outil d'un diamètre égal à deux fois le diamètre de la queue, et d'au moins 20 mm. Un porte-outil plus large, tel qu'un porte-outil de bibliothèque, est refusé, avec indication de son nom ; utilisez `.camtools` pour le conserver.

## Numérotation des outils

**Tool number** définit le numéro d'outil de la commande de la machine. Zéro désigne la position de l'outil dans la liste d'outils du document, à partir de un. Un numéro explicite doit être compris entre 1 et 99999. Une machine peut indiquer une limite de commande plus petite (`tooling.max_tool_number`, voir [Machines](@/guide/check-and-post/machines.md)) ; chaque post-processeur refuse un numéro d'outil supérieur à cette limite. Le numéro d'outil fournit le mot `T` du programme post-traité et le numéro de correction de longueur lorsque ce post-processeur en utilise un. Les outils importés d'une table `.csv` PathPilot ou `.TCM` Hurco conservent les numéros d'outil de la commande indiqués dans leur fichier (`T<n>`), et l'importation constitue une seule étape annulable.

Deux outils différents ne peuvent pas utiliser le même numéro explicite. Plus tard, une vérification effectuée lors du post-traitement détecte aussi un conflit entre un numéro explicite et un numéro automatique issu de la position dans la liste. La vérification porte sur les outils utilisés sur chaque machine, y compris les outils utilisés par des réglages différents sur cette machine. Avant le post-traitement, attribuez des numéros distincts qui correspondent à la table d'outils de la machine réelle.

## Refus courants

| Message ou situation | Action |
| --- | --- |
| `the document has no tools to export` | Ajoutez un outil avant d'exporter. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, version non prise en charge ou unités non prises en charge | Utilisez un fichier `.camtools`, `.csv` PathPilot ou `.TCM` Hurco valide. Conservez intacte la ligne 1 de PathPilot. |
| Un outil apparaît deux fois, n'a pas de nom ou a des dimensions non valides | Corrigez l'enregistrement nommé. Les tailles doivent être finies et valides pour le type d'outil. |
| Le type d'outil Hurco n'a pas d'équivalent parmi les types d'outil CamCraft | Supprimez ou convertissez le type d'outil Hurco non pris en charge qui est nommé (par exemple rainure de clavette, queue d'aronde ou lamage arrière). |
| `tool number T<n> is already '<other>'s` | Utilisez le mode **Replace library** ou renumérotez d'abord l'outil du document qui est en conflit. |
| `nothing to import` | Chaque outil importé correspond déjà au document. Aucune modification n'est nécessaire. |
| `replace would remove tool` | Conservez cet outil dans la bibliothèque ou affectez un autre outil à l'opération nommée. |
| Un corps conservé ou importé ne s'ajuste pas | Corrigez les cotes ou le placement de l'outil et du corps. L'importation n'applique rien. |
| Une contrainte d'assemblage est absente ou ambiguë | Fournissez les repères requis et sélectionnez les systèmes de coordonnées nommés de la cible et de l'élément à assembler. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Utilisez le post-processeur Haas, qui écrit un taraud à gauche sous la forme G74. Avec chacun des autres post-processeurs, utilisez un taraud à droite ou réalisez le filetage autrement. |
| `would both post as T` | Attribuez aux deux outils nommés des numéros d'outil distincts pour la commande CNC. |

Ces contrôles ne remplacent pas la mesure, une table d'outils correcte sur la machine ni [la mise au point du programme](@/guide/fundamentals/proving-out.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
