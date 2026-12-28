+++
title = "Opérations de fraisage 3D"
description = "Une section par type de fraisage 3D : son usage, ses principaux réglages et valeurs par défaut, ce qu'il sélectionne et les refus que vous risquez le plus de rencontrer."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence pour les types du groupe **Milling 3D** du ruban des [opérations](@/guide/operations/_index.md) : Poche 3D, Finition 3D et Ébavurage. Pour les onglets eux-mêmes et ce que sélectionne un clic, consultez la page des opérations ; pour la signification d'un refus en général, consultez [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min). Les valeurs par défaut ci-dessous sont celles d'une opération nouvellement créée : avance 1200, avance de plongée 300, fraisage en avalant activé, dégagement de 25 au-dessus du haut du brut, haut au sommet du modèle, bas au bas du modèle, profondeur de passe 5 et prise de passe latérale 3. Une opération dont le type a été changé conserve les valeurs qu'elle avait déjà. Une nouvelle Poche 3D créée avec un outil dimensionne son hélice d'entrée à 0.4 x le rayon de l'outil, arrondi à 0.01 mm et limité au rayon de l'outil. Sans outil, le rayon initial de l'hélice est 1.

Les trois types travaillent à partir du modèle lui-même : la zone où ils travaillent est l'ombre du modèle vue de dessus, et les niveaux, les surfaces et les arêtes viennent des facettes du modèle. Ébavurage peut restreindre son ensemble d'arêtes avec des chaînes sélectionnées, comme décrit ci-dessous. Poche 3D et Finition 3D utilisent les réglages de limite (Boundary) de l'onglet Geometry (confinement, décalage, limites supplémentaires) pour travailler une zone plus petite ; **3D Pocket** prend aussi en charge les faces et arêtes protégées **Do not touch** (les goujures, la queue et le porte-outil restent à l'écart lors de chaque coupe, entrée, remontée de coque, passe de reprise et lien en avance rapide, à la distance de dégagement **Clearance** configurée plus **Stock to leave** ; elles sont mises en surbrillance dans la fenêtre graphique tant qu'elles sont sélectionnées). Ébavurage n'a aucune zone à limiter.

**Changement de fichier incompatible :** la protection Do not touch utilise la version 73 du format de projet. Les versions du logiciel qui ne lisent que la version 72 ou une version antérieure refusent le fichier plus récent au lieu d'abandonner la protection. Les anciens projets se chargent avec une protection vide. Conservez une copie ancienne lorsque vous avez besoin d'une ancienne version du logiciel.

Dans un réglage de fraisage aligné sur la pièce, **3D Pocket**, **3D Adaptive** et **3D Finish** lisent le modèle ainsi que les paramètres de hauteur et de zone dans le repère de ce réglage. Les faces sources sélectionnées et les paramètres de limite (Boundary) y sont pris en charge. Cela n'active pas l'inclinaison du plan d'opération ni d'autres types non vérifiés ; ceux-ci sont toujours refusés avec un message qui les nomme. Consultez [Réglages](@/guide/set-up/setups.md).

Chaque type vérifie son outil : Poche 3D coupe avec une fraise en bout plate, une fraise à bout hémisphérique ou une fraise torique, Finition 3D avec une fraise à bout hémisphérique (ou, dans son motif Waterline uniquement, avec une fraise en bout plate ou une fraise torique), Ébavurage avec une fraise conique à chanfreiner. Un mauvais outil est refusé avec un message qui le nomme ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), et un document sans outil adapté reçoit l'instruction d'en ajouter un à la bibliothèque d'outils.

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

<a id="3d-pocket"></a>

## Poche 3D

<!-- catalog:examples:start -->
**Exemples de cas**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vue de passes de dégrossissage à des niveaux successifs autour d'un modèle 3D.](../../../operation-paths.svg#Pocket3D)

**Usage :** le dégrossissage d'une pièce 3D niveau par niveau, de Top Z jusqu'à Bottom Z. À chaque niveau, l'outil dégage autour de la matière qui se dresse au-dessus, de sorte que les niveaux suivent la forme du modèle plutôt qu'un seul fond plat. Choisissez-la plutôt que Poche 2D lorsque la pièce est une forme 3D, et laissez du brut qu'une Finition 3D enlèvera.

**Sélections :** aucune n'est nécessaire ; l'ébauche se fait autour de tout le modèle. Les opérations qui la précèdent dans le programme comptent : elle ne coupe que là où leur matière est encore en place.

