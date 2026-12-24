+++
title = "Glossaire"
description = "Ce que signifient les termes de CamCraft, dans les mots qu'emploie l'application, avec la page du guide qui traite chacun d'eux."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Chaque entrée indique comment CamCraft emploie le terme et renvoie à la page du guide qui le traite en détail. Les termes sont classés par ordre alphabétique.

**Adaptatif.** Un type d'opération de fraisage 2D qui réalise l'ébauche d'une zone par passes adaptatives, et aussi l'une des stratégies de poche 3D. Voir [Opérations](@/guide/operations/_index.md).

**Capacités.** Le masque qu'un post-processeur `.cps` déclare dans son manifeste : 1 pour le fraisage et 2 pour le tournage. Un post-processeur qui ne déclare aucun masque est considéré comme ne faisant pas de tournage, si bien que CamCraft ne devine jamais ce qu'un dialecte sait faire. Voir [Post-traitement](@/guide/check-and-post/posting.md#post-processors).

**Brut reporté.** La matière qu'un réglage laisse derrière lui. Un réglage ultérieur peut la prendre comme source de son brut à la place du brut initial, de sorte que la vérification et l'usinage de reprise voient la matière déjà enlevée. Les nouveaux réglages peuvent aussi reprendre le brut et le décalage d'origine du réglage actif. Voir [Réglages](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Collision.** Un mouvement qui heurte un montage. Le post-processeur contrôle les collisions sur tout le programme et refuse de l'écrire lorsqu'un mouvement en heurte un. Voir [Post-traitement](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Données CL.** Données de position de la fraise (cutter location) : la liste neutre des positions d'outil que la FAO produit avant qu'un post-processeur ne la transforme en G-code. Voir [Du modèle à la machine](@/guide/model-to-machine.md#the-five-steps).

**Dialecte.** La variante de G-code propre à la commande, qu'écrit un script de post-processeur. La page Post propose les dialectes par leur nom. Voir [Post-traitement](@/guide/check-and-post/posting.md#post-processors).

**Essai à vide.** L'exécution d'un programme sans couper (une passe à vide), pour détecter sans risque les alarmes et les mouvements erronés. Voir [Du modèle à la machine](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un convertisseur distinct, des fichiers CAO natifs vers des conceptions SolidCraft (`.sc`). Il n'appartient pas à CamCraft. Voir [Du modèle à la machine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Générer.** Calcule la trajectoire d'outil d'une opération et la contrôle. Une génération qui ne peut pas produire une trajectoire sûre s'arrête avec un message qui désigne le paramètre ou la géométrie en cause, et ne laisse jamais de trajectoire partielle. Voir [Opérations](@/guide/operations/_index.md#generating).

**Surusinage.** De la matière enlevée à la pièce là où le programme coupe dans le modèle. Le post-processeur refuse un programme qui présente un surusinage, et Deviate montre où il se trouve. Voir [Lire un refus](@/guide/reference/refusals.md#common-post-refusals).

**Porte-outil.** Le porte-outil qui serre la fraise. Un profil de porte-outil se dessine dans l'éditeur d'outils ou se prend dans le tableau de porte-outils, et un porte-outil qui heurte la pièce est signalé par un avertissement sur l'opération. Le guide donne les détails dans [Outils et tableaux d'outils](@/guide/set-up/tools.md#holders-and-profiles).

**Corps du porte-outil.** Le corps du porte-outil, c'est-à-dire la section située au-dessus de son nez, que dessine l'onglet Body de l'éditeur d'outils. Il est contrôlé par rapport à la pièce comme le reste du porte-outil. Voir [Outils et tableaux d'outils](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Outils motorisés.** Un outil motorisé dans la tourelle d'un tour ou d'une machine de tournage-fraisage. Lorsqu'une trajectoire indique des angles C de broche, il s'agit d'un travail à l'outil motorisé : le mot S entraîne l'outil motorisé, et la pièce ne tourne que sur C. Voir [Réglages](@/guide/set-up/setups.md#machines).

**MCP.** Le Model Context Protocol. `camcraft-cli mcp` expose CamCraft en tant que serveur MCP, de sorte qu'un agent d'IA peut le piloter sans interface graphique au moyen des mêmes commandes annulables que celles qu'utilise la fenêtre. Voir [Post-traitement](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** Dans CamCraft, un tour (un centre de tournage multitâche) qui sait aussi fraiser avec des outils motorisés, généralement sur un axe C, et qui réalise donc le fraisage et le tournage en un seul réglage. La fonction Mill-turning du groupe Setup affiche à la fois les groupes d'opérations de fraisage et de tournage. La machine intégrée est `millturn.mch` (Multitasking 5-axis). Le même terme est parfois employé pour le tournage sur une fraiseuse, qui est un réglage différent : voir cette entrée. Voir [Réglages](@/guide/set-up/setups.md#machines).

**Modèle.** Un maillage 3D, un fichier STEP ou une conception SolidCraft importés (STL, OBJ, STEP, `.sc` ou `.solidcraft`) qui décrivent la pièce. Importez-le avec **Model** dans le groupe File. Voir [Première utilisation](@/guide/getting-started/first-run.md#a-first-toolpath).

**Fichier natif.** Le fichier propre à un logiciel de CAO (`.f3d`, `.sldprt`), avec son historique de fonctions modifiable. CamCraft ne l'ouvre pas : exportez en STEP, ou convertissez-le avec Dutchman. Voir [Du modèle à la machine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Opération.** Une étape d'usinage : un outil, une zone à couper et la manière de la couper, définis dans ses onglets Geometry, Heights, Passes, Lead in / Lead out, Feeds et (pour quelques types) Machine. Voir [Opérations](@/guide/operations/_index.md).

**Pièce.** La pièce physique en cours d'usinage. Les modèles la décrivent, on coupe le brut pour l'obtenir, et Deviate compare le brut usiné avec elle. Voir [Première utilisation](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Un post-processeur : un script `.cps` qui transforme les opérations en programme CN pour une commande donnée. Un réglage choisit son post-processeur sur la page Post, ou charge le sien avec **Load post (.cps)**. Voir [Post-traitement](@/guide/check-and-post/posting.md#post-processors).

**Fidélité réduite.** Un modèle STEP importé avec un maillage plus grossier que celui que promet l'importateur. La page du modèle le signale, et le verrou du programme refuse de post-traiter en se fiant à des verdicts qu'il ne peut pas garantir, tant que le modèle n'a pas été réimporté avec un budget de facettes STEP plus élevé. Voir [Première utilisation](@/guide/getting-started/first-run.md#a-first-toolpath).

**Refus.** CamCraft refuse une action qu'il ne peut pas rendre sûre. Un post-traitement, une modification ou une génération refusés n'écrivent rien et indiquent la raison du refus ; ce n'est pas un plantage. Voir [Lire un refus](@/guide/reference/refusals.md).

**Matière restante.** La matière encore non coupée après les opérations précédentes, à partir de laquelle travaillent les opérations suivantes et l'usinage de reprise. **Frame rest** amène la vue sur la zone non coupée la plus défavorable. Voir [Opérations](@/guide/operations/_index.md#checking).

**Réglage.** Une manière de tenir la pièce sur une machine : son brut, son décalage d'origine, sa machine, son post-processeur, ses montages, ses outils et ses opérations. Voir [Réglages](@/guide/set-up/setups.md).

**Fiche de réglage.** Une page de texte pour un réglage, qui énumère ses outils dans l'ordre des changements, avec les longueurs de coupe et d'avance rapide et le temps estimé. **Export setup sheets…** les écrit ; le post-traitement ne le fait pas. Voir [Réglages](@/guide/set-up/setups.md#setup-sheets).

**Bloc par bloc.** Un mode de la commande qui exécute une ligne, puis attend. C'est la manière sûre de dérouler pas à pas un nouveau programme. Voir [Valider un programme](@/guide/fundamentals/proving-out.md).

**Périmée.** Une opération dont la trajectoire d'outil ne correspond plus à ses données d'entrée : le modèle, le brut, l'outil, le décalage d'origine ou ses propres paramètres ont changé après sa génération. Une opération périmée empêche le post-traitement tant qu'elle n'a pas été générée à nouveau. Voir [Opérations](@/guide/operations/_index.md#generating).

**Profondeur de passe.** La profondeur de coupe par passe le long de l'axe de l'outil, un paramètre de l'onglet Passes. Voir [Opérations](@/guide/operations/_index.md#the-settings-tabs).

**Prise de passe latérale.** La distance latérale entre des passes adjacentes, un paramètre de l'onglet Passes. Auto applique la loi de hauteur de crête là où le type d'opération la propose. Voir [Opérations](@/guide/operations/_index.md#the-settings-tabs).

**Porte-à-faux.** La longueur entre la pointe de l'outil et la face du nez du porte-outil : la goujure plus la queue, indiquée sur le profil de porte-outil de l'outil. Voir [Outils et tableaux d'outils](@/guide/set-up/tools.md#holders-and-profiles).

**Brut.** Le bloc brut dans lequel on coupe la pièce : un parallélépipède, un cylindre ou une copie d'un modèle, défini avec **Stock** dans le groupe Setup. La vérification et la simulation coupent dans ce brut. Voir [Réglages](@/guide/set-up/setups.md).

**Surépaisseur de matière.** La matière laissée sur la pièce pour qu'une opération ultérieure l'enlève, définie avec **Stock to leave** dans l'onglet Passes. Voir [Opérations](@/guide/operations/_index.md#the-settings-tabs).

**Numéro d'outil.** Le numéro `T` qu'un programme appelle (aussi appelé numéro de poche). Il doit correspondre à l'outil chargé à cet emplacement sur la machine et à la ligne de l'outil dans la table d'outils de la commande. Voir [Outils et tableaux d'outils](@/guide/set-up/tools.md).

**Correction d'outil.** La longueur (`H`) et le rayon (`D`) mesurés d'un outil, enregistrés dans la commande sous son numéro d'outil. Voir [Du modèle à la machine](@/guide/model-to-machine.md#at-the-machine).

**Broche porte-outil.** La broche qui fait tourner la fraise, par opposition à la broche porte-pièce qui porte le mandrin. Le S d'un post-processeur de fraisage l'entraîne. Voir [Réglages](@/guide/set-up/setups.md#machines).

**Trajectoire d'outil.** Les mouvements de la fraise qu'une opération génère et met en cache sur l'opération. **Paths** affiche en une fois toutes les trajectoires d'outil en cache. Voir [Opérations](@/guide/operations/_index.md#generating).

**Tournage sur une fraiseuse.** Une fraiseuse utilisée comme un tour : la pièce tourne dans la broche de la fraiseuse, les outils de tour sont placés sur la table et chaque outil a son propre décalage d'origine. Certains ateliers appellent aussi cela "mill-turn", mais ce n'est pas le type Mill-turn de CamCraft (outils motorisés sur un tour). CamCraft dispose pour cela d'un mode pièce en broche sur un réglage de fraisage, qui se définit uniquement par MCP. Les collisions du nez de la pince et des outils voisins sur la table ne sont pas encore contrôlées : vérifiez vous-même ces dégagements.

**Vérification.** Le contrôle de l'ensemble du programme avant son écriture : le brut simulé ne présente aucun surusinage, aucun mouvement ne heurte un montage et aucun mouvement ne dépasse une limite déclarée par la machine montée. Voir [Post-traitement](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Le système de coordonnées pièce dans lequel le programme est écrit. Chaque réglage en possède un, et le post-processeur le désigne par G54 à G59. Voir [Réglages](@/guide/set-up/setups.md#work-offset).

**Décalage d'origine.** Le placement du système de coordonnées pièce (WCS) sur le brut, défini avec **Origin** dans le groupe Setup. Les hauteurs mesurées à partir du décalage d'origine lisent le décalage du réglage. Voir [Réglages](@/guide/set-up/setups.md#work-offset).

**Broche porte-pièce.** La broche qui porte le mandrin sur un tour ou une machine de tournage-fraisage. Une section de tournage s'ouvre sur elle, et une vitesse à régime constant (G97) supérieure à la limite admise pour le mandrin du réglage est refusée au lieu d'être plafonnée. Voir [Réglages](@/guide/set-up/setups.md#machines).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
