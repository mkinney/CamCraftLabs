+++
title = "Votre première pièce à la défonceuse"
description = "Programmez une pièce en panneau sur la Sienci AltMill 4x4 (grblHAL) et préparez la sortie pour les défonceuses d'atelier RichAuto DSP A11."
weight = 5
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Ce guide parcourt un travail de défonceuse CNC sur panneau, du réglage du brut jusqu'à un fichier `.nc` vérifié, avec le profil machine **Sienci AltMill 4x4** de CamCraft et le post-processeur **grblHAL** intégré (`assets/posts/grblhal.cps`), et il ajoute des notes d'atelier pour les défonceuses **RichAuto DSP A11** à pupitre portatif.

Projet d'accompagnement dans le dépôt : `examples/first-router-part.camproj` (plaque de support `140 × 100 × 12 mm` centrée sur un brut en panneau `200 × 160 × 12 mm`). Vous pouvez l'ouvrir dans l'application avec **Open**, ou l'exécuter sans interface graphique à l'aide du [guide de la CLI](@/guide/automate/cli.md) :

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Pas à pas : d'un dessin 2D à un programme de défonceuse

Les sections ci-dessous parcourent en détail la pièce du projet d'accompagnement. Les mêmes étapes s'appliquent à toute pièce en panneau découpée d'après un dessin 2D :

1. **Préparez le panneau et la machine.** Chargez votre machine de défonçage (par exemple **Tormach 24R** ou **Sienci AltMill 4x4**), définissez un brut **Box** correspondant à l'épaisseur et aux cotes de votre panneau sur la page **Stock**, puis importez votre profil DXF 2D sur le dessus du brut.
2. **Coupez le contour avec des pattes de maintien.** Ajoutez une opération **2D Contour** sur la chaîne du profil extérieur, choisissez une fraise en bout plate (par exemple `EM-0400-2FL`) et, dans l'onglet **Passes**, réglez **Tab count**, **Tab width** et **Tab height** pour que la pièce reste maintenue au panneau lors de la passe du fond. Les pattes sont activées quand `Tab count` est supérieur à `0` ; il n'y a pas d'interrupteur distinct. Cliquez sur **Generate** et inspectez la trajectoire d'outil dans la fenêtre graphique.
3. **Post-traitez et faites une passe à vide.** Cliquez sur **Post** pour écrire le fichier G-code destiné à la commande de votre défonceuse. Faites toujours une passe à vide à sec au-dessus du panneau martyr avant de couper de la matière.

## Machine, brut en panneau et G54 au coin

1. **Sélectionnez le profil et le post-processeur de la défonceuse.** Ouvrez le sélecteur de machine et choisissez **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, broche `1200–24000 RPM`). Réglez le post-processeur sur **grblHAL** (`grblhal.cps`). Consultez [Machines](@/guide/check-and-post/machines.md) pour savoir comment CamCraft modélise les défonceuses sous le type de machine `mill`.
2. **Définissez le brut en panneau (`Setup > Stock`).** Utilisez un brut `Box` de `200 × 160 × 12 mm` autour du modèle de `140 × 100 × 12 mm`. Il reste ainsi une bordure de maintien de `30 mm` sur les quatre côtés pour des brides en périphérie, des vis en laiton ou du ruban adhésif double face sur votre panneau martyr en MDF.
3. **Modélisez les brides si elles se trouvent près d'une coupe.** CamCraft n'a pas encore de générateur dédié de panneau martyr, de table à dépression ou de brides pour les défonceuses : modélisez les brides réelles comme des montages (voir [Porte-pièce](@/guide/set-up/workholding.md)) ou gardez une hauteur de retrait suffisante au-dessus des têtes de fixation.
4. **Définissez un décalage d'origine au coin (`G54`).** Dans **Setup > Origin**, placez `G54` au **coin supérieur avant gauche** du brut en panneau (`X = -100`, `Y = -80`, `Z = 12` en coordonnées du document). Dans le G-code post-traité (`G54`), chaque coordonnée X/Y reste positive à l'intérieur de `0..200 mm × 0..160 mm`. Les profondeurs de coupe sont négatives par rapport au dessus du panneau : le contour atteint `-12 mm` et le foret atteint `-14.803 mm` pour déboucher (`1 mm` au-delà du diamètre plein, plus `1.803 mm` pour la pointe de foret à `118°`, sous le brut de `12 mm`). Cela correspond à une plaque de palpage Z de coin ou à une cale de point zéro posée sur le panneau. Consultez [Unités et coordonnées](@/guide/reference/units-and-coordinates.md) pour en savoir plus sur l'orientation du système de coordonnées pièce.

