+++
title = "Dépannage"
description = "Trouvez le message affiché, découvrez ce qu'il signifie et comment résoudre le problème."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Cette page est organisée selon ce que vous voyez. Trouvez le message (ou son début ; les parties entre chevrons sont remplacées par votre opération, votre outil ou vos valeurs), lisez ce qu'il signifie, puis appliquez la solution. Pour les règles à l'origine des refus, voir [Lire un refus](@/guide/reference/refusals.md).

## L'application n'ouvre pas de fenêtre

### `no GPU adapter could render to this window`

**Signification.** CamCraft dessine avec la carte graphique, et aucun des adaptateurs essayés n'a pu afficher dans la fenêtre. Le message indique ensuite ce qui a été essayé et ce qui a été ignoré.

**Causes.** Un pilote graphique ancien ou absent ; un bureau à distance ou une machine virtuelle sans GPU ; un pilote qui ne fonctionne qu'avec un seul backend graphique.

**Solution.**
1. Mettez à jour le pilote graphique et redémarrez l'application.
2. Choisissez un backend : démarrez CamCraft avec `--gpu-backend dx12`, `metal`, `vulkan` ou `gl`, ou donnez à la variable d'environnement `CAMCRAFT_GPU_BACKEND` l'une de ces valeurs. L'option de ligne de commande l'emporte sur la variable.
3. Si la carte utilisée n'est pas la bonne, désignez celle que vous voulez avec `--gpu <part of its name>` (ou `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Signification.** Le backend demandé n'est pas l'un des quatre. CamCraft le refuse en le nommant, au lieu d'en choisir un autre sans le dire.

**Solution.** Corrigez l'orthographe dans `--gpu-backend` ou `CAMCRAFT_GPU_BACKEND`. Une option sans valeur (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) est refusée de la même manière : donnez-lui-en une.

## Le bureau se fige ou redémarre à l'ouverture de CamCraft (Linux, deux GPU)

**Signification.** Vous avez plusieurs cartes graphiques, et CamCraft a dessiné sa fenêtre sur une carte dédiée à laquelle aucun écran n'est branché, alors que vos écrans sont sur l'autre carte (souvent celle intégrée au processeur). Certains bureaux Wayland ne parviennent pas à récupérer l'image d'une carte qui ne pilote aucun écran. Le problème a été observé avec KDE Plasma 6.8 et une carte Intel Arc sur un ordinateur de bureau : le bureau consigne `Vulkan device lost` et peut planter, ce qui ferme toutes les fenêtres ouvertes. D'autres programmes sur la même carte font de même, par exemple `vkcube` ; la cause est donc le bureau et le pilote graphique, et non CamCraft.

Le journal (`camcraft.log`) indique quelle carte a été utilisée. Lorsqu'une seconde carte était disponible, il contient aussi une ligne qui commence par `gpu: drawing on the discrete`.