Une trajectoire de dégrossissage sur tout le modèle dégage jusqu'au contour du brut, y compris le brut situé loin en dehors de la silhouette du modèle. Au niveau d'une encoche ouverte sur un côté, elle dépasse le bord ouvert pour ne pas laisser une crête du rayon de l'outil. Les autres pièces restent protégées ; une trajectoire qui en coupe une produit un avertissement et ne peut pas être post-traitée. Les zones sélectionnées et celles contrôlées par une limite (Boundary) conservent leurs limites indiquées. **3D Adaptive** utilise cette même trajectoire de dégrossissage avec sa stratégie adaptative.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Profondeur de passe | 5 |
| Hauteurs | Saut sous le dégagement (Z de retrait) | désactivé : chaque lien remonte à la hauteur de dégagement Clearance Z |
| Passes | Prise de passe latérale | 3 |
| Passes | Surépaisseur de matière | 0 |
| Passes | Stratégie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Début de la passe | Auto (Inside, Outside : lus par Waterline, par Anneaux à décalage et par les niveaux de repli de la stratégie Adaptatif) |
| Passes | Charge optimale (% de D) | environ 14.6 (utilisé par Adaptatif et Anneaux à décalage) |
| Passes | Méthode (Adaptatif uniquement) | Spirale (Trochoïdal) |
| Passes | Coques à décalage | désactivé |
| Passes | Dégrossissage de reprise | désactivé |
| Passes | Optimisation de l'avance | désactivé |
| Approche du contour / Sortie du contour | Entrée | Hélice, rayon adapté à l'outil (1 sans outil) ; Plongée, Rampe et Arc sont aussi disponibles |
| Approche du contour / Sortie du contour | Entre les passes / Entre les niveaux | Rester en bas / Plan de dégagement |

La stratégie Adaptatif planifie chaque niveau à charge constante ; un niveau que son planificateur refuse est coupé avec Anneaux à décalage, et la trajectoire l'indique. Un tel niveau commence ses anneaux là où **Pass starts at** l'indique (Inside ou Outside) ; avec Auto, il conserve l'ordre d'Anneaux à décalage, et une note de la trajectoire nomme le côté. Sous Adaptatif, **Method** permet de choisir Spirale ou Trochoïdal. Trochoïdal dégage chaque niveau par des boucles qui restent à l'intérieur de la zone de ce niveau. Les boucles entrent par leur propre hélice d'alésage et sont reliées par des liens au-dessus du plan de retrait ; les réglages d'entrée et de lien ne sont donc pas lus sur un niveau trochoïdal. Un niveau que les boucles ne peuvent pas couper est coupé par le plan en Spirale, et la trajectoire nomme son Z. Les Coques à décalage et le Dégrossissage de reprise conservent Anneaux à décalage. **Offset shells** permet aux anneaux de suivre la surface du modèle entre les niveaux, de sorte qu'une paroi raide est coupée comme en lignes de niveau au lieu d'un escalier. **Rest roughing** ajoute une série finale de passes au demi-pas pour ce que les niveaux laissent debout. **Feed optimization** ralentit les prises de matière plus lourdes en dessous de l'avance programmée (jamais au-dessus).

**La prise de passe latérale la plus large.** Une prise de passe latérale plus large que ce que la pointe de l'outil dégage laisse des crêtes entre les rangées de Zigzag et d'Auto, ou un plot au milieu des anneaux de Z constant (Waterline). La limite dépend donc de la pointe, et les anneaux acceptent la moitié de la prise de passe latérale des rangées :