## Choix des outils (fraise en bout plate et foret)

Ouvrez **Setup > Tools** et ajoutez deux outils coupants du catalogue :

- **Fraise en bout plate (`EM-0600-4FL`) :** diamètre `6 mm`, rayon d'angle `0 mm`, longueur taillée `15 mm`, diamètre de queue `8 mm`, `9500 RPM`, avance `1800 mm/min`. Le bout plat coupe le fond de la poche et le profil extérieur avec le même outil. Comparez toujours la longueur taillée utile à l'épaisseur du panneau avant le contournage : ici, des goujures de `15 mm` dépassent avec de la marge l'épaisseur du panneau de `12 mm`, alors qu'un panneau de `18 mm` amènerait la queue de `8 mm`, plus large, contre la paroi non coupée du brut et provoquerait un refus pour portée insuffisante.
- **Foret (`DR-0600`) :** foret hélicoïdal de `6 mm` (longueur taillée `18 mm`, `7500 RPM`, avance `620 mm/min`) pour les quatre trous de fixation de `Ø6.2 mm` dans les coins. Le foret hélicoïdal perce les trous débouchants avant que les coupes de fraisage ne libèrent la pièce.

Sur le bois sec, le MDF ou le contreplaqué, réglez **Coolant = Off** dans chaque opération pour que le post-processeur n'active pas l'arrosage en fluide de coupe (`M8`). Consultez [Outils](@/guide/set-up/tools.md) et [Réglages](@/guide/set-up/setups.md).

## Ordre de coupe et opérations

Ordonnez les opérations de l'intérieur vers l'extérieur pour que le panneau environnant continue de maintenir la pièce rigide jusqu'à la toute dernière coupe (voir [Ordre des opérations](@/guide/check-and-post/order-of-operations.md) et [Opérations 2D](@/guide/operations/operations-2d.md)) :

1. **`Drill1` (onglet Drill > Drill).** Cliquez sur **Detect holes** sur `router-part` pour ajouter les quatre trous débouchants pendant que le panneau est entièrement intact. Laissez **Cycle** sur `Auto` (`grblhal.cps` génère un débourrage brise-copeaux `G73` quand un débourrage de `4 mm` est défini), **Clearance** sur `Top of stock + 15 mm`, **Retract** sur `Top of stock + 5 mm` et **Coolant = Off**. Les trous débouchants détectés comprennent un dépassement de `1 mm` au-delà du diamètre plein (plus la pointe de foret de `1.803 mm` à `118°`) sous le brut de `12 mm` : le fond de perçage post-traité est à `-14.803 mm` en `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` pour le premier trou). Contrôlez cette profondeur avant de lancer le foret.
2. **`2D Pocket1` (onglet 2D > Pocket).** Sélectionnez la face du fond de l'évidement central de `50 × 30 × 4 mm` avec `EM-0600-4FL`. Utilisez la stratégie `Waterline`, **Entry = Helix** (rayon d'hélice `1.2 mm`), une prise de passe latérale de `3 mm`, une profondeur de passe de `2 mm`, une avance de plongée de `400 mm/min` et **Coolant = Off**.
3. **`2D Contour1` (onglet 2D > Contour — en dernier, avec des pattes de maintien).** Sélectionnez les chaînes d'arêtes inférieures extérieures de `router-part` avec la même fraise en bout plate `EM-0600-4FL`, de sorte que `Drill` -> `Pocket` -> `Contour` ne demande qu'un seul changement d'outil manuel (`T1 M6` -> `T2 M6`) :
   - Conservez **Side = Outside** et la compensation de fraise **In computer** (`G40`).
   - Réglez **Top** sur `Top of stock (0 mm)`, **Bottom** sur `Bottom of stock (0 mm)` et **Stepdown** sur `4 mm` (trois passes en profondeur : `-4`, `-8`, `-12 mm`).
   - Dans l'onglet **Passes**, réglez les pattes de maintien : **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Lors de la dernière passe à pleine profondeur, la fraise franchit quatre pattes de `8 mm` sur le pourtour, de sorte que la ferrure finie reste fixée au panneau au lieu de se détacher et d'aller contre l'outil.

