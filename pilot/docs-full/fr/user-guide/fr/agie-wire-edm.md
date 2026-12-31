> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Poster un job Agie Classic Cut 2S

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

CamCraft écrit directement le contour nominal, le manifeste des ressources et le script de pièce. Le job s'ouvre avec zéro étape d'érosion. Il demande de l'acier à outils pour travail à froid (matière 0001), du fil Berco Cut de 0.25 mm et un état de surface cible de Ra 0.30 µm. Vérifiez la technologie de travail effective sur la commande installée avant d'attribuer des étapes de coupe. La commande calcule les décalages et les reprises. L'aperçu du centre du fil de CamCraft utilise un jeu représentatif de 0.005 mm pour la passe de finition.

## Poster depuis l'espace de travail d'électro-érosion à fil

1. Montez **AGIECUT Classic 2S (template)** comme machine du réglage. Dans l'éditeur de machine, ouvrez **EDM** et ajoutez une condition avec l'identifiant **AGIE_QN2**, le rôle **rough** (ébauche), un diamètre de fil de **0.25 mm** et un jeu d'aperçu de **0.005 mm**. Appliquez cette modification à la machine montée. Choisissez **Agie Wire EDM (AgieVision)** dans le sélecteur de post, pour l'électro-érosion à fil.
2. Définissez un brut rectangulaire aligné sur les axes, d'au plus 350 × 250 mm en plan. Choisissez une épaisseur de brut de 15, 20, 40 ou 80 mm. Le brut et l'origine de travail doivent tenir ensemble dans cette plage. Vérifiez la référence de travail installée et la course d'axe disponible sur Agie Control. CamCraft refuse les profils avec une limite de course X ou Y indiquée, car son aperçu ne peut pas vérifier la trajectoire résidente complète par rapport à cette limite. Placez la première origine de travail, sans rotation, sur le dessus du brut. Sa position XY détermine les coordonnées du job.
3. Utilisez une pièce à usiner modélisée et créez un **Wire Contour**. Pour deux à neuf poinçons sur le même brut, suivez **Grouper des poinçons capturés** ci-dessous. Pour une ouverture de matrice, suivez **Sélectionner une ouverture de matrice** ci-dessous. Pour deux ouvertures dans une même plaque, suivez **Grouper deux ouvertures de matrice dans une plaque** ci-dessous. Pour un poinçon, sélectionnez le modèle complet du poinçon. Utilisez un poinçon à côtés rectilignes, à parois verticales et à extrémités planes aux plans du brut. Les faces inclinées sont prises en charge. Laissez au moins 0.4 mm de brut autour du polygone nominal. Les angles aigus peuvent demander plus de brut : le post vérifie aussi l'intersection des deux droites de face décalées et le fil balayé à cet angle. CamCraft vérifie chaque angle avec le décalage d'ébauche mesuré pour l'épaisseur de brut choisie. La marge de brut comprend le rayon de fil de 0.125 mm. Certains contours rentrants sont pris en charge. Un angle intérieur serré échoue si le décalage d'ébauche pour l'épaisseur de brut choisie laisse plus de 0.002 mm au sommet nominal. Les segments courts et les faces rapprochées échouent si des trajectoires d'ébauche voisines pouvaient se rejoindre. Le poinçon doit avoir une face extérieure plane qui permet à l'amorce de rester entièrement du côté déchet. Les corps supplémentaires, les sous-profils sélectionnés, les trous et les gradins sont refusés. Sélectionnez un fil de 0.25 mm et la condition **AGIE_QN2**. Réglez les plans de travail sur le dessus et le dessous du brut, et indiquez comment le poinçon est capturé. Le réglage de capture confirme le soutien du poinçon à sa libération. Gardez le fil vertical. La conicité, l'usinage à quatre axes, le burnout, les passes de finition explicites, les pattes et les modèles de montage ne sont pas pris en charge.
4. Placez le centre d'un trou d'enfilage prépercé de 2 mm dans le déchet. Le trou entier doit se trouver dans le brut. Prévoyez une approche perpendiculaire vers l'intérieur d'une face plane, avec au moins 3 mm d'amorce et au moins 3 mm de face plane de chaque côté de l'entrée. Générez l'opération.
5. Ouvrez **Post**, choisissez **One program** (un seul programme) et gardez les réglages généraux du post à leurs valeurs par défaut. Sous **Wire EDM technology** (technologie d'électro-érosion à fil), réglez **Separation cut length (mm)** sur **1.0**. Pour un contour fermé, zéro laisse la séparation non spécifiée et bloque le post. Pour une coupe ouverte, voir **Poster une coupe ouverte rectiligne**. Cette longueur s'applique au segment de séparation que génère Agie Control. Vérifiez sa position, ses reprises et la séquence de libération dans l'aperçu de job de la commande. Saisissez le dossier parent et un nouveau **Job folder name**, par exemple `PUNCH40`. Utilisez jusqu'à huit lettres majuscules ou chiffres, en commençant par une lettre. Le post publie le répertoire entier après validation. Pour conserver un job précédent, donnez un autre nom au nouveau.

### Sélectionner une ouverture de matrice

Utilisez une plaque conservée de 20 mm d'épaisseur avec une seule ouverture traversante, des faces d'extrémité planes et des parois verticales. Les autres épaisseurs de plaque sont refusées : la commande n'a validé le cycle automatique de matrice qu'à 20 mm. Dans l'onglet **Geometry** de Wire Contour, choisissez **Edges** et double-cliquez sur une arête du bord supérieur de l'ouverture pour prendre tout le bord, ou faites Ctrl+clic ou Shift+clic sur ses arêtes connectées une par une. Réglez le côté du fil sur **Die** et activez **Freed piece captured** lorsque le réglage retient la débouchure libérée. CamCraft compare le bord sélectionné avec l'ouverture pleine hauteur de la plaque. Une poche borgne, une arête extérieure ou un bord incomplet est refusé.

Les angles arrondis d'un solide (un modèle STEP) sont écrits en arcs. CamCraft relit chaque arc à partir du maillage du modèle, comme le fait le Wire Contour, et l'objet ISO a les mêmes blocs `G03` que pour un dessin de l'ouverture. Les conditions de **Ouverture de matrice à partir d'une chaîne DXF de droites et d'arcs** s'appliquent alors. Si les arcs ne peuvent pas être écrits, CamCraft utilise les facettes comme parois planes, et un refus dit aussi pourquoi les arcs n'ont pas été écrits.

Une ouverture de parois planes doit être convexe. La commande applique à une matrice un décalage vers l'intérieur de l'ouverture, donc chaque angle de l'ouverture est un angle intérieur de la plaque. Chaque angle échoue si le décalage d'ébauche de la ligne de 20 mm (0.245 mm) laisse plus de 0.002 mm au sommet nominal. Un angle d'équerre échoue. Les facettes d'un maillage, comme sur les extrémités à facettes de l'exemple, réussissent quand elles sont assez longues pour garder leurs angles d'ébauche écartés. Laissez au moins 0.4 mm de plaque et de brut entre chaque paroi et le bord du brut.

Placez le trou d'enfilage complet de 2 mm à l'intérieur de l'ouverture. CamCraft entre par la paroi plane la plus proche qui a au moins 3 mm d'amorce depuis le trou et au moins 3 mm de paroi plane de chaque côté de l'entrée perpendiculaire. Le point d'entrée reste à au moins 0.4 mm de chaque autre paroi. L'objet ISO énumère l'ouverture nominale dans le sens antihoraire à partir de l'entrée, et le script de réglage indique le côté matrice (`c_die`).

### Grouper deux ouvertures de matrice dans une plaque

Utilisez une plaque conservée avec exactement deux ouvertures traversantes, un réglage, un brut de 20 mm et la même condition de fil **AGIE_QN2** pour les deux opérations. La plaque doit être le seul modèle, sans dessin placé. Créez un **Wire Contour** pour chaque ouverture. Sélectionnez le bord supérieur de chaque ouverture, saisissez son propre trou d'enfilage à l'intérieur de cette ouverture et confirmez la capture de sa débouchure. Chaque ouverture doit respecter les règles de **Sélectionner une ouverture de matrice** ci-dessus. Laissez une bande libre de plaque selon X ou Y entre les deux zones de coupe. La zone de coupe de chaque travail comprend l'ouverture, son trou d'enfilage, l'amorce de 3 mm, l'angle d'ébauche le plus éloigné et le rayon de fil de 0.125 mm. Générez les deux opérations et postez vers un nouveau dossier de job dont le nom compte au plus sept caractères. CamCraft refuse un poinçon et une matrice dans un même groupe, la même ouverture sélectionnée deux fois, une plaque avec un autre nombre d'ouvertures et AGIE_BERCO_RA035.

Exécutez l'exemple original à deux ouvertures depuis la racine du projet.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Le dossier `DUODI20` contient deux fichiers ISO, un SBR et un SBL. Le travail de gauche `CUT1` enfile en X−35.5 Y0. Le travail de droite `CUT2` enfile en X24.5 Y0. Les deux travaux indiquent le côté matrice (`c_die`) et renvoient à une même qualité CCB030. Attribuez la ligne TECCUT à chaque travail.

Dans la vérification hors ligne sur la commande, chaque travail a affiché **Matrijs** et `CCB030[4]` après TECCUT, avec des décalages de 0.245, 0.155, 0.140 et 0.134 mm à l'intérieur de son ouverture. La vérification formelle n'a signalé aucune erreur. Le tracé a coupé d'abord la passe principale des deux ouvertures, puis les deux séparations de 1 mm, puis les trois reprises de `CUT1` et les trois reprises de `CUT2`. Aucun mouvement de coupe n'a traversé la plaque entre les ouvertures. Soutenez les deux débouchures avant que la commande libère chaque tronçon de séparation. Vérifiez chaque décalage vers l'intérieur et la libération des deux débouchures dans l'aperçu de la commande avant de lancer le job.

<a id="qn2-offsets-by-stock-thickness"></a>

### Décalages QN2 selon l'épaisseur du brut

Agie Control a calculé ces décalages du centre du fil sur les faces extérieures planes d'un poinçon rectangulaire synthétique. Toutes les cotes sont en millimètres. Le job AgieVision envoie la géométrie nominale. La technologie résidente applique chaque décalage. La revue du post nomme les décalages de l'épaisseur choisie. Vérifiez-les sur la commande avant GRAFICHECK et FORMALCHECK.

| Épaisseur du brut | Ébauche | Reprise 1 | Reprise 2 | Reprise 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Le contrôle de dégagement arrondit au dixième de millimètre supérieur le décalage d'ébauche plus le rayon du fil. Pour ces quatre épaisseurs, cela donne 0.4 mm sur une face plane. À un angle pointu, le post vérifie séparément l'onglet pour cette épaisseur. Les autres épaisseurs sont refusées. Elles demandent leurs propres mesures sur la commande.

### Demander Ra 0.35 µm pour un poinçon de 20 mm

Pour un poinçon polygonal fermé en acier à outils pour travail à froid de 20 mm, vous pouvez demander la qualité **CCB035** au lieu de CCB030. Ajoutez une condition de machine montée avec l'identifiant **AGIE_BERCO_RA035**, le rôle **rough** (ébauche), un diamètre de fil de **0.25 mm** et un jeu d'aperçu de **0.005 mm**. Sélectionnez **AGIE_BERCO_RA035** dans le champ de condition de Wire Contour. Le fichier de projet conserve la sélection. Le job demande **Ra 0.35**, **Te 1.50** et **Tkm 1.00**, avec l'option de vitesse (**Snelheid** sur la commande) activée et les deux autres options désactivées. Le job n'arme aucune technologie : après l'import, le travail affiche **CCB035[0]**. Tous les autres fichiers du job sont les mêmes que pour CCB030.

Sur la commande hors ligne, l'en-tête TECCUT de cette demande affiche **TYPE:VS**, et TECCUT présélectionne la technologie Ra 0.35 **`estbca25nsn060b035020`**. Identifiez la technologie par ce nom. Le nombre de la première colonne de TECCUT est une distance de correspondance qui change avec la demande ; ce n'est pas un numéro de ligne. Avec cette technologie attribuée, le travail compte **5 passes** (la coupe principale et quatre reprises) avec ces décalages : **0.234, 0.189, 0.154, 0.139 et 0.129 mm**. La dernière reprise s'exécute dans le sens de la coupe principale et se termine sur la face du contour. Si l'en-tête, la technologie présélectionnée, le nombre de passes ou les décalages diffèrent, arrêtez-vous et ne coupez pas. Ra est la valeur demandée ; seule une coupe physique peut mesurer la surface.

CamCraft refuse AGIE_BERCO_RA035 pour d'autres épaisseurs de brut, une ouverture de matrice, une coupe ouverte, un groupe de poinçons et un cercle ou un hippodrome DXF. Aucun fichier n'est écrit. Utilisez AGIE_QN2 pour ces jobs.

Exécutez `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` dans un nouveau répertoire `FINE20`.

### Demander Cobra Cut D 0.25 mm pour un poinçon de 40 mm

Pour un poinçon polygonal fermé en acier à outils pour travail à froid de 40 mm, vous pouvez utiliser du fil Cobra Cut D 0.25 mm. Ajoutez une condition de machine montée avec le rôle **rough** (ébauche), un diamètre de fil de **0.25 mm** et un jeu d'aperçu de **0.005 mm**, puis sélectionnez-la dans le champ de condition de Wire Contour. Chaque condition demande son propre nom de qualité :

| Condition | Qualité | Demande | Passes | Décalages en mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, trois options désactivées | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, trois options désactivées | 3 | 0.245, 0.165, 0.140 |

La pièce et le travail définissent tous deux le fil **Cobra Cut D 0.25**. Le job conserve la séparation de 1 mm. CamCraft utilise le premier décalage de la qualité pour ses contrôles de dégagement d'ébauche. Les décalages proviennent de deux jobs hors ligne synthétiques. Ce sont des valeurs de mouvement ; seule une pièce physique peut mesurer la surface. Avant d'attribuer TECCUT, vérifiez que la commande affiche Cobra Cut D 0.25, la qualité demandée et le nombre de passes. Si l'un diffère, arrêtez-vous et ne coupez pas.

CamCraft refuse AGIE_COBRA_RA030 et AGIE_COBRA_RA070 pour d'autres épaisseurs de brut, une ouverture de matrice, une coupe ouverte, un groupe de poinçons et un cercle ou un hippodrome DXF. Aucun fichier n'est écrit.

## Essayer le poinçon synthétique

Depuis la racine du projet, exécutez le script fourni avec une version locale du CLI de bureau CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Le script importe un poinçon rectangulaire original de 40 × 20 × 20 mm, le place dans un brut de 80 × 60 × 20 mm et fixe le point d'enfilage en X−30 Y0. Son appel de post sélectionne la coupe de séparation avec `options: {separationLengthMm: 1.0}`. Le dessus du brut est Z0 dans le job. Le répertoire `PUNCH40` contient le contour nominal dans `PUNCH40.ISO`, sa référence d'import dans `PUNCH40.SBR` et la pièce, le point de départ et la qualité demandée dans `PUNCH40.SBL`. Les destinations existantes sont refusées. Modifiez le nom de sortie du script pour créer un autre job.

Pour une entrée oblique, exécutez `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` avec une destination `POLY20` neuve. Ce poinçon pentagonal a une face d'entrée inclinée de 3:4. Son trou d'enfilage en X−20.5 Y6 rejoint X−12.5 Y0 perpendiculairement au milieu de cette face.

Exécutez `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` pour une face d'entrée de 7:10. Le job `SLOPE20` conserve le trou percé en X−20.5 Y6. Son entrée perpendiculaire tombe entre des coordonnées ISO à cinq décimales. CamCraft peut déplacer l'entrée jusqu'à 0.00001 mm vers le déchet en préservant l'amorce, la place de séparation et le dégagement de la passe d'ébauche. Les deux jobs s'ouvrent avec zéro étape d'érosion, comme le job rectangulaire.

Exécutez `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` pour une encoche rentrante de 20 mm de large et de 1 mm de profondeur. Le job `NOTCH20` entre en X−20 Y0 depuis le trou en X−30 Y0. La pointe nominale de l'encoche est en X0 Y9. Le job s'ouvre avec zéro étape d'érosion, comme les autres jobs.

Exécutez `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` pour une ouverture de matrice. Le script sélectionne le bord supérieur complet d'une plaque de 60 × 60 × 20 mm dans un brut de 70 × 70 × 20 mm. L'ouverture à 38 côtés a des parois planes en X±12.5 et des extrémités semi-circulaires à facettes. Le job `DIE20` entre dans la paroi en X−12.5 Y0 depuis le trou en X−5.5 Y0. Il s'ouvre avec zéro étape d'érosion. Son script de réglage est le script de réglage du poinçon avec le côté matrice.

## Grouper des poinçons capturés

Utilisez un réglage avec un brut de 20 mm et de deux à neuf poinçons modélisés complets. Créez un **Wire Contour** pour chaque poinçon. Sélectionnez le modèle du poinçon, le côté du fil **Punch**, ainsi que le même outil de fil et la même condition **AGIE_QN2** pour tous. Donnez à chaque opération son propre trou d'enfilage, et confirmez la capture séparément pour chaque poinçon. Chaque modèle doit être le poinçon d'une seule opération. Un autre modèle, un dessin placé, une ouverture de matrice, une coupe ouverte ou une dixième opération est refusé.

Gardez une bande libre selon X ou Y entre les zones de coupe complètes de chaque paire de poinçons, y compris deux poinçons qui ne sont pas voisins dans le programme. La zone de chaque poinçon comprend le solide, le trou d'enfilage, l'amorce de 3 mm, l'angle d'ébauche le plus éloigné de la ligne de 20 mm et le rayon de fil de 0.125 mm. CamCraft refuse le job quand deux zones ne sont pas séparées, et le message nomme les deux travaux. Cette vérification peut refuser certaines dispositions imbriquées ou diagonales sûres.

Choisissez un nouveau nom de job d'au plus sept lettres et chiffres. Le post ajoute un chiffre au nom pour chaque objet ISO, par exemple `PAIR201.ISO` et `PAIR202.ISO`. Le SBR unique liste tous les objets ISO, et le SBL unique a un groupe avec les travaux `CUT1`, `CUT2` et ainsi de suite, dans l'ordre du programme. Tous les travaux utilisent l'origine du brut et l'unique qualité demandée. Chaque travail s'ouvre avec zéro étape d'érosion. Attribuez TECCUT à chaque travail. Dans l'aperçu de la commande, vérifiez le profil, la séquence de séparation et le trou d'enfilage de chaque travail. La commande peut terminer les passes de profil de tous les poinçons avant de démarrer leurs coupes de séparation.

Exécutez l'exemple original depuis la racine du dépôt :

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Le poinçon rectangulaire de gauche démarre en X-30 Y0. Le poinçon à cinq côtés de droite démarre en X1 Y0. Copiez ensemble les quatre fichiers du répertoire `PAIR20`.

L'exemple à trois poinçons écrit un job `TRIO20` de cinq fichiers. L'exemple en grille place neuf poinçons rectangulaires au pas de 32 mm sur un brut de 120 × 100 × 20 mm et écrit onze fichiers dans le répertoire `NINE20`. Chaque poinçon démarre 13 mm à gauche de son centre.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Poster une coupe ouverte rectiligne

Utilisez de l'acier à outils pour travail à froid de 20 mm, du Berco Cut 0.25 mm et AGIE_QN2. Modélisez le solide conservé comme un prisme pleine hauteur. Sélectionnez l'arête de paroi rectiligne, parallèle à X ou à Y, qui atteint les faces opposées du brut rectangulaire. Dans **Geometry**, choisissez **Left** ou **Right** de sorte que la saignée soit du côté déchet lorsque la chaîne sélectionnée est parcourue. Décochez **Start hole stated**. Le post AgieVision prolonge chaque extrémité de la coupe nominale de 4 mm dans l'air. Il utilise une approche perpendiculaire distincte à chaque extrémité.

Bridez séparément les deux pièces obtenues. Gardez les brides à l'écart de toute la trajectoire du fil, des queues de 4 mm et des deux approches de 3 mm. La passe d'ébauche sépare la chute avant trois reprises supplémentaires. Un récupérateur seul laisse la chute bouger. Centrez le brut sur les milieux des courses X et Y installées. Dans **Passes**, confirmez **Both pieces clamped through all passes** et **Stock centered in installed XY travel**. Le post vérifie les queues dans l'air, les points d'approche, l'origine de travail et l'enveloppe du fil par rapport à la course centrée de 350 × 250 mm. Il utilise le décalage d'ébauche de la ligne de 20 mm (0.245 mm) plus le rayon de fil de 0.125 mm. Utilisez un dégagement de sortie de 3.6 mm ou moins.

Choisissez **Agie Wire EDM (AgieVision)**, réglez **Separation cut length (mm)** sur zéro et choisissez un nouveau répertoire de sortie. La commande alterne le sens de déplacement à travers la pièce d'une passe à l'autre. Après TECCUT, les quatre passes de la ligne de 20 mm ont un décalage vers le déchet de 0.245, 0.155, 0.140 et 0.134 mm. Examinez la vérification formelle et les quatre passes de coupe tracées avant l'usinage.

Exécutez l'un ou l'autre des exemples originaux depuis la racine du dépôt :

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Les exemples sélectionnent des côtés opposés d'un brut synthétique de 80 × 60 × 20 mm. Chacun écrit un job AgieVision, nommé `LOWER20` ou `UPPER20`. Chaque job s'ouvre avec zéro étape d'érosion et sans coupe de séparation. Le job de gauche a le côté `c_left` et le job de droite a `c_right`. Le point d'entrée `stp1` et le point de sortie `stp2` sont à 4 mm au-delà de faces opposées du brut et à 3 mm du côté déchet de la ligne. Attribuez la ligne TECCUT correspondante sur la commande avant la vérification formelle.

## Poinçon à partir d'un cercle ou d'un hippodrome DXF

Créez un brut parallélépipédique de 20 mm d'épaisseur, importez un profil DXF et placez-le sur le dessus du brut. Créez un poinçon vertical capturé **Wire Contour**. Dans **Geometry**, sélectionnez la chaîne fermée du contour du poinçon. La chaîne doit être un seul `CIRCLE` DXF, ou un hippodrome de deux droites et de deux entités `ARC` semi-circulaires tangentes de même rayon. Les côtés rectilignes doivent mesurer au moins 6 mm. Le reste de la géométrie du dessin doit rester à l'écart de la coupe.

Le générateur et les règles de fil utilisent un polygone qui enveloppe chaque arc réel à 0.000025 mm près. L'objet ISO AgieVision contient les arcs nominaux : des blocs `G03` avec les centres d'arc exacts en valeurs incrémentales `I` et `J`. La commande applique son propre décalage de fil. Le script de réglage est celui du poinçon modélisé.

Le job AgieVision a les restrictions suivantes :

- L'hippodrome a des côtés rectilignes parallèles à X ou à Y. Placez le trou d'enfilage à au moins 3 mm à l'extérieur d'un côté rectiligne, avec au moins 3 mm de ce côté de chaque côté de l'entrée perpendiculaire.
- Le cercle a un rayon de 6 à 15 mm. Placez le trou d'enfilage sur un rayon horizontal ou vertical, à au moins 3 mm au-delà du cercle. L'objet ISO commence en ce point du cercle et comporte deux demi-cercles. La commande applique la séparation de 1 mm le long du cercle.
- Les centres, le rayon et les extrémités d'arc doivent se trouver sur la grille ISO à cinq décimales.
- Le brut doit avoir au moins 0.4 mm au-delà de chaque extremum d'arc, et le trou complet doit se trouver dans le brut. Le reste du dessin doit rester en dehors de la même zone.

Les ouvertures de matrice avec arcs, les autres hauteurs de brut et les groupes sont refusés. Exécutez les exemples originaux depuis la racine du dépôt, chacun avec une nouvelle destination :

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Le job `RACE20` a un hippodrome R10, déplacé et tourné de 90 degrés, avec les centres de ses extrémités arrondies en X−6 Y1 et X10 Y1. Le job `CIRCLE20` a un cercle R10 avec le trou en X−17 Y0. Le job `NORTH15` a un cercle R15 avec le trou en X0 Y22.

## Poinçon à partir d'une boucle DXF convexe de droites et d'arcs tangents

Une chaîne DXF fermée d'entités `LINE` et `ARC` qui n'est ni un cercle ni un hippodrome peut aussi former un poinçon. Sélectionnez la chaîne comme pour un hippodrome. Ces conditions s'appliquent :

- Chaque raccord doit être tangent, et la boucle doit être convexe : chaque arc tourne dans le sens antihoraire autour du poinçon, de 180 degrés au plus. Les arcs peuvent avoir des rayons différents de 0.5 à 20 mm.
- La boucle a au moins un côté rectiligne et au plus 128 segments.
- Au moins un côté rectiligne est parallèle à X ou à Y. Placez le trou d'enfilage à au moins 3 mm à l'extérieur de ce côté, avec au moins 3 mm de ce côté de chaque côté de l'entrée perpendiculaire. Les autres côtés peuvent être obliques.
- Tous les raccords et centres d'arc doivent se trouver sur la grille ISO à cinq décimales. Le post vérifie le rayon exact au carré aux deux extrémités de chaque arc et la direction tangente à chaque raccord en unités de grille.
- Le brut doit avoir au moins 0.4 mm au-delà de chaque extremum de la boucle, et le trou complet doit se trouver dans le brut. Le reste du dessin doit rester en dehors de la même zone.

Le générateur et les règles de fil utilisent un polygone d'au plus 2,048 (deux mille quarante-huit) sommets qui enveloppe chaque arc réel à 0.000025 mm près. L'objet ISO AgieVision conserve chaque extrémité nominale et chaque centre d'arc. La commande applique son propre décalage de fil à chaque arc et à chaque droite.

Exécutez les exemples originaux depuis la racine du dépôt, chacun avec une nouvelle destination :

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Le job `ROUND20` a quatre arcs d'angle de rayons alternés de 6 et 4 mm, et le trou en X0 Y−21. Le job `THREEARC` a trois arcs de R5 qui balaient environ 143.13, 126.87 et 90 degrés, un côté rectiligne oblique et le trou en X12 Y−12.

## Ouverture de matrice à partir d'une chaîne DXF de droites et d'arcs

Une chaîne DXF fermée d'entités `LINE` et `ARC` peut former une ouverture de matrice dans une plaque de 20 mm. L'ouverture peut être rentrante : des zones de la plaque peuvent y faire saillie. Réglez le côté du fil sur **Die**, sélectionnez la chaîne comme pour un poinçon, placez le trou d'enfilage à l'intérieur de l'ouverture et activez **Freed piece captured**. Ces conditions s'appliquent :

- Chaque arc se raccorde tangentiellement à ses voisins. Seules deux parois planes peuvent se rejoindre à un angle vif.
- Un angle vif où la plaque fait saillie dans l'ouverture est accepté : la commande fait tourner le fil autour de lui. Un angle intérieur vif de la plaque échoue si le décalage d'ébauche (0.245 mm) laisse plus de 0.002 mm au sommet. Utilisez-y un congé de raccordement.
- Un arc qui tourne dans le sens antihoraire dans l'ouverture antihoraire (un congé de raccordement intérieur de la plaque) doit avoir un rayon supérieur au décalage d'ébauche, 0.245 mm. La commande ne refuse pas un arc plus petit : elle l'omet dans chaque passe dont le décalage est plus grand, et coupe un angle vif. CamCraft le refuse. Tous les arcs ont des rayons de 0.5 à 20 mm.
- La distance entre deux parois non voisines reste supérieure à deux décalages d'ébauche plus la plus longue pointe d'angle de la trajectoire d'ébauche, soit environ 1 à 1.2 mm.
- Au moins une paroi plane est parallèle à X ou à Y. Placez le trou à au moins 3 mm de cette paroi, vers l'intérieur de l'ouverture, avec au moins 3 mm de paroi de chaque côté de l'entrée perpendiculaire. Le trou complet de 2 mm est à plus de 1 mm de chaque paroi, et l'amorce rectiligne reste à plus de 0.4 mm de chaque autre paroi. CamCraft entre par la plus proche des parois qui remplissent ces conditions.
- Tous les raccords et centres d'arc doivent se trouver sur la grille ISO à cinq décimales, avec des rayons au carré égaux aux deux extrémités de chaque arc. La commande déplace le centre d'un arc dont les rayons diffèrent légèrement et ne trace aucune trajectoire quand ils diffèrent davantage.
- Laissez au moins 0.4 mm de plaque entre chaque paroi et extremum d'arc de l'ouverture et le bord du brut. Les autres éléments géométriques du dessin ne doivent ni toucher l'ouverture ni y entrer.

L'objet ISO énumère l'ouverture nominale dans le sens antihoraire depuis l'entrée, avec des blocs `G01`, `G02` et `G03` et des centres incrémentaux `I`/`J`. Le script de réglage est celui de la matrice (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Le job `REENT20` a des angles R2, une dent à deux pointes vives sur la paroi de droite, une languette à pointe arrondie R4 sur la paroi du haut, et le trou en X0 Y−7. Sur une copie hors ligne du logiciel de la commande, le job s'est importé avec zéro étape, a pris la ligne TECCUT de 20 mm et a réussi FORMALCHECK. Le tracé montrait la passe d'ébauche à l'intérieur de l'ouverture, un arc concentrique pour chaque congé de raccordement, un virage arrondi à chaque pointe de dent et la séparation de 1 mm avant l'entrée.

## Ouvrir le job dans Agie Control

Gardez ensemble tous les fichiers du répertoire du job. Un groupe de poinçons a un objet ISO pour chaque travail : importez-les tous. Dans le gestionnaire de fichiers de la commande, ouvrez **Imp/exp** et importez l'objet ISO dans **ISO Sys**. Importez ensuite le SBL dans **SBL Sys**, en gardant le SBR correspondant à côté du SBL. Dans la liste des pièces à usiner, choisissez **New workpiece → Script Files**, sélectionnez le SBL importé et confirmez avec **OK**.

Sélectionnez la pièce nouvellement créée. Après un nouvel import, une pièce précédente peut conserver ses étapes d'usinage. Vérifiez que la géométrie ISO et le trou d'enfilage du nouveau travail correspondent au réglage. Vérifiez que le nouveau travail affiche **[0]**. À ce stade, **FORMALCHECK** doit signaler une technologie non définie.

1. Ouvrez **Work Details** sur le nouveau travail. Contrôlez l'acier **0001**, le fil **Berco Cut 0.25**, la hauteur de brut choisie (**15**, **20**, **40** ou **80 mm** pour un poinçon, **20 mm** pour une matrice) et la qualité de travail effective. Les valeurs demandées de **CCB030** sont **Ra 0.30**, **Te 1.50** et **Tkm 1.00**, avec trois options désactivées. Pour **CCB035**, le Ra demandé est **0.35** et l'option de vitesse est activée. Vérifiez les deux options que la commande affiche. Une qualité résidente du même nom peut contenir d'autres valeurs.
2. Si une valeur visible diffère, utilisez **Quality → Define** sur ce travail pour sélectionner les valeurs demandées. Confirmez les réglages effectifs avant de continuer.
3. Ouvrez **Technology**, sélectionnez **TECCUT** et choisissez **Assign** sur la ligne correspondante. Examinez les étapes générées. Les décalages d'ébauche et de reprise doivent correspondre à la ligne de l'épaisseur de brut choisie dans [Décalages QN2 selon l'épaisseur du brut](#qn2-offsets-by-stock-thickness), dans cet ordre. La revue du post nomme les quatre mêmes décalages. Pour **CCB035**, vérifiez à la place le nom de la technologie et les cinq décalages sous **Demander Ra 0.35 µm pour un poinçon de 20 mm**. Une plaque de matrice et une coupe ouverte ont toujours 20 mm d'épaisseur, elles utilisent donc la ligne de 20 mm. Pour un brut de 20 mm, les décalages sont **0.245, 0.155, 0.140 et 0.134 mm**.
4. Lancez **FORMALCHECK**. Examinez les erreurs et les avertissements. Enregistrez la pièce et lancez **GRAFICHECK**. Contrôlez la référence XY installée et la course, l'approche depuis le trou et la compensation du fil : à l'extérieur d'un poinçon, à l'intérieur d'une ouverture de matrice. Contrôlez le tronçon de séparation de 1 mm, la séquence de reprises et le soutien pour la libération du poinçon ou de la débouchure. CamCraft ne commande pas de pause manuelle avant la coupe du tronçon.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=fr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=fr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
