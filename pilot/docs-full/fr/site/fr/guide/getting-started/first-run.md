+++
title = "Premier lancement"
description = "La fenêtre, le ruban et une première trajectoire d'outil."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## L'essayer d'abord dans le navigateur

Lorsque la version publiée de ce site propose une version navigateur, [CamCraft dans le navigateur](@/app.md) l'ouvre sans rien à installer (il faut un navigateur avec WebGL2 : un Chrome, Firefox, Edge ou Safari récent), ce qui vous permet de découvrir la fenêtre décrite ci-dessous ; si ce n'est pas le cas, cette page le signale, et la page d'accueil indique ce qu'il en est. La version navigateur ouvre un modèle ou un projet avec le sélecteur de fichiers du navigateur. Save et Save As téléchargent le projet. Post télécharge le programme lorsque Output est réglé sur un seul programme combiné ; un fichier par opération est refusé. La fiche de réglage, la liste des outils, le STL du brut usiné et l'export de la bibliothèque d'outils se téléchargent eux aussi sous forme de fichiers. Les commandes de fichiers qui exigent un dossier ou un sélecteur dont le navigateur ne dispose pas encore (fichiers récents, fichiers de thème, fichiers de montage et bibliothèque de montages, ainsi que quelques exports comme le fichier d'inspection Agie, le DXF de profil et les fichiers de porte-outil) sont grisées, ou refusées avec la raison indiquée sur la ligne d'état. Pour un travail réel, installez une [version de bureau](@/guide/getting-started/install.md).

## La fenêtre

Les raccourcis de cette page sont écrits avec Ctrl. Sous macOS, appuyez sur Cmd à la place (Cmd+N, Cmd+O, etc.) : CamCraft les y associe à la touche Commande.

- **La barre d'application** est la bande sombre tout en haut. À gauche, elle contient le nom CamCraft et les menus **File**, **Edit**, **View**, **Operations**, **Window** et **Help** ; puis les actions rapides **Save**, **Undo** et **Redo**, le bouton **Home** (la page de démarrage, ci-dessous) et un onglet pour le document ouvert, avec un bouton de fermeture. À droite se trouvent **Donate**, **Feedback**, **Help** et **Settings**. Chaque menu est construit à partir de la même table de commandes que le ruban : une commande ne figure donc que dans un seul menu, et une ligne qui ouvre une boîte de dialogue se termine par "…". **Operations** répertorie Setups, Stock et Origin, un sous-menu pour chaque section d'opérations, Generate, ainsi que Simulate, Paths et Deviate. **View** contient le sous-menu **Panels** (afficher ou masquer les volets du navigateur, des propriétés, des machines et AI Chat, dispositions de panneaux, réinitialisation de la disposition) et le sous-menu **Theme** (les thèmes, **Browse…** et les modes pour la vision des couleurs). Lorsque la fenêtre est trop étroite, les menus qui ne tiennent pas passent derrière un menu **More**.
- **Le ruban** est une carte située sous la barre d'application. Ses onglets suivent l'ordre du travail : **Setup**, un onglet pour chaque section d'opérations que la machine peut exécuter, **Simulate** et **Post**. Une machine de fraisage a les onglets Setup, 2D, 3D, Drill, Multi-axis, Simulate et Post ; un tour a Setup, Drill, Turn, Simulate et Post. L'ouverture d'une opération sélectionne l'onglet de sa section. Chaque groupe porte son nom sous ses boutons (sur l'onglet Setup : File, Setup, Edit et View ; sur un onglet de section : Create, Toolpath, Inspect et Output ; sur Simulate : Playback, Stock et View ; sur Post : Output et File). Cliquez sur le nom d'un groupe pour ouvrir un menu de toutes les commandes du groupe. Dans une fenêtre d'au moins 800 points de haut, les boutons portent des libellés ; dans une fenêtre plus basse, la rangée n'affiche que des icônes, et l'infobulle de chaque bouton indique sa commande. Dans une fenêtre étroite, les boutons rétrécissent, puis un groupe se replie en un seul bouton, puis dans le menu **»** à la fin de la rangée ; aucune commande n'est supprimée. Les touches Left et Right permettent de passer d'un onglet à l'autre.
  - **Setup:** le groupe File contient {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importer un modèle, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (un projet, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) et **Save As** (Ctrl+Shift+S). Le groupe Setup contient {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (le décalage d'origine) et {{ <icon name="tools" /> }} **Tools**. Le groupe Edit contient **Undo** (Ctrl+Z) et **Redo** (Ctrl+Y). Le groupe View contient **Panels** et **Theme**. **Panels** affiche ou masque Browser, Properties, Machines et AI Chat. **Panel setups...** enregistre des agencements de panneaux ; **Reset layout** rétablit la disposition par défaut.
  - **Le mode machine** (Milling, Turning, Mill-turning : fraisage, tournage, fraisage-tournage) est un bouton unique à gauche de la rangée d'onglets. Cliquez dessus, puis sur une ligne, pour changer d'espace de travail.
  - **Les onglets d'opérations** dépendent du mode machine. Le fraisage comporte **2D**, **3D**, **Drill** et **Multi-axis** ; un tour comporte **Turn**. Le groupe Create répertorie les opérations. Faites un clic droit sur une opération pour l'épingler (jusqu'à quatre épingles). Le groupe Toolpath contient {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) et **Delete**. Inspect contient {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) et {{ <icon name="act-frame-all" /> }} **Frame** (F). Output contient **Post** (Ctrl+P).
  - Un onglet de section affiche ses opérations sur une rangée. Si l'onglet est trop étroit, les dernières se replient derrière un bouton **More** qui les répertorie toutes. Une opération grisée en indique la raison dans son infobulle.
  - **Simulate:** lisez la trajectoire de l'outil avec **Simulate**, comparez le brut usiné avec **Deviate**, affichez **Paths**, ou cadrez la scène avec **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** écrit le programme ; **Save** et **Save As** enregistrent le projet.
  - **Search commands** est le champ à l'extrémité droite de la rangée d'onglets. Appuyez sur **S** (lorsqu'aucun champ de texte n'a le clavier) ou cliquez dessus, saisissez une partie d'un nom, d'un onglet, d'un groupe ou d'un chemin de menu, puis appuyez sur Enter ou cliquez sur une ligne pour exécuter la commande, quel que soit l'onglet où elle se trouve. Une commande qui ne peut pas être exécutée pour le moment est affichée en grisé.
  - **Fold** replie le ruban sur sa rangée d'onglets, de sorte que la vue gagne la rangée des commandes ; **Open** le rétablit. CamCraft conserve ce choix pour le prochain démarrage.
- **Le navigateur** répertorie le document : les modèles {{ <icon name="tree-part" /> }}, les réglages {{ <icon name="tree-setup" /> }} avec leur brut {{ <icon name="tree-stock" /> }}, la machine {{ <icon name="tree-machine" /> }}, le post {{ <icon name="act-post" /> }}, les montages {{ <icon name="tree-fixture" /> }} et les outils {{ <icon name="tools" /> }}, et les opérations {{ <icon name="tree-op-group" /> }}.
  - Chaque ligne d'opération porte un mot d'état : **current**, **never** (pas encore générée), **stale**, **review**, **refused** (le post la refuse) ou **blocked**. Une ligne discrète ou avec avertissement affiche son mot à la fin de la ligne ; une ligne stale ou review, ou une ligne avec des avertissements, porte en plus une marque d'avertissement. Une ligne refused ou blocked, ou dont la génération a échoué, porte une marque d'erreur et un bouton "Show ... in Issues" (avec le nom de l'opération) à la place du mot. Le bouton ouvre la carte Issues à sa ligne, où la raison est indiquée. Le texte au survol commence par le mot d'état et le type de l'opération, et contient les avertissements de la ligne.
  - Les lignes se replient avec leurs flèches, et l'œil d'une ligne la masque ou l'affiche. Le bouton radio d'une ligne de réglage en fait le réglage actif. Faites glisser une opération pour changer l'ordre du programme : un dépôt sur les 30 pour cent supérieurs d'une ligne la place avant cette ligne, et un dépôt sur le reste la place après.
  - Le clavier fonctionne dans l'arborescence : les touches fléchées parcourent les lignes, Left et Right replient et permettent de déplier, Enter ouvre une ligne comme un clic, et F2 renomme un groupe de modèles.
  - Les outils du document relèvent de la fenêtre **Tool library** - la cellule Tools du ruban, ou le menu View de ce Browser : elle répertorie tous les outils et permet d'en ouvrir, d'en modifier et d'en supprimer un. Sous un réglage, **Tools in this setup** répertorie les outils qu'utilisent les opérations de ce réglage, avec leurs numéros d'outil.
  - La ligne Machine affiche **not set** avec une marque d'avertissement lorsque le réglage n'a pas de machine ; un clic ouvre la page de la machine.
  - Tant que le programme ne contient aucune opération, une indication au pied du navigateur affiche "Setup first: machine, stock and work zero, then the operations in program order." (D'abord le réglage : machine, brut et point zéro de la pièce, puis les opérations dans l'ordre du programme.)
  - Le même état, le même nombre d'avertissements et le même nombre de refus du post apparaissent dans le bandeau Properties, les pilules, la ligne du navigateur et la ligne d'état. Une opération que le post refuse n'affiche jamais "OK" ni "up to date".
- **Le volet des propriétés** affiche la page de ce que vous avez sélectionné, quel que soit l'élément. Pour un outil, il affiche les paramètres de cet outil ; la consultation de la bibliothèque d'outils se fait dans la fenêtre distincte **Tool library** (voir [Outils](@/guide/set-up/tools.md)).
- **La zone d'affichage** montre le modèle, le brut, les trajectoires d'outil et la simulation. Elle correspond à l'espace que les cartes du navigateur et des propriétés laissent libre, et elle est dessinée sous ces cartes. Elle n'a pas de barre d'onglets.
- **Les messages** s'affichent sous forme de petites notifications en bas à droite de la zone d'affichage. Un message ordinaire disparaît après quelques secondes ; un refus ou un avertissement reste jusqu'à ce que vous le fermiez. Un post refusé et une importation échouée restent aussi dans la carte **Issues**.
- **La bande d'état** en bas affiche trois pastilles à droite : les **unités**, le **décalage d'origine** qu'utilise le post du réglage (par exemple G54, ou `preset 1` sur un post Heidenhain) et le **post**. Survolez une pastille pour lire ce qu'elle est. La bande n'affiche pas de nombre d'opérations. **Regenerate all stale** s'exécute en arrière-plan avec une carte de progression et **Cancel**, et la fenêtre reste utilisable.

### Cartes, replis et pilules

Le navigateur, le volet des propriétés et les autres volets sont des cartes aux coins arrondis, séparées par un petit espace et dotées d'une ombre douce. L'espace de travail repose sur le gestionnaire de panneaux de SolidCraft : vous pouvez ouvrir, fermer, replier, redimensionner, empiler et détacher une carte, et enregistrer l'agencement comme disposition de panneaux (**View > Panels**). Les dispositions de panneaux enregistrées par une version plus ancienne sont converties à leur chargement. Une disposition qui ne peut pas être convertie est refusée, le refus indiquant son nom, et la disposition par défaut reste en place ; le chargement ne réécrit jamais le fichier enregistré, de sorte qu'une version plus ancienne peut toujours le lire.

Repliez une carte latérale et elle reste à sa place sous la forme de sa bande d'en-tête : la poignée, le titre avec son état en texte et une flèche de dépliage, en haut de sa colonne et à la largeur de la carte ouverte. Le reste de la colonne revient à la vue. Un seul clic sur la flèche rouvre la carte au même endroit et à la même taille. Un clic ou un glissement sur une bande repliée ne sélectionne rien et ne met pas la vue en orbite. Un repli est un état de la vue : ce n'est pas une commande et il n'ajoute rien à Undo.

### Dans la fenêtre de visualisation

- **La pastille Display**, en bas au centre, est la barre d'outils de la fenêtre de visualisation. Elle contient **Display** et, par défaut, les commandes de vue : les vues de face, de dessus, de droite et isométrique, l'orbite, le panoramique, le zoom et l'ajustement à tout. Les trajectoires d'outil et l'interrupteur du mode filaire ne sont pas sur la barre par défaut. Affichez les trajectoires d'outil avec **Paths** dans le groupe Inspect du ruban, et choisissez l'aspect filaire dans le menu Display, sous **Display mode**. Vous pouvez remettre ces deux boutons sur la barre. Faites un clic droit sur la barre d'outils, ou ouvrez **Settings > Viewport toolbar**, pour ajouter un bouton (autres vues, projection, trajectoires d'outil, filaire, Generate, Simulate, Post), en retirer un, en déplacer un vers la gauche ou la droite, ou rétablir les boutons par défaut. La barre contient jusqu'à 12 boutons. Ce choix est conservé pour vous, et non dans le projet. Les autres outils (déplacement, rotation, sélection à travers, orbite, panoramique, zoom, axes du repère monde, projection) se trouvent dans le menu Display, dans le groupe **Tools** situé en haut de ce menu. Dans une vue étroite, la pastille se réduit au seul bouton Display, et son menu présente les boutons de la barre d'outils sous forme de lignes. Elle reste visible tant que la vue mesure au moins 128 points de large et 260 points de haut ; en dessous, la vue n'affiche ni pastille ni boussole de vue.
- **Measure features** (une ligne du groupe **Look at** dans le menu Display, la touche **I**, ou **Measure** dans Search commands) ouvre le panneau **Measure**. La ligne est cochée tant que l'outil est actif ; sélectionnez-la ou appuyez de nouveau sur **I** pour fermer l'outil. Cliquez sur une face, une arête ou un point d'une pièce, d'un montage ou du brut : une première sélection lit son élément (la hauteur, l'aire et la normale d'une face, le diamètre et la profondeur d'un trou, la longueur d'une arête, les coordonnées X Y Z d'un point), et une seconde sélection ajoute dX, dY, dZ, la distance en ligne droite et, pour deux faces planes parallèles, l'écart entre elles. Les valeurs lues sont exprimées dans le système de coordonnées pièce du réglage actif (par défaut) ou dans World, et indiquent le degré d'exactitude du maillage du modèle. Mesurer ne modifie rien et n'ajoute aucune étape d'annulation. Via MCP, `measure` donne les mêmes valeurs.
- **La ligne d'aide** sous la pastille indique le mode de saisie actif. Au repos, elle énumère les actions de la souris. Pour les gestes sur écran tactile, elle indique l'appui bref, l'orbite à un doigt, le panoramique à deux doigts et le zoom par pincement. Pour les gestes sur pavé tactile de précision, elle indique le panoramique et le zoom par pincement. La ligne nomme aussi le mode de caméra pendant un glissement.
- **La légende des hauteurs**, en haut à gauche, énumère les hauteurs de l'opération ouverte, chacune avec sa couleur et sa valeur. Une hauteur en Z apparaît dans la vue sous la forme d'un plan. Sur une opération sur axe rotatif, une hauteur qui est un rayon apparaît sous la forme d'un cylindre transparent autour de l'axe de rotation, et sa valeur commence par "R".
- **La légende Move types**, en haut à gauche, énumère les types de mouvement des trajectoires d'outil affichées dans la vue (avance, plongée, avance rapide), chacun avec la couleur de sa trajectoire. Elle apparaît quand les trajectoires sont affichées, ainsi que dans l'onglet Simulate. Elle cède la place à la légende des hauteurs tant que le groupe Heights d'une opération est ouvert, de sorte que les deux cartes ne sont jamais affichées ensemble.
- **Les flèches de direction** sur une trajectoire sont de petites flèches pleines d'une seconde couleur (bleu sarcelle sur la fenêtre de visualisation sombre). Leur taille reste à peu près la même à tous les niveaux de zoom, et une longue trajectoire porte une flèche par longue portion en avance.
- **La boussole de vue**, en haut à droite de la vue, a six extrémités d'axe. Cliquez sur une extrémité pour regarder le long de cet axe ; cliquez de nouveau dessus pour regarder depuis le côté opposé. **Home** cadre toute la scène, et un glissement sur la boussole met la vue en orbite. La vue isométrique correspond au bouton **Iso** de la barre d'outils. Une légende sous la boussole indique le décalage d'origine actif et la vue.
- **La vue par défaut** regarde depuis le côté opérateur, de l'avant et du dessus (+X, -Y, +Z).
- La **WCS page** indique, dans le texte affiché au survol d'un bouton de quart de tour grisé, pourquoi il est grisé. Les lignes Flip X, Flip Y et Flip Z ressemblent à des boutons.

### Apparence et contraste

L'interface utilise la palette de SolidCraft, les polices IBM Plex et sa règle de contraste : sur les thèmes intégrés, le texte courant atteint un contraste d'au moins 4.5:1 et les libellés secondaires d'au moins 3:1. L'onglet de l'opération ouverte et les boutons principaux actifs utilisent un remplissage d'accentuation plus foncé afin que leurs libellés respectent cette règle. La pastille **Donate** est une simple commande de la barre d'application, dans la teinte propre à la barre, de sorte que **Generate** reste la seule action principale. Les avertissements, les erreurs et les réussites conservent leurs propres couleurs. Les fenêtres, les boîtes de dialogue et les menus ont une bordure très fine, des coins plus arrondis et une ombre, et les commandes de formulaire (cases à cocher, boutons, listes déroulantes, champs numériques) sont celles du kit ; un champ numérique que vous quittez sans rien saisir conserve sa valeur exacte.

Survolez un bouton du ruban pour lire ce qu'il fait. Une opération grisée en donne la raison dans son infobulle, par exemple "No tool yet - add one (Setup > Tools)" (aucun outil pour l'instant : ajoutez-en un) ou "No stock yet - set up stock first (Setup > Stock)" (aucun brut pour l'instant : définissez d'abord le brut).

Tous les raccourcis clavier et gestes de la souris, pour Windows, Linux et macOS, se trouvent à la page [Clavier et souris](@/guide/getting-started/keyboard-and-mouse.md).

### La page de démarrage

Quand vous démarrez CamCraft sans indiquer de fichier, il rouvre le projet qui était ouvert lors de la dernière fermeture normale si **Reopen the last project at start** est activé (Settings > Appearance). Sinon, il affiche la page de démarrage à la place des volets. La page énumère vos projets récents, les plus récents en premier. Cliquez sur un projet pour l'ouvrir. Un fichier de projet qui n'est plus à son emplacement est grisé et marqué **(missing)** ; survolez-le pour voir où il se trouvait. La page propose aussi **Open project…**, **New project** et **Back to the project**.

Le bouton **Home** de la barre d'application affiche de nouveau cette page à tout moment. Appuyez de nouveau dessus, ou choisissez **Back to the project**, pour revenir à votre document. La page se ferme d'elle-même quand le document change, par exemple à l'ouverture d'un projet. L'ouverture d'un projet depuis cette page demande d'abord une confirmation si vous avez des modifications non enregistrées, comme toute ouverture de projet. Le ruban affiche le numéro de version quand il y a assez de place.

### Ouvrir un projet d'exemple

Un paquet de version fournit des projets d'exemple dans un dossier `examples` à côté du programme. Choisissez {{ <icon name="file-import" /> }} **Open** dans le groupe File de l'onglet **Setup**, puis **Open example**, et sélectionnez un projet. La liste affiche les fichiers de projet (`.cc` et `.camproj`) de ce dossier dans l'ordre des noms. Si le dossier n'en contient aucun, l'entrée affiche **No example projects**. L'entrée est absente quand le dossier est introuvable et dans la version pour navigateur. L'ouverture d'un exemple demande d'abord une confirmation si vous avez des modifications non enregistrées, comme toute ouverture de projet.

### Ouvrir un fichier depuis la ligne de commande

L'exécutable de bureau accepte un fichier sur la ligne de commande :

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un fichier de modèle est importé ; un fichier de projet est ouvert. Des options peuvent accompagner le chemin. Un fichier illisible, une extension inconnue ou plusieurs chemins de fichier produisent un message d'état `open refused` et laissent un projet vide. Voir [Ligne de commande](@/guide/automate/cli.md#open-a-file-in-the-window) pour les extensions prises en charge et la différence avec l'outil sans interface graphique. Une ouverture sans interface graphique d'un projet dont le fichier de modèle lié a changé depuis le dernier enregistrement ouvre quand même le projet : le fichier modifié est importé de nouveau, et l'ouverture n'est pas considérée comme un échec.

### Ce que vous voyez après l'ouverture d'un document

L'ouverture d'un document cadre la caméra sur la pièce et le brut ouverts, de sorte que l'orbite tourne autour de la pièce et non autour de la cible de l'ancienne vue. Appuyez sur F pour recadrer à tout moment. Sur un tour, la fenêtre de visualisation place l'axe de la broche de gauche à droite avec le chariot transversal vers le haut (un centre de tournage-fraisage, c'est-à-dire un tour à outils motorisés, conserve la vue de fraisage). Cela ne change que la vue, pas le décalage d'origine ni le programme post-traité.

### Avis de mise à jour

L'application de bureau consulte GitHub Releases au démarrage, au maximum une fois toutes les 24 heures. Quand elle trouve une version plus récente, **Update available: vX.Y.Z** apparaît dans le ruban. Sélectionnez cette mention pour ouvrir les notes de version dans votre navigateur. Pour désactiver les vérifications au démarrage, décochez **Check for updates** dans **Settings**.

### À propos

**Settings** comporte une section **À propos** : ce qu'est CamCraft, les liens vers le mainteneur et le dépôt, la **Version**, le **Build time** et le **Source commit** de la compilation, des liens vers les mentions relatives aux tiers et vers la licence de CamCraft, ainsi qu'une liste **Contributors** d'identifiants GitHub publics. La liste est intégrée à la compilation et s'affiche hors ligne ; une compilation qui ne la contient pas l'indique. Les robots, le mainteneur et les identifiants figurant sur la liste d'exclusion ne sont pas mentionnés. CamCraft est indépendant d'Autodesk, propriétaire de la marque HSMWorks.

### Thèmes et lecteurs d'écran

Le ruban, les légendes de ses groupes, les onglets d'opération et l'arborescence du navigateur tiennent leurs tailles et leurs couleurs du thème ; le texte et les symboles se lisent ainsi clairement avec Horizon Day comme avec Teal Night. Les lignes du navigateur, leurs boutons en forme d'œil et les lignes des menus contextuels portent des étiquettes d'accessibilité, pour qu'un lecteur d'écran ou un test automatisé puisse les nommer.

La liste des thèmes de la page **Appearance** de **Settings** présente d'abord **Dark** et **Light**, puis les thèmes intégrés au style de SolidCraft, tels que Nord, Gruvbox, Tokyo Night et SolidCraft 95. Les listes de thèmes courtes (**View > Theme** et le bouton de thème du ruban) se terminent par **More themes…**, qui ouvre cette page. Un thème modifie les fenêtres, les menus et les panneaux ; la vue 3D conserve le fond de Dark ou de Light, de sorte que les trajectoires d'outil, les déplacements et les avertissements se lisent de la même façon avec tous les thèmes. **Browse…** charge un fichier de thème au format propre à CamCraft ou au format de thème de SolidCraft. Un thème que le mode de vision des couleurs actif ne permet pas de lire est refusé au moment du choix, avec un message qui le nomme ("theme not selected: ..."), et rien ne change.

### Largeur de ligne et anticrénelage

Ouvrez **Settings** dans la barre d'application, puis sélectionnez **Graphics** pour régler la façon dont la fenêtre graphique dessine :

- **Line width** (1, 1.5, 2 ou 3 pt ; 1.5 est la valeur par défaut) définit la largeur des trajectoires d'outil, des plans de hauteur, des contours et des axes. Ces lignes ont toujours des bords lissés.
- **Anti-aliasing** (Off, 2x ou 4x ; 4x est la valeur par défaut) lisse les bords des modèles et du brut. 4x utilise le plus de mémoire graphique ; réduisez ce réglage sur une puce graphique intégrée lente. Une valeur que le périphérique graphique ne propose pas est affichée, mais ne peut pas être choisie.

Les deux choix sont conservés pour le prochain démarrage.

La fenêtre **Settings** comporte une liste de pages à gauche et un champ de recherche qui trouve un paramètre dans toutes les pages. Un choix s'affiche immédiatement, mais il n'est enregistré que lorsque vous cliquez sur **Apply** ou sur **OK**. **Cancel**, ou Esc, annule toutes les modifications. **Restore page defaults** rétablit les valeurs par défaut de la page ouverte. Les paramètres ne figurent pas dans l'historique d'annulation.

## La carte Issues

La **Issues card** est la fenêtre d'informations et d'erreurs située sous la vue. C'est une carte de l'hôte de panneaux comme les autres : vous pouvez donc l'ancrer, la replier et la rendre flottante. Dans une nouvelle disposition, elle est fermée au départ, et une carte fermée apparaît sous la forme d'une pastille. Sa rangée d'onglets comporte trois onglets : **Issues**, avec le nombre de problèmes ouverts ; **Jobs**, avec le nombre de générations en cours et en attente ; et **Checks**. La carte s'ouvre sur l'onglet Issues.

### Issues

L'onglet Issues comporte une ligne pour chaque problème ouvert. Chaque ligne est une fiche de rapport : son titre est la cause en une phrase, son sous-titre le mot qui indique son niveau (failed, stale, review ou note), et elle a un seul bouton de correction. Dépliez une ligne pour voir ses détails ; **Copy details** copie la cause entière, et la cause figure aussi dans le texte affiché au survol de la ligne. Le bouton **Report** de la carte ouvre la fenêtre qui permet de signaler un problème. Son bouton **Delete** ne supprime rien : un problème disparaît lorsque sa cause est corrigée, et la ligne d'état l'indique. Les lignes en échec viennent en premier, et le nombre sur l'onglet compte toutes les lignes.

| La cause | Le bouton | Ce qu'elle fait |
|---|---|---|
| L'outil ne convient pas à l'opération | **Choose tool** | Ouvre la page de l'opération à sa ligne Tool (outil) |
| Le post-processeur refuse l'opération | **Show warnings** | Ouvre la page de l'opération |
| La dernière génération de l'opération a échoué (un état Failed enregistré, voir [Comprendre un refus](@/guide/reference/refusals.md)) | **Regenerate** | Génère à nouveau l'opération, comme le fait son bouton Generate |
| Une fenêtre **Post refused** est restée ouverte | **Show refusal** | Met cette fenêtre au premier plan |
| La trajectoire d'outil est périmée | **Regenerate** | Génère à nouveau l'opération, comme le fait son bouton Generate |
| L'opération comporte des avertissements à lire | **Show warnings** | Ouvre la page de l'opération |
| L'opération comporte uniquement des notes sur l'entrée | **Show warnings** | Ouvre la page de l'opération |
| Un réglage n'a pas de machine | **Choose machine** | Ouvre la page Machine de ce réglage |

Une opération qui n'a jamais été générée n'a pas de ligne ; le navigateur l'affiche comme **never**. Les lignes lisent le même état d'opération que le navigateur, le bandeau Properties et la ligne d'état : les quatre ne se contredisent donc jamais. La carte est le seul endroit qui donne la raison d'un échec : une génération qui échoue ouvre la carte à sa ligne, et le bandeau ainsi que la ligne du navigateur y renvoient. Une ligne de refus reste après que vous avez modifié le document, et elle ajoute "The document has changed since." (le document a changé depuis). La ligne disparaît lorsqu'un post-traitement réussit, lorsque vous fermez la fenêtre **Post refused**, ou lorsque vous ouvrez ou commencez un autre document.

### Jobs

L'onglet Jobs comporte une ligne pour la génération en cours : l'opération, son temps d'exécution, son avancement (un pourcentage, ou une étape lorsque le générateur ne donne pas de total), une barre et **Cancel**. Chaque tâche en attente a aussi une ligne avec **Cancel**. Le bouton Cancel d'une ligne arrête cette tâche uniquement, et la file d'attente continue ; **Cancel generation**, dans la surimpression de la vue, arrête toujours la tâche en cours et abandonne la file d'attente. En dessous, l'onglet répertorie les opérations en échec et refusées (chacune indique "see Issues" (voir Issues)), un échec qu'aucun état d'opération n'enregistre, avec sa cause entière, ainsi que les dernières fins de tâches, générées ou annulées. Le libellé de l'onglet compte séparément les échecs et les refus, par exemple "Jobs 0 · 1 failed". Un post-traitement en cours occupe la première ligne.

### Checks

L'onglet Checks comporte trois lignes : **Collision**, **Machine travel** et **Fixture**. Chacune affiche passed (réussi), failed (échec) ou did not run (non exécuté). Un contrôle n'est réussi que si chaque opération a une trajectoire d'outil à jour et que rien n'a été trouvé ; sinon, il n'a pas été exécuté et indique combien. Sans machine, les contrôles de course et de montage n'ont pas été exécutés. La ligne du montage (Fixture) compte ses corps. Si elle ne trouve aucune collision et ignore un corps, elle affiche **partly checked** et "Not checked: ghost (no geometry to read)." (non contrôlé : ghost, aucune géométrie à lire). Un contrôle en échec apparaît dans le libellé de l'onglet ("Checks · 1 failed"). Le verrou du post-processeur s'applique toujours.

### La pastille Issues

Repliez ou fermez la carte : elle devient la **Issues pill** (pastille Issues) en bas à gauche de la vue. La pastille affiche "Issues", puis un symbole et les décomptes sous forme de texte, par exemple "1 failed · 1 note". Une fenêtre **Post refused** restée ouverte est comptée à part comme "refused" (refusé), de sorte que le décompte "failed" (en échec) est égal au nombre d'opérations en échec et refusées de la pastille du navigateur. Un clic sur la pastille rouvre la carte. Le bouton de fermeture de la pastille ne l'efface pas ("Issues cannot be cleared" (les problèmes ne peuvent pas être effacés)) : les problèmes disparaissent lorsque leurs causes sont corrigées.

<a id="a-first-toolpath"></a>

## Une première trajectoire d'outil

1. **Importez un modèle.** Cliquez sur {{ <icon name="folder-open" /> }} **Model** et choisissez un fichier STL, OBJ ou STEP. Si un maillage importé présente des trous, la page du modèle propose **Repair mesh**, qui soude les sommets, bouche les trous et indique ce qui a été modifié. Les coques STL et OBJ fermées dont les faces sont orientées vers l'intérieur sont retournées vers l'extérieur à l'importation, pour que leurs contrôles de solide utilisent l'extérieur de la pièce. Une coque fermée STEP dont le maillage présente des parois manquantes peut se charger comme **Incomplete** pour la visualisation et le réglage. Sa page nomme le trou ; chaque opération sur cette coque est refusée par le post-processeur. Réexportez un modèle correct ou importez un STL ; augmenter le budget de facettes ne répare pas les parois manquantes.
2. **Définissez le brut.** Cliquez sur {{ <icon name="tree-stock" /> }} **Stock**. Le brut est un parallélépipède, un cylindre ou une copie d'un modèle.
3. **Placez le décalage d'origine.** Cliquez sur {{ <icon name="tree-wcs" /> }} **Origin** pour définir le système de coordonnées pièce (WCS) dans lequel le programme est écrit.
4. **Ajoutez un outil.** Cliquez sur {{ <icon name="tools" /> }} **Tools**, puis sur **New tool…**. Renseignez le type et la taille de la fraise, puis choisissez **Add tool**. Voir [Outils et bibliothèques d'outils](@/guide/set-up/tools.md) pour les porte-outils, les numéros d'outil ainsi que l'importation et l'exportation des bibliothèques `.camtools`.
5. **Ajoutez une opération.** Choisissez-en une dans un groupe d'opérations, par exemple {{ <icon name="op-face" /> }} **Face** sous l'onglet **2D**. Sa page s'ouvre avec des onglets : Géométrie, Hauteurs, Passes, Approche du contour / Sortie du contour, Avances (et Machine pour quelques types). Un type n'affiche que les onglets pour lesquels il a des paramètres.
6. **Générez.** Cliquez sur {{ <icon name="act-generate" /> }} **Generate** en bas de la page. **Apply** valide les paramètres modifiés sans générer ; **Clear toolpath** supprime la trajectoire mais conserve l'opération.
7. **Contrôlez-la.** Utilisez {{ <icon name="act-simulate" /> }} **Simulate** pour exécuter le programme sur le brut, et {{ <icon name="tree-stock" /> }} **Deviate** pour comparer le brut usiné avec le modèle.
8. Avec {{ <icon name="device-floppy" /> }} **Save**, enregistrez le projet (`.cc`), puis {{ <icon name="act-post" /> }} [post-traitez-le](@/guide/check-and-post/posting.md).

Autres tâches : [Procédures courantes](@/guide/getting-started/workflows.md).

Des premières pièces complètes, chacune sur une machine : [Votre première pièce à la défonceuse](@/guide/getting-started/first-router-part.md) (un travail à la défonceuse sur des panneaux) et [Votre première pièce 4 axes](@/guide/getting-started/first-4axis-part.md) (usinage 3+1 indexé sur une Tormach 770MX avec un microARC 4). Sur la même machine, [Votre premier programme 4 axes continu](@/guide/getting-started/first-continuous-4axis-part.md) post-traite et exécute en passe à vide un programme qui fait tourner A pendant les mouvements en avance.

## Annuler

Chaque modification du document est une commande : Ctrl+Z et Ctrl+Y (Cmd+Z et Cmd+Y sous macOS) parcourent donc les importations, le brut, les outils, les paramètres d'opération et les réglages. Les changements de thème, le déplacement de la vue, le survol et la position de lecture de la simulation ne font pas partie de l'historique.

Avant d'importer un modèle, lisez [Unités et coordonnées](@/guide/reference/units-and-coordinates.md) : un fichier STL ou OBJ n'a pas d'unité, et une erreur d'un facteur 25.4 passe facilement inaperçue.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