## Simuler, contrôler les dégagements et post-traiter en `.nc`

Cliquez sur **Simulate**, parcourez `Drill1` -> `2D Pocket1` -> `2D Contour1` avec le curseur et contrôlez **Deviate** :

- Vérifiez que le nombre d'entailles dans la pièce est de `0` et confirmez que les quatre pattes de maintien du pourtour restent reliées à la chute extérieure du panneau.
- De petits congés de raccordement intérieurs de `3 mm` restent non coupés dans les coins vifs à `90°` de la poche (surplus de matière laissé par une fraise en bout cylindrique de `6 mm`, et non une entaille dans la pièce).
- Contrôlez le dégagement à la fois pour le contour (Z à `-12 mm` en `G54`) et pour le débouchage du foret (Z à `-14.803 mm` : `1 mm` au-delà du diamètre plein, plus la pointe de foret de `1.803 mm` sous le brut de `12 mm`). Confirmez que le panneau martyr permet cette pénétration et que toutes les vis et autres fixations restent à l'écart des trajectoires de perçage et de contour sur toute leur profondeur de coupe.

Cliquez sur **Post** (avec **grblHAL** sélectionné) pour écrire `first-router-part.nc`. Un programme valide commence par l'en-tête métrique de `grblhal.cps`, remonte avec `G53 G0 Z0` avant chaque `T<n> M6`, exécute `G54`, le débourrage `G73` pour `Drill1`, une entrée en hélice pour `2D Pocket1`, des passes périphériques avec pattes pour `2D Contour1`, et se termine proprement par `G53 G0 Z0` / `M30` (et n'émet aucune ligne `G43`, `G49` ou `%`) :

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Refus courants avec les défonceuses

Plusieurs garde-fous protègent les travaux sur défonceuse avant l'écriture d'un fichier `.nc` (voir [Post-traitement et vérification](@/guide/check-and-post/posting.md) et [Référence des refus](@/guide/reference/refusals.md)) :