**Solution.** Choisissez la carte sur laquelle vos écrans sont branchés :
1. Démarrez CamCraft avec `--gpu <part of its name>`, par exemple `--gpu "UHD Graphics 630"`, ou donnez à `CAMCRAFT_GPU` le même texte. Les noms figurent dans les lignes `gpu: seen` du journal.
2. Ou exécutez-le via X11 au lieu de Wayland, ce qui conserve la carte dédiée : `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Le calcul sur GPU se replie sur le CPU

Le journal peut signaler `uncaptured GPU error` ou `GPU compute device lost`. Le périphérique de calcul partagé reste alors désactivé jusqu'à la fin du processus. CamCraft conserve la cause du premier échec, la consigne une seule fois et utilise la voie CPU pour les calculs ultérieurs de coupe du brut. Il ne recrée pas à plusieurs reprises le périphérique de calcul défaillant.

Pour démarrer avec le calcul désactivé, définissez `CAMCRAFT_GPU_COMPUTE=off` avant de lancer CamCraft. Cela ne sélectionne pas l'adaptateur qui dessine la fenêtre. Le repli du calcul ne permet pas de se remettre de toutes les défaillances du pilote graphique : si la fenêtre ne peut pas s'afficher, suivez les étapes de dépannage de la fenêtre ci-dessus. Le repli sur le CPU ne contourne pas la vérification et n'établit pas la sécurité de la machine.

## Post-traitement

Tous ces messages apparaissent dans la fenêtre **Post refused** ; rien n'a été écrit dans le fichier.

### `no operations to post`

**Signification.** Le document n'a aucune opération à écrire.

**Solution.** Ajoutez une opération, puis générez-la et relancez le post-traitement.

### `no operations to post: every operation is suppressed`

**Signification.** Il y a des opérations, mais toutes sont désactivées : le programme serait donc vide.

**Solution.** Réactivez les opérations qui doivent figurer dans le programme.

### `<operation>: no toolpath yet - generate it first`

**Signification.** L'opération n'a jamais été générée : il n'y a donc rien à post-traiter.

**Solution.** Sélectionnez l'opération et cliquez sur **Generate**, puis relancez le post-traitement.

### `<operation>: inputs moved since generation - regenerate before posting`

**Signification.** La trajectoire d'outil de l'opération n'est plus à jour. Le modèle, le brut, l'outil, le décalage d'origine ou les réglages propres à l'opération ont changé après sa génération. La page de l'opération affiche le même état, `Stale`, avec sa raison.

**Solution.** Sélectionnez l'opération et cliquez sur **Generate**. Pour trouver toutes les opérations périmées, cherchez `Stale` sur les pages des opérations. Un outil de même nom chargé depuis un fichier de tableau d'outils rend aussi périmées les opérations qui l'utilisent : régénérez-les.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Signification.** L'outil avec lequel l'opération a été construite a été supprimé, n'est plus un outil ou ne peut pas couper ce type d'opération (le message précise ce dont l'opération a besoin). Une régénération n'y changerait rien : le post-traitement est donc bloqué, et le message cite le nom en cause.

**Solution.** Ouvrez l'opération, choisissez un outil adapté dans son onglet Geometry (ou ajoutez de nouveau l'outil), puis cliquez de nouveau sur **Generate**.

### `<operation>: tool <n> is not in the library`

**Signification.** Le numéro d'outil de l'opération n'est pas dans le tableau d'outils du document.

**Solution.** Ajoutez l'outil, ou choisissez-en un autre pour l'opération, puis régénérez.

### `post blocked - <operation>: <n> warning(s): ...`

**Signification.** Les contrôles propres à l'opération ont détecté un élément dangereux dans sa trajectoire d'outil. Les mouvements signalés sont marqués dans la fenêtre d'affichage. Les rubriques ci-dessous expliquent les avertissements courants.

**Solution.** Lisez les avertissements, corrigez le réglage ou la géométrie que chacun désigne, puis régénérez.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Signification.** La simulation du programme complet a détecté de la matière enlevée à la pièce, dans un certain nombre de cellules de la grille, avec la profondeur la plus grande et son emplacement.

**Causes.** Une surépaisseur de matière trop faible ou négative ; un outil trop gros pour un angle ; un brut ou un modèle mal placés l'un par rapport à l'autre ; la trajectoire d'outil d'une opération précédente qui coupe dans la surface de finition.

**Solution.**
1. Lancez **Simulate** et **Deviate** pour voir à quel endroit.
2. Corrigez l'opération qui coupe à cet endroit (vérifiez sa surépaisseur de matière, son outil et ses profondeurs) et régénérez-la.
3. Relancez le post-traitement.

### `stock sim did not judge this program: ...`

**Signification.** La simulation du brut n'a pas pu vérifier le programme : CamCraft ne peut donc pas affirmer qu'il est sûr. Lorsqu'aucun autre contrôle ne couvre non plus les opérations, le post-traitement est refusé au lieu d'être accepté sans avoir été jugé.

**Solution.** Lisez la raison indiquée après les deux-points. Les raisons typiques sont un brut manquant (voir la rubrique `no stock yet` ci-dessous) ou une opération sans résultat à jour : définissez le brut, régénérez les opérations nommées et relancez le post-traitement.

### `<operation> carries no generator-time verify verdict`

**Signification.** La trajectoire d'outil de l'opération a été générée sans le contrôle de sécurité exécuté à la génération : rien ne l'a donc jugée.

**Solution.** Régénérez l'opération.

## Des opérations deviennent périmées après une mise à jour

Une nouvelle version peut corriger un défaut dans un générateur de trajectoires d'outil. Lorsqu'une telle correction modifie la trajectoire d'outil, chaque trajectoire d'outil en cache qu'un projet a enregistrée avant la correction apparaît une fois comme périmée. Générez de nouveau ces opérations avant de lancer le post-traitement. Ainsi, un ancien mouvement erroné ne peut jamais être post-traité sans que vous en soyez averti.

## Avertissements de vérification (collisions)

Ils s'affichent sur la page de l'opération et dans la fenêtre d'affichage, et bloquent le post-traitement.

### `shank/holder at move <n> collides with the uncut stock` (ou `... the part or an island`)

**Signification.** La queue ou le porte-outil de l'outil pénètre dans la matière lors de ce mouvement : l'outil est trop court pour la profondeur, ou le porte-outil est trop large pour l'espace disponible.

**Solution.** Utilisez un outil plus long ou davantage de porte-à-faux (**Tools**, porte-outil et longueur de l'outil), un porte-outil plus fin ou une profondeur de passe plus faible, puis régénérez.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Signification.** Le porte-outil s'approche de la pièce ou du brut non usiné à une distance inférieure à son dégagement.

**Solution.** La même que ci-dessus : davantage de porte-à-faux ou un porte-outil plus petit.

La simulation CN d'un programme externe (un programme que CamCraft n'a pas généré) lit elle aussi l'outil tel qu'il est monté : son porte-à-faux, son col dessiné et le corps de son porte-outil, jugés par rapport à la pièce, et non comme un simple cylindre. Ainsi, une collerette de porte-outil qui heurte la pièce dans un tel programme est signalée par la simulation comme un problème de corps, et n'est pas acceptée en silence.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Signification.** Un mouvement rapide traverserait le brut au lieu de passer au-dessus. Le mouvement est sous le plan de dégagement, ou il est dans le plan de dégagement et ce plan lui-même est à l'intérieur du brut. Dans le second cas, l'opération porte aussi la note `Clearance in stock: ...` avec les hauteurs.

**Solution.** Relevez la hauteur de dégagement dans l'onglet Heights de l'opération jusqu'au sommet du brut ou au-dessus, puis régénérez. Dresser le brut vers le bas dans une opération précédente ne corrige pas un plan de dégagement situé à l'intérieur du brut : le premier mouvement de l'opération doit toujours passer au-dessus du brut tel qu'il était au départ (voir la rubrique sur le premier mouvement rapide ci-dessous).

La simulation CN d'un programme post-traité ou externe coupe le brut dans l'ordre du programme et juge chaque mouvement rapide par rapport au brut que laissent les mouvements précédents ; un mouvement rapide dans du brut pas encore coupé y est donc détecté aussi. Un mouvement rapide que le contrôle n'a pas pu atteindre dans les limites de son budget affiche "rapid move <n> was not judged (station budget spent)". Ce n'est pas une réussite.

### `tool meets the part on rapid move <n>`

**Signification.** L'outil, sa queue ou son porte-outil touche la pièce finie lors d'un mouvement rapide. Le mouvement peut être une montée ou une descente, et pas seulement une traversée. Il ne s'agit pas du message sur le brut ci-dessus : le plan de dégagement peut être correct. Les diagnostics présentent les mouvements rapides dans la pièce dans leur propre groupe, à part des mouvements rapides dans le brut, chacun avec son numéro de mouvement. La commande MCP `verify` signale le type `rapid_in_part`. Ce constat bloque le post-traitement.

**Solution.** Sélectionnez le mouvement nommé dans la fenêtre de visualisation. Éloignez l'entrée ou le lien de la pièce, augmentez la hauteur de retrait ou de dégagement, ou utilisez un ensemble d'outil plus court ou plus fin. Régénérez ensuite.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Signification.** Après un changement d'outil, la machine ne sait pas où se trouve l'outil au-dessus de la table. Elle monte ou descend d'abord à la hauteur de dégagement, puis se déplace à cette hauteur jusqu'au début de l'opération. Ce mouvement peut passer au-dessus de n'importe quelle partie du brut ou de n'importe quel montage. (Le post-processeur Haas monte plutôt à la hauteur de sécurité de la machine lorsque le fichier machine en indique une, et redescend au début de l'opération. Le contrôle est le même.) Ici, la hauteur de dégagement `Z<h>` est inférieure au dessus du brut ou d'un montage (`Z<t>`), de sorte que le mouvement pourrait le heurter. Le contrôle prend en compte le brut entier tel qu'il était au départ et chaque montage du réglage, où qu'ils se trouvent, parce que l'endroit d'où vient l'outil n'est pas connu. Sur une opération inclinée (3+2), les hauteurs sont mesurées le long de l'outil incliné, à partir de l'origine du plan incliné.

**Solution.** Augmentez la hauteur de dégagement dans l'onglet Heights de l'opération au-dessus de `Z<t>`, puis régénérez. Cela vaut aussi pour une opération dans une poche qu'une opération précédente a déjà coupée : sa hauteur de dégagement doit tout de même passer au-dessus du brut tel qu'il était au départ, et au-dessus de chaque montage.

Le post-traitement et **Verify** refont ce contrôle avec les montages et le brut tels qu'ils sont maintenant, sans régénération. Un montage que vous ajoutez ou rehaussez après Generate est détecté au post-traitement, et un montage que vous écartez du premier mouvement ne bloque plus le post-traitement. Lorsque cette nouvelle lecture ne peut pas aboutir, ou ne peut pas juger la table de la machine, les verdicts du dernier Generate sont conservés, et la ligne de post-traitement le dit. La page de l'opération affiche le verdict du dernier Generate jusqu'à ce que l'opération soit de nouveau générée.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Signification.** Le même contrôle que dans l'entrée ci-dessus, sur une opération inclinée (3+2). Les hauteurs sont mesurées le long de l'outil incliné. `<h>` est la hauteur de dégagement telle que l'opération la définit, et `<t>` est le coin le plus haut du brut ou d'un montage, mesuré de la même façon. Le coin le plus haut se trouve du côté que l'inclinaison soulève ; il peut donc être plus haut que le dessus du brut lorsque le brut est à plat.

**Solution.** Augmentez la hauteur de dégagement dans l'onglet Heights de l'opération d'au moins `<d>` mm, puis régénérez.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Signification.** L'outil, le porte-outil ou un mouvement rapide heurte un étau, une bride ou un autre montage du réglage. Le contrôle prend l'outil tel qu'il est installé : le porte-à-faux, le col dessiné et le corps du porte-outil. La simulation CN d'un programme post-traité juge la même forme installée par rapport aux montages.

**Solution.** Déplacez ou redimensionnez le montage sur la page Fixtures du réglage, ou modifiez l'opération pour qu'elle reste à distance (un outil plus long, une autre approche), puis régénérez.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Signification.** Le réglage comporte un porte-pièce, et le contrôle des montages a été exécuté sans le carter de broche, parce que le fichier machine n'en indique aucune dimension (ou aucune machine n'est montée : la ligne dit alors "no machine is mounted"). L'outil, la queue et le porte-outil ont été contrôlés. CamCraft ne suppose jamais de dimension de carter. Le rapport de vérification et la simulation CN donnent tous deux cette ligne. C'est une ligne "not judged" (non jugé), et non une réussite.

**Solution.** Indiquez le diamètre et la longueur du corps de broche sur la tête de la machine (`body_diameter` et `body_length` dans le fichier `.mch`), ou montez une machine qui les indique, puis relancez la vérification. D'ici là, contrôlez sur la machine le dégagement entre le carter de broche et le porte-pièce.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Signification.** Le réglage comporte un porte-pièce, et le fichier machine n'indique que le nez de broche (`body_nose_only: true`). Le contrôle des montages a jugé l'outil, la queue, le porte-outil et le nez, mais pas la tête de broche, plus large, au-dessus du nez. Les fichiers Tormach PCNC 770 et PCNC 1100 donnent cette ligne : Tormach publie la dimension de leur nez, mais pas la forme complète de la tête. C'est une ligne "not judged" (non jugé), et non une réussite.

**Solution.** Contrôlez sur la machine le dégagement entre la tête de broche et un porte-pièce haut. Si vous connaissez la forme de votre tête, indiquez dans votre propre copie du fichier machine un corps qui la contient, et supprimez `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Signification.** Le vérificateur Envelope a contrôlé par rapport au solide du modèle les mouvements de coupe droits d'une fraise en bout plate ou d'une fraise torique en position verticale, à la recherche de surcoupes (les mouvements en arc ou inclinés sont d'office rejetés comme des surcoupes), mais il n'a pas mesuré le brut restant pour ces fraises. Il le mesure pour une opération 3D Finish Waterline à la profondeur de passe indiquée pour celle-ci ; vous y voyez encore cet avertissement lorsque le modèle a plus de faces que le contrôle n'en échantillonne, ou une face orientée vers le bas à l'intérieur des niveaux. La commande MCP `verify` le signale comme type `rest_unjudged`.

**Solution.** Comme un brut restant non mesuré n'est jamais considéré comme égal à zéro, cet avertissement bloque le post-traitement. Utilisez une fraise à bout hémisphérique pour les opérations de finition Envelope, ou vérifiez le mode de l'opération et le type d'outil avant le post-traitement.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Signification.** Une opération 3D Finish Waterline avec une fraise en bout plate ou une fraise torique laisse du brut hors de portée de la fraise : placée de façon à toucher le modèle à cet endroit, elle couperait dans une face voisine. La cause habituelle est un coin intérieur de rayon plus petit que celui de l'outil. Le nombre est la plus grande quantité de brut restant, mesurée à partir des coupes de cette opération. La commande MCP `verify` le signale comme type `rest_unformed`.

**Solution.** L'avertissement bloque le post-traitement, même lorsqu'une opération ultérieure doit usiner le coin. Utilisez un outil dont le rayon n'est pas plus grand que celui du coin.

## Limites de la machine

### `machine <name>: <n> limit problem(s): ...`

**Signification.** Le programme demande plus que ce que la machine montée déclare pouvoir faire. Chaque problème est nommé. En voici deux que vous verrez souvent :

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ou `below`) : la vitesse de broche est hors de la plage de la machine.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>` : un mouvement dépasse l'extrémité d'un axe.

**Causes.** Le programme est réellement hors de la plage de la machine, ou la valeur du fichier machine est fausse.

**Solution.**
1. Pour les rpm, modifiez la vitesse de broche de l'opération (ou celle de l'outil).
2. Pour une course, déplacez le décalage d'origine ou la pièce pour que le mouvement reste dans la course, ou choisissez une autre machine.
3. Si la valeur du fichier machine est fausse, corrigez-la dans l'éditeur de machine d'après le manuel de la machine.

## Brut, réglages et montages

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Signification.** L'opération a besoin d'un brut pour ses calculs et le réglage n'en a aucun.

**Solution.** Allez dans Setup > Stock et définissez le brut (voir [Réglages](@/guide/set-up/setups.md)), puis relancez la génération. La boîte de dialogue de l'étau dit la même chose en d'autres termes : un étau serre le brut, et non le modèle importé.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Signification.** L'étau et le brut présentent un recouvrement, de sorte que l'étau ne peut pas être placé.

**Solution.** Écartez l'étau du brut (ou corrigez la taille ou la position du brut sur la page Stock) et placez-le de nouveau.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Signification.** Une opération 2D Pocket, 2D Adaptive ou 2D Offset dont la source est le brut, autour de matière de la pièce conservée, ne peut placer la fraise nulle part dans la bande de brut une fois appliqués les limitations de zone et la surépaisseur de matière. Sur une bande rectangulaire entre le brut et la pièce, le message inclut `(minimum side width <w>)` ; pour les bandes courbes, concaves ou à plusieurs îlots, cette largeur est omise. Toutes les longueurs sont dans les unités du document.

**Solution.** Utilisez un outil plus petit, augmentez la marge de brut dans Setup > Stock, réduisez la surépaisseur de matière, ou bien coupez plutôt l'extérieur de la pièce avec un **2D Contour**.

## Outils

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Signification.** Un outil de tour n'a pas d'orientation de plaquette, de sorte que CamCraft ne peut pas savoir quel coin est palpé.

**Solution.** Ouvrez l'outil dans l'éditeur d'outils et réglez son orientation de tour sur le numéro de 1 à 9 qui correspond à la plaquette.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Signification.** Le porte-outil que vous avez dessiné, importé ou choisi dans la bibliothèque n'a pas été accepté. La raison suit. Pour un porte-outil de la bibliothèque, ce peut être `a Ø<d> mm shank does not fit - the holder takes <sizes>` ou `there is no holder '<name>' in the holder library` ; pour un corps d'outil, `the tool body reaches into the flutes`.

**Solution.** Choisissez un porte-outil qui accepte la queue de l'outil, ou corrigez le profil pour qu'il commence à l'extrémité de la queue, puis appliquez-le de nouveau. L'outil conserve son cylindre de porte-outil tant qu'un profil n'est pas accepté.

## Le programme n'est pas écrit

### `cannot write <path>: <reason>`

**Signification.** Le programme CN n'a pas pu être enregistré à l'emplacement que vous avez choisi. Rien n'a été post-traité.

**Causes.** Le dossier n'existe pas ou est en lecture seule, le fichier est ouvert dans un autre programme, ou le disque est plein.

**Solution.** Fermez le fichier là où il est ouvert, choisissez un dossier dans lequel vous pouvez écrire, puis relancez le post-traitement.

### `<operation>: no post resolved for its setup`

**Signification.** Le réglage de l'opération n'a pas de post-processeur.

**Solution.** Ouvrez la page Post du réglage et choisissez un post-processeur intégré, ou chargez un script de post-processeur `.cps` avec **Load post (.cps)**.

## Importation d'un modèle

### `file is empty`

**Signification.** Le fichier que vous avez choisi n'a aucun contenu.

**Solution.** Réexportez le modèle depuis votre programme de CAO et importez le nouveau fichier.

### `corrupt STL: <reason>` (aussi `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Signification.** Le fichier n'a pas pu être lu dans le format qu'annonce son extension. La raison après les deux-points indique où le problème s'est produit. Rien n'a été importé.

