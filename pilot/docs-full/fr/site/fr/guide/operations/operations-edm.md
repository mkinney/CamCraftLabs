+++
title = "Électro-érosion à fil et par enfonçage"
description = "Les opérations Wire Contour, Sinker Burn et Sinker Side Burn : la machine d'électro-érosion et les conditions qu'elles exigent, leurs réglages et valeurs par défaut, et les refus que vous risquez le plus de rencontrer."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence pour les types d'électro-érosion du ruban des [opérations](@/guide/operations/_index.md) : **Wire Contour**, l'unique type du groupe **Wire EDM**, ainsi que **Sinker Burn** et **Sinker Side Burn** (intitulé **Side Burn**), les deux types du groupe **Sinker EDM**. Pour les onglets eux-mêmes et ce que sélectionne un clic, voir cette page ; pour la signification d'un refus en général, voir [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces) ; les avances sont en mm/min. Les types à fil viennent en premier ; les types par enfonçage suivent à partir de [Sinker EDM](#sinker-edm).

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Électro-érosion à fil : la machine, le fil et le post-processeur

**Une machine d'électro-érosion à fil.** Wire Contour exige un réglage dont le fichier machine déclare le type `wire_edm`. La bibliothèque comprend la **Sodick ALC400G** ; sa course et sa limite de conicité sont indiquées. Elle fournit aussi un jeu de départ à titre d'exemple : trois conditions, des hauteurs de guides et l'enfilage automatique du fil (voir **Conditions** ci-dessous). Les exemples permettent de générer et de post-traiter une première opération Wire Contour. Ce ne sont pas des valeurs Sodick : remplacez-les avant de couper. Pour une autre machine, fournissez un fichier avec ses propres données (les clés se trouvent dans [Types de machines](@/guide/check-and-post/machines.md)). Le groupe **Wire EDM** du ruban ne s'affiche que lorsqu'une telle machine est montée. Sur toute autre machine, l'opération est refusée ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (une opération Wire Contour est un travail d'électro-érosion à fil ; la machine du réglage est d'un autre type : montez d'abord une machine d'électro-érosion à fil)), et une machine d'électro-érosion à fil n'accepte à son tour aucun autre type ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (une machine d'électro-érosion à fil ne coupe que des opérations d'électro-érosion à fil)).

**Aucun outil de la bibliothèque d'outils.** Le fil n'est pas un outil de la bibliothèque d'outils : son diamètre et la distance d'étincelage viennent de la **condition** d'électro-érosion de la machine, seule source pour les deux. Une opération qui désigne un outil est refusée ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (une opération Wire Contour ne monte aucun outil de la bibliothèque d'outils : le fil relève de la condition d'électro-érosion de la machine ; laissez l'outil vide)).

**Conditions.** Le fichier machine énumère ses conditions sous `edm.conditions`, chacune avec un `id` et, pour une coupe au fil, un `gap` (par côté) et un `wire_diameter`, tirés du manuel de votre machine. CamCraft ne lit que ces deux nombres ; la puissance et le rinçage restent du ressort de la commande, qui les choisit d'après l'id de la condition.

