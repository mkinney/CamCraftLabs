> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Utiliser un STEP de montage ou d'étau d'un fournisseur

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Les fournisseurs de plaques de montage, de plaques de base et d'étaux modulaires publient des modèles STEP de leur matériel. Cette page montre comment en importer un dans CamCraft comme montage, le tourner dans la bonne orientation, le placer sur la machine et l'enregistrer dans la bibliothèque de montages. Les libellés ci-dessous sont ceux que l'application affiche.

## 1. Ouvrir le modèle : unités et échelle

1. Choisissez **File > Model** (Ctrl+O) et sélectionnez le fichier `.step` (ou `.stp`).
2. Un fichier STEP qui déclare des pouces est lu en pouces et affiché en millimètres. Vérifiez une cote connue par rapport au plan du fournisseur (par exemple, la longueur hors tout d'une plaque). Si l'écart est de 25.4 fois, l'unité du fichier n'est pas celle que dit le plan ; demandez au fournisseur un modèle métrique ou corrigé avant de continuer.
3. La page **Post** du réglage a un choix **Program units**, **Millimeters** ou **Inches**. Il change la manière dont les nombres sont affichés et saisis, ainsi que l'unité du programme post-traité. Le modèle lui-même est toujours stocké en millimètres.
4. Un assemblage STEP qui déplace, tourne ou répète une pièce par ses occurrences est refusé, et le message nomme le corps. CamCraft n'applique pas encore les placements d'assemblage (#6707). Avant #6707, une telle pièce arrivait au mauvais endroit, ou en une seule copie. Demandez au fournisseur le modèle en une seule pièce, ou exportez-le depuis un programme de CAO en une seule pièce sans la structure d'assemblage.

## 2. L'orienter pour qu'il repose sur la table

Le modèle doit reposer avec sa face de montage vers le bas, sur la table de la machine.

1. Sélectionnez le modèle importé dans l'arborescence de l'explorateur pour ouvrir sa page **Model**. Les boutons **Turn X+ / X- / Y+ / Y- / Z+ / Z-** font tourner le modèle d'un quart de tour autour des axes du monde et s'appliquent aussitôt.
2. Pour tout autre angle, saisissez **Tilt about X (roll)**, **Tilt about Y (pitch)** et **Turn about Z (yaw)** en degrés (et **X**, **Y**, **Z** pour le déplacer), puis appuyez sur **Apply**. Chaque changement est une étape d'annulation. (Les commandes de rotation et **Align WCS (3-2-1)** de **Setup > Origin** déplacent le système de coordonnées de travail du réglage, pas le modèle. Ne les utilisez pas pour redresser un montage.)
3. Regardez le modèle de dessus avant de continuer : la pièce doit être posée comme elle le sera sur la machine.

## 3. Le marquer comme montage

1. Dans l'arborescence de l'explorateur, ouvrez le menu du modèle et choisissez **Use as fixture** pour en faire un montage (ou **Stop using as fixture** pour l'annuler).
2. Un montage est contrôlé pour les collisions avec les trajectoires d'outil. Il n'est pas usiné : CamCraft refuse une opération dont la source est un montage.
3. Pour ajouter directement un montage depuis un fichier, ouvrez le nœud **Fixtures** du réglage et choisissez **Import fixture…**.

## 4. Le placer sur la machine

1. Ouvrez **Setup > Setups**, trouvez le montage dans la section **Fixtures** et choisissez **Locate part…** sur sa ligne.
2. Choisissez de une à trois coïncidences : une face ou un sommet de la pièce, puis la face ou le sommet du montage sur lequel elle repose. Les coïncidences typiques sont un fond, un mors fixe et une butée (trois points, 3-2-1).
3. Réglez un décalage en millimètres ou une rotation en degrés si nécessaire, puis choisissez **Apply locate**. CamCraft refuse un placement qui met la pièce à l'intérieur du montage et en donne la raison.
4. Le même placement peut être lancé depuis la ligne **Locate in fixture** de la pièce, sur la page du modèle.

## 5. L'enregistrer dans la bibliothèque et le réutiliser

1. Sur le nœud **Fixtures** du réglage, choisissez **Save fixture to library…**. CamCraft demande avant de remplacer une entrée du même nom.
2. Dans un autre réglage ou document, ouvrez le nœud **Fixtures** et choisissez **Insert from library…**, puis sélectionnez l'entrée.

## 6. Limites à connaître

- **Ouverture des mors non réglable.** Un modèle d'étau d'un fournisseur a une seule ouverture de mors. Modélisez-le à l'ouverture que vous utiliserez, ou utilisez les étaux paramétriques intégrés (livrés dans les PR #802, #788).
- **Grille de trous de la plaque de montage.** Les plaques de montage intégrées placent les montages sur une grille de trous en une seule étape (livrées dans les PR #823, #819). Utilisez **Locate part…** pour placer un montage qui n'est pas sur une grille de plaque.
- **Vérifiez les dégagements.** Le modèle n'est exact que dans la mesure du fichier du fournisseur. Vérifiez le dégagement par rapport au matériel réel avant une première coupe.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=fr&commit=485ba2026fa8702e87091060be95f53cab10e857) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=fr&commit=485ba2026fa8702e87091060be95f53cab10e857).