**Causes.** Un fichier tronqué par une copie ou un téléchargement qui a échoué ; un fichier renommé avec une autre extension ; une exportation qui a écrit autre chose qu'un modèle.

**Solution.** Réexportez depuis le programme de CAO et vérifiez que le fichier s'y ouvre.

### `STEP model not meshed: <reason>`

**Signification.** Le fichier STEP a été lu, mais CamCraft n'a pas pu créer, pour l'un des corps, un maillage qui reste dans la tolérance d'importation. La raison nomme le corps et ce qui a arrêté le maillage. Rien n'a été importé : un maillage hors de sa tolérance n'est jamais utilisé pour une trajectoire d'outil.

**Causes.** Le plus souvent une limite du mailleur, et non un défaut du fichier. Par exemple, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` indique que le mailleur a cessé d'affiner la face 0 alors que ses triangles s'écartaient encore de 0.27 mm de la surface, et que l'importation exige 0.005 mm. D'autres raisons nomment un corps trop grand pour la tolérance, ou un maillage qui ne se ferme pas.

**Solution.** Pour une face ou une arête signalée `capped`, exportez de nouveau cette surface ou cette courbe sous une forme plus simple (par exemple en B-spline de degré 3), ou importez un STL de la pièce. Pour les autres raisons, réexportez le modèle, ou importez un STL.

### Subdivision de courbe STEP refusée

**Signification.** Une arête ou une courbe de balayage est discontinue, produit des points non finis ou dépasse le budget d'évaluation limité. Le message nomme l'arête et la coque, ou la face balayée. CamCraft arrête cette importation au lieu de passer un temps illimité à la subdiviser.

**Solution.** Réparez ou réexportez la géométrie source. Un nœud de B-spline raccordé peut être valide ; un saut réel ne peut pas être rendu sûr par une tolérance grossière.

Une coque qui liste la même face plus d'une fois est refusée à la lecture de la coque, avant le maillage de toute face. Le message nomme la face, par exemple "face #53 is used twice" (la face est utilisée deux fois). Corrigez le modèle source ; n'élargissez pas une tolérance pour contourner ce refus.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Signification.** Une remarque, et non un refus. Un modèle surfacique (une nappe, et non un solide fermé) a deux faces dont les arêtes libres se longent sans être raccordées : une fissure à l'intérieur de la nappe. La remarque nomme chaque paire de faces une fois (les huit premières, puis "and N more" (et N de plus)) ainsi que l'écart le plus large. La nappe est importée comme auparavant. Une très grande nappe reçoit à la place "the free edges of the sheet were not checked for gaps between its faces" (les arêtes libres de la nappe n'ont pas été contrôlées pour détecter des écarts entre ses faces).

**Solution.** Si la fissure a de l'importance pour la trajectoire d'outil, raccordez ou cousez ces faces dans le programme de CAO et importez de nouveau le fichier.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Signification.** Un solide n'a pas pu être maillé de façon fermée, et CamCraft n'a pas pu nommer les faces qui restent ouvertes. Il refuse l'importation plutôt que de fournir un modèle avec un trou qu'aucun message ne signale.

**Solution.** Réparez ou réexportez le solide dans le programme de CAO.

### Importation STEP refusée pour un sommet écarté de ses arêtes

**Signification.** Après la réparation, le solide présente encore à une extrémité un écart supérieur à la limite d'importation. La limite est de 0.001 mm lorsque le fichier n'indique aucune tolérance ; un fichier qui en indique une obtient cette tolérance, dans la plage de 0.001 à 0.01 mm. Le refus indique la limite utilisée, et donne l'écart ainsi que les coordonnées, en millimètres, du sommet présentant le plus grand écart, par exemple `vertex (40.000000, 40.000000, 60.500000) mm`, pour que vous puissiez le trouver dans le programme de CAO.

**Solution.** Réparez ou réexportez le modèle à ce sommet.

Certains fichiers sont lus avec moins de difficultés qu'auparavant. Un solide n'est plus refusé lorsque le noyau arrête une courbe construite sur une face à un écart d'arrondi avant son arête (une arête elliptique Fusion sur un rayon d'angle). Un fichier dont les arêtes courbes s'écartent de leurs surfaces et qui indique une tolérance peut être maillé une nouvelle fois avec une tolérance plus grossière que celle demandée, dans la mesure permise par les écarts de ses arêtes. Ce modèle a une fidélité réduite, et les contrôles le traitent comme tel ; un fichier qui ne peut pas être maillé même dans ces conditions est refusé, et le message indique la tolérance demandée. Annuler une lecture STEP interrompt désormais aussi la lecture en cours de construction des courbes d'une face comportant de nombreuses arêtes.

### Le modèle '<model>' a été `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Signification.** Le modèle a été chargé pour inspection, mais une coque STEP fermée présente des parois manquantes après le maillage. La page du modèle et l'état de l'importation nomment le trou. Toute opération sur le modèle est refusée au post-traitement, car aucun contrôle de sur-usinage par rapport à ce modèle n'est fiable.

