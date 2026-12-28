+++
title = "Opérations de fraisage 2D"
description = "Une section par type de fraisage 2D et de perçage : son usage, ses principaux réglages et valeurs par défaut, ce qu'il sélectionne et les refus que vous risquez le plus de rencontrer."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence des types d'opération des groupes **Milling 2D** et **Drilling** du ruban des [opérations](@/guide/operations/_index.md) (voir [Utilisation du palpeur](@/guide/operations/operations-probing.md) pour Probe). Pour les onglets eux-mêmes et ce que sélectionne un clic, voir la page des opérations ; pour la signification d'un refus en général, voir [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min). Une opération nouvellement créée démarre avec les valeurs par défaut suivantes : avance 1200, avance de plongée 300, fraisage en avalant activé, dégagement 25 au-dessus du dessus du brut, haut au sommet du modèle, bas au bas du modèle, profondeur de passe 5, prise de passe latérale 3 et, lorsque le type en possède un, un plan de retrait 10 au-dessus du dessus du brut. Une opération dont on a changé le type conserve les valeurs qu'elle avait déjà. Les opérations Poche, Adaptatif 2D et Décalage 2D fixent leur hélice d'entrée à 0.4 x le rayon de l'outil lorsqu'elles sont créées avec un outil.

Chaque type d'opération vérifie son outil. Les opérations Face, Contour, Poche, Adaptatif, Décalage, Rainure, Rainure trochoïdale, Circulaire et Alésage coupent avec une fraise en bout plate ou une fraise torique ; une opération Rainure avec un **Floor radius** (une rainure à fond arrondi) coupe avec une fraise en bout hémisphérique ; les opérations Tracé et Graver acceptent toute fraise ou un outil à conicité ; V-Carve n'accepte qu'une fraise conique à chanfreiner (V-bit) ; l'opération Rainure en contre-dépouille n'accepte qu'une fraise pour rainure en T, pour logement de clavette, à queue d'aronde ou de type sucette (lollipop). Un outil inadapté est refusé avec un message qui le nomme ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), et un document sans outil adapté est invité à en ajouter un à la bibliothèque d'outils.

Utilisez Ctrl+click pour constituer une sélection d'éléments à partir de plusieurs arêtes. CamCraft accepte la première arête même lorsque cette arête seule ne peut pas définir une région ; **Generate** vérifie la sélection terminée. Une ligne de limite activée accepte les faces et les arêtes, quel que soit le mode de sélection de la barre d'outils. Sa limite ouverte peut contenir des chaînes séparées qui conservent la zone située entre elles. Les chaînes qui se croisent, se touchent ou sont ambiguës sont refusées ; l'opération Contour suit toujours une seule chaîne de limite ouverte. Les limites Include et Exclude doivent rester fermées. Une limite Include ou Exclude peut aussi être une chaîne fermée ou un calque entier d'une esquisse DXF placée. Une chaîne ouverte à cet endroit est refusée avec un message qui la désigne ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Une limite restreint la trajectoire, sinon elle est refusée. Sur une opération d'évidement telle que Poche 2D, une limite Include située entièrement dans la zone déjà usinée "adds no area, so it limits nothing" (elle n'ajoute aucune surface et ne limite donc rien) et elle est refusée à la génération avec un message qui la nomme : pour garder la coupe à l'intérieur de cette boucle, définissez-la plutôt comme **Boundary**. Une limite vue par la tranche selon l'axe de l'outil de l'opération n'y délimite aucune surface, et elle est refusée dès que vous la définissez. Une trajectoire d'outil enregistrée avant cette règle est signalée **Stale** une fois, puis se génère à nouveau.

Dans **Geometry > Boundary > Tool**, **Inside boundary offset** déplace l'arête ou la boucle de face sélectionnée avant le confinement de l'outil : une valeur positive agrandit la zone vers l'extérieur et une valeur négative la réduit. **Outside boundary offset** déplace uniquement la limite côté brut d'une limite ouverte ; l'arête sélectionnée reste en place. Par exemple, Outside boundary offset -2 mm ramène les passes à vide de 2 mm vers l'intérieur sans déplacer l'arête côté pièce. Une zone fermée n'a pas de côté extérieur, ce réglage n'y a donc aucun effet. Les limites qui se croisent ou sont ambiguës sont toujours refusées ; corrigez les sélections au lieu d'ajouter un décalage.

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

<a id="dxf-profiles"></a>

## Profils DXF