Le fichier **Sodick ALC400G** fournit trois exemples de conditions pour un fil de 0.25 mm : `C110` (ébauche, distance d'étincelage 0.04 mm), `C120` (passe de reprise, distance d'étincelage 0.02 mm) et `C130` (finition, distance d'étincelage 0.01 mm). Chacune porte la note "EXAMPLE - not a Sodick figure" (exemple, pas une valeur Sodick). Le fichier indique aussi des exemples de hauteurs de guides (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) et `edm.awt: true`, de sorte que le post-processeur Sodick écrit T91 / T90. Pour remplacer les exemples :

1. Copiez `sodick-alc400g.mch` et donnez à la copie votre propre nom de modèle.
2. Dans `edm.conditions`, écrivez une ligne pour chaque condition de la table de votre commande : son numéro C comme `id`, sa distance d'étincelage par côté comme `gap` et son fil comme `wire_diameter`.
3. Supprimez les lignes d'exemple que votre table ne contient pas.
4. Réglez `edm.lower_guide_z` et `edm.upper_guide_z` sur les hauteurs de vos guides. Réglez `edm.awt` sur `false` si votre machine n'a pas d'enfilage automatique.
5. Montez la copie sur le réglage. Une opération qui désigne un id d'exemple supprimé est refusée, et le message nomme cet id.

**Post-traitement et contrôles.** Les post-processeurs intégrés **Generic ISO Wire EDM** et **Sodick Wire EDM (Mark 21)** sont destinés aux machines à fil. Un post-processeur `.cps` utilisateur peut déclarer `wireEdm = true` ; son manifeste et la prise en charge de la machine sont vérifiés avant le post-traitement. Voir [Post-traitement](@/guide/check-and-post/posting.md). Les codes et les conditions d'électro-érosion de la machine doivent venir du manuel de la commande réelle. Le programme vérifie la saignée du fil, le profil, le point d'enfilage, le plan de libération et les limites indiquées pour la machine. La simulation (Simulate) n'enlève pas de brut pour le travail au fil : les contrôles du fil en jugent.

Le post-processeur Sodick ne prend en charge que les coupes verticales à 2 axes. Il refuse, en nommant l'opération, la conicité, les profils à 4 axes, les déplacements par mot d'angle non pris en charge et les corrections G41/G42 par registre H côté commande. CamCraft vérifie la trajectoire du centre du fil qu'il a générée, et non un décalage choisi séparément sur la commande. Les décalages de passes de reprise sur la même trajectoire ne sont pas pris en charge. Quand la machine à fil indique dans l'éditeur de machine son **Tank** (immergé ou non immergé) et son **Flushing** (fort ou faible), le post-processeur Sodick écrit T94 / T89 et T84 / T85 après chaque enfilage, avant le mot de condition ; s'ils ne sont pas indiqués, ils ne sont pas programmés et se règlent sur la commande. Les mots de remplissage du bac, de vidange, de pompe de rinçage et d'entraînement du fil ne sont jamais écrits. La sortie Sodick n'a toujours pas été vérifiée sur une commande réelle.

<a id="wire-contour"></a>

## Contournage au fil

<!-- catalog:examples:start -->
**Exemples de cas**

Pas encore de cas dans le catalogue.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vue de dessus de la course du fil depuis un avant-trou autour d'un profil de matrice.](../../../operation-paths.svg#WireContour)

**Pour :** couper un profil à travers la pièce à usiner avec un fil vertical ou incliné. Une **matrice** conserve l'ouverture (le fil passe à l'intérieur du profil et la débouchure tombe) ; un **poinçon** conserve la pièce (le fil passe à l'extérieur). La coupe commence à un avant-trou, rejoint la trajectoire en ligne droite, fait une fois le tour du profil dans le sens antihoraire et ressort par le même chemin qu'à l'aller.

**Sélections :** l'unique profil fermé à couper, dans l'onglet Geometry. Sans sélection, l'opération coupe la silhouette débouchante du modèle, qui doit alors être un seul contour. Une coupe ouverte pour tronçonner utilise un seul tracé ouvert qui atteint le bord du brut aux deux extrémités, et le côté **Left** ou **Right**. **Run-out clearance** indique de combien le point d'enfilage et la sortie de course dépassent le brut.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Côté | Die (matrice) - le fil passe à l'intérieur du profil ; ou Punch (poinçon) - le fil passe à l'extérieur du profil |
| Géométrie | Avant-trou indiqué | désactivé |
| Géométrie | Avant-trou X / Avant-trou Y | 0 / 0 à la première activation de la case |
| Géométrie | Angles intérieurs vifs au rayon du fil | désactivé par défaut |
| Géométrie | Angle de conicité | 0 degrés (vertical) |
| Géométrie | 4 axes (profils supérieur et inférieur) | désactivé |
| Hauteurs | Haut de la pièce à usiner | haut du modèle |
| Hauteurs | Bas de la pièce à usiner | bas du modèle |
| Passes | Condition | (aucune choisie) |

Il n'y a ni onglet d'approche du contour / sortie du contour ni onglet d'avances : l'approche du contour est la ligne droite partant de l'avant-trou, et le générateur de la commande fixe la vitesse de coupe d'après la condition.

**Saignée.** La trajectoire est celle du centre du fil : elle se tient à une distance égale au rayon du fil + la distance d'étincelage du profil, du côté que vous indiquez. Le côté n'est jamais deviné d'après la géométrie. Les notes de la trajectoire générée donnent le côté, le décalage et ses deux termes, la largeur de la saignée (deux fois le décalage) et l'avant-trou.

**Compensation du rayon de l'outil.** Wire Contour possède un mode de compensation du rayon de l'outil : ordinateur, commande ou usure. Avec la compensation par ordinateur, le post-processeur écrit la trajectoire du centre du fil. Avec la compensation par la commande, un post-processeur qui la prend en charge (le post-processeur Sodick LN2W) écrit le contour de la pièce et laisse la commande appliquer le décalage du fil sous G41 / G42. Les règles du fil continuent de juger la trajectoire du centre du fil dans chaque mode. Un post-processeur qui ne peut pas écrire le décalage côté commande le refuse en le nommant.

**Portée des guides.** Une pièce dont l'origine est au bas de la pièce est post-traitée lorsque le guide inférieur est à Z0. La vérification de la portée des guides n'interprète pas une erreur d'arrondi en virgule flottante comme un écart, et ses messages n'affichent jamais "-0.000".

**Avant-trou.** Saisissez ses coordonnées X et Y ; il ne se sélectionne pas dans la vue graphique. Pour une matrice, c'est un trou dans la chute, à l'intérieur du profil ; pour un poinçon, c'est un trou ou le bord du brut à l'extérieur du profil. Dans les deux cas, il doit être éloigné du profil d'une distance supérieure au décalage de saignée.

**Hauteurs.** Une seule passe à travers la pièce à usiner. Le profil est lu sur le dessus, et la trajectoire est programmée sur le plan inférieur ; le bas doit se trouver sous le dessus.

**Condition.** La liste Condition propose les conditions que déclare la machine montée. Une condition que la machine ne déclare plus reste affichée sous la forme "... (not stated by the machine)" (non déclarée par la machine) jusqu'à ce que vous en choisissiez une autre.

**Passes et libération.** **Add skim** ajoute une passe après la coupe d'ébauche. Choisissez pour chaque passe de finition sa condition, son indicateur d'inversion et son ordre dans la liste. Utilisez les boutons de déplacement et de suppression pour modifier cet ordre. Les passes de finition ne peuvent pas être combinées avec la conicité, le 4 axes, les pattes ou l'évidement total. **Freed piece captured** déclare qu'un dispositif de récupération, un aimant ou un maintien de la machine retient la pièce libérée. Sinon, **Hold with tabs** exige un nombre, une largeur et des positions sur le profil explicites, ainsi que **Tab cut-off condition**. **Burn out the pocket (no core)** enlève l'intérieur par des anneaux de décalage ; **Wall clearance** doit être au moins égal au décalage de saignée. Un plan de libération incomplet est refusé.

**Closing overlap** (profils fermés) prolonge la coupe au-delà de son point de raccord sur la longueur indiquée, avant la sortie du contour, afin qu'aucune marque témoin ne reste au départ. Une passe de finition reprend le même recouvrement. Il est refusé avec des pattes, sur un tracé ouvert et avec une longueur négative. Pour un tracé ouvert, le côté **Centre** coupe une fente le long de la ligne du tracé : la saignée brûle les deux côtés et aucun côté n'est conservé. Les passes de finition fonctionnent aussi sur les tracés ouverts. Chaque passe de finition entre de nouveau depuis le vide à l'extrémité de départ du tracé. Une passe de finition inversée sur un tracé ouvert est refusée par un message qui la nomme.

**Conicité.** Une valeur positive de **Taper angle** élargit le profil vers le bas à partir du plan supérieur ; une valeur négative le rétrécit. La machine doit déclarer une conicité maximale. Le réglage d'une conicité non nulle est refusé lors de l'application (Apply) si `edm.max_taper_deg` est absent, si l'angle le dépasse ou si une machine U/V n'a pas de plans de guidage. Les machines U/V utilisent la géométrie de leurs guides. Les commandes à mot d'angle exigent en revanche un sens de l'angle positif et une règle d'angle explicites dans `edm.taper_angle`, ainsi que les codes de conicité. CamCraft modélise les règles d'angle `mitre` et `cone`. Une approche du contour en cône qui rencontre un angle est refusée ; déplacez l'avant-trou. Une commande à mot d'angle ne peut pas couper des profils supérieur et inférieur différents.

**Profils 4 axes.** Sélectionnez un profil supérieur sur le plan supérieur et un profil inférieur sur le plan inférieur. Choisissez l'appariement par longueur d'arc ou **By sync points**, et réglez **Twist tolerance**. Les paires de synchronisation peuvent être saisies ou collectées avec **Pick sync points in the viewport** : cliquez sur un sommet du profil supérieur, puis sur un sommet du profil inférieur. **Apply** enregistre les paires. Un éventail peut maintenir une extrémité immobile pendant que l'autre parcourt une portion. Un ordre de paires croisé, des génératrices identiques et un tour complet ambigu à une extrémité sont refusés. Les tracés ouverts séparés ne sont pas raccordés en un profil ; sélectionnez une face ou une chaîne d'arêtes fermée.

Là où les deux profils vrillent l'un par rapport à l'autre, un fil droit ne peut pas reposer dans la surface qui les relie : il s'en écarte au maximum de la tolérance de vrillage. **Stand off** indique où. **Only where the surface twists** (réglage par défaut) coupe chaque tronçon rectiligne à la cote et n'écarte le fil qu'au niveau du vrillage. **The same all round** écarte chaque tronçon autant que le plus défavorable l'exige. Un vrillage qui demande plus que la tolérance est refusé à l'endroit où il se trouve.

**Verify tolerance.** La vérification avant le post-traitement lit les facettes du modèle. Les facettes d'un modèle lissé dépassent de sa surface réelle jusqu'à la tolérance de corde avec laquelle le modèle a été facettisé, si bien qu'une coupe 4 axes correcte peut être lue comme une surcoupe de quelques microns. Indiquez cette tolérance dans le champ **Verify tolerance** de la coupe : la vérification laisse alors la saignée pénétrer dans les facettes de cette valeur et pas davantage, et le rapport indique la pénétration la plus profonde qu'elle a admise. 0 (valeur par défaut) vérifie les facettes telles quelles. Une surcoupe est toujours refusée avec la valeur la plus profonde, à toute hauteur, afin que vous puissiez voir si la tolérance du modèle l'explique. La valeur doit être inférieure au décalage de saignée et ne pas dépasser 0.25 mm.

Une coupe avec un **Taper angle** est jugée selon la tolérance de corde que l'importateur garantit lui-même, 0.005 mm. Un modèle importé avec une fidélité réduite n'élargit jamais cette tolérance : un modèle grossier rend la vérification plus stricte, et non plus lâche. Un modèle dont CamCraft ne connaît pas la précision (un projet enregistré avant que CamCraft n'enregistre la fidélité du maillage) est refusé avec un message qui nomme le modèle ; importez-le de nouveau pour donner à la vérification une précision connue.

**Angles intérieurs.** Dans **Geometry**, **Sharp inside corners at the wire radius** est désactivé par défaut : un angle, une rainure ou un col hors de portée de la saignée est refusé. Activez-le seulement si le rayon d'angle propre au fil est acceptable. La trajectoire conserve le rayon du fil + la distance d'étincelage dans un angle intérieur vif, et ses notes indiquent le plus grand reste non coupé et son emplacement. Par exemple, un fil de 0.25 mm avec une distance d'étincelage de 0.02 mm laisse un rayon d'angle de 0.145 mm. Cette latitude admet les angles vifs de 60 degrés ou plus ; elle n'admet pas n'importe quelle rainure étroite ni les angles aigus. Un refus indiquant "even with sharp inside corners stated" (même avec les angles intérieurs vifs déclarés) signifie que le reste dépasse ce rayon du fil + distance d'étincelage. Ouvrez l'angle à au moins 60 degrés, arrondissez-le dans le modèle ou choisissez une condition à fil plus fin.

La note nomme aussi les encoches étroites : une encoche peu profonde ou une rainure plus étroite que deux fois la somme (rayon du fil + distance d'étincelage) reste non coupée, et la note le signale avec cette largeur. Avec des passes de finition, la note donne ce que laisse la dernière passe, car aucune passe ne se tient plus près du profil que la dernière ; elle se termine par "(after the last pass, skim N)" (après la dernière passe, passe de finition N) et remplace la note de la passe d'ébauche.

<a id="agie-wire-edm-agievision"></a>

## Électro-érosion à fil Agie (AgieVision)

Montez la machine **AGIECUT Classic 2S (template)** et configurez-la pour la machine installée. Dans les réglages **EDM** de la machine, ajoutez la condition d'ébauche `AGIE_QN2` pour l'acier à outils pour travail à froid (matériau 0001) et le fil Berco Cut de 0.25 mm. Réglez la distance d'étincelage de l'aperçu à 0.005 mm. Utilisez un brut rectangulaire dans l'étendue XY de 350 × 250 mm, avec la première origine pièce, non pivotée, sur le dessus du brut. La distance d'étincelage de l'aperçu positionne le fil dans CamCraft. La commande utilise sa propre technologie pour appliquer un décalage au contour nominal.

Générez un **Wire Contour** vertical et sélectionnez **Électro-érosion à fil Agie (AgieVision)** dans **Post**. Choisissez **One program** et un nouveau répertoire de tâche d'usinage. Réglez **Separation cut length (mm)** à 1.0 pour les coupes fermées et à 0 pour une coupe de séparation ouverte. La tâche d'usinage s'ouvre avec zéro étape d'érosion. Conservez ensemble ses fichiers ISO, SBR et SBL. Contrôlez la qualité effective et affectez la technologie TECCUT correspondante sur la commande. Vérifiez l'origine de référence réelle, la course et les décalages dans FORMALCHECK et GRAFICHECK avant de couper. Sur les coupes fermées, vérifiez la séparation et le soutien de chaque pièce libérée.

### Épaisseur du brut et décalages QN2

Pour un poinçon modélisé, QN2 accepte les épaisseurs de brut mesurées ci-dessous. La matrice, la coupe de séparation rectiligne, le groupe de deux poinçons et le poinçon à arcs DXF exigent chacun un brut de 20 mm. Les cotes du tableau sont en millimètres.

| Épaisseur du brut | Ébauche | Reprise 1 | Reprise 2 | Reprise 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft utilise le décalage d'ébauche mesuré pour l'épaisseur choisie afin de vérifier les angles. La marge de face plane inclut le rayon du fil et est arrondie au supérieur à 0.4 mm pour ces épaisseurs. Les angles extérieurs vifs peuvent exiger plus de place. Le post-processeur refuse les épaisseurs qui ne figurent pas dans le tableau.

### Poinçon modélisé avec angles intérieurs

Utilisez un seul solide fermé et vertical, à extrémités planes situées dans les plans du brut. Sélectionnez le poinçon complet et réglez **Side** sur **Punch**. Confirmez **Freed piece captured**. Placez le trou d'enfilage de 2 mm en entier dans la chute, à l'intérieur du brut. L'approche du contour perpendiculaire exige au moins 3 mm à partir du trou et au moins 3 mm de face plane de chaque côté de l'entrée.

Une encoche rentrante peut être acceptée si le décalage d'ébauche atteint chaque coin nominal à 0.002 mm près. CamCraft vérifie aussi que chaque segment peut s'ajuster à ses raccords de coin et que le fil, sur tout son balayage, ne touche pas les faces non adjacentes. Il refuse une encoche trop étroite ou un poinçon sans amorce dégagée depuis une face extérieure.

### Ouverture débouchante convexe

Dans **Geometry**, sélectionnez tout le bord supérieur d'une ouverture débouchante convexe dans une plaque verticale de 20 mm et réglez **Side** sur **Die**. Confirmez **Freed piece captured** lorsque le réglage retient la débouchure. CamCraft compare le bord sélectionné à l'ouverture sur toute la hauteur et refuse un fond borgne, un bord incomplet ou le bord extérieur de la plaque.

Placez le trou d'enfilage de 2 mm entièrement à l'intérieur de l'ouverture. L'amorce doit atteindre une paroi plane depuis l'intérieur de l'ouverture sans toucher les autres parois. CamCraft vérifie la plaque conservée et la portée dans les coins avec le décalage d'ébauche de 0.245 mm. Un coin d'équerre échoue au contrôle de portée. La tâche d'usinage indique le côté matrice, de sorte que la commande applique le décalage vers l'intérieur de l'ouverture.

### Coupe de séparation rectiligne ouverte

Dans **Geometry**, sélectionnez une arête rectiligne, parallèle à X ou à Y, du solide conservé sur toute la hauteur, qui va jusqu'aux faces opposées du brut de 20 mm. Choisissez **Left** ou **Right** pour placer la saignée du côté de la chute et décochez **Start hole stated**. Réglez **Run-out clearance** à 3.6 mm au maximum.

Dans **Passes**, confirmez **Both pieces clamped through all passes** et **Stock centered in installed XY travel**. Le post-processeur prolonge la coupe de 4 mm en passe à vide à chaque extrémité et place des points d'entrée et de sortie distincts, décalés de 3 mm vers le côté de la chute. Il vérifie les coins du brut et la course avec le décalage d'ébauche et le rayon du fil. Le réglage enregistre le côté choisi et deux points d'extrémité en passe à vide, avec une séparation nulle.

### Deux poinçons dans une même tâche d'usinage

Utilisez deux opérations **Wire Contour** sur le même brut de 20 mm et le même réglage. Sélectionnez un poinçon complet différent pour chaque opération. Utilisez le même fil et la même condition QN2. Indiquez le trou d'enfilage et confirmez la retenue de la pièce pour chaque poinçon. Les zones de coupe doivent être séparées par un intervalle net suivant X ou Y. Chaque zone comprend le poinçon, son trou et son amorce, le coin d'ébauche le plus éloigné et le rayon du fil. CamCraft refuse toute la tâche d'usinage si les zones ne peuvent être séparées suivant aucun des deux axes.

Utilisez un nom de tâche d'usinage de sept lettres majuscules ou chiffres au maximum, commençant par une lettre. La tâche d'usinage comporte deux objets ISO, un SBR et un SBL. Affectez la technologie et vérifiez la séquence de libération de chaque travail sur la commande.

### Poinçon en cercle ou en piste oblongue à partir d'un DXF

Importez un DXF, placez-le sur le dessus du brut et sélectionnez une chaîne fermée dans **Geometry** pour un **Punch** vertical avec pièce retenue. Utilisez un brut de 20 mm et QN2. Un cercle exige un rayon de 6 à 15 mm et une amorce radiale horizontale ou verticale. Une piste oblongue exige deux demi-cercles tangents égaux et deux côtés rectilignes parallèles à X ou à Y, chacun d'au moins 6 mm de long. Placez le trou à au moins 3 mm du profil et entrez dans la piste oblongue par un côté rectiligne, avec au moins 3 mm de paroi rectiligne de chaque côté de l'entrée.

Le post-processeur exige que les centres, les rayons et les points d'extrémité soient sur la grille ISO à cinq décimales. Il vérifie que la coupe d'ébauche ne touche pas le reste du dessin et reste dans les limites du brut. L'aperçu utilise un polygone autour des arcs. L'objet ISO AgieVision écrit des arcs nominaux `G03` en sens antihoraire avec des centres incrémentaux `I` et `J`.

### Demander CCB035 pour un poinçon

Pour un poinçon polygonal fermé dans de l'acier de 20 mm avec du fil Berco Cut 0.25 mm, ajoutez la condition d'ébauche `AGIE_BERCO_RA035` avec la même distance d'aperçu de 0.005 mm et sélectionnez-la dans **Passes**. La tâche d'usinage demande **CCB035** avec Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm et l'option de vitesse activée. Elle s'ouvre avec zéro étape d'érosion. Les autres épaisseurs, les ouvertures de matrice, les coupes de séparation ouvertes, les groupes de poinçons et les poinçons à arcs DXF sont refusés avec cette condition.

Avant d'affecter la technologie, vérifiez que TECCUT affiche `TYPE:VS` et présélectionne `estbca25nsn060b035020`. Vérifiez les cinq décalages dans l'ordre : 0.234, 0.189, 0.154, 0.139 et 0.129 mm. CamCraft utilise le premier décalage pour ses contrôles de dégagement d'ébauche. Arrêtez-vous si la technologie ou les décalages diffèrent. Ra 0.35 µm est une finition de surface demandée.

### Demander Cobra Cut D 0.25 mm pour un poinçon de 40 mm

Pour un poinçon polygonal fermé dans de l'acier de 40 mm avec du fil Cobra Cut D 0.25 mm, ajoutez la condition d'ébauche `AGIE_COBRA_RA030` (qualité **CCD030**, Ra 0.30 µm, 4 passes) ou `AGIE_COBRA_RA070` (qualité **CCD070**, Ra 0.70 µm, 3 passes) avec la même distance d'aperçu de 0.005 mm. La pièce et le travail définissent tous deux le fil Cobra. Vérifiez les décalages dans l'ordre : 0.250, 0.170, 0.145 et 0.135 mm pour CCD030 ; 0.245, 0.165 et 0.140 mm pour CCD070. Les autres épaisseurs, les ouvertures de matrice, les coupes de séparation ouvertes, les groupes de poinçons et les poinçons à arcs DXF sont refusés avec ces conditions.

### Inspection nominale pour la Classic Cut 2S

Utilisez **Setup → Post → Agie nominal inspection** pour créer un réglage d'inspection à partir d'une ouverture DXF fermée. Utilisez un brut de référence de 10 mm avec le point zéro Z de la pièce sur son dessus et un outil à fil de 0.25 mm. Indiquez le centre d'un trou d'enfilage de 3 mm qui tient entièrement dans l'ouverture. Sélectionnez l'opération enregistrée et utilisez **Export Agie inspection setup**.

L'export AgieVision contient la géométrie nominale et zéro étape d'usinage. Utilisez-le pour inspecter la géométrie sur la commande. Consultez la [procédure d'export d'inspection](@/guide/automate/mcp.md#agie-nominal-inspection) pour les commandes CLI et MCP et les messages de contrôle de la commande numérique.

## Refus du contournage au fil

Lors de **Apply** ou de la création, à propos de la condition :

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (un contournage au fil exige qu'une machine d'électro-érosion à fil soit montée sur son réglage ; les conditions EDM de la machine indiquent le diamètre du fil et la distance d'étincelage) ;
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (le contournage au fil ne désigne aucune condition EDM ; choisissez une des conditions de la machine) : choisissez-en une dans l'onglet Passes ; "it states none - add edm.conditions to the machine file" signifie que le fichier machine n'en répertorie aucune ;
- "machine ... states no EDM condition \"...\" (it states ...)" : l'identifiant ne figure pas dans le fichier machine ;
- "machine ...: EDM condition \"...\" states no gap" (ou "no wire_diameter") : ajoutez la valeur manquante à cette condition.

Lors de **Generate**, à propos de la géométrie et de l'avant-trou (chaque message commence par "wire contour:", c'est-à-dire contournage au fil) :

- "no profile to cut" (aucun profil à couper) ;
- Un profil ouvert avec le côté Die ou Punch : utilisez Left ou Right pour une coupe ouverte prise en charge. Plusieurs profils fermés exigent des opérations et des départs distincts.
- "the profile crosses itself - a wire path cannot cross its own kerf" (le profil se croise lui-même ; une trajectoire de fil ne peut pas croiser sa propre saignée) ;
- Un profil sans aire, ou un col, une rainure ou un coin intérieur plus serré que ne le permet la saignée : corrigez le profil ou utilisez une condition à fil plus fin.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (aucun avant-trou n'est indiqué ; un profil fermé se coupe à partir d'un point d'enfilage ; le fil ne peut pas être enfilé à travers de la matière pleine, dans un solide) : cochez **Start hole stated** et indiquez X et Y ;
- Un avant-trou sur la trajectoire ou à une distance inférieure au décalage de saignée : éloignez le trou du profil. Pour une matrice, le fil s'enfile à l'intérieur de la débouchure ; pour un poinçon, à l'extérieur de la pièce conservée.
- "the workpiece's bottom (...) does not stand below its top (...)" (le dessous de la pièce à usiner ne se trouve pas plus bas que son dessus).

Vous pouvez cliquer sur un message qui désigne un endroit pour cadrer celui-ci. Pour les autres messages, consultez [Dépannage](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Électro-érosion par enfonçage

Une machine d'électro-érosion par enfonçage usine une cavité en faisant avancer une électrode de forme suivant Z, vers le bas, dans la pièce ; la face de l'électrode est reproduite dans la pièce, agrandie de la distance d'étincelage. CamCraft propose deux types d'enfonçage : **Sinker Burn**, une plongée jusqu'à la profondeur (avec une orbite facultative au fond), et **Sinker Side Burn**, la même plongée suivie d'un seul déplacement latéral qui repousse une paroi vers l'extérieur.

**Une machine d'électro-érosion par enfonçage.** Les deux types exigent un réglage dont le fichier machine déclare le type `sinker_edm`, et ce fichier doit indiquer un axe Z ("Z axis: required for a sinker EDM machine"). Aucun fichier de machine d'enfonçage n'est fourni. Le groupe **Sinker EDM** du ruban ne s'affiche que lorsqu'une telle machine est montée. Sur toute autre machine, l'opération est refusée ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), et une machine d'enfonçage n'accepte aucun travail de fraisage, de tournage, de plasma ou de découpe au fil.

**L'électrode est un outil de la bibliothèque.** Contrairement au fil, l'électrode est un outil de type **Sinker electrode** dans la bibliothèque d'outils. Sa face peut être un bloc rectangulaire à angles vifs ou un contour fermé extrudé suivant Z. La commande MCP `electrode_from_faces` déduit une électrode à partir des faces d'une cavité, y compris des poches arrondies, des formes en L et des rectangles pivotés. Utilisez `list_features` pour identifier le fond horizontal et chaque paroi verticale plane. Fournissez ces sélections, un `undersize` ou un identifiant de `condition` machine (pas les deux), le `stub` du porte-outil et le décalage `pickup`. Un rayon `orbit` facultatif réduit aussi le contour de l'électrode. Le contrôle de l'enfonçage applique la distance d'étincelage de la condition à la face déduite. Sur la page de l'outil :

| Champ de l'outil | Signification |
|---|---|
| Taille X de l'électrode | la taille suivant X de la face qui érode |
| Taille Y de l'électrode | la taille suivant Y de la face qui érode |
| Longueur taillée | la longueur de l'électrode sous le porte-outil : la profondeur maximale qu'elle peut usiner sans enfouir son porte-outil |
| Longueur de queue | le décalage de prise de référence, de la face supérieure de l'électrode en remontant jusqu'au point de référence à partir duquel la commande mesure l'électrode |

Pour une électrode issue d'un corps, X et Y sont les dimensions hors tout du contour. Le projet et le tableau d'outils conservent ce contour ; la modification d'une dimension sans contour correspondant est refusée. L'aperçu de l'outil reste rectangulaire : il ne montre donc pas la section réelle du corps.

Une électrode ne fait tourner aucune broche : sa vitesse (rpm) est donc 0 et elle n'a pas de rayon d'angle. L'outil est refusé s'il indique le contraire :

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (une électrode d'enfonçage ne fait tourner aucune broche : son rpm doit être nul) ;
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (une électrode d'enfonçage indique sa dimension Y dans sa largeur ; son diamètre est la dimension X) ;
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (la face d'une électrode d'enfonçage a des angles vifs : un rayon d'angle n'est pas modélisé).

Une opération d'enfonçage ne monte qu'une électrode d'enfonçage, et aucun autre type d'opération n'en monte : "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (aucune électrode d'enfonçage parmi les outils : une opération Sinker Burn a besoin d'une électrode pour couper ; ajoutez-la au tableau d'outils), ou "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (l'outil nommé est d'un autre type ; une opération Sinker Burn coupe avec une électrode d'enfonçage).

**Conditions.** Le fichier machine liste ses conditions sous `edm.conditions`, comme pour une machine d'électro-érosion à fil. Une condition d'enfonçage déclare un `gap` (la distance d'étincelage par côté, supérieure à 0 et d'au plus 0.5 mm) et peut déclarer un `undersize` (la sous-dimension de l'électrode par côté qu'elle demande, d'au plus 1 mm et pas inférieure à la distance d'étincelage) ; elle ne déclare jamais de `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine") (wire_diameter est un champ propre au fil ; il s'agit ici d'une machine d'enfonçage). L'érosion ne lit que la distance d'étincelage : la pointe de l'électrode s'arrête à cette distance au-dessus du fond d'érosion.

**Orbites.** Un Sinker Burn peut effectuer une orbite au fond. Le fichier machine indique les motifs que propose sa commande numérique, sous `edm.orbits` (chacun avec un `kind` - `circular`, `vector` ou `planetary` - et le `word` propre à la commande numérique pour ce motif), ainsi que le plus grand rayon d'orbite qu'elle autorise, `edm.max_orbit_radius`. Ni l'un ni l'autre n'est supposé par défaut : une machine qui ne liste aucune orbite n'en accepte aucune, et une machine qui ne déclare aucun maximum n'en accepte aucune non plus.

**Post-traitement.** Le post-processeur "Sinker EDM (ISO)" sert une machine d'enfonçage, et c'est le seul à le faire : tout autre post-processeur s'arrête avec "... does not serve ..., a sinker EDM machine" (il ne sert pas la machine d'enfonçage). Il écrit lui-même les mots de mouvement et prend chaque code EDM dans `edm.codes` du fichier machine : le mot d'unité (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, et en option `{f}`) et `end`. Un code que la machine ne déclare pas arrête le post-processeur, qui nomme ce code. Il écrit un Sinker Burn droit et, pour un Sinker Side Burn, des avances latérales parallèles aux axes. Une avance latérale doit garder un Z constant et une vitesse d'avance positive. La machine doit fournir `edm.codes.side` avec `{x}`, `{y}`, `{z}` et `{f}`. Un mouvement latéral inférieur à la résolution du programme est refusé. Une condition que `edm.conditions` de la machine ne liste pas, ainsi qu'une orbite, sont refusées avec un message qui les nomme. Non testé sur une commande numérique EDM réelle.

**Vérification.** Pour le verdict du programme, la face de l'électrode, agrandie de la distance d'étincelage, vient couper le brut à chaque mouvement. Une électrode issue d'un corps utilise son contour réel ; une électrode rectangulaire utilise sa boîte. La vue du brut ne dessine pas encore d'électrode d'enfonçage et l'indique : "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (la vue du brut n'a pas encore d'atome d'électrode d'enfonçage ; le verdict du programme, avec l'atome boîte du moteur à colonnes, juge l'érosion).

## Sinker Burn

<!-- catalog:examples:start -->
**Exemples de cas**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vue de côté d'une électrode qui plonge dans une empreinte puis se rétracte.](../../../operation-paths.svg#SinkerBurn)

**Usage :** éroder une empreinte ayant la forme de la face de l'électrode, verticalement suivant Z. L'électrode va en déplacement rapide au plan d'approche au-dessus du point d'érosion, descend en avance jusqu'à la profondeur d'érosion (sa pointe à une distance d'étincelage au-dessus du fond d'érosion), effectue éventuellement une orbite à cet endroit pour élargir l'empreinte latéralement, puis remonte en déplacement rapide. Choisissez-le pour une empreinte borgne, une nervure ou un détail hors de portée d'un outil de fraisage ; une opération correspond à une plongée en un point.

**Sélections :** le point d'érosion est saisi en X et Y ; c'est le centre de la face de l'électrode. Une orbite a aussi les lignes facultatives **Orbit start stated** et **Orbit exit stated** (départ et sortie de l'orbite), avec des coordonnées X et Y saisies. Un Sinker Side Burn a les lignes **Side move start stated** et **Side move exit stated**. Il s'agit de points saisis, et non de sélections dans la fenêtre graphique. Une plongée droite sans orbite n'accepte pas de point de départ ni de sortie.

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Érosion en X / Érosion en Y | 0 / 0 |
| Géométrie | Condition EDM | (vide) - saisissez l'identifiant de la condition de la machine |
| Hauteurs | Plan d'approche | le plan de dégagement du brouillon |
| Hauteurs | Dessus de la pièce | haut du modèle |
| Hauteurs | Face de référence du fond d'empreinte | bas du modèle |
| Passes | Profondeur depuis | Dessus de la pièce (profondeur vers le bas) ; ou Fond d'empreinte (écart vers le haut) ; ou Pointe de l'électrode (vers le bas depuis l'approche) |
| Passes | Profondeur | 5 mm |
| Passes | Orbite | Aucune (plongée simple) ; ou Circulaire, Vectorielle, Planétaire |
| Passes | Rayon d'orbite | 0.1 mm lorsqu'un motif est choisi pour la première fois |
| Passes | Vecteurs (orbite vectorielle uniquement) | 4, de 1 à 72 |
| Passes | Tours (orbite planétaire uniquement) | 1, de 1 à 20 |
| Avances | Avance asservie | 50 mm/min |

Il n'y a pas d'onglet approche du contour / sortie du contour : l'électrode entre verticalement, vers le bas.

**Profondeur.** La profondeur est mesurée à partir de la face de référence que vous choisissez : vers le bas depuis le dessus de la pièce, vers le haut depuis la face de référence du fond d'empreinte (un écart laissé au-dessus d'elle ; 0 érode exactement jusqu'à elle), ou vers le bas depuis le plan d'approche. Quel que soit votre choix, le fond d'érosion ne doit pas dépasser la face de référence du fond d'empreinte ni le point le plus bas du modèle, et il doit se trouver sous le dessus de la pièce.

**Orbite.** Une orbite circulaire parcourt une fois un cercle du rayon d'orbite au fond d'érosion ; une orbite vectorielle fait un aller-retour suivant le nombre donné de directions régulièrement espacées ; une orbite planétaire s'écarte en spirale sur le nombre de tours donné, puis parcourt le cercle. Chacune revient au centre avant le retrait. Le motif doit être l'un de ceux que la machine liste, et le rayon doit respecter son maximum.

Les notes de la trajectoire générée donnent la profondeur et la face de référence, le fond d'érosion et le Z de la pointe, la distance d'étincelage et la face de référence du fond d'empreinte, ainsi que le motif, le rayon et le nombre de mouvements de l'orbite.

**Dimensionnement en ébauche et en finition.** **Electrode pass** permet de choisir Électrode unique, Ébauche (sous-dimensionnée) ou Finition (à la cote). Ébauche et Finition demandent aussi **Finished cavity X/Y** (dimensions X/Y de l'empreinte finie). La sous-dimension de la condition détermine la taille de l'électrode. La vérification des dimensions inclut deux fois la somme de la distance d'étincelage et du rayon d'orbite XY. Une ébauche doit rester à l'intérieur de l'empreinte finie ; une finition doit atteindre sa cote. L'écart de la pointe par rapport au fond est égal à la sous-dimension moins le rayon d'orbite. Une orbite vectorielle de finition exige un nombre de directions divisible par quatre pour que sa portée s'étende aux quatre parois. Une orbite qui érode trop ou qui laisse une finition sous la cote est refusée.

**Couches et usure.** **Layer step** permet de diviser la plongée en couches. **Measured wear** et **Measured over** indiquent la longueur perdue pour la profondeur érodée. Les deux valeurs sont requises ensemble. L'usure mesurée est prioritaire sur le taux d'usure de la condition ; sans l'une ni l'autre, l'érosion n'est pas compensée. Les notes de la trajectoire indiquent le taux, le pas de couche, la position la plus profonde commandée pour la pointe et la longueur d'électrode restante. La compensation reste soumise aux vérifications du fond et de la longueur d'électrode.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Exemples de cas**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vue de côté d'une électrode qui plonge, se déplace vers une paroi puis revient.](../../../operation-paths.svg#SinkerSideBurn)

**Usage :** déplacer d'une petite valeur vers l'extérieur une paroi d'une empreinte érodée, après la plongée. L'électrode plonge comme pour un Sinker Burn, puis se déplace en avance latéralement suivant un axe, de la valeur que vous indiquez, revient au centre et remonte en déplacement rapide. Choisissez-le pour la finition ou la mise à la cote d'un côté d'une empreinte avec une électrode sous-dimensionnée ; pour un agrandissement uniforme de tous les côtés, utilisez plutôt un Sinker Burn avec orbite.

Les onglets Geometry, Heights et Feeds (avances), ainsi que **Depth from** et **Depth** dans l'onglet Passes (passes), sont ceux du Sinker Burn, avec les mêmes valeurs par défaut. À la place de l'orbite, l'onglet Passes contient :

| Onglet | Réglage | Par défaut |
|---|---|---|
| Passes | Paroi à éroder | Paroi +X ; ou paroi -X, paroi +Y, paroi -Y |
| Passes | Déplacement de la paroi | 0.1 mm |
| Passes | Sous-dimension de l'électrode | 0.2 mm (par côté) |

**Marge de déplacement.** L'électrode est plus petite que l'empreinte finie de la valeur de sa sous-dimension sur chaque côté ; la distance d'étincelage en utilise déjà une partie. La paroi peut donc se déplacer au maximum de la sous-dimension moins la distance d'étincelage de la condition. Un déplacement plus grand entamerait la pièce finie : il est refusé avec un message qui le nomme, et n'est jamais raccourci à votre place. Les valeurs initiales sont un brouillon à modifier, et non des valeurs pour votre machine.

Les notes de la trajectoire générée donnent le déplacement et sa paroi, le Z d'érosion et le Z de la pointe, la sous-dimension, la distance d'étincelage et la marge de déplacement restante.

Side Burn propose aussi **Layer step**, **Measured wear** et **Measured over**. Seule l'usure axiale mesurée s'applique ; le taux d'usure de la condition ne compense pas à lui seul une érosion latérale. Le mouvement latéral et le retour s'exécutent à la dernière position compensée de la pointe. L'usure latérale n'allonge pas le mouvement latéral.

## Refus en enfonçage

Au moment de **Apply** ou de la création, les refus portant sur les valeurs d'une érosion latérale (chacun commence par "sinker side burn:") :

- "a lateral amount of ... moves no wall - state a positive, finite amount" (la valeur latérale ne déplace aucune paroi ; indiquez une valeur positive et finie) ;
- "an electrode undersize of ... per side is not a finite, non-negative number" (la sous-dimension de l'électrode par côté n'est pas un nombre fini et non négatif) ;
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (le mouvement latéral entame la pièce finie : il dépasse la sous-dimension de l'électrode par côté) ;
- dès qu'une condition est nommée, s'ajoutent les refus liés à la condition et à la marge de déplacement, listés ci-dessous sous Generate.

Au moment de **Generate**, les refus concernant la machine et la condition (ceux de l'érosion latérale disent "Sinker Side Burn") :

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (un Sinker Burn s'exécute sur une machine d'enfonçage ; la machine du réglage est d'un autre type) ;
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (le Sinker Burn ne nomme aucune condition d'électroérosion : nommez l'une des conditions de la machine ; sa distance d'étincelage positionne l'électrode) - saisissez-en une dans l'onglet Geometry ;
- "machine ... states no EDM section, so no condition \"...\"" (la machine n'a pas de section EDM, donc pas cette condition) - ajoutez au fichier machine une section `edm` avec des `conditions` ;
- "machine ... states no EDM condition \"...\"" (la machine n'indique pas cette condition d'électroérosion) - l'identifiant ne figure pas dans le fichier machine ;
- "machine ...: EDM condition \"...\" states no gap" (la condition d'électroérosion n'indique aucune distance d'étincelage) - ajoutez la distance d'étincelage à cette condition.

À propos de l'orbite (Sinker Burn uniquement) :

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (la machine ne liste pas cette orbite sous edm.orbits : érodez sans orbite, ou choisissez un motif proposé par la machine) ;
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (la machine n'indique pas de rayon d'orbite maximal : une orbite ne peut pas être vérifiée par rapport à lui) ;
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (le rayon d'orbite dépasse le rayon d'orbite maximal de la machine) ;
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (une orbite de ce rayon ne déplace rien : indiquez un rayon positif).

À propos de la profondeur et de l'électrode (chacun de ces messages commence par "sinker burn:") :

- "a depth of ... from the ... burns nothing - state a positive depth" (cette profondeur n'érode rien : indiquez une profondeur positive) ;
- "the servo feed ... must be positive" (l'avance asservie doit être positive) ;
- "the cavity floor datum (...) stands above the work top (...)" (la face de référence du fond de l'empreinte se trouve au-dessus du dessus de la pièce) ;
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (cette profondeur atteint une cote Z située au-delà de la face de référence du fond de l'empreinte) - érodez moins profond, ou abaissez la face de référence si l'empreinte est réellement plus profonde ;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (cette profondeur atteint une cote Z située au-delà du fond du modèle) ;
- "the burn floor Z ... does not enter the work (its top is Z ...)" (le fond d'érosion ne pénètre pas dans la pièce) ;
- "the approach plane Z ... must stand above the work top Z ..." (le plan d'approche doit se trouver au-dessus du dessus de la pièce) - relevez le plan d'approche dans l'onglet Heights ;
- Distance d'étincelage aussi grande que la profondeur d'érosion : érodez plus profond ou sélectionnez une distance d'étincelage plus petite pour que l'électrode pénètre dans la pièce.
- Érosion plus profonde que la longueur de l'électrode : utilisez une électrode plus longue ou érodez moins profond pour que le porte-électrode reste au-dessus de la pièce.

À propos de la marge de déplacement disponible pour l'érosion latérale (chacun de ces messages commence par "sinker side burn:") :

- Distance d'étincelage supérieure à la sous-dimension de l'électrode : choisissez une condition dont la distance d'étincelage est compatible avec la sous-dimension.
- Déplacement supérieur à la sous-dimension moins la distance d'étincelage : déplacez moins la paroi ou utilisez une électrode davantage sous-dimensionnée.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (un Sinker Side Burn se déplace suivant un seul axe : il n'accepte pas d'orbite ; pour une orbite, utilisez un Sinker Burn).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