**Solution.** Réexportez le modèle ou importez un STL sain. Un budget de facettes plus élevé agit sur les surfaces grossières, et non sur ces parois manquantes. Les importations de corps d'outil et de montage refusent toujours de telles coques au lieu de les charger incomplètes.

### `unsupported file type: <ext>`

**Signification.** CamCraft lit les fichiers STEP, STL et OBJ ; cette extension n'est aucune de celles-là.

**Solution.** Exportez le modèle en STEP (le meilleur choix, il conserve les surfaces exactes), STL ou OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Signification.** Les fichiers IGES (`.iges`, `.igs`) et les fichiers de CAO natifs (par exemple `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) sont refusés avec un message qui les nomme : CamCraft n'a pas de lecteur pour eux. L'application de bureau comporte une ligne **cadmpeg program** dans **Settings > Tools and import** pour un convertisseur de fichiers natifs vers STEP, mais aucun format natif n'est encore converti par ce moyen. Dans la version navigateur, les mêmes fichiers sont refusés avant le début de l'importation.

**Solution.** Réexportez le modèle au format STEP depuis votre programme de CAO.

### `model exceeds the import limit`

**Signification.** Le modèle a plus de facettes qu'une importation ne peut en contenir.

**Solution.** Exportez un maillage plus grossier, ou un fichier STEP (il est tessellé selon un budget à l'importation).

### `imported mesh contains non-finite coordinates`

**Signification.** Le fichier contient une coordonnée qui n'est pas un nombre, le modèle n'est donc pas fiable.

**Solution.** Réparez ou réexportez le modèle dans le programme de CAO.

### `the STEP file states no length unit`

**Signification.** Le fichier STEP n'a aucune unité de longueur dans ses contextes d'unités. CamCraft ne lit pas le modèle avec une unité devinée, car une mauvaise supposition rend la pièce 25.4 fois trop grande ou trop petite.

**Solution.** Dans l'application de bureau, choisissez l'unité dans la question **Length unit** que l'importation affiche. Un script ou un client MCP importe de nouveau le fichier avec `units` réglé sur `"mm"` ou `"in"`. Pour un porte-outil ou un montage, exportez de nouveau le fichier en indiquant son unité. CamCraft ne conserve pas la réponse : la prochaine importation du fichier, y compris celle qui suit une modification d'un fichier lié, pose de nouveau la question.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Signification.** Un fichier STEP déclare plusieurs unités de longueur et elles ne concordent pas. CamCraft le refuse plutôt que de deviner l'échelle de votre pièce.

**Solution.** Réexportez le fichier STEP avec une seule unité de longueur. Un fichier en pouces qui arrive 25.4 fois trop petit ou trop grand a été exporté sans unité indiquée : vérifiez la taille sur la page du modèle et réexportez en millimètres.

### Un maillage d'usinage est refusé ou recalculé

Un maillage d'usinage est la surface que lisent les contrôles de sur-usinage. Si son écart mesuré par rapport au modèle dépasse la tolérance demandée, CamCraft le recalcule une fois avec une corde réduite de moitié, en conservant tous les critères d'acceptation, et consigne la corde plus fine dans le rapport de maillage. L'écart sur les faces spline et de révolution est mesuré par projection orthogonale, et la borne couvre la surface entre les points d'échantillonnage, et pas seulement ces points. Un maillage dont la borne dépasse encore la tolérance est refusé par un message qui le nomme. Réexportez un modèle avec des faces plus simples, ou n'acceptez une tolérance plus large que si la pièce le permet.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Signification.** Le modèle STEP a été tessellé plus grossièrement que le plafond habituel afin de respecter le budget de facettes, et la page du modèle l'indique.

**Solution.** Si vous avez besoin de contrôles plus serrés, augmentez le **STEP facet budget** sur la page du modèle et importez de nouveau. Lorsqu'une face a atteint le plafond d'évaluations de l'affinage, ou qu'une face courbe n'a pas pu être mesurée, un budget plus élevé n'aide pas : exportez de nouveau le modèle, ou importez un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Signification.** Les contrôles de sécurité de l'opération exigent un modèle plus fin que celui importé ; le post-traitement est donc bloqué plutôt qu'autorisé sans avoir été contrôlé. Une forme voisine se termine par `imported too coarsely to verify; re-import with a larger STEP facet budget`. Deux autres formes nomment leur cause : `imported too coarsely to verify because a face hit the refinement evaluation cap` et `imported too coarsely to verify because a curved face could not be measured`. La cause est conservée avec le modèle à travers les modifications, les annulations et le fichier de projet.

**Solution.** Faites ce que dit le message. Pour la forme générale, réimportez le modèle avec un **STEP facet budget** plus élevé, puis régénérez. Pour le plafond d'évaluations ou une face courbe non mesurée, un budget plus élevé n'aide pas : exportez de nouveau le modèle depuis votre programme de CAO, ou importez un STL, puis régénérez.

## Tournage

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Signification.** Une opération de tournage a reçu un outil qui n'est pas une plaquette de tournage. La même formulation vaut, avec leur nom en tête, pour Ébauche de profil, Finition de profil, Chanfreinage, Tournage de cône et Tournage multipasse.

**Solution.** Choisissez une plaquette de tournage dans l'onglet Geometry de l'opération.

### `the part's axis of revolution is not the lathe spindle: ...`

**Signification.** La pièce est inclinée, ou décentrée par rapport à l'axe de la broche : tournée telle qu'elle est postée, on couperait donc une conicité ou un excentrique. Le message indique l'inclinaison et le décalage.

**Solution.** Alignez l'axe de la pièce avec l'axe Z du repère global et placez le décalage d'origine sur la broche, comme l'indique le message, puis régénérez.

### `a Plasma Profile operation cannot be posted through a lathe post` (également pour Probe)

**Signification.** Un post-processeur de tour fait tourner la pièce à la vitesse de l'outil ; une opération qui n'est pas une opération de tournage serait écrite de façon erronée. Un message commençant par `a <kind> operation would be posted on the work spindle` correspond au même refus pour une opération de fraisage.

**Solution.** Postez-la avec le post-processeur de sa propre machine, coupez-la avec un outil motorisé en axe C lorsque la machine en dispose, ou désactivez l'opération.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Signification.** L'outil de l'opération n'est pas une torche.

**Solution.** Choisissez un outil de type torche ; son diamètre est la largeur de la saignée.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Signification.** Une opération plasma n'a pas de trajectoire d'outil : les contrôles de l'ordre de coupe et de la saignée n'avaient donc rien à évaluer.

**Solution.** Sélectionnez l'opération, cliquez sur **Generate**, puis postez de nouveau.

### `the 3D stock sim does not run for plasma`

**Signification.** Ce n'est pas un échec : le rapport indique qu'une torche est évaluée par les règles plasma (ordre de coupe, croisement de saignée, etc.) et non par la simulation 3D du brut.

**Solution.** Aucune ; si les règles plasma refusent le programme, le post-processeur nomme le problème.

## Signaler un problème ou demander une fonctionnalité

Ouvrez **Report an issue** dans le bandeau d'état, à côté de **Debug info**. Saisissez un titre court, puis choisissez **Report a bug** ou **Request a feature**. CamCraft ouvre dans votre navigateur une issue GitHub préremplie. Le titre, les informations de diagnostic et l'étiquette de bug ou d'amélioration sont renseignés. Ajoutez ce qui s'est passé et les étapes pour le reproduire, puis envoyez l'issue dans GitHub. L'ouverture du navigateur ne l'envoie pas à votre place.

Le même bouton demande une capture d'écran de toute la fenêtre de l'application et la copie dans le presse-papiers. Collez l'image dans la description de l'issue GitHub. La ligne d'état confirme la copie ou signale qu'aucune capture d'écran n'est arrivée. Consultez d'abord les issues ouvertes pour éviter un doublon. Si CamCraft ne peut pas relire l'image de la fenêtre, la ligne d'état le signale et ne reste pas sur la copie en cours. Le rapport texte complet est conservé.

## Paramètres de connexion d'AI Chat

Ouvrez **AI Chat** depuis **View > Panels**. Choisissez un **Provider** et un **Model**. Les versions de bureau prennent en charge Anthropic, OpenAI (modèles ChatGPT), Gemini et Ollama. Tous les préréglages locaux du panneau utilisent Ollama. Le panneau n'a pas de champ pour le point de terminaison. Pour les autres environnements d'exécution et les agents externes, consultez le [guide de l'IA](../../automate/ai/). Les clés cloud proviennent d'abord de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ou `GEMINI_API_KEY`, puis du trousseau du système d'exploitation. Utilisez **Set API key...** dans le panneau pour enregistrer une clé dans le trousseau du système d'exploitation ; les clés ne sont enregistrées ni dans le projet ni dans les préférences.

**Offline only** (dans **Settings > AI**) est mémorisé d'une exécution à l'autre et n'autorise que les points de terminaison de bouclage (loopback) sur cet ordinateur. Désactivez-le pour utiliser un fournisseur cloud. Un point de terminaison HTTP non chiffré et non local est refusé. Ceci n'est qu'une brève indication sur la connexion ; consultez le [guide de l'IA](../../automate/ai/) pour les étapes complètes de mise en place.

## Pas encore couvert

Les refus liés à l'électro-érosion à fil et par enfonçage ne figurent pas encore sur cette page. Si vous rencontrez un message qui n'y est pas, [signalez-le](https://github.com/NeoTech/Camcraft/issues) en joignant le texte et, si vous le pouvez, le fichier de projet.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