| Outil | Zigzag et Auto | Waterline (Z constant) |
|---|---|---|
| Fraise en bout à bout carré | le diamètre | la moitié du diamètre |
| Fraise torique | le plat (le diamètre moins deux rayons d'angle) ou 0.6 du diamètre, la plus grande des deux valeurs | la moitié de cette valeur |
| Fraise à bout hémisphérique | 0.6 du diamètre | 0.3 du diamètre |
| Fraise à plaquettes indexables avec un angle d'attaque inférieur à 90 degrés | le plat à la pointe : 48.4 mm pour la fraise à surfacer à 45 degrés, bien que son diamètre déclaré soit de 60 mm | la moitié du plat à la pointe : 24.2 mm |

Une fraise à bout hémisphérique, ou une fraise torique avec un grand rayon d'angle, laisse à sa limite des crêtes d'au plus un dixième de son diamètre.

Une prise de passe latérale plus large est refusée avec un message qui la nomme ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (la prise de passe latérale laisse des bandes hors de portée de l'outil)). Rotary Offset (table rotative) et Multi-Axis Rough (ébauche multiaxe) ont les mêmes limites.

Lorsque **3D Adaptive** se replie sur Anneaux à décalage, il émet un avertissement **Adaptive fell back to Offset rings** qui compte une unité pour chaque niveau (et zone) de repli. L'état de la page de l'opération liste chaque note de repli sous l'avertissement : les notes nomment chaque zone et la raison pour laquelle le planificateur adaptatif n'a pas pu la couper. Par exemple, une coque à décalage conserve Anneaux à décalage parce que les retours relevés du plan adaptatif sont prouvés sur un plan. L'avertissement de repli est indicatif : **le post-traitement n'est pas bloqué**, car les anneaux sont toujours soumis à la vérification. En revanche, un avertissement de collision ou de surcoupe bloque toujours le post-traitement. Pour modifier le plan, examinez la zone nommée et ajustez sa stratégie ou ses paramètres, puis régénérez.

**Liens à côté du brut restant.** Lorsqu'une opération précédente a laissé du brut sur une paroi (par exemple une surépaisseur de matière, ou un outil trop large pour un coin), un lien qui descend à côté de cette paroi ne le traverse pas en avance rapide. Il descend en mouvement rapide jusqu'à juste au-dessus du brut restant, puis continue à l'avance de plongée, sur la même ligne. Avec un outil à bout sphérique ou une fraise torique, le coin de l'outil compte aussi : un mouvement rapide dont le coin arrondi balaierait à travers le brut restant à côté de la paroi est exécuté en avance de la même façon. Les notes de la trajectoire le signalent, et Verify refuse, en le nommant, un mouvement rapide à travers un tel brut qui se trouve encore dans un programme.

**Refus courants :** "nothing to cut: the model fills the pocket at every level" (rien à couper : le modèle remplit la poche à tous les niveaux) ; "nothing left to cut - the operations ahead in the program already machined this area" (plus rien à couper : les opérations précédentes du programme ont déjà usiné cette zone) ; "helix radius must be positive and at most the tool radius" (le rayon de l'hélice doit être positif et au plus égal au rayon de l'outil) ; "optimal load must be in (0, 50] % of the tool diameter" (la charge optimale doit être dans la plage autorisée, en % du diamètre de l'outil) ; "retract plane sits inside the material" (le plan de retrait se trouve dans la matière).

Lorsqu'il reste de l'espace mais que la fraise ne peut pas y passer, le message de refus indique le diamètre de l'outil et la surépaisseur de matière. Utilisez un outil plus petit ; ou bien réduisez la surépaisseur, mais uniquement si la tâche d'usinage le permet. Ce cas diffère d'un modèle qui remplit tous les niveaux, où il n'y a aucune zone à dégager.

Avant de générer une Poche 3D verticale, CamCraft vérifie si une queue ou un porte-outil plus large atteindrait la matière à **Bottom of Part Z**. Le simple contact est également refusé. Le message nomme l'outil et la bande de sa queue ou de son porte-outil : remontez Bottom of Part Z ou utilisez un outil de plus grande portée pour usiner la pièce. Ce contrôle de profondeur prudent ne tient compte ni de la place latérale (dégagement) ni de la matière enlevée auparavant ; une tâche d'usinage profonde peut donc être refusée même là où un dégagement latéral semble exister.

La Poche 3D accepte un point de départ et un point de sortie. Chaque niveau descend sur son premier anneau au point le plus proche du point de départ. Les rangées en zigzag commencent par leur extrémité la plus proche. L'opération se termine sur son dernier anneau au point le plus proche du point de sortie. Une sélection impossible est refusée avec un message qui la nomme. La stratégie adaptative et le dégrossissage de reprise refusent ces sélections en les nommant.

Un niveau de forme ronde en mode adaptatif reçoit la spirale courte. Le bruit d'arrondi du décalage dans le contour ne produit plus un plan trois fois trop long.

Une opération de reprise (Poche 3D, Ébauche multiaxe, Poche 2D de reprise ou Adaptatif 2D) simule les opérations précédentes dans sa tâche en arrière-plan. L'interface graphique et les appels MCP restent réactifs pendant la préparation de l'opération.

Lorsqu'une passe redémarre à l'intérieur d'un niveau après un saut de retrait au-dessus de Retract Z ou de Clearance Z (par exemple, de l'autre côté d'un îlot), CamCraft vérifie si un mouvement de coupe droit antérieur, à cette profondeur ou plus bas, est déjà passé sur le point de redémarrage, afin de prouver que le disque complet de l'outil est libre (les arcs ne prouvent pas le dégagement du disque complet). Si le disque complet n'est pas prouvé libre et que **Entry** n'est pas **Plunge**, CamCraft essaie les descentes suivantes dans l'ordre, sans croiser un mouvement antérieur ni plonger dans le solide : le réglage **Entry** propre à l'opération (**Helix**, **Ramp** ou **Arc**) depuis le plan de coupe situé au-dessus ; une rampe en zigzag le long de la passe (note `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`) ; ou une plongée droite (note `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Lorsque **Entry** est **Plunge** avec un outil à coupe au centre, ou lorsque le disque complet est prouvé libre, le redémarrage se fait en plongée, sans note.

Si l'option **Centre cutting** de l'outil est désactivée, un redémarrage de passe à l'intérieur d'un niveau vérifie aussi si des mouvements de coupe antérieurs, à cette profondeur ou plus bas, ont dégagé le noyau de l'outil (à moins de la moitié du rayon de l'outil, soit un quart du diamètre de l'outil, de l'axe de redémarrage). Lorsque le noyau est encore dans la matière non coupée, CamCraft essaie une **Helix** ou une rampe en zigzag le long de la première coupe et refuse l'opération, en la nommant, si aucune des deux ne passe (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Lorsque des coupes antérieures ont dégagé le noyau, CamCraft essaie tout de même d'abord une **Helix** ou une **Ramp** propre ; si aucune des deux ne passe, il ne refuse pas l'opération et plonge au-dessus du noyau dégagé avec la note `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Les faces sélectionnées limitent le dégagement.** Une Poche 3D avec une sélection de faces ne dégage que l'empreinte des faces sélectionnées, déterminée comme le fait la Finition 3D et découpée selon la région d'usinage. Une sélection qui ne peut pas limiter le dégagement est refusée avec un message qui la nomme, et n'est pas interprétée comme le modèle entier : aucune face, une paroi vue sur chant le long de l'axe d'outil, des sélections sur plusieurs modèles ou une empreinte hors de la zone d'usinage. Une Poche 3D sans sélection, ou sur l'entité entière, dégage tout le modèle. Une poche ouverte sur le bord de la pièce est coupée au-delà de son bord ouvert, comme en Poche 2D ; une encoche plus étroite que l'outil est refusée avec un message qui la nomme.

**Un outil sans coupe au centre (une fraise à surfacer).** CamCraft entre dans chaque niveau dans cet ordre : depuis le vide, à l'écart de la pièce, puis par une avance latérale ; sinon par une rampe ; jamais par une plongée dans le métal. Une Poche 3D sur le modèle entier entre dans chaque niveau par une plongée dans le vide à l'extérieur du brut pour tout outil de ce type, sur les plans adaptatifs, ainsi que sur les anneaux de décalage et Waterline démarrés à l'**Outside**. **Stock to leave** élargit cette bande de vide ; l'entrée dans un niveau se fait donc toujours depuis le vide lorsqu'une surépaisseur est laissée. À l'intérieur d'un niveau, un redémarrage de passe après une levée descend d'abord à l'extrémité la plus proche, à moins d'un diamètre d'outil, d'une coupe droite antérieure, là où le disque est déjà dégagé, puis entre en avance à partir de là ; lorsqu'aucune extrémité de ce type n'est prouvée, la règle d'entrée ci-dessus s'applique. Un lien de jonction ou de redémarrage ne croise jamais une avance déjà effectuée à la profondeur du niveau. L'outil peut aussi plonger là où les opérations précédentes du programme (ou la partie de reprise propre à l'opération, dans sa passe grossière) ont dégagé tout ce qui se trouve sous son disque : ainsi, une fraise à surfacer en finition après une ébauche plonge directement là où l'ébauche a dégagé le brut, au lieu de descendre en rampe depuis le haut.

Sur les niveaux d'anneaux de décalage et Waterline démarrés à l'**Outside**, on entre par le côté dans un anneau qui est à portée de la zone de passe à vide à côté du brut : l'outil descend dans cette zone à côté du brut et entre en ligne droite depuis le bord du brut le plus proche, à la place d'une rampe ou d'une hélice. Cette entrée latérale n'est utilisée que si elle est prouvée libre par rapport à tout le contour du brut et ne croise pas la coupe propre du niveau ; sinon, l'anneau conserve l'entrée décrite ci-dessus. Les anneaux de ces niveaux sont post-traités en arcs ajustés, et non en de nombreuses lignes courtes.

Lorsque **Entry positions (pre-drilled)** est activé, chaque niveau de l'échelle simple plonge tout droit dans un trou vérifié d'un perçage au foret (Drill) exécuté auparavant dans le même réglage ; voir [Entrée pré-percée](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Niveaux Waterline d'un dégrossissage de poche 3D CamCraft dégageant le brut au-dessus d'une surface en dôme courbe](../../../images/guide/op-3d-pocket-roughing.png)

## Finition 3D

<!-- catalog:examples:start -->
**Exemples de cas**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vue de passes de finition à passes parallèles suivant une surface courbe.](../../../operation-paths.svg#Finish3D)

**Pour :** la finition de surfaces 3D avec une fraise à bout hémisphérique, selon une tolérance donnée. Un seul type d'opération regroupe tous les motifs de finition ; choisissez le motif selon le terrain. Utilisez-la après qu'une Poche 3D a dégrossi la pièce.

**Sélections :** aucune n'est nécessaire ; la trajectoire couvre tout le modèle. Avec les réglages de limite, la trajectoire sur le modèle entier est découpée selon la zone, et elle la quitte et y revient en passant par le plan de dégagement.

**Do not touch** dans **Geometry > Boundary > Boundaries** (limite) protège aussi des faces du modèle ou des chaînes d'arêtes en Finition 3D. Choisissez **Pick protected**, sélectionnez les éléments, choisissez **Done**, définissez **Clearance**, puis **Apply**. CamCraft restreint la zone de finition afin que l'ensemble complet de l'outil (goujures, queue et porte-outil) reste dégagé depuis les profondeurs de coupe jusqu'au plan de dégagement. La valeur Clearance s'ajoute à une valeur positive de **Stock to leave**. Le contrôle final porte sur les coupes, les entrées, les levées et les liens en avance rapide ; une trajectoire non sûre est refusée et ne peut pas être post-traitée. Les éléments protégés restent en surbrillance tant que l'opération est sélectionnée.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Hauteurs | Top Z / Bottom Z | haut du modèle / bas du modèle : le plan du premier anneau et celui du dernier niveau |
| Hauteurs | Saut sous le dégagement (Z de retrait) | désactivé |
| Passes | Motif | Passes parallèles |
| Passes | Hauteur de crête | 0.05 |
| Passes | Tolérance de corde | Auto : un quart de la hauteur de crête |
| Passes | Prise de passe latérale | Auto : d'après la hauteur de crête et l'outil, selon la loi des crêtes |
| Passes | Pas minimal | Auto |
| Passes | Rampe entre les lignes / Entrées d'anneau en rampe | désactivé / désactivé |
| Passes | Angle de rampe (en cas de rampe) | 45° |
| Passes | Prise de passe latérale en zone raide (Steep and shallow uniquement) | Auto |
| Passes | Boule de référence (Pencil uniquement) | Aucune : tous les coins concaves |
| Avances | Passe de limite d'abord (passes parallèles uniquement) | désactivé |
| Avances | Avance de limite (avec la passe de limite) | Auto : l'avance de l'opération |

**Boundary pass first** coupe une passe le long du bord du balayage à passes parallèles avant ses lignes, à l'avance **Boundary feed** (limite). Chaque ligne commence alors dans de la matière que cette passe a déjà coupée, et ne prend donc que sa prise de passe latérale. La passe suit le rectangle qui entoure les lignes du balayage. Elle a les restrictions suivantes :

- Elle fonctionne uniquement avec le motif à passes parallèles. Tous les autres motifs sont refusés tant que la case est cochée.
- Elle nécessite un outil à bout sphérique. Une fraise en bout plate ou une fraise torique est refusée tant que la case est cochée.
- Le rectangle doit être le bord de la zone que les lignes coupent. Une zone arrondie ou en forme de L, ou une direction inclinée par rapport aux côtés de la zone, est refusée : la passe laisserait une partie du bord non coupée. Le message nomme le point qui reste hors de portée de la passe.
- Les points de départ et de sortie sont refusés tant que la case est cochée.
- Les réglages de limite, les faces sélectionnées et les éléments **Do not touch** limitent la passe comme tout autre déplacement. La passe ne suit pas le bord qu'ils forment. S'ils coupent dans le balayage, l'opération est refusée tant que la case est cochée : assouplissez-les ou décochez la case.

Décochez la case pour générer l'opération sans la passe.

**Chord tolerance** borne l'erreur lorsque les lignes et les arcs ajustés suivent le modèle. Ce réglage est distinct de **Cusp height**, qui détermine l'espacement des passes. La ligne est masquée pour Pencil, Corner et Geodesic, qui n'utilisent pas ce réglage.

Pour les motifs qui ajoutent des anneaux de paroi après les passes peu inclinées, **Passes > Steep flanks** est réglé par défaut sur **Waterlines**. Sélectionnez **Leave uncut** (`waterlines: false`) pour omettre les anneaux sur les flancs inclinés à plus de 45°. L'opération avertit que les flancs raides restent non usinés. Vérifiez le brut restant avant l'opération suivante. La génération refuse l'opération s'il n'y a aucune coupe peu inclinée. Waterline, Blend et Morph exigent les anneaux.

**Fill openings** est sur **Off** par défaut : la trajectoire suit le modèle, trous compris. Donnez-lui une largeur : les trous fermés et les poches dans lesquels un disque de cette largeur ne peut pas entrer sont alors recouverts d'un couvercle au niveau de leur bord, de sorte que les passes les survolent et que leurs parois restent non usinées. Le couvercle suit la surface environnante à travers l'ouverture, de sorte que les passes restent régulières au-dessus. Lorsque le bord est trop haut, trop large ou a trop peu de points pour cet ajustement, l'ouverture conserve un couvercle plat, et la remarque de trajectoire indique combien d'ouvertures sont dans ce cas. La vérification des entailles utilise toujours le modèle réel. Geodesic, Pencil et Corner ne peuvent pas boucher les ouvertures et sont refusés avec un message qui les nomme ; effacez **Fill openings** ou choisissez un autre motif.

Lorsque **Ramp ring entries** est activé, une rampe d'anneau impossible à réaliser fait refuser l'opération ; elle n'est pas remplacée par une plongée droite, car rien ne prouve que la plongée évite le brut restant. Le message de refus indique la hauteur de la rampe refusée ("ramp entry at z ... refused" (entrée en rampe à z ... refusée)). Utilisez une approche dont le dégagement est prouvé ou une autre stratégie de finition.

**Gap link** (`gap_link`) détermine comment la finition 3D Finish franchit un intervalle entre des parcours sur la surface. **Jump**, la valeur par défaut, conserve le saut avec retrait. **Straight** tente un lien en avance à la hauteur des pointes aux extrémités des parcours et vérifie la bille balayée par rapport au modèle. Lorsque cette ligne couperait le modèle, CamCraft conserve le lien Jump. Straight ne garantit donc pas une avance continue à travers chaque intervalle. Ce choix s'applique aux parcours en balayage ; les anneaux géodésiques conservent leurs sauts. Les anciens projets conservent Jump.

Lorsque **Hop below clearance (Retract Z)** est activé, un lien entre deux anneaux au même niveau se déplace à la hauteur de retrait. CamCraft vérifie ce lien par rapport au modèle avec la bille balayée. Si le lien devait toucher le modèle, il se déplace à la hauteur de dégagement à la place. Seule la hauteur de ce lien change. Un lien qui évite le modèle conserve la hauteur de retrait. La descente vers l'anneau suivant est vérifiée à partir de la hauteur utilisée par le lien.

Avec une fraise à bout hémisphérique, il n'y a pas de profondeur de passe : les niveaux descendent de 2 x sqrt(rayon de l'outil x Cusp height), de sorte que la crête sous la bille est d'environ la valeur de Cusp height (un peu plus avec une valeur de Cusp height grossière).

**Fraise en bout plate ou fraise torique (Waterline uniquement).** Choisissez le motif Waterline et indiquez une valeur de **Stepdown**. Chaque niveau de Top à Bottom est coupé en boucles entières autour de la pièce avec des déplacements en ligne droite, calculés avec la forme propre de la fraise, de sorte que les zones peu inclinées entre les niveaux gardent des marques en escalier. Les déplacements rapides de l'outil ne descendent pas à moins de 1 mm au-dessus du sommet du modèle et du brut, et l'outil descend et remonte en avance à partir de là. Les niveaux sont calculés sur le maillage importé et vérifiés par rapport à lui, comme ceux de la fraise à bille : un maillage STEP par défaut peut se situer jusqu'à 0.005 mm à l'intérieur de la surface réelle, si bien qu'une trajectoire qui évite le maillage peut pénétrer d'autant dans le modèle CAO. Verify recherche les entailles dans ces coupes avec la fraise réelle et mesure le brut qu'elles laissent. Les marques en escalier entre les niveaux apparaissent sous forme de remarque de crête et ne bloquent pas le post-traitement ; une opération Waterline sans défaut peut donc être post-traitée. Le brut restant dans un coin plus serré que la fraise est signalé ("... mm left near move <n> where the flat or bull-nose cannot form the model") et bloque le post-traitement : utilisez un outil dont le rayon s'ajuste au coin. Tous les autres motifs refusent ces outils avec un message qui les nomme. Le bouchage des ouvertures, les entrées en rampe, les liens droits entre intervalles, une tolérance de corde indiquée, les réglages de zone, les faces sélectionnées, les éléments 'Do not touch' et les sélections de départ ou de sortie sont eux aussi refusés pour ces outils, avec un message qui les nomme.

![Passes parallèles de finition 3D de CamCraft s'écoulant régulièrement sur un dôme sphérique avec une fraise à bout hémisphérique](../../../images/guide/op-3d-finish-parallel.png)

Les motifs, dans l'ordre de la liste Pattern :

- **Waterline** : anneaux de niveau sur les parois uniquement.
- **Parallel**, **Parallel - multi**, **Scallop** : d'abord des lignes sur les zones plates (selon un axe, les deux axes ou les diagonales), puis les anneaux traitent les parois. **Ramp** correspond à Parallel (passes parallèles) avec les entrées en rampe toujours activées.
- **Radial**, **Spiral**, **Morphed spiral** : des cordes passant par le centre, une courbe unique en spirale vers l'intérieur, ou cette même courbe espacée selon la pente située sous elle.
- **Contour**, **Project** : boucles concentriques du contour du modèle, ou ce contour projeté sur la surface.
- **Steep and shallow** : les anneaux restent à l'écart des zones peu inclinées, et les parois ont leur propre espacement (prise de passe latérale des zones raides, Steep stepover).
- **Blend** : les lignes conservent les zones plates et les anneaux tous les parcours sur les zones inclinées à plus de 30 degrés, de sorte que la bande jusqu'à 45 degrés est coupée par les deux et que l'escalier de la frontière est rasé.
- **Flat** : les fonds uniquement.
- **Pencil**, **Corner** : le long de chaque angle concave, en nettoyant ce qu'une bille de référence plus grosse (Pencil) ou la bille propre à l'opération (Corner) y laisse.
- **Geodesic** : des anneaux qui progressent le long de la surface à partir du bord ouvert du modèle. Un solide fermé n'a pas de bord ouvert et est refusé.
- **Morph** : les anneaux waterline, plus un guide à mi-chemin entre chaque paire de niveaux.
- **Flow** : des lignes qui suivent le fil propre de la surface ; sur les zones sans fil, elles deviennent le balayage droit.

**Refus fréquents :** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (la finition exige une fraise à bout hémisphérique, et l'outil nommé est d'un autre type) ; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (l'outil est une fraise en bout plate, alors que le motif à passes parallèles coupe avec une fraise à bout hémisphérique : choisissez le motif Waterline et indiquez sa profondeur de passe, ou utilisez une fraise à bout hémisphérique) ; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (avec une fraise en bout plate, Waterline descend d'une valeur indiquée : réglez la profondeur de passe) ; "3D finish tolerance ... mm reaches the scallop ceiling" (la tolérance de finition atteint le plafond de crête) ; "no surface reaches within one ball radius of the requested depths" (aucune surface n'arrive à moins d'un rayon de bille des profondeurs demandées) ; "... needs ... levels (cap ...): refine the spacing or the tolerance" (le nombre de niveaux nécessaire a un plafond : ajustez l'espacement ou la tolérance) ; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (le balayage demande trop de lignes pour cette prise de passe latérale : augmentez la prise de passe latérale ou la tolérance) ; "geodesic needs an open boundary to march from - this model is a closed shell" (le motif géodésique a besoin d'une limite ouverte d'où partir, or ce modèle est une coque fermée) ; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (la finition des zones plates n'a trouvé, dans les profondeurs programmées, aucun fond plat à une tolérance près) ; "pencil reference diameter ... does not exceed the op's ball" (le diamètre de référence Pencil ne dépasse pas la bille de l'opération).

3D Finish (finition) accepte un point de départ et un point de sortie. Ils déterminent le coin du balayage Parallel (passes parallèles) où la coupe commence et celui où sa dernière passe se termine. Une sélection que le balayage ne peut pas respecter est refusée avec un message qui la nomme. Une passe de finition qui se termine sur une paroi peut se rétracter : la vérification n'interprète plus ce retrait comme une avance rapide dans la pièce.

<a id="deburr"></a>

## Ébavurage

<!-- catalog:examples:start -->
**Exemples de cas**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vue d'une trajectoire d'outil qui suit les arêtes exposées d'un modèle 3D.](../../../operation-paths.svg#Deburr)

**Usage :** casser les arêtes exposées du modèle avec une fraise conique : le bord d'un modèle ouvert, ou un pli convexe à la rencontre de deux faces. Le cône repose sur la cassure d'arête. Préférez cette opération à 2D Chamfer pour une légère cassure sur les arêtes propres du modèle, à n'importe quelle hauteur ; choisissez 2D Chamfer pour un chanfrein de largeur et d'angle indiqués sur des arêtes sélectionnées.

**Sélections :** les chaînes d'arêtes sélectionnent uniquement les arêtes exposées de ces chaînes. Avec un modèle entier, ou des sélections ne contenant aucune chaîne d'arêtes, l'opération d'ébavurage trouve automatiquement les arêtes. Les sélections de faces désignent le modèle ; elles ne limitent pas le parcours à cette face. Les réglages de limite sont refusés : il n'y a aucune zone à délimiter. Le dimensionnement et le nombre de passes se règlent dans Geometry ; il n'y a pas d'onglet séparé Passes ni Lead in / Lead out (approche du contour / sortie du contour).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Mode de cassure | Constant width (ou Constant depth) |
| Géométrie | Largeur de cassure | 0.5 ; affiché en mode Constant width |
| Géométrie | Profondeur de cassure | 0.25 ; affiché en mode Constant depth |
| Géométrie | Profil de cassure | Chamfer, chanfrein (Round, arrondi, est refusé avec la fraise conique actuelle) |
| Géométrie | Nombre de passes | 1 (1 à 100) |
| Géométrie | Angle d'arête minimal | 40 degrés pour une nouvelle opération |
| Géométrie | Ignorer les trous ronds | désactivé ; diamètres de trou minimal et maximal facultatifs |
| Géométrie | Arêtes inaccessibles | Ignorer avec une note (ou Refuser) |
| Hauteurs | Z supérieur de la fenêtre / Z inférieur de la fenêtre | haut du modèle / bas du modèle |
| Avances | Avance / Avance de plongée | 1200 / 300 |

Dans **Geometry**, **Constant width** maintient la **largeur de corde** du chanfrein en travers de l'arête. **Constant depth** maintient la profondeur perpendiculaire entre l'arête d'origine et la face du chanfrein. Aucun des deux n'est un décalage Z direct de la pointe de l'outil : CamCraft détermine les contacts du cône avec les deux faces adjacentes. Un bord ouvert utilise une seconde face virtuelle orthogonale. Une face sans contact valide avec le cône est refusée, au lieu de recevoir une coupe approximative.

Par exemple, une corde de 0.5 mm sur une arête à 90 degrés correspond à une profondeur de cassure perpendiculaire de 0.25 mm. Réglez **Number of passes** sur 2 pour atteindre cette cassure en deux étapes de même taille, de la plus petite à la taille complète. Chaque passe se rétracte au dégagement avant de rentrer à nouveau. **Constant width** ignore les dièdres plus aigus que 30 degrés ; **Constant depth** ignore les dièdres plus ouverts que 150 degrés. Les notes de la trajectoire signalent ces arêtes ignorées.

Les plans **Window Top Z / Window Bottom Z** limitent la pointe de l'outil, et non l'arête elle-même. Une arête qui sort de la fenêtre est tronquée aux limites de celle-ci, en suivant sa propre ligne. Chaque passe doit tenir dans la fenêtre : "a pass leaves the tip window" (une passe sort de la fenêtre de la pointe) signifie qu'il faut élargir la fenêtre ou utiliser moins de passes. **Round** reste indisponible avec une fraise conique à pointe vive : "a Round break profile needs a ball-tipped cutter" (un profil de cassure arrondi exige une fraise à bout sphérique) ; choisissez **Chamfer**.

**Changement de format de fichier incompatible :** la version 76 du format de projet enregistre le nouveau dimensionnement de la cassure. Le chargement d'un ébavurage de version 75 ou antérieure multiplie son ancienne largeur par sqrt(2), ce qui convertit l'ancien recul en largeur de corde sur une arête à 90 degrés, et sélectionne une passe Chamfer (chanfrein) en mode Constant width. Par exemple, une ancienne largeur de 0.5 mm devient environ 0.7071 mm. Les versions antérieures du logiciel ne peuvent pas lire le format de projet plus récent ; conservez au besoin une ancienne copie et régénérez l'ébavurage pour vérifier ses contacts réels avec les faces avant de lancer le post-traitement.

Dans Geometry, **Exclude the picked edges** ajoute les chaînes d'arêtes sélectionnées à la liste des exclusions. Les arêtes exclues restent vives, y compris lorsqu'elles sont aussi sélectionnées pour la coupe. Une chaîne exclue manquante est refusée, et le message la nomme.

L'angle d'arête minimal retire de l'ensemble automatique des arêtes les plis convexes peu marqués. Le filtre de trous laisse de côté les bords des trous ronds reconnus dont le diamètre est dans la plage indiquée. Ces deux filtres ne retirent pas une arête sélectionnée explicitement. Chaque groupe ignoré donne une note de trajectoire d'outil. Les anciens fichiers sans angle minimal conservent zéro degré : leur ensemble automatique d'arêtes reste donc inchangé. Une sélection de chaînes d'arêtes enregistrée ne coupe désormais que ces arêtes et doit être régénérée une fois.

**Unreachable edges** détermine le traitement des arêtes trop raides pour la portée du cône. **Skip with note** les laisse et indique le nombre d'arêtes ignorées. **Refuse** arrête la génération, indique leur nombre et ne laisse aucune trajectoire d'outil. Les arêtes hors de la fenêtre de hauteur ne sont pas comptées. Lisez les notes avant de lancer le post-traitement.

**Refus courants :** "Deburr rides its cone over the edge - it needs a chamfer mill" (l'ébavurage fait passer son cône sur l'arête : il faut une fraise conique) ; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (la portée de la cassure sur le flanc du cône dépasse ce qu'offre la goujure de l'outil) ; "deburr found no exposed edge inside the programmed window" (l'ébavurage n'a trouvé aucune arête exposée dans la fenêtre programmée) ; "deburr clearance plane below the window top - the plunge would start inside the cut" (le plan de dégagement de l'ébavurage est sous le haut de la fenêtre : la plongée commencerait dans la coupe).

L'ébavurage accepte un point de départ et un point de sortie. La chaîne la plus proche du point de départ est coupée en premier, à partir de son extrémité la plus proche. La chaîne la plus proche du point de sortie est coupée en dernier. Une sélection impossible est refusée, et le message la nomme. C'est aussi le cas d'un point de départ et d'un point de sortie placés sur une même chaîne alors qu'il reste d'autres chaînes.

## Sur un modèle à fidélité réduite

Un modèle STEP importé plus grossièrement que ce que promet l'importateur est marqué comme étant à fidélité réduite. La poche 3D et la finition 3D sont tout de même vérifiées par rapport à lui, avec des tolérances resserrées d'autant qu'il est plus grossier : plus strictes, jamais plus lâches. Quand l'excès consomme une tolérance entière (pour la finition 3D, sa propre hauteur de crête), le post-processeur refuse l'opération : "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (le modèle a été importé trop grossièrement pour être vérifié ; réimportez-le avec un budget de facettes STEP plus grand). Les contrôles de l'ébavurage ne lisent pas encore cet excès : l'ébavurage est donc refusé sur tout modèle à fidélité réduite : "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (ce type d'opération ne peut pas être vérifié par rapport à ce modèle ; réimportez-le avec un budget de facettes STEP plus grand).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