- **Compensation de fraise `G41` / `G42` :** `grblhal.cps` refuse la compensation par la commande (Control) ou d'usure (Wear) en la désignant nommément dans son message (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Laissez **In computer** sélectionné.
- **Taraudage rigide (`G84`) :** `grblhal.cps` refuse les cycles fixes de taraudage `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Hauteurs de dégagement ou de retrait manquantes / `AfterOperation::Home` :** `grblhal.cps` refuse une opération sans plan de dégagement ou de retrait indiqué, et refuse une action `Home` après une opération.
- **Limites de vitesse de broche :** les valeurs de RPM supérieures à `24000` (ou les valeurs négatives ou non finies) sont refusées au regard de la plage de la broche de `Sienci AltMill 4x4`.
- **Palpage avec grblHAL :** les opérations de palpage sont refusées par `grblhal.cps`.
- **Portée de la queue et collisions avec la table ou les montages :** les découpes profondes qui dépassent la valeur utile de `flute_len` avec une queue plus grosse, ou les trajectoires d'outil qui entrent en collision avec les montages ou les limites de course en Z, échouent à la vérification et empêchent le post-traitement.

## Défonceuses d'atelier avec RichAuto DSP A11

CamCraft fournit le post-processeur dédié `richauto.cps` pour **RichAuto DSP A11**. Il écrit des fichiers métriques `.mmg`. Les profils machine Laguna et Grizzly ne sont pas encore fournis ; configurez et contrôlez un fichier machine pour votre défonceuse. Le programme grblHAL ci-dessus n'est pas un programme RichAuto.

Par défaut, le post-processeur RichAuto produit un seul outil par programme. Un changement manuel au sein d'un programme exige l'option de post-processeur `ReadT`, un boîtier de commande portable réglé sur Read T et un fichier machine qui déclare les changements d'outil manuels. Suivez ces pratiques de préparation de la commande, tirées des manuels opérateur OEM publics de RichAuto DSP A11 :

- **Formatage de la clé USB (`FAT16` / `FAT32`) et noms de fichiers `8.3` :** formatez la clé USB en **`FAT32`** (ou `FAT16` ; les clés de `2–8 GB` sont généralement les plus fiables — évitez exFAT et NTFS) et nommez chaque fichier avec un nom strictement au format **`8.3`**, en majuscules ASCII et sans espaces (par exemple `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copiez les programmes de plus de quelques centaines de kilooctets de `U-Disk` vers la mémoire interne du DSP (`512 MB`) avant d'appuyer sur Start, pour qu'une déconnexion USB ne puisse pas bloquer le mouvement en pleine coupe.
- **Vérifiez `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`) :**
  - Réglez **`AbsCntr = Off`** pour que les centres d'arc incrémentaux (`I`/`J`, conformes à `G91.1`) soient utilisés, au lieu d'interpréter `I`/`J` comme des coordonnées de centre en absolu, ce qui déforme les petits arcs en grands cercles.
  - Contrôlez `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` et `Ign G40` par rapport au câblage de votre défonceuse avant de couper le brut.
- **Étalonnez votre palet de palpage Z (`C.A.D Thickness`) :** mesurez au pied à coulisse la hauteur en millimètres du palet de palpage en aluminium ou en laiton et enregistrez cette valeur exacte dans **`MENU -> Machine Setup -> C.A.D Thickness`**. Déplacez manuellement X et Y jusqu'au coin avant gauche de votre panneau (`G54` `(0, 0)`) et appuyez sur **`XY→0`** pour définir l'origine pièce en X/Y. **`ORIGIN/OK`** revient à l'origine pièce existante ; il ne définit pas l'origine. Consultez le [manuel OEM RichAuto A11, sections 2.3 et 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Posez le palet à plat sur la surface du panneau sous l'outil (fixez la pince de masse si nécessaire) et appuyez sur **`ON/OFF + MENU`** pour définir automatiquement le point zéro en Z (ou faites l'affleurement avec une feuille de papier comme cale et mettez Z au point zéro manuellement).
- **Utilisez un fichier `.mmg` par outil avec les réglages par défaut du post-processeur.** Désactivez dans CamCraft les opérations de l'autre outil, sélectionnez le post-processeur RichAuto DSP A11 et post-traitez un fichier à **outil unique** par fraise ou foret : `DRILL1.MMG` pour `DR-0600`, puis `MILL1.MMG` pour `EM-0600-4FL`. Contrôlez dans le programme et dans les réglages du boîtier de commande portable l'origine pièce et le dégagement voulus avant une **passe à vide** au-dessus de la pièce à usiner. Les conditions d'un changement manuel au sein d'un même programme sont indiquées ci-dessus.

## Liste des captures d'écran

La capture de l'interface en mode sans affichage (headless) est disponible. Les images suivantes du guide restent à capturer et à contrôler :

- Boîte du brut (`200 × 160 × 12 mm`), modèle de la ferrure et origine `G54` à l'avant gauche
- Rampe hélicoïdale de `2D Pocket1` et passes waterline concentriques à l'intérieur de l'évidement central
- Trajectoire périphérique de `2D Contour1` montrant les quatre pattes de maintien de `8 mm` lors de la dernière passe
- Vue `Simulate` + `Deviate` de l'enlèvement de matière sur la ferrure finie avec ses pattes

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