Un profil DXF appartient au brut d'une configuration de la pièce ; ce n'est pas un modèle solide. Voir [Placer un profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Une opération 2D peut désigner le profil comme sa source. **Les opérations Contour 2D, Chanfrein 2D, Tracé, Graver, Rainure, Rainure trochoïdale, Poche 2D, Adaptatif 2D et Décalage 2D se génèrent à partir de chaînes ou de calques sélectionnés.** Les autres types 2D, dont Face, refusent avec un message qui les nomme et ne laissent aucune trajectoire d'outil. Les opérations Contour 2D, Chanfrein 2D, Tracé et Graver se génèrent aussi à partir d'un profil entier. L'opération Chanfrein exige des chaînes dessinées fermées : un dessin ouvert n'indique aucun côté matière. Pour chanfreiner une arête ouverte de la pièce, sélectionnez plutôt cette arête sur le modèle ; une arête ouverte du modèle tire son côté de la paroi située sous elle. Les opérations Contour, Tracé et Graver prennent aussi en charge les chaînes ouvertes, avec leurs propres restrictions. Un profil entier est refusé comme source des opérations Poche 2D, Adaptatif et Décalage. Sélectionnez plutôt les chaînes fermées voulues ou un calque. Les opérations Rainure et Rainure trochoïdale exigent la sélection d'un seul contour de rainure ou d'un seul axe, et non du profil entier. Une opération coupe une seule chaîne : créez une opération pour chaque rainure d'un calque. Un axe peut être droit ou courbe (lignes et arcs tangents, voir Rainure ci-dessous). Une chaîne fermée est toujours lue comme un contour de rainure, jamais comme un axe. L'opération Contour au fil, hors du groupe de fraisage, prend en charge une seule chaîne fermée sélectionnée, sous réserve de ses contrôles du fil et du brut. Un profil n'a ni haut ni bas de modèle : utilisez des références de hauteur liées au brut ou fixes. Les opérations 3+2 inclinées sur des profils sont refusées.

Pour [Chanfrein 2D](#2d-chamfer), une chaîne dessinée n'autorise pas à chanfreiner une pièce à conserver. Le contrôle de recouvrement sur l'ensemble de la sélection utilise les régions échantillonnées, avec la tolérance de courbe et de grille décrite ci-dessous. Ce n'est pas un test d'intersection exact des courbes d'origine. Les chaînes identiques et les chaînes imbriquées qui partagent une limite sont également refusées. Ces contrôles s'appliquent avant la génération, pour tout décalage de pointe et tout côté matière, Auto compris. Les régions échantillonnées séparées, strictement imbriquées, en contact par une arête ou en contact par un point restent admissibles, sous réserve des contrôles de côté, d'outil et de dégagement du décalage ci-dessous. Des courbes analytiquement imbriquées, plus proches que leur erreur d'échantillonnage, peuvent avoir des limites échantillonnées qui se croisent et être refusées. De minimes effets de crénelage de la grille peuvent aussi transformer un contact réel en un refus pour limites coïncidentes ; il n'est pas garanti que chaque contact véritable ou courbe imbriquée sera généré.

## Surépaisseur au fond

Dans **Heights**, pour **Face**, **Contour 2D** ou **Poche 2D**, réglez **Surépaisseur au fond** pour ajuster le dernier niveau de coupe. Une valeur positive laisse de la matière au-dessus de **Bottom Z** ou de **Cut Z**. Une valeur négative coupe sous cette hauteur lorsque les contrôles de la pièce, du brut et du montage le permettent. La valeur zéro conserve les niveaux de coupe habituels. **Stock to leave** définit toujours la surépaisseur radiale sur la paroi. CamCraft refuse un dernier niveau situé à la hauteur du **Top Z** de l'opération ou au-dessus. Pour une surépaisseur de **Face** différente de zéro, activez **Stage down to Cut Z** et réglez **Top Z** et **Stepdown**. **Top Z** donne à CamCraft une limite explicite pour la dernière coupe. Pour une opération **Face** à un seul plan sans **Top Z**, laissez **Surépaisseur au fond** à zéro.

Les anciens projets et recettes de coupe sans **Surépaisseur au fond** enregistré se chargent avec la valeur zéro. Une bibliothèque contenant une surépaisseur différente de zéro utilise la version 2 des recettes de coupe. Un CamCraft plus ancien refuse toute la bibliothèque tant qu'une de ses recettes a une surépaisseur différente de zéro. Une bibliothèque dont toutes les surépaisseurs sont nulles utilise la version 1.

## Face

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vue de dessus de passes parallèles de dressage sur le dessus du brut.](../../../operation-paths.svg#Face)

**Usage :** enlever la matière du brut située au-dessus de la pièce ; c'est généralement la première opération. Une nouvelle opération Face coupe par paliers, du dessus du brut jusqu'au dessus de la pièce. Le départ et la sortie sont **Automatic**. Dans le groupe **Geometry** ouvert, **Pick start** ou **Pick exit** suivi d'un clic sur la pièce ou sur le brut inscrit le point ; le générateur l'accroche à un coin de la face. **Type X Y** part du coin automatique. Choisissez cette opération plutôt qu'une poche lorsque la zone à dégager est tout le dessus du brut, et non une région à l'intérieur de la pièce.

**Sélections :** aucune n'est nécessaire. Par défaut, l'opération dresse toute la surface délimitée par le contour du brut ; les sélections la limitent à une zone plus petite.

Lorsque vous sélectionnez une face, la légende des hauteurs dans la zone d'affichage montre une ligne **Picked face** sous **Cut** : la hauteur de la face et la matière du brut au-dessus d'elle. Cette ligne ne modifie aucune hauteur. Si la sélection ne donne aucun plan, la ligne indique pourquoi et quoi sélectionner à la place. Par exemple, un "open body" (corps ouvert) a un trou dans son maillage : réparez le maillage, ou sélectionnez une face d'un corps fermé. Dans une vue étroite, la ligne occupe deux lignes, ou n'affiche que la hauteur ou la cause.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Cut Z | dessus du modèle + 0 (dessus du brut + 0 lorsqu'aucune pièce n'est chargée) |
| Hauteurs | Descente par paliers jusqu'à Cut Z (Top Z, profondeur de passe) | activé : Top Z vide (à partir du dessus du brut), profondeur de passe 0.5 mm |
| Hauteurs | Surépaisseur au fond | 0 |
| Passes | Prise de passe latérale (espacement en Y) | 3 |
| Passes | Trous | Passer par-dessus (ou Couper à travers le vide en passe à vide, passer par-dessus les îlots ; Couper tout droit à travers) |
| Passes | Début de la passe | Auto, non utilisé : les rangées vont d'un bord à l'autre, il n'y a donc pas d'ordre intérieur ou extérieur |

Dans **Passes**, activez **Arc turns at row ends** pour arrondir les demi-tours entre les rangées de dressage. Avec **Arc radius = half the row spacing**, le demi-tour est un demi-cercle là où la place le permet. Pour définir un **Arc radius** plus petit, décochez cette case. Là où il y a de la place, CamCraft relie deux quarts d'arc par un déplacement en ligne droite hors de la zone de dressage.

**Do not touch** se trouve dans **Geometry > Boundary > Boundaries** (limites). Choisissez **Pick protected**, sélectionnez des faces du modèle ou des chaînes d'arêtes, puis choisissez **Done** et **Apply**. **Clearance** ajoute un dégagement autour de l'ensemble d'outil complet (goujures, queue et porte-outil). Les rangées de dressage s'arrêtent avant les éléments protégés quand chaque niveau conserve un espace sûr ; la matière à cet endroit n'est pas dressée. Quand un élément protégé bloque un ou plusieurs niveaux de dressage inférieurs, de sorte que la face s'arrêterait au-dessus de **Cut Z**, CamCraft refuse l'opération avec un message qui nomme l'élément (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) au lieu de s'arrêter avant la cote avec une simple note. Quand aucun niveau n'a d'espace sûr pour le dressage, CamCraft refuse avec `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Les éléments protégés restent en surbrillance tant que l'opération est sélectionnée.

**La prise de passe latérale la plus large.** Une opération Face refuse une prise de passe latérale plus large que ce que son outil dégage en une rangée : une nervure resterait entre deux rangées. Une fraise en bout dégage son diamètre. Une fraise torique dégage son plat, soit le diamètre moins deux rayons d'angle : une fraise torique de 10 mm avec un rayon d'angle de 1 mm accepte au plus 8 mm. Une fraise à surfacer à plaquettes indexables dégage son diamètre de coupe à la pointe (DC) moins deux rayons de bec, et non le diamètre plus grand au sommet de sa coupe : une fraise à 45 degrés avec DC 50 et un bec de 0.8 mm accepte au plus 48.4 mm. Une nouvelle opération Face démarre à 3 mm pour chaque outil ; réglez donc une prise de passe latérale plus petite pour une fraise en bout de 2 mm. Une face qui ne demande qu'une seule rangée ne lit aucune prise de passe latérale.

**Ce que le plat n'atteint pas.** Une fraise torique ou une fraise avec un angle d'attaque laisse de la matière au-dessus de Cut Z là où son plat ne passe pas : le long d'une paroi, le long des bords d'une face plus large que le plat qui ne demande qu'une rangée, et à côté d'un trou que les passes franchissent sans relever l'outil. L'opération s'affiche alors comme incomplète, et sa note indique la dimension : la largeur d'une bande, la hauteur et la largeur d'une crête de coin, ou la surface à côté des trous. Une fraise en bout plate ne laisse pas de telle crête.

**Refus courants :** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (la prise de passe latérale laisse des bandes hors de la portée de l'outil) ; "staged facing needs a positive stepdown" (le dressage par niveaux exige une profondeur de passe positive) ; "Top Z (first cut level) is below Cut Z" (Top Z, le premier niveau de coupe, est sous Cut Z) ; "clearance plane not above the first cut level" (le plan de dégagement n'est pas au-dessus du premier niveau de coupe) ; "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (impossible de dresser la face jusqu'à Cut Z en restant à distance des éléments protégés).

<a id="2d-contour"></a>

## Contour 2D

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vue de dessus d'un profil en décalage suivi autour d'une paroi.](../../../operation-paths.svg#Contour)

**Pour :** une paroi, intérieure ou extérieure, suivie sur une série de niveaux : profils, bossages et alésages. Préférez cette opération à une poche quand seule la paroi doit être usinée.

**Sélections :** des faces ou des chaînes d'arêtes fermées pour la paroi ; une chaîne ouverte peut être ajoutée comme limite ouverte.

**La page Contour.** Contour 2D a une page à une seule colonne, sans onglets. Un bandeau d'état en haut affiche un seul mot d'état : **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ou **Blocked**. En dessous, six groupes repliables contiennent les réglages : **Tool and cutting data** (outil et données de coupe), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** et **Accuracy and output**. Un groupe replié affiche un résumé de ses valeurs sur une ligne, et un groupe qui présente un problème affiche une marque d'avertissement. Chaque ligne de hauteur (**Clearance** (dégagement), **Retract** (retrait), **Top**, **Bottom**) affiche en dessous son résultat sous la forme du Z dans le décalage d'origine du réglage ; quand aucun Z de décalage d'origine ne peut être donné (système de coordonnées pièce (WCS) tourné, retourné ou avec la pièce dans la broche), elle affiche le Z absolu (repère global) et en indique la raison. **Generate**, **Apply** et **Close** sont en bas de la page ; **Rename**, **Clear toolpath**, **Discard edits** et **Delete operation** sont dans son menu d'options supplémentaires.

**Finish in this operation** (groupe Passes) exécute une séquence de finition après la passe d'ébauche. Quand cette option est désactivée, l'opération n'a aucun enregistrement de finition. Quand elle est activée, la séquence démarre avec **Finish allowance** (`A`) à 0.25 mm (la matière radiale qui s'ajoute à **Stock to leave** `S` et que les passes de finition enlèvent), **Finishing passes** (`N`) à 1 (de 1 à 64) et **Spring passes** à 0 (de 0 à 4).

- **Bandes radiales :** la bande d'ébauche coupe à `S + A`, chaque passe de finition `i` (`1..=N`) coupe à `S + A * ((N - i) / N)`, de sorte que la dernière passe de finition arrive à `S`, et chaque passe à vide répète cette dernière trajectoire de paroi à `S`. La valeur finale **Stock to leave** (`S`) reste sur la paroi et sur le fond. Par exemple, `S = 0` mm, `A = 0.30` mm, `N = 2` et `1` passe à vide donnent les surépaisseurs de bande `0.30, 0.15, 0, 0` mm : la bande d'ébauche laisse `0.30` mm, la passe de finition 1 laisse `0.15` mm, la passe de finition 2 coupe jusqu'à `0` mm (`S`), et la passe à vide répète cette trajectoire de paroi à `0` mm. Avec `S = 0.10` mm et les mêmes `A`, `N` et passe à vide, chaque bande est plus grande de `0.10` mm (`0.40, 0.25, 0.10, 0.10`) et il reste `0.10` mm de surépaisseur de matière ; la surépaisseur de finition `A` est la matière entre la bande d'ébauche et `S`, et non la surépaisseur finale.
- **Avance de finition :** **Override finish feed** (groupe Tool, outil) copie la valeur actuelle de **Feed** dans **Finish feed** à l'activation, puis la conserve indépendamment des modifications ultérieures de **Feed** ; si vous le désactivez, les passes de finition et les passes à vide héritent de nouveau de **Feed**. La valeur forcée reste dans l'opération tant que la séquence est désactivée.
- **Approches et sorties, retraits et refus :** chaque bande réutilise les réglages d'approche et de sortie de l'opération et se rétracte jusqu'au plan de dégagement entre les bandes radiales. Les restrictions existantes de la compensation de fraise (G41/G42) s'appliquent, et si une bande suivante ne peut pas être coupée proprement, l'opération est refusée avec un message qui la nomme.
- **Quand utiliser une opération distincte :** utilisez des opérations d'ébauche et de finition distinctes quand la finition exige un autre outil ou une autre stratégie d'entrée, et utilisez une passe de finition **Poche 2D** distincte pour l'évidement d'une poche plutôt que de répéter une trajectoire d'évidement de zone. Apply envoie les valeurs par la même modification annulable que MCP, et une valeur incorrecte est refusée avec un message qui la nomme.

Pour un profil DXF placé, chaque chaîne d'esquisse ouverte propose, sous **Per-chain overrides**, le choix **Centerline**, **Left** ou **Right**. Left et Right placent le centre de l'outil à une distance de la chaîne égale à un rayon de fraise plus **Stock to leave**. La première primitive de la chaîne dans l'ordre d'importation définit sa direction. Les entités directes précèdent les INSERT développés ; les éléments propres d'un bloc précèdent les INSERT imbriqués. La symétrie miroir est appliquée avant ce choix. Des primitives de directions mélangées n'ont pas de direction dessinée unique ; vérifiez donc les extrémités indiquées et l'aperçu. Left et Right utilisent cette direction après **Reverse** ; modifier le réglage d'usinage en avalant de l'opération change le sens de coupe, et non le côté physique choisi. Centerline conserve le parcours existant sur la chaîne. Un choix explicite Left/Right est prioritaire sur le réglage Side de l'opération pour cette chaîne. Les chaînes d'esquisse fermées conservent leurs choix Auto, Inside et Outside.

Une nouvelle sélection de la géométrie ou un changement de la source supprime les choix Left/Right hérités pour les chaînes qui ne sont plus sélectionnées ; Undo restaure à la fois la source et ses choix. Les anciennes lignes inactives Inside/Outside ou Reverse n'ont aucun effet. Une ligne Left/Right fournie explicitement doit désigner une chaîne ouverte sélectionnée ; sinon, elle est refusée avec un message qui la nomme, y compris après l'ouverture d'un projet. Si le profil sélectionné ne peut pas être lu, CamCraft conserve ses choix et signale l'erreur de lecture au lieu de les effacer sans avertir.

MCP utilise le même réglage dans `set_operation_geometry` : une sélection `sketch_chain` peut contenir `"side":"left"` ou `"side":"right"`, avec en option `"reverse":true`. Pour un parcours ouvert sur l'axe, omettez `side` ou indiquez `null`. Pour une chaîne d'esquisse ouverte, `list_features` renvoie `drawn_start` et `drawn_end` en coordonnées globales. Choisissez Left/Right en regardant de `drawn_start` vers `drawn_end`, puis appliquez Reverse. Les deux champs sont nuls pour une chaîne fermée. Les anciens champs `start` et `end` conservent leur ordre canonique pour les clients existants et pour le déplacement inchangé sur l'axe sans réglage de côté ; ils n'indiquent pas le sens du dessin. Inside/Outside sur une chaîne ouverte et Left/Right sur une chaîne fermée sont refusés avec un message qui nomme la chaîne. Ces choix par chaîne ne modifient pas les réglages de côté matière de **Boundaries** et ne s'appliquent pas à l'opération Chanfrein 2D.

Une chaîne d'esquisse à côté défini qui se touche elle-même, repasse sur elle-même ou a un décalage replié est refusée avec un message qui nomme la chaîne. À la profondeur de coupe, son parcours principal, sa plongée, ses approches, ses sorties et leurs prolongements doivent rester, par rapport aux parois fermées sélectionnées et aux parois ouvertes à côté défini, à une distance d'au moins un rayon de fraise plus **Stock to leave**. La tolérance d'effleurement est la plus petite de ces deux valeurs : 0.01 mm ou la moitié de ce décalage ; un contact réel entraîne toujours un refus. Une approche ou une sortie qui croise une autre branche de cette paroi est refusée, même dans les tâches d'usinage avec brut seul. Les trajectoires des chaînes fermées sont aussi vérifiées par rapport aux parois ouvertes à côté défini, y compris la hauteur du dessus de leur source quand elle est reportée dans la coupe. Un refus nomme la paroi et la chaîne en cours de coupe, ou indique qu'il s'agit d'un groupe quand plusieurs boucles fermées sont coupées en une seule passe. Les axes ouverts sans réglage de côté ne sont pas des parois et conservent le mouvement demandé, mais leurs coupes finales doivent aussi rester à distance d'une paroi à côté défini de la même opération. Utilisez une opération sur l'axe distincte pour un croisement voulu. Sans chaîne ouverte à côté défini, le comportement existant est inchangé. Les axes sans réglage de côté conservent aussi leurs messages de refus existants. Les pattes et les sélections de départ et de sortie de la source sont également refusées pour ce parcours. Les vérifications existantes de la compensation par la commande ou d'usure sur les chaînes ouvertes s'appliquent toujours ; les approches et sorties, les niveaux de profondeur, les entrées et les liens conservent leur comportement existant. Examinez l'aperçu et la trajectoire générée avant de post-traiter.

Ces vérifications de paroi ajoutées utilisent des approximations par cordes, et non la distance exacte à la courbe. Les arcs CL demandent une flèche de corde de 0.001 mm ; les échantillons de chaînes DXF demandent 0.0001-0.0005 mm, selon la tolérance de l'opération. Chaque échantillonneur limite un arc à 1024 segments. Lorsque ces erreurs demandées sont respectées, le dégagement réel peut être inférieur d'environ 0.0015 mm au résultat échantillonné, en plus de la marge de frôlement admise. Sur un arc très grand, les limites de l'échantillonneur peuvent rendre ses cordes moins précises. La vérification exige alors un dégagement plus grand, si bien que cette borne reste valable. Un arc d'entrée vertical (XZ ou YZ) peut être refusé juste au-dessus de la matière, à moins de deux fois sa propre erreur de corde. Si les cordes d'une chaîne ouverte à côté défini sont trop écartées de la courbe pour vérifier son propre parcours, la chaîne est refusée et le message la nomme. Divisez cette courbe en arcs plus courts. Une chaîne fermée n'est pas refusée pour ce seul motif, mais seulement lorsqu'une coupe à côté défini s'en approche.

La modification de la géométrie importée, des calques ou de l'ordre de dessin dans un dessin source rend périmée une opération comportant une chaîne Left/Right. Cela concerne aussi les chaînes que vous n'avez pas sélectionnées, et les modifications qui conservent tous les identifiants de chaîne. Générez-la de nouveau.

Avec **Do not touch**, l'aperçu montre toujours le parcours nominal. Il lit les éléments protégés pour concorder avec la décision de la génération ; Generate vérifie la trajectoire de coupe qui reste après son rognage par les zones protégées. Dans un réglage avec un décalage d'origine incliné, l'aperçu peut montrer un parcours que Generate refuse.

| Groupe | Réglage | Par défaut |
|---|---|---|
| Géométrie | Côté | Auto (Inside, Outside) ; Auto peut aboutir à Inside d'après les anneaux sélectionnés, et l'indique |
| Hauteurs | Retrait (entre les passes) | dessus du brut + 10 |
| Hauteurs | Profondeur de passe | 5 |
| Hauteurs | Surépaisseur au fond | 0 |
| Passes | Surépaisseur de matière | 0 |
| Passes | Nombre / largeur / hauteur des pattes | 0 / 5 / 1 |
| Approche du contour / Sortie du contour | Approche du contour/sortie | Linear, longueur 8 (None, Arc, Tangential, Perpendicular) |
| Approche du contour / Sortie du contour | Entrée | Plongée, rayon d'hélice 1 |
| Précision et sortie | Tolérance | 0.01 |

Une patte ne doit pas être plus haute que la coupe. Lorsque les pattes sont activées, une hauteur de patte supérieure à la profondeur de coupe (Top Z moins Bottom Z) est refusée avec un message explicite, par exemple "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", de sorte qu'un saut de patte ne puisse jamais monter au-delà du plan de dégagement.

**Positions des pattes.** Par défaut, les pattes sont réparties uniformément autour de chaque anneau fermé. Pour placer chaque patte là où la tâche d'usinage l'exige, indiquez sa position sous forme de point X/Y du modèle : sur MCP, `edit_operation` avec `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (le nombre doit être égal au nombre de positions) ; le fichier de projet les conserve sous `picks.tabs`, et un tel fichier est enregistré en version 104 afin qu'un CamCraft plus ancien le refuse au lieu d'espacer les pattes uniformément. La page Contour n'affiche pour le moment que le nombre de pattes. Chaque position appartient à l'anneau fermé le plus proche - sélectionnez sur la paroi ou à côté, à une distance de la trajectoire de la fraise d'au plus une fois et demie le diamètre de l'outil plus la surépaisseur de matière - et une patte y est centrée. Chaque anneau que le nombre de pattes munirait de pattes - chaque anneau coupé sous le dessus des pattes et, pour un contour sur le modèle entier, les anneaux de chaque bande de profondeur - a besoin d'au moins une position : un anneau sans position pourrait libérer sa pièce, le contour est donc refusé et l'emplacement indiqué par le refus marque cet anneau. Seul un anneau où aucune patte ne peut s'ajuster reste entier sous le dessus des pattes, comme avec le nombre de pattes. Un refus désigne une patte par son numéro dans la liste. La patte suit la même règle qu'une patte comptée : sa largeur plus le diamètre de l'outil reste non coupée sous le dessus de la patte, sur une longueur plus grande là où un coin ou une approche l'exige pour conserver la largeur, et la patte n'est jamais déplacée. Une position qui ne peut pas respecter cette règle est refusée avec un message qui la nomme, et rien n'est coupé : en dehors de tout anneau, deux pattes qui se chevauchent ou fusionnent en grandissant, une patte plus longue que son anneau, un anneau qui n'est pas coupé sous le dessus des pattes, une patte entamée par une autre coupe. Un point de départ en plus des positions indiquées, un contour incliné (3+2), une source esquisse DXF, les tronçons ouverts et les éléments **Do not touch** refusent pour le moment les positions indiquées ; leur sélection dans la fenêtre graphique et une liste sur la page Contour arriveront dans la prochaine tranche de développement.

**Side Auto sur un anneau sélectionné** lit la pièce au niveau propre de l'anneau. Il regarde juste sous le haut et juste au-dessus du bas de la plage de hauteur des sélections et détermine de quel côté se trouve la matière. Le bord d'un alésage borgne est donc coupé par l'intérieur, même si le fond de l'alésage remplit le contour de la pièce vu de dessus. Si les deux niveaux ne concordent pas, ou s'il y a de la matière des deux côtés, Auto refuse avec un message explicite : "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Réglez alors Side vous-même. Si aucun niveau ne montre de matière d'un côté ou de l'autre (une pièce surfacique, sans épaisseur), le contour de la pièce décide.

Un anneau sélectionné dont le côté choisi se trouve dans la pièce à tous les niveaux est lui aussi refusé, au lieu de couper seulement le plan supérieur en passe à vide. Par exemple, Outside sur la paroi d'un trou : le message nomme l'anneau, le dessus de la pièce et la solution : "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Un Contour sur le modèle entier est inchangé. Lorsqu'un Contour sur le modèle entier laisse du brut debout entre les balayages de deux contours, une note indique l'endroit et la hauteur ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). La trajectoire d'outil reste la même ; enlevez ce brut avec une poche, ou vérifiez que la paroi peut tenir.

Un tronçon ouvert sélectionné sur une pièce est coupé du côté vide, avec un décalage égal au rayon de l'outil plus la surépaisseur de matière. Pour un tronçon sélectionné sur le brut, c'est **Side** qui choisit le décalage : Inside va vers le brut et Outside s'en éloigne. Auto s'éloigne de la pièce ; il lui faut une pièce dont le côté est sans ambiguïté à tous les niveaux. Un côté ambigu est refusé. Contrôlez la trajectoire générée avant le post-traitement. CamCraft refuse un tronçon ouvert dont le côté vide change ou dont le décalage entame la pièce conservée. Un tronçon issu de la pièce sans matière de la pièce à côté de lui conserve un parcours sur l'axe, et les notes de trajectoire l'indiquent.

Dans **Passes**, activez **Arc turns at corners** pour arrondir les coins qui tournent vers le vide. Les coins qui tournent vers la pièce restent vifs, et les notes de trajectoire les signalent. **Arc radius = tool radius** est le réglage automatique. Décochez-le pour saisir un **Arc radius**.

Une entrée **Ramp** intérieure descend le long de l'approche et de l'anneau selon l'angle d'entrée. Un angle d'entrée non défini vaut 3 degrés, indépendamment de l'angle de lien. S'il n'y a pas assez de place pour cette rampe, la trajectoire signale son remplacement et utilise l'avance de plongée. Lisez les notes d'entrée générées.

Sur un contour extérieur, **Ramp** descend aussi le long de l'approche du contour et de l'anneau jusqu'à chaque niveau. **Helix** utilise la même rampe, et non une orbite hélicoïdale ; une note de trajectoire explique ce remplacement une seule fois. La valeur par défaut **Plunge** est inchangée. Là où des pattes se trouvent au niveau, ou lorsque l'approche du contour et l'anneau sont trop courts pour l'angle de rampe, la trajectoire utilise à la place une plongée rasante à l'approche du contour et en indique la raison. Contrôlez ces notes et la descente générée. Cela ne garantit pas une rampe entre tous les anneaux à la même profondeur.

Une entrée **Arc** sur un contour extérieur descend à côté de la paroi, sur un arc qui se termine dans la direction de la première coupe. L'avance rapide s'arrête à la **Plunge height** au-dessus du dessus du brut (2 mm par défaut), comme pour les autres entrées. L'outil descend ensuite jusqu'au début de l'arc à l'avance de plongée. L'arc complet est parcouru à l'avance de coupe, y compris sa première partie raide. Pour ralentir l'arc, réglez **Entry feeds > Ramp / helix / arc feed**.

Une rampe sur une approche du contour courbe ou en arc reste dans le vide de l'approche du contour lorsque la descente peut s'y ajuster, et ne passe sur l'anneau que si l'approche du contour est vide ou trop courte. Les segments en arc de la rampe sont écrits sous forme d'arcs hélicoïdaux à la tolérance de l'opération, et non comme de nombreuses cordes droites courtes ; l'angle de rampe est respecté sur les deux. Ceci remplace l'ancienne rampe qui continuait jusqu'à la paroi.

Avec la compensation de fraise par la commande ou pour l'usure (**In control (G41/G42)** ou **Wear (G41/G42)** sous **Accuracy and output > Cutter compensation > Compensation**), les entrées Ramp et Helix (**Entry > Type**) ou les transitions entre niveaux (**Linking > Level to level**) sont refusées avec un message explicite (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Comme la rampe descend le long de l'approche du contour et de l'anneau avant l'activation de G41/G42, le registre de rayon de fraise ou d'usure de la commande ne s'applique pas à cette descente, qui pourrait couper dans la paroi finie. Utilisez une entrée et une transition **Plunge** ou **Arc**, ou passez à la compensation **In computer** ; ne supprimez pas la vérification de compensation pour obtenir une trajectoire.

**Compensation du rayon de l'outil par la commande et compensation d'usure sur un contour ouvert.** **In control** et **Wear** fonctionnent aussi sur un contour ouvert dont le côté matière est connu : une chaîne d'esquisse réglée sur Left ou Right, une limite ouverte avec un confinement Inside ou Outside, et une suite d'arêtes ouverte sélectionnée sur une pièce avec de la matière à côté. Un axe ouvert n'a aucune paroi par rapport à laquelle appliquer un décalage et reste refusé, avec un message qui le nomme : une chaîne d'esquisse non réglée, une limite ouverte sur son axe (confinement On) ou une suite sans matière de la pièce à côté. Choisissez **In computer** pour ces cas. G41/G42 s'active à l'entrée et G40 l'annule à la sortie, les approches et les sorties ont donc besoin de place : une approche ou une sortie perpendiculaire ou linéaire d'une longueur au moins égale au rayon de l'outil, ou, avec une approche ou une sortie en arc ou tangentielle, une extension **Before lead-in** et **After lead-out** (**Lead in / Lead out > Extensions**) d'au moins le rayon de l'outil chacune. Une approche ou une sortie linéaire se prolonge au-delà des extrémités ouvertes par une passe à vide, de sorte qu'une rainure ouverte étroite permet encore d'entrer et de sortir sur des passes parallèles. Les pattes, les raccords d'angle, **Overlap past the start**, les liaisons sans remontée, les entrées Rampe et Hélice et les réglages inclinés (usinage 3+2) restent refusés avec la compensation par la commande ou d'usure, de même que le fait d'ajuster la trajectoire par **Do not touch** et un angle intérieur ou un arc trop serré pour la fraise en mode de compensation par la commande.

<div class="guide-pair">

![Trajectoire de l'outil d'un contour 2D sans approche du contour, plongeant directement sur le coin de la pièce à usiner](../../../images/guide/op-2d-lead-before.png) *Avant : avec l'approche réglée sur None, l'outil fait une plongée directement sur le contour.*

![Trajectoire de l'outil d'un contour 2D avec une approche du contour en arc de six millimètres, qui rejoint tangentiellement la paroi](../../../images/guide/op-2d-lead-after.png) *Après : l'approche du contour en arc entre tangentiellement depuis une zone libre de brut.*

</div>

**Refus courants :** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (l'alésage est plus étroit que l'outil : réglez Side sur Outside ou choisissez un outil plus petit) ; "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (impossible de couper l'intervalle : il est plus étroit que le diamètre de l'outil) ; "a Contour's open boundary must be an open chain" (la limite ouverte d'un Contour doit être une chaîne ouverte) ; "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (la compensation du rayon de l'outil ne suit pas ce type d'entrée ou de transition).

Contour 2D accepte des faces et des arêtes **Do not touch** (groupe Geometry, **Boundaries**). L'outil entier reste à l'écart de ces éléments pendant les coupes, les approches et les sorties, les liaisons et les plongées. Une coupe qui ne peut pas rester à l'écart est refusée, avec un message qui la nomme.

**Séquence de finition.** Avec **Finish in this operation** activé (groupe Passes), le Contour exécute une séquence de finition sur les anneaux fermés sélectionnés, sur les suites ouvertes sélectionnées et sur les sources modèle entier et brut. La bande d'ébauche coupe à la surépaisseur de matière plus **Finish allowance**. Les passes de finition se rapprochent ensuite de la paroi par parts égales jusqu'à la surépaisseur de matière, et chaque passe de reprise coupe à la surépaisseur de matière. Le fond reste à la surépaisseur de matière dans chaque bande. La bande d'ébauche coupe à **Feed** ; les bandes de finition et de reprise coupent à **Finish feed**, ou à Feed quand aucune valeur de remplacement n'est définie, et les avances d'approche et de sortie suivent l'avance de leur bande. Chaque bande est planifiée à nouveau avec ses propres approches, sorties et niveaux de profondeur, et l'outil remonte au plan de dégagement entre les bandes. Une bande radiale est entièrement coupée, avec tous ses anneaux, suites et niveaux de profondeur, avant que la bande suivante commence. Si une bande ne peut pas être coupée, l'opération est refusée, avec un message qui nomme la bande et sa distance à la paroi, par exemple `rough band 1 of 2 at 6.0000 mm from the wall`.

Une même liste de sélection peut contenir des anneaux fermés et des suites ouvertes. Chaque bande radiale coupe alors d'abord ses anneaux, puis ses suites, et l'outil remonte au plan de dégagement entre les deux. Les pattes, les éléments **Do not touch**, la compensation du rayon de l'outil par la commande ou d'usure, une inclinaison 3+2 et une source d'esquisse DXF sont refusés avec la séquence, avec un message qui les nomme, et ne sont pas coupés en une seule passe.

**Point de départ sur une suite ouverte.** Un point de départ que vous sélectionnez sur une suite ouverte de la pièce ou du brut est pris à l'extrémité de la suite où la coupe commence. Ce point est un point de la suite, et non de la trajectoire de l'outil. Une sélection à l'autre extrémité, le long de la suite, ou sur un départ que deux extrémités pourraient revendiquer est refusée, avec un message qui la nomme, et le refus indique l'extrémité à sélectionner.

**Les pièces illisibles sont refusées.** Un Contour n'annonce plus de coupe, ni "the part is solid below it" (la pièce est pleine en dessous), quand une section de la pièce à une profondeur donnée ne peut pas être lue. Les trajectoires sur modèle entier, sur pièce, d'évitement et sur sélection sont refusées avec un message qui indique que la section ne peut pas être lue (par exemple une coque ouverte ou non manifold). Un contour extérieur qui se réduit à rien après normalisation n'est plus lu comme dégagé. Réparez ou réimportez le modèle, puis relancez la génération.

**Outils sans coupe au centre.** Un outil qui ne coupe pas au centre ne plonge à une approche du contour, ou d'un niveau à l'autre, que là où son disque entier est à l'écart du brut déclaré du réglage. CamCraft le prouve à l'aide d'une enveloppe prudente du brut, agrandie de l'erreur du maillage du brut (pour une barre ronde, elle inclut l'arrondi réel entre les cordes du maillage). Sans brut déclaré, ou quand il y a recouvrement entre le disque et l'enveloppe, la plongée est refusée, avec un message qui la nomme, et il en va de même pour un brut dont la fidélité du maillage est inconnue.

**Hauteur de début d'avance.** Le groupe **Feed start** de l'onglet Lead in / Lead out, qui fixe où une plongée passe de l'avance rapide à l'avance de travail, est lu uniquement par Contour 2D et Poche 2D. Tout autre type d'opération refuse une hauteur spécifiée, avec un message qui la nomme (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** reste accepté pour tous les types. Un projet enregistré par une version antérieure avec une hauteur spécifiée sur un autre type s'ouvre avec la hauteur lue comme Auto et une note de chargement qui nomme l'opération.

## Poche 2D

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vue de dessus de passes qui vident l'intérieur d'une poche.](../../../operation-paths.svg#Pocket)

**Usage :** vider l'intérieur d'une zone fermée jusqu'à un fond, en laissant les îlots debout. **Detect pockets / slots** sur la page Model trouve les poches et en crée une par ligne.

**Sélections :** une face de fond ou une chaîne d'arêtes fermée ; une chaîne ouverte est refusée pour une limite d'inclusion ou d'exclusion.

Sur un profil DXF, sélectionnez des chaînes fermées ou un calque du profil. Une chaîne située à l'intérieur d'une autre chaîne sélectionnée du même profil est un îlot. Les chaînes de profils différents ne forment jamais d'îlots les unes dans les autres. Une boucle sélectionnée d'un profil qui entoure un îlot d'un autre profil vide aussi cet îlot. Les chaînes ouvertes et les chaînes qui se chevauchent partiellement sont refusées, avec un message qui les nomme, quand vous les sélectionnez. Une poche sur des chaînes DXF n'accepte aucune inclinaison. Supprimez l'inclinaison. Définissez les hauteurs à partir du brut, car un profil DXF n'a pas de hauteurs de modèle. Adaptatif 2D et Décalage 2D acceptent les mêmes sélections.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Passes | Stratégie | Auto (Zigzag, Waterline, anneaux de décalage) ; Auto prend Waterline pour un contour rond, Zigzag sinon |
| Passes | Prise de passe latérale | 3 |
| Passes | Surépaisseur de matière | 0 |
| Passes | Charge optimale (% de D) | environ 14.6 (utilisé par les anneaux de décalage) |
| Passes | Début de la passe | Auto (Inside, Outside) ; utilisé par Waterline et les anneaux de décalage |
| Hauteurs | Profondeur de passe | 5 |
| Hauteurs | Surépaisseur au fond | 0 |
| Approche du contour / Sortie du contour | Entrée | Hélice, rayon 1 (Plongée, Rampe, Arc) |

**Un pas trop petit pour être post-traité.** L'espacement des passes (la prise de passe latérale, ou le pas que donne **Optimal load**) doit être d'au moins 0.001 mm, le plus petit pas qu'une coordonnée post-traitée peut représenter. Un pas plus petit produirait des mouvements qui s'arrondissent au même mot ; il est donc refusé, avec un message qui le nomme, avant la construction de toute géométrie ("stepover ... mm is below the 0.001 mm posting lattice" (la prise de passe latérale est inférieure à la résolution du post-traitement), ou "optimal-load step ..." (pas de charge optimale)).

**Rampe sans angle de rampe.** Une entrée **Ramp** sans angle de rampe défini descend à 3 degrés le long de la première coupe, jamais plus raide. Quand cette rampe n'a pas la place nécessaire, une hélice la remplace et la note de trajectoire l'indique. Quand aucune hélice ne tient non plus, l'opération est refusée, avec un message qui la nomme ("entry refused: no ramp at the default ramp angle and no helix fits" (entrée refusée : aucune rampe à l'angle de rampe par défaut et aucune hélice ne tient)) ; essayez un rayon d'hélice plus petit ou une autre entrée. L'entrée ne plonge jamais dans le brut plein à la place de la rampe.

![Opération de poche 2D sélectionnée, avec le panneau des paramètres Passes et la trajectoire de l'outil de la poche à plusieurs niveaux dans la fenêtre d'affichage](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Trajectoire de l'outil d'une poche 2D en zigzag avec une large prise de passe latérale de quatre virgule cinq millimètres, laissant un espacement grossier entre les passes](../../../images/guide/op-2d-stepover-before.png) *Avant : une prise de passe latérale plus grande (4.5 mm) espace davantage les passes.*

![Trajectoire de l'outil d'une poche 2D en zigzag avec une fine prise de passe latérale de un virgule huit millimètre, remplissant le fond de passes denses](../../../images/guide/op-2d-stepover-after.png) *Après : une prise de passe latérale plus petite (1.8 mm) resserre les passes sur le fond.*

</div>

<div class="guide-pair">

![Trajectoire de l'outil d'une poche 2D en waterline avec une entrée en plongée verticale directe jusqu'au fond de la poche](../../../images/guide/op-2d-entry-before.png) *Avant : l'entrée en plongée descend tout droit suivant Z.*

![Trajectoire de l'outil d'une poche 2D en waterline avec une entrée en spirale hélicoïdale, qui descend progressivement à chaque profondeur de la poche](../../../images/guide/op-2d-entry-after.png) *Après : l'entrée en hélice descend en spirale suivant le rayon programmé.*

</div>

**Pass starts at** (onglet Passes) définit où commence chaque niveau d'anneaux. C'est la même option que sur Décalage 2D :

- **Auto** coupe les anneaux du milieu de la zone vers l'extérieur. Quand la zone a un îlot et que son bord extérieur se trouve hors du brut sur tout son pourtour, Auto commence au bord extérieur, comme le fait **Outside**. Une coupe débouchante ne détache alors pas la bande de brut entre l'îlot et le bord du brut.
- **Outside** commence au bord extérieur de la zone et progresse vers l'intérieur. Avec un confinement Outside, le bord extérieur est le bord du brut.
- **Inside** commence à la paroi de l'îlot ou de la pièce et progresse vers l'extérieur.

Seules les stratégies à anneaux (Waterline, Offset rings) ont un ordre des anneaux. Pour les passes en anneaux autour d'une pièce, un lien entre anneaux qui ne peut pas rester à la profondeur remonte au plan **Between passes** (**Lead in / Lead out > Linking > Between passes**) : **Clearance plane** remonte à la hauteur de dégagement, et **Retract plane** ou **Keep down** remonte au plan de retrait, et le plan est nommé dans la note de remontée groupée. Choisir **Helix** (hélice), **Ramp** (rampe) ou **Plunge** avec **Inside** ou **Outside** sur Waterline ou Offset rings conserve cette entrée et déclenche un seul avertissement consultatif (`entry_not_recommended`) qui recommande **Arc**. Les rangées Zigzag et la reprise de matière restante gardent leur propre ordre et leurs liens antérieurs. Quand vous réglez Inside ou Outside sur elles, les notes de trajectoire indiquent que l'option n'est pas utilisée.

**Do not touch** s'applique aussi à 2D Pocket (poche), y compris à la reprise de matière restante. Dans **Geometry > Boundary > Boundaries** (limites), choisissez **Pick protected** et sélectionnez des faces du modèle ou des chaînes d'arêtes. Choisissez **Done**, réglez **Clearance** (dégagement), puis choisissez **Apply**. La zone interdite protège les goujures, la queue et le porte-outil pendant les coupes, les entrées, les liens avec l'outil maintenu en bas, les liens en avance rapide et la remontée finale au dégagement. Clearance ajoute une distance supplémentaire à **Stock to leave**. Une coupe sans espace sûr est refusée avec un message qui la nomme ; inspectez le brut restant autour des éléments protégés. L'outil MCP `set_operation_do_not_touch` définit la même protection.

Un dégagement d'angle prévu qui reste hors de portée de toute passe n'est pas une coupe réalisée. Les notes de l'opération identifient le coin de la limite : `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Chaque coin manqué est nommé une seule fois, même sur plusieurs niveaux. La matière reste dans ce coin. Inspectez la trajectoire et modifiez au besoin le choix de l'outil, de la limite ou du dégagement d'angle ; régénérez et vérifiez avant de post-traiter.

**Entry positions (pre-drilled)** (onglet Lead in / Lead out, approche du contour / sortie du contour) : le texte d'aide au survol de l'interrupteur indique que l'outil effectue une plongée verticale dans un trou pré-percé par une opération de perçage antérieure de ce réglage lorsque le trou laisse passer l'outil jusqu'à ce niveau ; les autres niveaux gardent la méthode d'entrée (Entry) indiquée au-dessus.

**Avertissement à l'édition sur l'ajustement de l'outil :** lorsque l'outil d'une 2D Pocket (poche) n'a aucune position à l'intérieur de la région exacte que Generate va couper (après soustraction du rayon de l'outil et de **Stock to leave**), CamCraft avertit dès l'édition au lieu d'attendre un refus à la génération. Le même conseil apparaît dans l'onglet **Geometry** de l'opération dans l'application et comme champ `warning` de premier niveau dans les réponses MCP `add_operation`, `edit_operation`, `set_tool` et `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). La modification réussit quand même et reste annulable. Aucun avertissement n'est émis lorsque l'outil peut s'ajuster (par exemple avec un confinement **Outside** où l'outil entre dans la coupe depuis le vide, hors de la matière), lorsque la reprise de matière restante est activée, ou lorsque la région du générateur ne peut pas être construite à l'édition (comme un repère 3+2 incliné, un système de coordonnées pièce tourné ou un contour d'esquisse) ; ainsi, une poche valide ne reçoit jamais d'avertissement à cause d'une estimation approximative.

**Refus courants :** "pocket is narrower than the tool" (la poche est plus étroite que l'outil ; pour une bande issue du brut autour d'une pièce, le refus nomme la bande de brut, le diamètre de l'outil, la surépaisseur de matière par paroi et, sur une bande rectangulaire, la largeur minimale des côtés, et propose un outil plus petit, une marge de brut plus large ou un contournage 2D Contour) ; "stepover leaves bands the tool cannot reach" (la prise de passe latérale laisse des bandes hors de portée de l'outil) ; une sélection qui "projects to a line from above and bounds no area" (se projette en une ligne vue de dessus et ne délimite aucune surface).

Pocket (poche), 2D Adaptive et 2D Offset peuvent aussi utiliser deux arêtes ouvertes de la pièce comme parois d'une bande. Le contour du brut ferme ses extrémités. Les deux parois doivent être de niveau à la même hauteur et longer l'une l'autre sans se croiser. **Extend past** prolonge les extrémités ouvertes de la bande le long des parois, sans l'élargir. Avec une extension nulle, le centre de l'outil s'arrête à un rayon à l'intérieur du bord du brut ; une extension d'au moins un rayon dépasse ce bord. Les sélections mêlant ouvert et fermé, les bandes ambiguës et le confinement d'outil On ou Outside sont refusés.

Une rainure borgne en U peut utiliser sa face de fond ou les trois arêtes de son pourtour. Les deux parois latérales et l'extrémité fermée définissent la rainure ; le contour du brut ferme son embouchure ouverte. **Extend past** ouvre cette embouchure au-delà du bord du brut. Une paroi manquante, des hauteurs de paroi inégales ou une embouchure ambiguë entraînent un refus.

**Arc turns at corners and links** (virages en arc aux coins et aux liens) arrondit les coins des opérations de la famille poche. Son paramètre facultatif **Arc radius** prend par défaut le rayon de l'outil s'il n'est pas indiqué. Un rayon indiqué doit être d'au moins 0.01 mm et ne pas dépasser le rayon de l'outil. Les notes de trajectoire signalent la matière laissée dans les coins par l'arrondi. La méthode trochoïdale d'Adaptive refuse cette option, car ses boucles fournissent déjà le mouvement en arc.

**Rest machining** dans **Passes** permet à un outil plus petit de couper ce que le dégrossissage précédent a laissé. Activez-le, choisissez **Rest stock from > Previous operations**, puis **Apply**. CamCraft lit le brut laissé par les opérations antérieures de ce réglage à chaque profondeur de coupe ; il masque les cotes saisies de l'outil précédent. **Rest allowance** agrandit la zone de reprise pour créer un recouvrement avec la coupe précédente. Par exemple, faites l'ébauche d'une poche avec une fraise de 12 mm, puis placez après elle une opération Pocket de 6 mm pour enlever la matière restante dans les coins. Générez le programme dans l'ordre. Si les opérations antérieures n'ont rien enlevé à ces profondeurs, toute la poche est coupée ; s'il ne reste rien, la génération indique "no rest material" (aucune matière restante).

La reprise de matière restante prend en charge Waterline, Offset rings et Zigzag ; Auto utilise Waterline. L'ancienne stratégie Pocket Adaptive (poche adaptative) est refusée. Les trajectoires d'outil antérieures manquantes ou périmées sont refusées avec un message qui les nomme : "generate the program in order" (générez le programme dans l'ordre) ou "regenerate the program in order" (régénérez le programme dans l'ordre). Une opération antérieure désactivée qui comporte une coupe enregistrée entraîne aussi un refus ; réactivez-la ou choisissez **Entered tool**, qui se fie aux cotes que vous saisissez au lieu de lire les coupes précédentes. La reprise à partir des opérations précédentes est refusée sur une Pocket inclinée ; supprimez l'inclinaison ou utilisez Entered tool (outil saisi). L'entrée pré-percée et la reprise de matière restante ne peuvent pas être combinées ; désactivez l'une des deux.

**Un trou à travers le fond n'est pas un îlot.** La coupe passe par-dessus un trou qui débouche à travers le fond sélectionné d'une poche, au lieu de le laisser debout comme un îlot : un lamage au-dessus d'un trou débouchant est usiné en poche avec un outil qui s'ajuste dans le lamage, et une rainure avec des trous à travers son fond n'a plus de nervures en travers. **Detect pockets / slots** (et l'outil MCP `detect_pockets`) ne comptent comme îlots que les anneaux intérieurs où de la matière dépasse du fond, et répertorient les autres comme `holes`.

**Une poche ouverte est coupée au-delà de son bord ouvert.** Une 2D Pocket (poche) sur un fond sélectionné dépasse chaque bord ouvert, là où aucune matière de la pièce ne se trouve au-delà : le centre de l'outil franchit le bord d'un demi-rayon d'outil, de sorte que la fraise le dépasse d'un rayon et demi et ne laisse ni pellicule le long du bord ni matière dans les coins où une paroi le rejoint. **Stock to leave** s'applique uniquement aux parois, pas au bord ouvert. Une poche fermée reste inchangée, de même qu'une zone que vous avez dessinée vous-même avec **Boundaries**. Une encoche ouverte un peu plus large que l'outil est coupée ; une encoche plus étroite que l'outil est refusée avec un message qui la nomme (il en va de même pour un fond ouvert sélectionné présentant un angle intérieur vif de moins d'environ 84 degrés). 3D Pocket applique la même règle à ses faces sélectionnées.

<a id="pre-drilled-entry"></a>

### Entrée pré-percée

Lorsque **Entry positions (pre-drilled)** (positions d'entrée pré-percées) est activé, les opérations 2D Pocket (poche), 2D Adaptive (adaptatif), 3D Pocket et Slot (rainure) effectuent une plongée verticale dans un trou réalisé par une opération Drill (perçage) placée avant elles dans le même réglage. Tout autre type d'opération refuse l'interrupteur avec un message qui le nomme. Le trou n'est utilisé que s'il est prouvé :

- le trou percé dépasse d'au moins 0.1 mm de chaque côté le diamètre de l'outil ;
- le brut laissé par le programme qui précède est ouvert sous le disque de l'outil, jusqu'au niveau dans lequel on entre ;
- le cône de la pointe du foret ne compte que là où il est plus large que le disque.

Un trou non prouvé n'est jamais considéré comme une zone de passe à vide. Lorsqu'aucun trou n'est prouvé (aucun Drill avant, un foret trop étroit, un trou qui s'arrête au-dessus du niveau, un outil qui ne coupe pas au centre, une position 3+2), la méthode d'entrée (Entry) que vous avez choisie est conservée, et une note sur la trajectoire en indique la raison.

- **2D Pocket (poche) :** le trou prouvé d'où la coupe peut sortir est utilisé ; chaque niveau y effectue sa plongée.
- **Slot (rainure) :** le parcours est scindé à son point le plus proche du trou : la partie finale est coupée en avançant, puis la partie initiale est coupée en sens inverse après une nouvelle entrée par le trou. Une rainure à fond arrondi (un **Floor radius** supérieur à 0) ne lit pas encore les trous et le signale explicitement, en la nommant.
- **2D Adaptive (adaptatif) :** le plan Spiral (spirale) se développe à partir du trou, avec le disque de l'outil comme alésage, et chaque niveau y effectue sa plongée sans hélice ni rampe. Cela exige un trou prouvé ouvert jusqu'au dernier niveau de coupe, un centre situé au moins 0.05 mm à l'intérieur de la zone du centre de la fraise, un outil à coupe au centre et **Pass starts at** (début de passe) réglé sur Auto. La reprise de matière restante, la méthode trochoïdale et les éléments **Do not touch** ne lisent pas encore les trous, et chacun le signale dans une note.
- **3D Pocket (poche) :** dans la succession simple de niveaux, chaque niveau effectue sa plongée dans un trou ouvert jusqu'au plan du niveau, dont le centre se trouve à l'intérieur de la zone du centre de la fraise pour ce niveau, et à partir duquel une seule corde située dans cette zone met le parcours planifié à portée, sans croiser de passe prévue. **Pass starts at** réglé sur Inside ou Outside, ainsi que les niveaux servis par un plan HSM, gardent leur propre entrée.

**Un point d'entrée saisi (Poche 2D).** Vous pouvez indiquer à la main un trou qu'aucune opération Foret n'a percé, via MCP `edit_operation` avec `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` et `hole_exists`). Le point n'est accepté qu'avec le choix explicite `hole_exists: true`, qui indique que le trou est réellement là, et seulement sur une Poche 2D avec l'entrée pré-percée activée. Sans ce choix, sur un autre type d'opération ou avec un nombre inutilisable, il est refusé avec un message qui le nomme. À la génération, le point est refusé avec un message qui donne les valeurs lorsque le diamètre est inférieur au diamètre de l'outil plus 0.1 mm de chaque côté, lorsque son centre se trouve hors de la région que la poche coupe, lorsque `bottom_z` est au-dessus de la coupe la plus profonde, lorsque la poche est positionnée en usinage 3+2, ou lorsque sa colonne de plongée pénètre dans une zone interdite **Do not touch**. Un point accepté s'ajoute aux trous des opérations Foret qui précèdent ; la trajectoire porte une note qui nomme le point et indique qu'il repose sur votre choix, car aucune opération ne le prouve. La modification du point rend la trajectoire obsolète.

## Adaptatif 2D

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vue de dessus de passes de poche en boucles à faible engagement radial.](../../../operation-paths.svg#Adaptive2D)

**Usage :** le dégrossissage d'une poche avec une charge latérale constante sur l'outil, ce qui lui permet de travailler plus profond et plus vite qu'avec une prise de passe latérale fixe. Préférez-le à Poche pour les matériaux durs ou le dégrossissage profond ; c'est la mécanique de Poche, avec un espacement fixé par la charge.

**Sélections :** comme pour Poche. Sur un profil DXF, les sélections et les refus de Poche 2D s'appliquent.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Passes | Charge optimale (% de D) | environ 14.6 |
| Passes | Surépaisseur de matière | 0 |
| Hauteurs | Profondeur de passe | 5 |
| Approche du contour / Sortie du contour | Entrée | Hélice, rayon 1 |

Adaptatif et les anneaux de décalage espacent leurs passes de **Optimal load** x le diamètre de l'outil, et non d'une prise de passe latérale. Un appel MCP ou de script qui indique un `stepover` pour Adaptatif 2D, ou pour une Poche 2D ou 3D en Adaptatif ou en anneaux de décalage, est refusé avec un message qui le nomme : définissez `optimal_load` (prise de passe latérale / diamètre de l'outil, au plus 0.5) et omettez `stepover`. Une prise de passe latérale enregistrée par un appel antérieur n'est pas refusée.

Une entrée en hélice est maintenue à une pente assez faible pour que le premier tour qui la suit reste dans la limite de charge du planificateur. Un pas plus raide est ramené à cette limite, et la trajectoire d'outil le signale ("adaptive: helix pitch held at ... mm", c'est-à-dire « adaptatif : pas d'hélice maintenu à ... mm »). Lorsque la limite exige plus de tours qu'une hélice ne peut en sortir au post-traitement, la poche est refusée avec un message qui la nomme ; utilisez une entrée en rampe ou en plongée, ou un niveau plus profond.

Les passes de nettoyage trochoïdales d'Adaptatif 2D et 3D sont contrôlées par rapport à la limite d'engagement. Si une passe de nettoyage prend plus que la limite, la passe descend d'elle-même par paliers de profondeur et la trajectoire d'outil affiche un avertissement informatif nommé.

Avec **Entry positions (pre-drilled)** activé, le plan Spirale peut commencer à un trou percé et prouvé d'une opération Foret antérieure du réglage ; voir [Entrée pré-percée](#pre-drilled-entry).

**Method** choisit Spirale ou Trochoïdal. Trochoïdal suit les couloirs médians de la poche, y compris les branches parallèles autour des îlots, puis nettoie les coins. Avec **Method = Trochoidal**, ces paramètres supplémentaires apparaissent :

| Onglet | Réglage | Par défaut |
|---|---|---|
| Passes | Engagement maximal | 90 degrés ; le pas vers l'avant se resserre pour respecter cette limite |
| Passes | Largeur de boucle | Toute la place disponible ; vous pouvez aussi limiter la bande balayée par les centres des boucles |
| Passes | Retour | Auto : une micro-levée de 0.3 mm si le dégagement le permet, sinon Retract (retrait) |
| Passes | Hauteur de micro-levée | 0.3 mm lorsque Microlift est sélectionné |
| Avances | Avance de retour | Avance de coupe ; vous pouvez indiquer une autre avance |

L'engagement maximal doit être supérieur à 0 et au plus égal à 180 degrés. Une largeur de boucle indiquée doit être positive ; le canal disponible restreint sa largeur réelle. Une micro-levée supérieure au dégagement est refusée. Choisissez Retract (retrait) lorsque le retour doit monter plus haut. Ces paramètres ne s'appliquent pas à Spirale.

**Pass starts at** (onglet Passes) définit où commence chaque niveau. C'est la même option que sur Décalage 2D :

- **Auto** est le plan qu'Adaptatif 2D a toujours coupé.
- **Outside** commence au bord extérieur de la zone et progresse vers l'intérieur. Lorsque la zone s'étend au-delà du bord du brut, avec de la place pour une entrée dans l'air, le plan adaptatif coupe la bande depuis l'air, hors du brut, vers l'intérieur et termine sur la paroi de la pièce. Dans le cas contraire (par exemple un confinement Outside qui s'arrête là où l'outil touche le brut, ou une poche fermée), les anneaux de décalage coupent la zone depuis son bord extérieur vers l'intérieur, et les notes de l'opération le signalent.
- **Inside** commence au milieu d'une poche sans îlots et s'étend jusqu'à sa paroi (le plan adaptatif). Une zone contenant des îlots ou une pièce est coupée avec des anneaux de décalage à partir de la paroi de l'îlot ou de la pièce vers l'extérieur, et les notes le signalent.

La méthode Trochoïdal n'a pas d'ordre d'anneaux : elle refuse Inside et Outside.

**Do not touch** (onglet Geometry, **Boundaries**) : comme pour Décalage 2D, avec les deux méthodes. Adaptatif 2D planifie une seule zone pour tous les niveaux ; sa zone interdite couvre donc chaque niveau depuis le fond jusqu'à la hauteur de dégagement. À côté d'un élément protégé plus bas que le haut de la coupe, il laisse plus de brut que Décalage 2D, qui évite la zone niveau par niveau.

**Refus courants :** comme pour Poche. Avec **Method = Trochoidal**, un **Pass starts at** autre qu'Auto.

## Décalage 2D

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vue de dessus de passes de décalage concentriques dans une poche.](../../../operation-paths.svg#Offset2D)

**Usage :** le dégrossissage d'une poche par anneaux concentriques, de la limite vers l'intérieur, avec une prise de passe latérale fixe. Préférez-le à Adaptatif lorsque vous voulez un motif de décalage régulier plutôt qu'une charge constante.

**Sélections :** comme pour Poche. **Réglages :** Prise de passe latérale 3, Profondeur de passe 5, Surépaisseur de matière 0, Entrée en hélice de rayon 1.

Sur un profil DXF, Décalage 2D accepte les mêmes sélections que Poche 2D.

**Problème connu dans la version 0.26.0 :** **Inside** et **Outside** sur Décalage 2D peuvent produire des coupes linéaires en rampe et des relevages au lieu des anneaux de niveau prévus. Contrôlez ces trajectoires avant le post-traitement ; utilisez **Auto** si cela affecte la tâche d'usinage. Cette note de version s'applique jusqu'à la livraison d'une version contenant les corrections.

**Pass starts at** (onglet Passes) définit où commence chaque niveau :

- **Auto** coupe les anneaux d'une poche fermée du milieu de la zone vers l'extérieur. C'est l'ordre dans lequel Décalage 2D a toujours coupé. Autour d'une pièce, **Auto** sélectionne Inside ou Outside (voir ci-dessous).
- **Outside** commence au bord extérieur de la zone et progresse vers l'intérieur. Chaque anneau est décalé d'une prise de passe latérale vers l'intérieur par rapport au précédent. La paroi de la pièce vient en dernier. Avec un confinement Outside, le bord extérieur est le bord du brut : chaque niveau commence hors du brut et se termine sur la paroi de la pièce. Utilisez-le pour éviter les rainures sur toute la largeur de l'outil dans le brut.
- **Inside** commence à la paroi de la pièce ou de l'îlot et progresse vers l'extérieur. Chaque anneau suit les parois, et le bord extérieur vient en dernier.
- Là où les anneaux de décalage de deux lobes se rejoignent, les anneaux ne coupent plus de passe en pleine largeur à la jonction.
- Certaines coupes prennent encore toute la largeur de l'outil. La trajectoire d'outil affiche alors un avertissement **Pass start** qui nomme le cas :
  - **Outside** sur une poche fermée : le premier anneau longe la paroi de la poche.
  - **Inside** sur un confinement Outside : le premier anneau longe la paroi de la pièce.
  - **Inside** autour d'un îlot : le premier anneau longe la paroi de l'îlot.
  - Un endroit plus étroit que l'outil augmenté d'une prise de passe latérale, ou du brut hors de portée du bord de départ.
- La matière à l'intérieur d'un trou (l'alésage d'un bossage creux, le brut à l'intérieur d'une pièce en forme d'anneau) commence à partir de son propre bord. Avec **Inside**, elle n'a aucun trou d'où partir ; elle est donc coupée du milieu vers l'extérieur, comme **Auto** la coupe, et une note le signale.
- Si les anneaux partant du côté de départ devaient laisser de la matière non usinée, cette zone est coupée à la place dans l'ordre **Auto**, et un avertissement **Pass start** indique quelle surface les anneaux auraient laissée.

Lorsque la zone contourne une pièce (un confinement Outside), Auto, Inside et Outside coupent les mêmes anneaux. Les anneaux sont des décalages de la pièce, limités à la zone à portée du centre de l'outil. Là où les anneaux de deux côtés de la pièce se rejoignent, des anneaux de remplissage à pas réduit coupent la bande entre eux. Le choix ne change que le côté de départ et l'ordre des anneaux :

- **Inside** coupe d'abord la paroi de la pièce et progresse vers l'extérieur.
- **Outside** coupe les mêmes anneaux dans l'ordre inverse. Le bord extérieur vient en premier et la paroi de la pièce en dernier. Aucun anneau ne s'arrête sur la paroi de la pièce.
- **Auto** sélectionne Outside lorsque le brut est connu et que le bord extérieur de la zone se trouve dans l'air, hors du brut, sur tout son pourtour. Dans tous les autres cas, il sélectionne Inside.

Chaque coupe sur toute la largeur de l'outil est signalée sur la trajectoire. Lisez ces notes avant le post-traitement.

**Start** et **Exit** (groupe Entry and exit, entrée et sortie) définissent où chaque niveau entre et sort. Cliquez sur **Type X Y** et saisissez X et Y du modèle, ou cliquez sur **Pick start** ou **Pick exit**, puis cliquez dans la fenêtre d'affichage.

- Le premier anneau de chaque niveau commence en son point le plus proche du point de départ. Une plongée, une hélice ou une rampe descend à cet endroit. Une entrée Arc descend en passe à vide hors du brut, et son arc rejoint l'anneau à cet endroit. **Pass starts at** sélectionne l'anneau qui vient en premier.
- Le dernier anneau de chaque niveau se prolonge jusqu'à son point le plus proche du point de sortie, et l'outil s'y relève.
- Un point peut se trouver à 1.5 diamètres d'outil au maximum de son anneau. Un point plus éloigné, ou une entrée qu'on ne peut pas y ajuster, est refusé avec un message qui le nomme. Le point n'est pas déplacé.
- Une opération 2D Offset inclinée (3+2) n'accepte pas ces points.

**Approach distance** (onglet **Lead in / Lead out**, groupe **Approach**) s'applique lorsque **Pass starts at** est sur **Inside** ou **Outside**. C'est la distance à l'extérieur du bord du brut à laquelle l'outil descend à la profondeur de coupe, en passe à vide, avant d'avancer jusqu'à la première coupe. La valeur par défaut est de 2 mm, et la valeur zéro est autorisée. La ligne est masquée pour Auto. 2D Pocket et 2D Adaptive ont la même ligne. Une modification constitue une seule étape d'annulation, et le fichier de projet conserve la valeur. Les agents la définissent sous la forme `links.approach.approach_distance` avec `edit_operation` ou `add_operation`. Une valeur négative est refusée avec un message qui la nomme : "the approach distance outside the stock must be zero or a positive length in mm" (la distance d'approche à l'extérieur du brut doit être nulle ou être une longueur positive en mm).

**Liens d'anneaux dans le plan et relevages nommés :** pour les passes Waterline et Offset rings autour d'une pièce (avec 2D Offset, 2D Pocket et le repli en anneaux de 2D Adaptive) avec **Pass starts at** réglé sur **Inside**, **Outside** ou **Auto**, les anneaux restent en profondeur et se raccordent dans le plan de coupe. Avec **Inside** et **Outside**, lorsque le bord du brut est proche d'une paroi courbe de la pièce, CamCraft lit la paroi de la pièce comme une seule paroi (avec une tolérance de limite de 10 um qui couvre les écarts dus à l'approximation des arcs des deux côtés) au lieu d'en détacher de minuscules tronçons de paroi ; cela évite de relever l'outil pour traverser la pièce vers de minuscules tronçons et d'y faire une plongée dans la matière. CamCraft démontre soit qu'une corde droite en avance passe dans l'air (passe à vide) ou dans de la matière déjà coupée, soit qu'un déplacement le long du bord de la zone, dans la limite de **Max stay-down distance**, ne coupe pas sur toute la largeur de l'outil. L'outil ne se relève que lorsqu'aucun lien dans le plan ne peut être démontré, selon **Lead in / Lead out > Linking > Between passes** : il monte à la hauteur de dégagement lorsque **Between passes** est sur **Clearance plane**, ou au plan de retrait (rétracter) lorsque **Between passes** est sur **Retract plane** ou **Keep down**. Les relevages sont regroupés par motif et par plan. Chaque groupe ajoute une note qui nomme le plan (`the tool lifted to the clearance height` ou `the tool lifted to the retract plane`), le nombre de relevages, la position du premier relevage et le motif (sortie de la zone dégagée, choc avec un montage Do not touch, croisement d'une coupe prévue, coupe de brut non usiné sur toute la largeur de l'outil, dépassement de la distance maximale sans relevage, ou aucune zone certifiée). Les poches fermées, les rangées Zigzag et les spirales Adaptive conservent leurs liens antérieurs.

**Entrée Arc en passe à vide :** pour les passes en anneaux autour d'une pièce avec **Pass starts at** réglé sur **Inside** ou **Outside** (ou **Auto** une fois résolu), le choix de **Entry > Type = Arc** donne une entrée **Arc** qui effectue une plongée en passe à vide, à l'extérieur de la boîte englobante du brut, à une distance égale au rayon de l'outil plus **Approach distance**, descend en avance à la profondeur de coupe, puis rejoint le premier anneau dans le plan de coupe par un arc G17 tangent. **Arc radius** est par défaut égal au diamètre de l'outil (`Auto`) et **Arc sweep** est par défaut de 90 degrés (`Auto`, jusqu'à 90 degrés) ; si le rayon nominal ne peut pas s'ajuster, CamCraft essaie jusqu'à quatre divisions successives par deux et ajoute une note lorsqu'il utilise un rayon plus petit. Le rayon nominal et ces quatre rayons plus petits donnent au maximum cinq essais. Lorsqu'aucune entrée en passe à vide ne convient avec **Outside** et **Arc**, la génération refuse avec un message qui nomme le motif (`entry refused: no air room for an Outside entry...`) au lieu de se replier sur une hélice ou une rampe ; lors d'une nouvelle entrée après un relevage, sur la matière, elle essaie d'abord une approche en passe à vide, puis une plongée sur le fond déjà coupé à cette profondeur, et refuse avec un message qui le nomme si aucune des deux ne convient. L'espace libre pour la passe à vide est délimité par la silhouette entière du brut vue suivant l'axe de l'outil ; un rebord mince d'un brut modèle compte donc : 2D Offset, ainsi qu'une opération 2D Adaptive qui se replie sur ses anneaux, ne descendent jamais à travers lui. Là où aucune approche depuis l'air n'a la portée nécessaire pour atteindre la pièce au-delà du rebord, le niveau est refusé avec un message qui le nomme ("no air room for an Outside entry" (pas d'espace libre pour une entrée Outside)). Un rebord d'un seul côté, plus large que le corps, est refusé pour **Outside**, et une opération 2D Offset sur **Auto** près d'un tel rebord est refusée aussi, sans repli sur Inside. Avec **Inside** et **Arc**, lorsqu'aucune entrée en passe à vide ne convient, CamCraft utilise une entrée Helix ou Ramp de remplacement, qui est nommée (avertissement consultatif `entry_stand_in`), ou refuse avec un message qui le nomme si aucune des deux ne convient.

**Avertissement de plongée de remplacement :** avec 2D Pocket et les autres séries de niveaux plans, lorsque l'entrée choisie (une hélice, une rampe ou un arc) ne peut pas s'ajuster à un niveau, une plongée axiale à l'avance de plongée la remplace. L'opération porte alors un avertissement consultatif (`stand_in_dive` via MCP) qui compte les niveaux et nomme le premier mouvement ; les notes de la trajectoire de l'outil indiquent où a lieu chaque plongée. Auparavant, seules les notes le signalaient. Le post-traitement n'est pas bloqué, car la coupe est toujours vérifiée. Utilisez un rayon d'hélice, un angle de rampe ou un rayon d'arc plus petit, ou une zone plus large, pour que l'entrée choisie puisse s'ajuster, et un outil capable de couper en plongée si vous conservez l'entrée de remplacement.

**Passage automatique à Arc avec 2D Offset :** si vous faites passer **Pass starts at** de **Auto** à **Inside** ou **Outside** alors que **Entry > Type** est encore sur la valeur par défaut **Helix**, **Entry** passe automatiquement à **Arc** lorsque vous choisissez **Apply** ou **Generate** (une seule étape Undo rétablit à la fois **Auto** et **Helix**). Le même changement s'applique avec les commandes MCP `add_operation` et `edit_operation` lorsque `"entry"` est omis. CamCraft conserve l'entrée que vous avez choisie lorsque `"entry"` est défini explicitement dans le même appel MCP, lorsqu'une recette de coupe est appliquée, lorsque **Plunge** ou **Ramp** était déjà choisi, lorsque vous revenez à **Auto**, ou lorsque vous sélectionnez à nouveau **Helix** après être passé à **Inside** ou **Outside**.

**Entrée explicite en hélice (Helix), en rampe (Ramp) ou en plongée (Plunge) :** les quatre types d'entrée (**Plunge**, **Ramp**, **Helix** et **Arc**) restent sélectionnables dans **Lead in / Lead out > Entry > Type**. Lorsque **Pass starts at** est sur **Inside** ou **Outside** et que vous conservez **Helix**, **Ramp** ou **Plunge**, CamCraft exécute l'entrée sélectionnée telle que choisie (il n'y a pas de repli automatique sur une rampe en cul-de-sac), affiche la recommandation Arc directement sous **Type** dans la page **Lead in / Lead out** de **Décalage 2D**, et émet à la génération un avertissement consultatif non bloquant (`entry_not_recommended` : `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Le post-traitement n'est pas bloqué par cet avertissement consultatif une fois la coupe vérifiée.

**Do not touch** (onglet Geometry, **Boundaries**) : sélectionnez des faces ou des chaînes d'arêtes à protéger de toute coupe, plongée, rampe, hélice, liaison sans relevage (lien) et lien en avance rapide, pour l'ensemble outil complet (goujures, queue et porte-outil). **Clearance** ajoute un dégagement 3D supplémentaire en plus de **Stock to leave**. Les faces et arêtes protégées restent en surbrillance dans la fenêtre d'affichage tant que l'opération est sélectionnée.

**Changement de fichier incompatible :** les opérations protégées exigent la version 73 du format de projet. Une version antérieure du logiciel qui ne prend en charge que la version 72 ou une version antérieure refuse le fichier plus récent. Elle ne peut pas l'ouvrir en ignorant la protection. Les anciens projets se chargent sans aucune sélection protégée. Conservez une copie antérieure si vous devez revenir à une version antérieure du logiciel.

**Refus courants :** comme pour Pocket ; sélection d'un élément déjà présent dans la sélection à usiner de l'opération ou dans la limite Include ; ou absence d'espace de coupe sûr autour d'un élément protégé.

## Rainure

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vue de dessus de passes droites entre les extrémités de la rainure.](../../../operation-paths.svg#Slot)

**Pour :** une rainure droite de largeur donnée entre deux points. La rainure est saisie au clavier ou initialisée à partir d'une géométrie de rainure sélectionnée qui convient ; **Detect pockets / slots** peut en créer une le long de l'axe d'une rainure reconnue.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Géométrie | Largeur de rainure | 4 |
| Géométrie | Prolongement au-delà de A / au-delà de B | 0 / 0 |
| Géométrie | Rayon de fond | 0 (fond plat) |
| Passes | Prise de passe latérale / Surépaisseur de matière | 3 / 0 |
| Passes | Début de la passe | Auto (fixe) |
| Hauteurs | Profondeur de passe | 5 |
| Approche du contour / Sortie du contour | Entrée | Plongée, rayon d'hélice 1 |

L'opération Slot coupe une passe continue à chaque profondeur. Elle suit l'axe lorsque la largeur de coupe est égale au diamètre de l'outil. Une coupe plus large raccorde les rangées et se termine par un tour le long des parois.

**Axe courbe à partir d'un profil DXF.** Sélectionnez une chaîne ouverte de lignes et d'arcs tangents. Les extrémités de la rainure sont initialisées à partir des extrémités de la chaîne, et la largeur saisie est conservée. Les opérations Slot et Trochoidal slot (rainure trochoïdale) suivent la chaîne, et la zone usinée est le canal que la largeur balaie le long de celle-ci. Les cas suivants sont refusés avec un message qui les nomme : un angle vif dans la chaîne ("the picked centerline has a sharp corner" (l'axe sélectionné présente un angle vif)), un arc plus serré que la moitié de la largeur de rainure ("the picked centerline bends at a radius of ..." (l'axe sélectionné se courbe selon un rayon de ...)) et une rainure plus étroite que l'outil. Sur un axe courbe, les prolongements aux extrémités, un fond arrondi, les sélections de départ ou de sortie, une entrée pré-percée et les virages en arc aux extrémités des rangées ne sont pas encore disponibles. Dans une courbe, Trochoidal slot peut refuser des boucles qui remplissent tout le canal ("the centre line turns too tightly for loops this wide" (l'axe tourne trop court pour des boucles aussi larges)) : définissez une largeur de boucle un peu inférieure à celle du canal.

Dans **Passes**, activez **Arc turns at row ends** pour arrondir les angles là où les rangées de la rainure se raccordent. **Arc radius = tool radius** est le réglage automatique. Décochez-le pour saisir un **Arc radius**. Une rainure à une seule rangée n'a aucun virage à arrondir. Sur les rainures plus larges, lisez les notes de la trajectoire concernant la matière laissée par l'arrondi.

Avec Face, 2D Contour et Slot, les virages en arc sont désactivés par défaut. Un rayon explicite doit être d'au moins 0.01 mm et au plus égal au rayon de l'outil.

Les champs A et B se trouvent dans leur propre section **Manual** de l'onglet Geometry ; la largeur de rainure (Slot width) et les lignes de prolongement restent en dehors. Tant que l'onglet Geometry est ouvert sur l'opération, sans aucune sélection et avec Properties visible, la zone d'affichage marque A et B par des croix et trace la ligne qui les relie. Les marques suivent chaque modification avant que vous choisissiez Apply. Elles servent uniquement à l'affichage ; la modification validée est le changement de paramètre que l'on peut annuler.

**Contrôle de la largeur et de la surépaisseur à la modification :** la modification de **Slot width**, **Stock to leave** ou **Floor radius** vérifie que l'outil passe au moment où vous validez la modification (dans l'application avec **Apply** et via MCP avec `edit_operation`), et laisse le document inchangé si l'outil ne peut pas passer. La place disponible est `width - 2 * stock_to_leave` ; une coupe sur l'axe en pleine largeur, où le diamètre de l'outil est égal à cette place, est autorisée, et tout outil plus large est refusé par un message qui le nomme (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ou `no tool fits - make the stock to leave smaller` lorsque `width - 2 * stock_to_leave <= 0`). La modification de champs sans rapport, comme les avances ou les hauteurs d'une rainure étroite existante, réussit toujours, pour que les anciennes opérations restent modifiables.

**Refus courants :** "slot is narrower than the tool" (la rainure est plus étroite que l'outil) ; "slot width must be positive" (la largeur de rainure doit être positive) ; "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (l'outil est trop large pour la rainure : choisissez un outil plus petit).

**Floor radius** produit une rainure à fond arrondi (une gorge à rayon), usinée avec une fraise en bout hémisphérique. La valeur zéro donne un fond plat. Bottom Z est le point le plus bas du fond arrondi : la pointe de la boule l'atteint sur l'axe, et le centre de la boule se trouve un rayon de boule au-dessus. Un rayon de fond égal au rayon de la boule donne une seule passe sur l'axe à chaque profondeur. Un rayon de fond plus grand donne des rangées espacées au maximum de la valeur de **Stepover**. Une rangée est toujours sur l'axe, et les rangées des deux côtés sont symétriques par rapport à elle. Chaque rangée est coupée à la profondeur où la boule touche le fond, et l'outil remonte à la hauteur de dégagement entre les rangées. Une prise de passe latérale plus petite laisse des crêtes plus basses sur le fond. **Stock to leave** reste sur les parois et sur le fond arrondi, mesurée perpendiculairement au fond.

Aux deux extrémités, chaque rangée va à sa pleine profondeur jusqu'à la paroi d'extrémité arrondie. La section arrondie se prolonge donc jusqu'à la paroi d'extrémité : l'extrémité du fond n'est pas une forme de révolution (sphérique). Utilisez une opération 3D si la pièce exige une extrémité sphérique.

Refusés avec un message qui nomme le problème : une fraise en bout hémisphérique sur un fond plat (les angles du fond restent non coupés), une fraise en bout plate ou une fraise torique sur un fond arrondi, un rayon de fond inférieur au rayon de la boule, un rayon de fond inférieur à la moitié de la largeur de rainure, et une rainure trop peu profonde pour son fond arrondi.

Lorsque **Entry positions (pre-drilled)** est activé, une rainure Slot effectue une plongée dans un trou dont une opération au foret (Drill), placée avant elle dans le même réglage, prouve qu'il est ouvert ; sinon, la méthode d'entrée (Entry) que vous avez demandée est conservée, et une note en indique la raison. Voir [Entrée pré-percée](#pre-drilled-entry).

**Extend past A** et **Extend past B** prolongent la passe au-delà de chaque extrémité, dans le sens de la longueur de la rainure. Les valeurs doivent être finies et non négatives. Les prolongements restent soumis aux contrôles de la pièce. Un prolongement qui entre dans de la matière à conserver bloque le post-traitement.

## Rainure trochoïdale

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vue de dessus de boucles qui se chevauchent et progressent le long d'une rainure.](../../../operation-paths.svg#TrochoidalSlot)

**Usage :** une rainure plus large que l'outil, évidée par de petites passes en boucle qui maintiennent un faible engagement de l'outil. Préférez-la à la rainure Slot dans une matière dure, ou lorsqu'une coupe de rainurage en pleine largeur surchargerait l'outil.

**Géométrie :** saisie comme pour la rainure Slot.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | A / B | (-20, 0) / (20, 0) |
| Géométrie | Largeur de rainure | 16 |
| Géométrie | Largeur de boucle | Toute la place (la largeur moins l'outil) |
| Hauteurs | Profondeur de passe | 5 |
| Passes | Pas vers l'avant | 1 |
| Passes | Engagement maximal | 90 deg |
| Passes | Retour | Microlift, hauteur 0.3 (ou Retract, retrait) |
| Passes | Rayon de lissage | 1 |
| Passes | Début de la passe | Auto (fixe) |
| Avances | Avance de retour | 2 x l'avance de coupe |

À chaque profondeur, l'outil ouvre un alésage d'entrée et coupe des boucles qui se chevauchent le long de la rainure. Un retour Microlift repasse sur l'arc qui vient d'être coupé, à un Z légèrement plus haut. La coupe progresse dans cet ordre, de sorte que chaque boucle part d'une matière dégagée par la coupe précédente.

**Le pas d'avancement le plus long.** Entre deux boucles, une petite crête reste sur la paroi, et l'écart entre l'alésage d'entrée et la première boucle est encore plus large : dans un canal large, il dépasse un rayon d'outil. L'opération refuse un pas d'avancement dont les crêtes sont plus hautes que 6.7 % du diamètre de l'outil (0.67 mm pour un outil de 10 mm) et indique le pas le plus long qui convient. Un pas d'un rayon d'outil convient à un canal étroit ; un canal large demande un pas plus court, et dans un canal très large aucun pas d'avancement ne convient : le refus indique alors un outil plus grand, ou une opération Pocket ou Adaptive. La limite d'engagement par défaut de 90 degrés raccourcit un pas plus long. Une note indique la hauteur de crête quand un contour de finition en vaut la peine.

**Refus courants :** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (le canal est trop étroit pour que l'outil y décrive des boucles : coupez-le comme une simple rainure Slot) ; "a loop width of ... leaves the channel" (la largeur de boucle sort du canal) ; "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (le pas d'avancement laisse des bandes hors de portée de l'outil ; la loi de crête n'est respectée qu'avec des pas limités, et dans un canal très large aucun pas ne convient : un outil plus grand, ou une opération Pocket ou Adaptive, le coupe) ; "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (le microlift ferait le retour en avance au-dessus du plan de dégagement : utilisez le retour Retract, avec retrait, pour passer plus haut).

<a id="slot-undercut"></a>

## Rainure en contre-dépouille

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vue en coupe de la fraise qui descend à l'extérieur de la paroi, avance latéralement sous le plafond, puis ressort.](../../../operation-paths.svg#SlotUndercut)

**Usage :** la partie d'une rainure qui est plus large en bas qu'à son ouverture, dans la pièce : une rainure en T, un logement de clavette, une queue d'aronde, une gorge arrondie en contre-dépouille. La tête de la fraise est plus large que son col, elle ne peut donc pas descendre dans la rainure par le dessus. Elle descend à l'extérieur de la paroi, avance latéralement dans la rainure à la profondeur voulue, y coupe toutes les passes, ressort en avance par le même chemin et ne remonte qu'ensuite.

**Outil :** une fraise pour rainure en T, pour logement de clavette, à queue d'aronde ou sucette (lollipop). Dans la bibliothèque d'outils, le diamètre est celui de la tête, la longueur taillée est la hauteur de la tête, et le diamètre et la longueur de la queue sont ceux du col. L'angle de pointe d'une fraise à queue d'aronde est l'angle entre sa face inférieure et son flanc (60 pour une queue d'aronde de 60 degrés). La longueur taillée d'une fraise sucette va jusqu'à l'endroit où le col quitte la boule.

**Géométrie :** saisie au clavier. A et B sont les extrémités de l'axe de la rainure. Un bombement (Bulge) de 0 donne une rainure droite ; toute autre valeur fait de l'axe un arc de A à B (la tangente du quart de son angle, positive dans le sens antihoraire).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | A / B | (-20, 0) / (20, 0) |
| Géométrie | Bombement | 0 (droite) |
| Géométrie | Largeur de la contre-dépouille | 20 |
| Géométrie | Course d'entrée | 15 |
| Géométrie | Largeur de la rainure du col | 0 (rien au-dessus du col) |
| Hauteurs | Bottom Z | le fond de la contre-dépouille (la pointe de la fraise) |
| Passes | Prise de passe latérale | 3 |

La largeur de la contre-dépouille se mesure au point le plus large de la fraise : le bord d'une fraise pour rainure en T ou pour logement de clavette, l'arête de pointe d'une fraise à queue d'aronde, l'équateur d'une fraise sucette. La première passe suit l'axe. Chaque paire de passes suivante élargit la contre-dépouille de la prise de passe latérale.

**La prise de passe latérale la plus large.** Slot Undercut refuse une prise de passe latérale qui laisse une bande entre deux passes. Une fraise pour rainure en T ou pour logement de clavette dégage le plat à son fond : le diamètre de sa tête moins deux rayons d'angle, de sorte qu'une fraise de 10 mm avec un rayon d'angle de 1 mm accepte au plus 8 mm. Une fraise à queue d'aronde dégage le petit bout de sa tête : une fraise à queue d'aronde de 20 mm, 60 degrés, avec une tête de 5 mm de haut, accepte au plus 14.226 mm. Une fraise sucette accepte au plus le diamètre de sa bille ; la bille laisse des crêtes sur le fond, et une note les signale quand elles sont hautes. Une rainure trop étroite pour qu'il reste une bande accepte toute prise de passe latérale.

La course d'entrée est la distance depuis A, en remontant le long de la ligne de la rainure, jusqu'au point où la fraise descend et remonte. Placez ce point à l'extérieur du brut, ou dans une poche coupée par une opération antérieure.

Coupez d'abord la rainure pour le col, avec une opération Slot (rainure), et indiquez sa largeur comme largeur de la rainure du col. Une queue d'aronde ou un logement de clavette ouvert sur le dessus n'a pas besoin de rainure pour le col.

**Contrôles qui bloquent le post-traitement :** un mouvement en Z alors que de la matière se trouve dans la tête de la fraise ou au-dessus ("moves the undercut cutter in Z with material in or over its head", la fraise pour contre-dépouille se déplace en Z avec de la matière dans ou sur sa tête) ; le col ou le porte-outil dans la matière au-dessus de la tête ("shank/ holder ... collides with the uncut stock", la queue ou le porte-outil entre en collision avec le brut non coupé), ce qui se produit lorsque la rainure du col est absente ou trop étroite ; la tête ou le col à l'intérieur de la pièce.

**Refus courants :** "entry slot ... mm is too narrow for the ... mm cutter neck" (la rainure d'entrée est trop étroite pour le col de la fraise) ; "undercut width ... mm is narrower than the ... mm cutter head" (la largeur de la contre-dépouille est inférieure à celle de la tête de la fraise) ; "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (la prise de passe latérale laisse des bandes hors de portée de l'outil) ; "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (l'opération de rainure en contre-dépouille coupe avec une fraise pour rainure en T, pour logement de clavette, à queue d'aronde ou sucette).

**Simulation :** la vue du brut enlève la forme réelle de la tête et du col, de sorte que la contre-dépouille apparaît sous son plafond. La vérification du programme exécutée avant un post-traitement lit le brut par le dessus et laisse le brut d'une contre-dépouille tel qu'il était ; ce sont les contrôles ci-dessus qui jugent la contre-dépouille à la place.

## Trace

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vue de dessus d'une trajectoire sur l'axe qui suit une chaîne sélectionnée.](../../../operation-paths.svg#Trace)

**Usage :** faire passer le centre de l'outil exactement le long des arêtes sélectionnées, à une profondeur donnée : gorges, traits tracés, coupe le long d'une chaîne. Aucun décalage d'outil n'est appliqué, on peut donc utiliser n'importe quelle fraise ou un outil à cône.

**Sélections :** chaînes d'arêtes, ouvertes ou fermées. **Réglages :** Top Z, Bottom Z et une profondeur de passe (Stepdown) de 5 dans Heights, les avances dans Feeds. Il n'y a pas d'onglet Passes. **Refus courant :** "empty trace region" (région de traçage vide) lorsque rien d'utilisable n'est sélectionné.

Pour marquer le brut sans pièce 3D, placez une esquisse sur le brut et sélectionnez le profil, des chaînes individuelles ou un calque. Trace et Engrave suivent les chaînes ouvertes et fermées et conservent les arcs de cercle. L'outil se relève entre les traits séparés. La vérification contrôle le marquage par rapport au brut et peut bloquer le post-traitement si la coupe n'est pas sûre.

**Do not touch** dans **Geometry > Boundary > Boundaries** protège des faces du modèle ou des chaînes d'arêtes. Choisissez **Pick protected**, terminez la sélection, puis **Apply**. Trace découpe les parcours de coupe autour des éléments protégés et vérifie les entrées, les remontées et les liens en avance rapide avec l'ensemble d'outil complet. **Clearance** ajoute un dégagement supplémentaire ; une coupe entièrement bloquée est refusée par un message qui nomme l'élément. Le message de refus nomme chaque élément protégé que l'outil rencontre, et pas seulement le premier, pour que vous puissiez tous les corriger en une seule passe. Ne placez pas le même élément à la fois dans la sélection à usiner et dans la sélection protégée.

Trace accepte un **Start point** et un **Exit point**, saisis en X et Y du modèle (les mêmes lignes que pour le Contournage 2D) ou définis avec `edit_operation` via MCP. La boucle la plus proche du point de départ est tracée en premier, à partir de l'endroit où ce point la rencontre ; la boucle la plus proche du point de sortie est tracée en dernier, et s'arrête à l'endroit où le point de sortie la rencontre. Un point désigné ne fait que déplacer les points de départ des boucles fermées et modifier l'ordre des boucles ; la coupe est donc la même que sans points désignés. Un point désigné est refusé, avec un message qui le nomme, quand il est hors de portée (à plus de 1.5 diamètre d'outil d'une boucle), quand il est à la même distance de deux endroits, quand une même boucle fermée ne peut pas recevoir à la fois le départ et la sortie, et sur un Trace incliné ou un Trace sélectionné à partir d'un croquis.

## Graver

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vue de dessus d'une trajectoire de gravure qui suit la ligne médiane du marquage.](../../../operation-paths.svg#Engrave)

**Usage :** le même parcours sur la ligne médiane que Trace, sous un nom destiné à graver du texte et des marquages avec une fraise en V. Choisissez Graver quand il s'agit de marquer, Trace quand il s'agit d'une gorge fonctionnelle ; la trajectoire est la même.

**Sélections et réglages :** comme pour Trace.

**Do not touch** dans **Geometry > Boundary > Boundaries** (la limite) s'applique aussi à Graver. Sélectionnez les faces du modèle ou les chaînes d'arêtes à protéger et réglez **Clearance** (le dégagement) comme pour Trace. La trajectoire laisse des interruptions autour d'elles et tient les goujures, la queue et le porte-outil à l'écart, y compris lors des entrées, des remontées et des liens en mouvement rapide. Une coupe sans espace suffisant pour être sûre est refusée. Choisissez **Apply** pour valider les sélections.

Graver accepte le **Start point** et le **Exit point** de Trace, avec la même portée de 1.5 diamètre d'outil et les mêmes refus : la boucle la plus proche du point de départ est coupée en premier, à partir de l'endroit où ce point la rencontre, et la boucle la plus proche du point de sortie est coupée en dernier. Un point désigné est refusé avec un message qui le nomme, et non ignoré, dans chacun de ces trois cas : quand il est associé à des éléments **Do not touch**, quand il est utilisé sur un Graver de traits de croquis, ou quand il est utilisé sur un Graver incliné (3+2). Sans point désigné, la trajectoire est inchangée.

<a id="typed-text"></a>

### Texte saisi

Pour graver un numéro de pièce ou une étiquette, saisissez-le sur la page Graver. Dans la liste **Source**, choisissez **New text…**. Un formulaire s'ouvre sous la ligne Source : le texte, la hauteur des majuscules, l'espacement des lettres, les X et Y sur le brut et l'angle. **Pick on stock** renseigne X et Y à partir d'un point sur le dessus du brut. **Engrave this text** place le texte sous forme de profil sur le dessus du brut et en fait la Source de cette opération, en une seule étape d'annulation.

Le formulaire refuse les mêmes saisies que la page Stock, et nomme chacune d'elles : un texte vide, un caractère sans glyphe (les lettres minuscules aussi), une hauteur ou un espacement hors limites, ou l'absence de brut. Un texte refusé reste dans le formulaire pour que vous le corrigiez.

Avec un texte saisi comme Source, **Update text** modifie ce profil en une seule étape d'annulation. Un nouvel emplacement déplace le profil ; un nouveau texte, une nouvelle hauteur ou un nouvel espacement recrée le profil sous le même nom. Ce profil est un profil de brut normal : il figure sous **Stock → Profiles**, et une autre opération peut aussi l'utiliser. Une mise à jour le modifie pour chaque opération qui l'utilise, et ces opérations doivent être générées à nouveau. **Close text** ferme le formulaire ; **Edit text** le rouvre. Le formulaire connaît les valeurs d'un texte créé pendant la session en cours ; après la réouverture d'un projet, choisissez **New text…** pour en créer un nouveau.

## V-Carve

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vue de dessus de la pointe de la fraise en V suivant la ligne médiane d'un contour sélectionné.](../../../operation-paths.svg#VCarve)

**Usage :** sculpter des lettres, des logos et d'autres formes fermées avec le cône d'une fraise en V. La pointe suit la ligne médiane de chaque contour sélectionné et descend d'autant plus profond que la forme est large à cet endroit, de sorte que le cône touche les deux parois en même temps. Préférez cette opération à Graver quand la forme a une largeur, et n'est pas un simple trait.

La ligne médiane est l'**axe médian** : les centres des cercles qui tiennent à l'intérieur du contour et touchent ses parois. Leur rayon local et l'angle inclus de la fraise en V déterminent la profondeur de la pointe sous Top Z. Par exemple, une fraise en V à 90 degrés dans un trait droit de 2 mm de large demande environ 1 mm de profondeur (la trajectoire garde une petite surépaisseur sur les parois) ; un trait plus étroit remonte vers la surface. **Bottom Z** dans **Heights** plafonne cette profondeur. Si Bottom Z n'est que 0.5 mm sous Top Z, ce trait garde un fond non évidé, sauf si **Flat clearing** dans **Passes** est activé. Sélectionnez des contours fermés et une fraise en V ; les refus ci-dessous concernant l'outil et les hauteurs manquantes nomment ce qui doit être corrigé.

**Outil :** une fraise conique (fraise en V). Son angle de pointe détermine le cône, et sa goujure doit couvrir la coupe la plus profonde.

**Sélections :** des contours fermés. La fraise en V coupe à l'intérieur de ceux-ci.

Avec un modèle entier comme source, la fraise en V coupe à l'intérieur du contour que le modèle présente à Top Z. Utilisez pour cela un modèle contenant uniquement les lettres, avec chaque trou d'une lettre (comme dans un O) ouvert jusqu'au bas du modèle. Une pièce dans laquelle les lettres sont gravées, ou qui a une face plane plus basse à côté du contour, est refusée : la gravure couperait sa face supérieure finie. Sélectionnez plutôt les arêtes de la gravure.

Avec le brut comme source, la fraise en V coupe à l'intérieur du contour du brut. Un brut qui contient une telle pièce est aussi refusé, quand la gravure descend assez profond pour atteindre la pièce. Il en va de même pour une pièce ayant une face inclinée ou arrondie au-dessus de Bottom. Le message nomme la pièce. Pour graver uniquement le brut au-dessus de la pièce, réglez Bottom au-dessus de la pièce.

Une sélection sur le brut, par exemple sa face supérieure, suit la même règle quand la zone sélectionnée couvre la face supérieure d'une telle pièce, y compris celle d'une pièce sélectionnée à côté du brut. Les arêtes de la gravure, et le fond autour des lettres en relief, sont gravés. Réglez Bottom sur le fond de la gravure, ou sur le fond autour des lettres : un Bottom plus profond est refusé. La fraise en V doit aussi suivre les parois de la gravure. Quand une paroi est plus couchée que le flanc de la fraise en V, ou quand une face raide se trouve dans l'évidement sélectionné, la V-Carve est refusée et le message donne la profondeur de la coupe. Une fraise en V d'angle plus ouvert peut suivre une paroi plus couchée. Là où deux parois se rejoignent sur un coin de la pièce qui pointe vers l'intérieur de la gravure, elles doivent être plus raides que le flanc. Réglez Top sur la hauteur de la pièce à côté du contour sélectionné : quand la pièce est plus haute que Top à cet endroit, le flanc de la fraise en V la coupe, et la V-Carve est refusée.

Le maillage du modèle, ou d'une pièce dans le brut, doit montrer lequel de ses côtés est à l'extérieur. Un corps dont les facettes sont orientées dans les deux sens, ou avec une coque ouverte, est refusé, car une gravure qu'il contient peut être manquée. Un jour dans le maillage de plus de 0.005 mm crée une coque ouverte. Un modèle avec un espace creux fermé au-dessus de Bottom est aussi refusé. Réparez le maillage ou réexportez le modèle, ou sélectionnez les arêtes de la gravure. Il en va de même pour une sélection sur le brut qui couvre la face supérieure d'une telle pièce.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Top Z | le dessus du modèle (la profondeur de départ) |
| Hauteurs | Bottom Z | 2 sous Top Z (la profondeur maximale de la pointe) |
| Hauteurs | Profondeur de passe | 5 |
| Passes | Évidage à plat | désactivé |
| Passes | Prise de passe latérale au fond | 0.25 (affiché seulement quand l'évidage à plat est activé) |

Là où la forme est plus large que le cône à la profondeur maximale, la pointe s'arrête à Bottom Z. L'évidage à plat vient alors couper ce fond à plat, avec la prise de passe latérale au fond ; quand il est désactivé, les zones larges conservent la matière que le cône n'atteint pas.

**La plus grande prise de passe latérale du fond.** Le vidage à plat refuse une prise de passe latérale du fond qui peut laisser une nervure de toute la profondeur. La limite est la moitié de la largeur que le cône coupe à la profondeur maximale : une fraise en V de 90 degrés à 2 mm de profondeur accepte au plus 1.990 mm. La pointe vive laisse de petites crêtes à chaque prise de passe latérale ; une note les signale quand elles sont hautes.

**Refus courants :** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve coupe avec le cône d'une fraise en V et exige une fraise conique) ; "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (la goujure du cône est plus courte que la profondeur maximale de cette V-Carve) ; "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (la prise de passe latérale du fond laisse des bandes hors de portée de l'outil) ; "V-Carve needs Top of Part Z: set the height" (réglez la hauteur Top of Part Z) ; "this model has a flat floor ... mm under Top beside that outline" (le modèle a un fond plat sous Top à côté de ce contour) ; "this model closes a hole of that outline under Top" (le modèle ferme un trou de ce contour sous Top) ; "the model has a body with facets that are wound both ways" (facettes orientées dans les deux sens), "with an open shell" (coque ouverte), "with an edge that more than two facets share" (arête partagée par plus de deux facettes), "with no volume" (sans volume) ou "that is wound inside-out" (orienté à l'envers) (aussi un espace creux fermé au-dessus de Bottom of Part Z : réglez Bottom au-dessus de lui) ; "the picked recess has a steep finished face that the V-bit cannot follow" (l'évidement sélectionné a une face finie raide que la fraise en V ne peut pas suivre) ; "this part stands over Top of Part Z beside the picked area" (la pièce dépasse Top of Part Z à côté de la zone sélectionnée).

<a id="2d-chamfer"></a>

## Chanfrein 2D

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vue en coupe du cône de l'outil à chanfreiner appliqué le long de la face du chanfrein.](../../../operation-paths.svg#Chamfer2D)

**Usage :** casser une arête supérieure avec une fraise conique en une passe : le cône de l'outil repose sur la face du chanfrein. Préférez cette opération à Ébavurage pour un chanfrein de largeur imposée sur des arêtes 2D.

**Sélections :** les arêtes, ou les faces dont l'arête supérieure reçoit le chanfrein. Il faut un outil à cône (à chanfreiner) dont le cône correspond à l'angle.

Un Chanfrein 2D vertical sur des boucles fermées, avec un décalage de pointe égal à zéro, accepte un **Start point** et un **Exit point**, sur la page de l'opération et via MCP. Chaque boucle est toujours coupée sur un tour complet dans son propre sens, avec l'entrée et la sortie au raccord désigné. Quand les deux points désignés tombent sur des boucles différentes, la boucle de départ est coupée en premier et la boucle de sortie en dernier. Deux raccords distincts sur une même boucle, les parcours ouverts ou mixtes, un croquis comme géométrie source, un outil incliné et un décalage de pointe sont refusés avec un message qui les nomme.

Dans un réglage vertical avec un brut, un profil DXF placé ou des chaînes de croquis fermées sélectionnées peuvent piloter l'opération sans modèle de pièce. **Auto** interprète l'imbrication à l'intérieur de chaque profil : les boucles extérieures sont des arêtes de bossage et les trous sont des arêtes d'alésage. **Inside** et **Outside** utilisent le côté matière indiqué. Chaque chaîne sélectionnée doit être fermée et conserver une région non vide sur la grille de 0.000001 mm. Une chaîne ouverte ou écrasée par la grille fait refuser toute la sélection, avec un message qui nomme cette chaîne, au lieu de disparaître sans avertissement à côté d'une autre chaîne.

Un croquis ne donne aucune autorisation de couper une pièce à conserver. Les contrôles existants du cône, de la portée, du décalage de pointe, du dégagement et du post-traitement s'appliquent. Les chaînes de croquis circulaires utilisent un ajustement d'arcs en XY borné par la tolérance et peuvent produire des G2/G3 au post-traitement ; les côtés rectilignes restent linéaires. Avant de générer la moindre trajectoire, chaque paire sélectionnée est contrôlée à tous les décalages de pointe et pour tous les côtés matière. Les chaînes coïncidentes, les limites échantillonnées incompatibles et les chaînes contenues qui partagent une arête sont refusées avec un message qui nomme les deux. Choisir un autre côté ne contourne pas le contrôle.

Le contrôle utilise les contours échantillonnés et arrondis sur la grille, et non les relations exactes entre les courbes d'origine. Une limite connexe qui, à un endroit, est strictement à l'extérieur d'une autre région et qui, ailleurs, pénètre à l'intérieur de celle-ci de plus que la marge de la paire est refusée, même si le nettoyage booléen perd sa mince zone découpée. Les contrôles existants de profondeur d'intersection et de pénétration vers l'intérieur s'appliquent aussi. Un calcul vérifié sur la grille qui est invalide ou en dépassement de capacité entraîne un refus, avec un message nominatif.

La marge de la paire additionne les erreurs de corde réelles des deux chaînes, les réserves de calcul du placement et 0.000016 mm pour les effets de grille. L'erreur de corde demandée est de 0.0001 à 0.0005 mm, mais le plafond de 1,024 (mille vingt-quatre) pas peut rendre l'erreur réelle d'un grand arc plus élevée. À une tolérance de 0.01, des cercles R4 égaux ont une marge d'environ 0.001012884 mm ; des cercles R200 égaux, d'environ 0.001898476 mm. Certains croisements inférieurs à la marge restent acceptés ; les recouvrements ne sont pas tous détectés.

Les contacts et l'imbrication stricte ne sont pas acceptés dans tous les cas. En particulier :

- Des cercles R4 qui se recouvrent de 0.0001 mm peuvent avoir des échantillons séparés et passer au post-traitement.
- Une forme dessinée à l'intérieur d'une autre, qui la touche ou en est séparée par un jeu infime, peut être refusée quand l'échantillonnage en segments droits d'un type de courbe pris en charge, quel qu'il soit, fait se croiser les contours avant l'arrondi sur la grille. À une tolérance de 0.01 mm, R4 en `(0,0)` et R2 en `(1.19994,1.59992)` ont un jeu dessiné de 0.0001 mm, et pourtant leurs contours échantillonnés se croisent et sont refusés. Aucune valeur maximale n'est promise pour le jeu qui peut ainsi être refusé, et rien ne garantit que tout jeu plus grand convienne ; les grandes courbes au plafond de 1,024 (mille vingt-quatre) pas peuvent avoir des erreurs d'échantillonnage plus grandes.
- De très petits contacts réels entre arêtes rectilignes peuvent s'arrondir en limites coïncidentes sur la grille et être refusés.
- Une forme à côtés rectilignes **telle qu'elle est dessinée** peut en toucher une autre par l'intérieur ou avoir un jeu positif plus petit que le pas de la grille, puis se retrouver en partie à l'extérieur après l'arrondi. Si ce même contour connexe s'étend à l'intérieur au-delà de la marge, il est refusé. Un petit jeu dessiné peut être perdu ; aucune valeur exacte du plus grand jeu perdu ni aucune garantie pour chaque contact ou forme imbriquée n'est donnée. Cela concerne l'arrondi sur la grille, indépendamment de l'échantillonnage des courbes. Cette limite d'arrondi n'entraîne pas de nouveaux refus pour les contacts uniquement extérieurs, ni pour une forme échantillonnée qui reste à l'intérieur après l'arrondi.

Les cas témoins sur grille à paroi rectiligne, à arête inclinée restant à l'intérieur, à formes séparées et à formes imbriquées peuvent être générés et post-traités. Les cas témoins arc/paroi inclinée sont aussi post-traités avec la tolérance de jonction par défaut et avec 0.00001 mm. Un cas témoin de contact interne entre cercles dans la direction d'un axe est généré, mais le constat existant "cross in XY at shared depth" bloque son post-traitement. Une pente intérieure hors grille et un contact interne entre cercles dans une direction non échantillonnée sont refusés. Il s'agit de cas témoins précis, et non d'une promesse pour tout dessin répondant à la même description générale. Examinez le refus qui désigne les éléments et les mouvements générés ; la génération seule ne garantit pas l'autorisation de post-traiter.

Avec un décalage de pointe non nul, un parcours décalé qui chevauche un parcours sélectionné voisin est également refusé en désignant la chaîne par son nom ; la vérification du dégagement existante n'est pas assouplie par la marge d'échantillonnage. Le test existant de la bande de décalage a aussi une limite liée à la grille : un recouvrement ou un jeu entre bandes plus petit que le pas de la grille peut disparaître à l'arrondi. Pour des parois à X=0 et X=2 et un rayon de cône minimal de 1.0000002 mm, un recouvrement idéal des bandes de 0.0000004 mm est inférieur au pas de cette grille. La nouvelle vérification de la sélection ne change pas cette limite existante. Laissez les réglages **Boundary** à leurs valeurs par défaut : le cône d'un chanfrein s'appuie sur la paroi sélectionnée, son parcours ne peut donc être ni décalé ni rogné par une limite. Ce refus existant s'applique aussi bien aux sources issues du modèle qu'à celles issues d'un croquis ; sélectionnez plutôt d'autres chaînes.

Via MCP, désignez le profil comme source de `add_operation`, ou utilisez `list_features` et `set_operation_geometry` pour sélectionner les identifiants de ses chaînes ou de ses calques. Le côté et le sens restent des paramètres de l'opération. Générez et vérifiez avant de post-traiter. L'enregistrement et la réouverture conservent les chaînes sélectionnées et la trajectoire. Le nouveau terme d'empreinte, propre au chanfrein sur croquis, rend périmées les trajectoires enregistrées par des builds de PR antérieurs ; une ancienne trajectoire avec recouvrement ne peut donc pas être post-traitée simplement parce que ses entrées sont inchangées. Régénérez-la avec les nouvelles vérifications de la sélection. Le chanfrein sur croquis enregistre aussi, une seule fois, une empreinte de la géométrie primitive exacte de chaque dessin utilisé. Le remplacement d'un dessin sous le même nom ne peut plus laisser l'ancienne trajectoire à jour simplement parce que ses identifiants de chaîne sont inchangés. La modification de toute autre partie de ce même dessin peut aussi rendre l'opération périmée ; régénérez-la. Les identifiants de chaîne utilisés pour la sélection restent stables. Les empreintes de Chamfer sur modèle, de Deburr et des autres opérations sont inchangées.

Pour chanfreiner seulement une portion d'une boucle d'arêtes d'un modèle solide, sélectionnez une ou plusieurs chaînes ouvertes. Des sélections connectées forment un seul parcours. Des chaînes séparées donnent des parcours séparés. La fraise entre dans chaque parcours et en sort du côté vide. Chaque parcours a besoin d'une paroi du modèle à la profondeur du chanfrein. Lorsque **Top of Part Z** se trouve au-dessus de l'arête sélectionnée et qu'aucune paroi n'est trouvée à la profondeur du chanfrein sous ce niveau, le parcours lit à la place la paroi juste sous l'arête sélectionnée, et le cône travaille à partir de la hauteur propre de l'arête. Un parcours sans paroi à aucun de ces deux endroits est refusé : "the selected open chamfer edge has no model wall at the programmed chamfer depth". Pour les chaînes ouvertes, laissez désactivés les réglages de limite **Boundary** qui modifient la forme des zones.

**Do not touch** sur l'onglet Geometry protège des faces du modèle ou des chaînes d'arêtes contre un 2D Chamfer. Choisissez **Pick protected**, sélectionnez les éléments, puis **Apply**. **Clearance** ajoute une distance de dégagement. Les autres réglages de limite (Boundary) ne s'appliquent toujours pas. Le parcours du cône est l'arête sélectionnée, il n'est donc ni déplacé ni rogné autour d'un élément. Chaque coupe, plongée et lien est vérifié avec l'outil entier : le cône, les goujures au-dessus, la queue et le porte-outil. Le cône est lu comme un cône, et non comme le cylindre qui l'entoure. Les liens en avance rapide passent au-dessus d'un élément protégé dans un réglage vertical. Un parcours qui s'approche malgré tout plus près que la distance de dégagement est refusé avec le nom de l'élément (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) et rien n'est post-traité. Sélectionnez des chaînes ouvertes pour chanfreiner uniquement les arêtes qui restent dégagées. Une face de l'arête chanfreinée elle-même ne peut pas être protégée : le cône la coupe, et le message de refus la désigne par son nom.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Largeur du chanfrein | 0.8 |
| Géométrie | Angle du chanfrein | 45° |
| Géométrie | Côté | Auto |
| Géométrie | Tolérance | 0.01 |

Le fond n'est pas réglé : il découle de la largeur et de l'angle. Il n'y a pas d'onglet Passes.

**Refus courants :** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (la face est usinée par un cône : il faut une fraise conique à chanfreiner) ; "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (l'angle du cône de l'outil ne convient pas au chanfrein) ; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (la goujure du cône est trop courte pour la profondeur de cette face).

Sur une passe fermée issue d'une source du modèle, 2D Chamfer écrit des arcs en interpolation circulaire (G2/G3) là où l'ajustement reste dans la tolérance.

## Circulaire

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vue de dessus de passes concentriques évidant une poche circulaire.](../../../operation-paths.svg#Circular)

**Pour :** une poche circulaire, de centre et de rayon donnés, coupée en anneaux, avec un fond plat ou en dôme (**Vault - dome floor**). Choisissez-la plutôt que Pocket lorsque le cercle est une cote, et non une face du modèle.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Centre X / Centre Y | 0 / 0 |
| Géométrie | Rayon | 25 |
| Géométrie | Vault - fond en dôme | désactivé |
| Passes | Prise de passe latérale / Surépaisseur de matière | 3 / 0 |
| Hauteurs | Profondeur de passe | 5 |
| Approche du contour / Sortie du contour | Entrée | Plongée, rayon d'hélice 1 |

Une opération Circular à fond plat coupe tous les anneaux d'un niveau en un seul parcours à la profondeur, avec une entrée par niveau, sur le premier anneau de l'ordre **Pass starts at**. Le lien d'un anneau au suivant est une avance radiale dans le plan de coupe, dont le dégagement est prouvé par la règle des anneaux ; l'outil ne remonte donc pas pour entrer de nouveau à chaque anneau. Un lien dont le dégagement ne peut pas être prouvé est relevé à la place, et une note sur la trajectoire en indique la raison. Les rayons des anneaux et les arcs de chaque anneau ne changent pas.

Une opération Circular plate prend un point de départ et un point de sortie (l'onglet Geometry, ou un clic dans la fenêtre d'affichage). Chaque point est lu comme un rayon partant du milieu du cercle ; seuls ses X et Y comptent. Le premier anneau dans l'ordre **Pass starts at** démarre sur le rayon de départ, et chaque anneau suivant démarre sur le rayon opposé. Au dernier niveau, le dernier anneau coupe un tour complet puis continue, dans le sens de coupe, jusqu'au rayon de sortie. Un point au milieu, hors du cercle, ou sur une opération Circular en voûte, ou sur une Circular inclinée, est refusé avec un message qui le nomme. Sans point défini, la trajectoire ne change pas.

Avec une sortie du contour **Perpendicular**, le dernier anneau de chaque niveau quitte la paroi à l'avance de coupe, tout droit vers le milieu du cercle, avant que l'outil ne se relève. Un anneau trop petit pour la sortie du contour n'offre pas la place de sortir sur le côté : l'outil remonte alors en avance, tout droit, hors de sa propre coupe, et la trajectoire l'indique. Sans sortie du contour définie, la trajectoire ne change pas.

Un lien relevé redescend par la rampe ou l'hélice que vous avez choisie. Lorsque ce n'est pas possible, l'outil effectue une plongée à la place. Si cette plongée entre dans une colonne qu'aucune coupe précédente n'a dégagée, la trajectoire affiche l'avertissement `EntryStandIn` (qui compte chaque plongée de ce type), et la note indique "plunged into material at the plunge feed" (plongée dans la matière à l'avance de plongée). L'avertissement est informatif : le post-traitement n'est pas bloqué. Un outil qui ne coupe pas au centre n'effectue jamais cette plongée ; ses liens relevés redescendent par une hélice. Un centre décalé de la grille au micron d'une fraction de micron relie ses anneaux dans le plan comme n'importe quel autre.

Un fond **Vault** conserve l'ordre anneau par anneau : chaque anneau a sa propre échelle de profondeurs, et Circular remonte verticalement jusqu'au plan **Clearance** défini sur **Heights**, traverse à ce niveau, puis entre dans l'anneau suivant. Par exemple, avec Top Z 0 et Clearance Z 10 mm, le transfert entre les anneaux de la voûte se fait à Z 10 même lorsque les anneaux coupent sous Z 0. Un "clearance plane below the first cut level" (plan de dégagement sous le premier niveau de coupe) est refusé ; relevez Clearance avant de générer.

**Refus courants :** "circle radius must be positive" (le rayon du cercle doit être positif) ; "stepover must stay within the cutter radius - the last ring could leave an uncut core" (la prise de passe latérale doit rester dans la limite du rayon de la fraise : le dernier anneau pourrait laisser un noyau non usiné).

## Filetage

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vue de la course hélicoïdale de l'outil autour d'un filetage intérieur.](../../../operation-paths.svg#Thread)

**Pour :** le fraisage d'un filetage intérieur avec une fraise à fileter hélicoïdale. Choisissez-le plutôt qu'un cycle fixe de taraudage pour les gros filetages, les matériaux durs ou une machine sans broche permettant le taraudage rigide. Le pas vient de l'outil.

**Sélections :** des trous, trouvés avec **Detect holes**. Outil : une fraise à fileter (un outil de type taraud qui porte le pas).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Bottom Z | le fond propre à chaque trou (remplacement facultatif) |
| Passes | Pénétration radiale par passe | 0.1 |
| Avances | Fraisage en avalant | activé (un filetage à droite) |

**Un filetage sous un lamage** est coupé à partir du fond du lamage vers le bas, dans l'alésage plus étroit situé en dessous. Trois cas sont refusés avec un message qui désigne le trou par ses coordonnées X Y : un alésage qui ne se poursuit pas sans interruption jusqu'au fond du filetage ("thread milling cuts only a bore it can see", c'est-à-dire que le fraisage de filetage n'usine qu'un alésage qu'il peut voir) ; un filetage qui pénètre dans l'épaulement, là où l'alésage étroit a une profondeur inférieure à un pas au-dessus du fond du filetage ; et un épaulement situé à l'intérieur du diamètre majeur du filetage, là où les dents de la fraise le couperaient.

**Un trou débouchant** est fileté jusqu'à sa sortie. La fraise dépasse la sortie de la valeur **Break-through** (onglet Heights). La valeur par défaut est un pas du filetage, ou un quart de la hauteur du pas (l'avance axiale en un tour complet, tous filets compris) pour un filetage à plus de 4 filets, parce que l'arc d'approche du contour monte d'un quart de cette hauteur du pas avant le début du filetage. Si vous indiquez un dépassement plus court que cette montée, l'opération comporte une note qui indique quelle longueur du trou à sa sortie n'a pas de filet. La fraise a besoin d'autant d'espace libre sous la pièce.

**Refus courants :** "thread milling needs at least one hole" (le fraisage de filetage exige au moins un trou) ; "a thread mill needs a positive pitch to time its helix against" (une fraise à fileter exige un pas positif pour synchroniser son hélice) ; "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (la pénétration radiale par passe doit être comprise entre zéro et la profondeur de filet correspondant à ce pas) ; "the thread at (...) reaches into the step ..." (le filetage pénètre dans l'épaulement) ; "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (l'épaulement au-dessus du filetage se trouve à l'intérieur de son diamètre majeur).

## Perçage

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vue de côté d'une course de perçage axial et du retrait.](../../../operation-paths.svg#Drill)

**Pour :** le perçage, le pointage, le taraudage et l'alésage par cycles fixes. **Detect holes** remplit la liste des trous à partir du modèle ; une nouvelle opération Drill est vide au départ et refuse la génération tant qu'elle n'a pas de trous.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Plan R (l'avance commence ici) (`top_z` dans MCP) | haut du modèle + 2 mm |
| Hauteurs | Bottom Z | le fond propre à chaque trou ; **Override the hole floors** pour en définir un |
| Passes | Cycle fixe | Auto : l'outil décide (un taraud taraude, une barre d'alésage alèse, un foret choisit selon la profondeur dans la matière par rapport à son diamètre) ; ou Pointage, Perçage, Débourrage, Taraudage (rigide), Alésage, Alésage en tirant, Taraudage (porte-outil flottant), Alésage à l'alésoir, Alésage fin, Débourrage profond (retrait complet), Taraudage (rigide, brise-copeaux) |
| Passes | Profondeur de débourrage | Auto (selon le cycle fixe) |
| Passes | Temporisation au fond | 0 s |

Outils : foret, taraud ou barre d'alésage.

Dans MCP (`add_operation`, `edit_operation` et `list_operation_types`), `top_z` est le plan R des cycles fixes de perçage : la hauteur où le mouvement rapide s'arrête et où le mouvement en avance commence, et non l'entrée du trou. Une nouvelle opération Drill (perçage) place par défaut `top_z` à 2 mm au-dessus du haut du modèle, pour que l'outil approche dégagé de la face et qu'un taraud ait une course d'entrée. Si vous placez le plan R sur le haut d'un trou, CamCraft génère et post-traite quand même l'opération, et ajoute une note (`R plane on hole top:`) pour avertir qu'il n'y a ni jeu d'approche ni course d'entrée du taraud.

Auto mesure la profondeur de chaque trou depuis son entrée, et non depuis le plan R. Le vide entre le plan R et le trou ne compte pas. Un foret prend le cycle fixe Drill (`G81`) jusqu'à une profondeur d'un diamètre dans la matière, le débourrage avec brise-copeaux (`G73`) jusqu'à quatre diamètres, et le débourrage avec retrait complet (`G83`) au-delà. Choisissez **Deep peck (full retract)** pour obtenir `G83` sur n'importe quel trou, par exemple dans une matière collante qui bourre les copeaux.

Choisissez **Tap (rigid, chip break)** (`chip_break_tap` dans MCP) pour un taraud qui doit briser son copeau dans un trou profond ou une matière à copeaux filants. Le taraud coupe sur une **Peck depth**, ressort du filetage et poursuit la coupe. Cela n'est sûr que sur une commande qui maintient la broche et l'avance synchronisées pendant que le taraud ressort. Ce cycle n'est donc jamais automatique, et il exige une profondeur de débourrage saisie : Auto est refusé, et le message le nomme. Seul le post-processeur Fanuc l'écrit, sous la forme `Q` sur `G84` après `M29 S`, et uniquement avec son option **Rigid tap M29 before G84** activée. Chacun des autres post-processeurs refuse l'opération en la nommant et n'écrit aucun fichier. La commande décide de la course de chaque dégagement (une courte distance ou le plan R ; paramètre Fanuc 5200 bit 5). La trajectoire d'outil et la simulation montrent chaque dégagement jusqu'au plan R, qui est le plus long des deux.

Le perçage refuse une hauteur de saut, un fond, un débourrage ou un fond résolu dont la valeur n'est pas finie, en nommant la valeur en cause, avant de planifier les débourrages. Une opération Cross Drill (perçage radial) vérifie aussi, par rapport au rayon du brut, chaque avance rapide qui débouche sur l'avance de travail, et refuse une avance rapide qui traverse la broche ou place l'arête du foret à l'intérieur du rayon du brut.

Les trous radiaux (cross holes) sont un travail pour outil motorisé : ils exigent un tour ou un centre de tournage-fraisage avec une tourelle. Sur une fraiseuse ou une machine plasma, jet d'eau, laser, d'électro-érosion à fil ou d'électro-érosion par enfonçage, **Generate** refuse un Cross Drill en le nommant ("cross holes are live-tooling work - the mounted machine is a ... with no turret") (les trous radiaux exigent un outil motorisé - la machine montée n'a pas de tourelle). **Detect holes** sur une fraiseuse ignore un trou radial et indique où il se trouve et quoi faire : "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (le trou radial a été ignoré : la machine est une fraiseuse sans tourelle - percez-le avec un foret dans un réglage qui lui fait face).

Un perçage radial peut utiliser un modèle de fidélité réduite lorsque son erreur de maillage laisse une tolérance de vérification positive. CamCraft augmente la distance d'écartement, l'entrée, la portée et le dégagement du porte-outil requis pour tenir compte de cette erreur. Il resserre aussi les contrôles de la pièce et des avances rapides radiales. Si l'erreur consomme toute la tolérance, importez de nouveau le modèle avec un budget de facettes STEP plus élevé.

Le cycle fixe **Bore** (un alésage étendu : entrée en avance, puis sortie en avance rapide) exige un arrêt de broche avant le retrait. Heidenhain, TinyG et Carvera ne peuvent pas le faire et le refusent donc, avec ou sans temporisation : "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". Le perçage ordinaire reste disponible sur ces post-processeurs. Choisissez un autre post-processeur ou un autre cycle fixe.

La détection des trous traite séparément les trous coaxiaux situés dans des plaques distinctes. Deux alésages alignés de part et d'autre d'une cavité fermée (une paroi plus large que les parois situées de chaque côté, de sorte qu'aucun outil droit ne l'a à sa portée par l'une ou l'autre extrémité) sont deux trous, chacun borgne au niveau de la cavité, et non un seul trou débouchant étagé à travers le vide.

Dans Drill (perçage), Bore et Thread, chaque groupe Point de départ et Point de sortie a un bouton **Pick** : un clic sur un trou inscrit le centre de ce trou. Un clic en dehors d'un trou n'inscrit rien, et la ligne d'état l'indique. Un Drill qui taraude (**Tap (rigid)**, **Tap (floating holder)**, ou Auto avec un taraud) refuse un trou que rien n'a percé. CamCraft lit le brut à l'intérieur du cercle du diamètre intérieur du filetage, depuis le haut jusqu'au point le plus bas du taraud, ainsi que la matière laissée par les opérations précédentes du réglage là où le brut fait obstacle. Un trou encore fermé est refusé, et le message le désigne, avec sa position, la hauteur qui fait obstacle et le diamètre intérieur du filetage à percer : "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap". Si rien n'est coupé auparavant, ou si un programme précédent ne peut pas être lu, le trou est considéré comme non ouvert. Un réglage sans brut n'est jamais considéré comme du vide : seul le programme précédent peut donc y ouvrir le trou. Déplacer le Drill après le taraud marque le taraud comme périmé.

Drill (perçage), Bore et Thread ne signalent plus de surcoupe à chaque mouvement quand un trou borgne a un fond mince situé au-dessus d'une ouverture inférieure et que l'outil s'ajuste dans le trou. Le fond mince ne fait plus apparaître l'ouverture du dessous comme une paroi du trou. Une paroi qui se trouve dans le trou, comme le méplat d'un alésage en D, ou un trou du modèle plus étroit que le trou déclaré, bloque toujours le post-traitement.

**Refus courants :** "no holes to drill" (aucun trou à percer au foret) ; "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" ; "tap leaves no thread core" (le taraud ne laisse aucun noyau de filet) ; un taraud dans un trou qui n'est pas percé.

## Alésage

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vue de l'interpolation circulaire dans un trou.](../../../operation-paths.svg#Bore)

**Usage :** vider un trou et en faire la finition avec une fraise en bout plus petite que le trou. La stratégie **Rings** coupe les trous larges en anneaux concentriques, niveau par niveau : à chaque niveau, l'outil plonge au centre, des balayages radiaux ouvrent chaque bande annulaire, et le dernier anneau assure la finition de la paroi. La stratégie **Helical** coupe un lamage ou un trou jusqu'à deux fois le diamètre de l'outil sans plongée (voir ci-dessous). Préférez Bore (alésage) à un cycle fixe d'alésage de Drill quand aucune barre d'alésage de la bonne taille n'est disponible.

**Sélection :** des trous, trouvés avec **Detect holes**.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Profondeur de passe (pas de l'hélice pour Helical) | 5 |
| Hauteurs | Bottom Z | le fond propre à chaque trou |
| Passes | Stratégie | Rings (niveau par niveau) |
| Passes | Passe à vide (Helical uniquement) | désactivé |
| Passes | La passe commence à (Rings uniquement) | Auto |
| Passes | Surépaisseur de matière | 0 |
| Passes | Tolérance | 0.01 |

**Pass starts at** définit l'ordre des anneaux à chaque niveau. **Auto** coupe du centre vers l'extérieur et termine sur la paroi. Un trou n'a pas de paroi intérieure, donc **Inside** donne le même ordre. **Outside** coupe d'abord l'anneau de la paroi, puis progresse vers le centre. Chaque niveau commence toujours par la plongée au centre.

**Refus courants :** "boring needs at least one hole" (l'alésage exige au moins un trou) ; "clearance plane below a hole entry" (plan de dégagement sous l'entrée d'un trou).

Pour un trou borgne, l'espacement des anneaux tient compte de la portée de la fraise au fond, de sorte qu'une fraise torique ne laisse pas de crête intérieure au fond. Les petits trous gardent un seul anneau quand ses bandes au fond se rejoignent. Un plan qui nécessite plus de 4,096 (quatre mille quatre-vingt-seize) anneaux est refusé avant la génération ; vérifiez les dimensions du trou et de l'outil.

La page Bore (alésage) comporte un groupe **Entry** : plongée (par défaut), **Ramp** (rampe) ou **Helix** (hélice). Les angles d'approche de la rampe et de l'hélice limitent chaque descente. Une entrée en rampe ou en hélice fonctionne dès que le trou est plus large que l'outil d'au moins 0.025 mm. Une entrée Arc est refusée, et le message la nomme.

Une entrée **Ramp** (rampe) de Bore (alésage) avance en zigzag le long du premier balayage radial. Un angle d'entrée non défini vaut 3 degrés. Un angle de lien distinct ne la rend pas plus raide. Si le balayage est trop court, la trajectoire indique qu'elle y substitue une plongée à l'avance de plongée ; la descente de retour vers un anneau est aussi mentionnée dans les notes d'entrée.

### Stratégie Helical

Réglez **Strategy** sur **Helical** dans l'onglet Passes. Pour chaque trou, l'outil se place au-dessus du trou à la hauteur de dégagement et descend jusqu'à la hauteur de plongée au-dessus de la matière. Il coupe ensuite une hélice continue, l'arête de la fraise sur la paroi finie, de cette hauteur jusqu'au fond du trou. Au fond, il décrit un cercle plat complet pour supprimer la marche laissée par la rampe. Puis il s'écarte de la paroi vers le centre et se rétracte. **Spring pass** ajoute un second cercle au fond sans profondeur supplémentaire. Pour un trou débouchant, l'hélice se poursuit au-delà du fond sur la valeur du dépassement de débouchage.

L'onglet Heights appelle la profondeur de passe **Helix pitch** : la descente à chaque tour de l'hélice. **Climb milling**, dans l'onglet Feeds, définit le sens (en avalant, le sens est antihoraire, G3). L'hélice utilise l'avance en rampe de l'onglet Lead-in (approche du contour) lorsque vous en définissez une, sinon l'avance de coupe. Lorsque la limite **Engagement** de l'onglet Lead-in est activée, l'avance de l'hélice et l'avance du premier cercle de fond sont réduites ou ajustées à cette limite, et les notes de la trajectoire l'indiquent. La passe à vide conserve l'avance de coupe. Les liens entre niveaux de l'onglet Lead-in ne s'appliquent pas, car l'hélice n'a pas de niveaux.

Une seule hélice dégage le fond uniquement lorsque l'arête intérieure de la fraise atteint le centre. Avec une fraise en bout plate, le plus grand trou vaut deux fois le diamètre de l'outil (plus deux fois la surépaisseur de matière) : une fraise en bout Ø6 coupe des trous jusqu'à Ø12. **Detect holes** ignore un trou plus large et le nomme. Utilisez la stratégie Rings ou un outil plus grand pour ce trou.

Une fraise sans coupe au centre a un noyau non coupé sur son axe (un quart de son diamètre, la même règle que pour une plongée). L'hélice ne coupe l'axe du trou que si le cercle de paroi reste au moins à cette distance de lui ; le plus petit trou pour une telle fraise est donc son diamètre plus la moitié de son diamètre (plus deux fois la surépaisseur de matière) : Ø9 avec une fraise en bout Ø6. Un outil à coupe au centre n'a pas cette limite.

**Pass starts at** ne s'applique pas à la stratégie Helical, car une seule hélice par trou n'a pas d'ordre d'anneaux. Laissez ce réglage sur **Auto**.

Exemple : un lamage M6, Ø11 x 7 de profondeur, avec une fraise en bout plate Ø6 et un pas d'hélice de 1 mm. L'outil commence l'hélice 2 mm au-dessus de la matière (la hauteur de plongée par défaut) et fait neuf tours jusqu'au fond. Il coupe ensuite un cercle de fond.

**Helical refusals:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (le trou est trop large pour une seule hélice avec cette fraise : l'hélice laisse un noyau au fond) ; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (l'hélice dans le trou descend avec une pente trop forte : réglez la profondeur de passe, c'est-à-dire le pas de l'hélice, à la valeur indiquée ou moins) (la valeur est arrondie à la valeur inférieure, vous pouvez donc la saisir telle qu'elle est affichée). Une hélice dont la pente dépasse 15 degrés est proche d'une plongée. Cela se produit dans un trou à peine plus large que l'outil. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (le trou est trop petit pour une hélice avec une fraise sans coupe au centre) ; "Pass starts at ... is not available with the Helical strategy" (ce réglage de début de passe n'est pas disponible avec la stratégie Helical).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
