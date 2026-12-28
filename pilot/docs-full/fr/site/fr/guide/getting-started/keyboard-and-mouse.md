+++
title = "Clavier et souris"
description = "Tous les raccourcis clavier et gestes de pointeur, pour Windows, Linux et macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page liste les touches et les gestes de pointeur que CamCraft associe à des actions aujourd'hui. Chaque ligne a été vérifiée par rapport au code. Les raccourcis utilisent la touche de commande de la plateforme : Ctrl sous Windows et Linux, Cmd sous macOS. Lorsqu'une ligne indique **Control**, il s'agit de la touche Control physique sur toutes les plateformes, et non de Cmd. Tout ce qui ne figure pas dans un tableau se trouve dans [Pas encore attribué](#not-bound-yet).

## Fichier et Édition

| Action | Windows/Linux | macOS |
|---|---|---|
| Nouveau document | Ctrl+N | Cmd+N |
| Ouvrir un modèle | Ctrl+I | Cmd+I |
| Ouvrir un projet | Ctrl+O | Cmd+O |
| Enregistrer | Ctrl+S | Cmd+S |
| Enregistrer sous | Ctrl+Shift+S | Cmd+Shift+S |
| Poster le programme | Ctrl+P | Cmd+P |
| Quitter | Ctrl+Q | Cmd+Q (la commande Quit du menu de l'application fait de même) |
| Annuler | Ctrl+Z | Cmd+Z |
| Rétablir | Ctrl+Y ou Ctrl+Shift+Y | Cmd+Y ou Cmd+Shift+Y |
| Copier l'opération sélectionnée | Ctrl+C | Cmd+C |
| Coller l'opération copiée | Ctrl+V | Cmd+V |
| Supprimer l'élément sélectionné | Delete | Fn+Delete (la touche de suppression vers l'avant ; non vérifié sur du matériel) |
| Valider une valeur saisie (champs de paramètre et de budget de facettes STEP) | Enter | Enter (Return) |

Nouveau, ouvrir, enregistrer, post-traiter, quitter, copier, coller et supprimer ne font rien tant qu'un champ de texte a le clavier : une lettre saisie n'ouvre donc jamais de boîte de dialogue. Annuler et rétablir fonctionnent partout.

Les touches qui modifient le document derrière une fenêtre (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P et I) restent aussi sans effet tant qu'une fenêtre de bibliothèque, d'éditeur, de réglages ou d'invite est ouverte, comme le tableau d'outils, et la ligne d'état indique quelle fenêtre détient la touche ; les touches de fichier (New, Open, Save, Post, Quit) fonctionnent toujours.

## Fenêtres et invites

Escape ferme la fenêtre située au sommet d'une pile : **Tips**, **Keyboard shortcuts**, **Panel setups**, la saisie **Set API key** et les fenêtres similaires. Un appui ferme une seule fenêtre, jamais celle qui est en dessous, et Escape attend tant qu'une invite est ouverte. Fermer la saisie **Set API key** n'enregistre rien.

Enter ne répond jamais à une invite qui demande une décision. Dans **Unsaved changes**, cliquez sur **Save**, **Don't Save** ou **Cancel** ; dans l'invite d'écrasement, cliquez sur **Save As**, **Overwrite** ou **Cancel**. Escape et le bouton de fermeture valent **Cancel**.

## Opérations

| Action | Windows/Linux | macOS |
|---|---|---|
| Générer l'opération sélectionnée | Ctrl+G | Cmd+G |
| Simuler | Ctrl+M | Cmd+M |
| Rechercher des commandes (hors d'un champ de texte) | S | S |

## Vue

| Action | Windows/Linux | macOS |
|---|---|---|
| Cadrer toute la scène | F | F |
| Basculer entre perspective et orthographique | P | P |
| Tourner la vue de 15 degrés | Touches fléchées : Left, Right, Up ou Down | Identique |
| Tourner la vue de 90 degrés | Shift avec une touche fléchée | Identique |
| Zoom avant ou arrière d'un facteur de 1.25, autour du centre de la vue | PageUp ou PageDown | Identique |
| Mesure d'éléments : activer ou fermer (hors d'un champ de texte) | I | I |
| Augmenter l'échelle de l'interface | Ctrl+Plus ou Ctrl+Equals | Cmd+Plus ou Cmd+Equals |
| Réduire l'échelle de l'interface | Ctrl+Minus | Cmd+Minus |
| Réinitialiser l'échelle de l'interface | Ctrl+0 | Cmd+0 |

## Souris dans la fenêtre d'affichage

| Action | Windows/Linux | macOS |
|---|---|---|
| Orbite | Faites glisser avec le bouton gauche (au-delà d'un déplacement de 4 px) ou avec le bouton central | Identique. Le glissement avec le bouton central nécessite un bouton central |
| Panoramique | Faites glisser avec le bouton droit | Identique |
| Zoom | Molette de souris à défilement par lignes ou par pages, vers le curseur (voir les réglages de la molette ci-dessous) | Identique |
| Désigner (sélectionner un modèle, ou une face, une arête ou un sommet dans ces modes) | Clic gauche sans faire glisser | Clic gauche sans faire glisser |
| Passer à une vue standard depuis la boussole de vue | Clic gauche sur l'extrémité d'un axe (cliquez de nouveau dessus pour le côté opposé) | Identique |
| Tout cadrer depuis la boussole de vue | Clic gauche sur **Home** | Identique |
| Orbite depuis la boussole de vue | Faites glisser sur la boussole | Identique |

Les réglages de la molette se trouvent dans **Settings > Navigation**, sous l'affectation de la souris :

- **Reverse zoom direction** : désactivé par défaut. Ce réglage inverse le zoom à la molette, par pincement et par glissement. **SolidWorks** l'active lorsque vous choisissez cette affectation.
- **Zoom to the cursor** : activé par défaut. Désactivé, le zoom se fait autour du centre de la vue.
- **Mouse wheel zoom speed** : 1.00x par défaut, de 0.25x à 4.00x. Ce réglage met à l'échelle chaque cran de la molette.
- **Smooth wheel zoom** : activé par défaut. Désactivé, chaque cran est appliqué en une seule image.

Les touches fléchées et les touches PageUp et PageDown n'agissent que lorsque le pointeur est au-dessus de la vue, qu'aucun champ ni aucune commande n'a le focus clavier et qu'aucun menu ni aucune fenêtre contextuelle n'est ouvert. Une simulation en cours de lecture conserve les touches fléchées. Une simulation ouverte conserve PageUp et PageDown.

Les lignes Orbite et Panoramique correspondent à l'affectation de la souris propre à CamCraft, celle par défaut. Pour changer ce que font les boutons central et droit, ouvrez **Settings > Navigation** et choisissez un **Mouse mapping** : Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ou HFSS. La liste est la même que celle de SolidCraft, les deux programmes peuvent donc utiliser la même affectation. La ligne sous la liste indique ce que fait la souris, et la ligne d'aide dans la vue suit l'affectation. Dans chaque affectation, un glissement avec le bouton gauche met la vue en orbite, sauf si l'affectation donne à ce glissement une autre action lorsque Shift ou Alt est maintenu. Ce choix est conservé pour vous, et non dans le projet.

Les boutons d'orbite, de panoramique et de zoom verrouillent un outil pour une **souris physique**. L'outil prend en charge un glissement de la souris avec n'importe quel bouton. Le toucher direct et les gestes sur un pavé tactile de précision n'utilisent pas cet outil de souris verrouillé.

En mode modèle, un clic simple sur un espace vide annule la sélection. Un clic droit dans la fenêtre d'affichage n'ouvre pas de menu ; il démarre le glissement avec le bouton droit défini dans l'affectation de la souris (un panoramique par défaut), de sorte qu'un clic droit sans mouvement ne fait rien.

## Écran tactile et pavé tactile

Sur un écran tactile, une touche brève sélectionne et un glissement à un doigt met la vue en orbite, comme le fait le bouton gauche. Deux doigts déplacent la vue en panoramique, et un pincement zoome autour du centre du geste. Un geste tactile conserve la vue jusqu'à ce que le dernier doigt se lève, de sorte que lever un seul doigt ne lance jamais par erreur une orbite ou une sélection.

Sur un pavé tactile de précision Windows, un mouvement à deux doigts déplace la vue en panoramique, et un pincement zoome vers le pointeur. La molette de la souris zoome toujours, comme auparavant.

Pendant qu'un geste est en cours, la ligne d'aide dans la vue affiche les commandes tactiles ou du pavé tactile à la place de celles de la souris ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Ces mouvements ne modifient que la vue : ce ne sont pas des étapes d'annulation.

Un outil de souris verrouillé ne change pas ces actions tactiles et du pavé tactile. Une molette de souris dont le défilement arrive en lignes ou en pages conserve l'action Zoom de la souris. Tant que des doigts sont sur l'écran, le tactile direct contrôle seul les entrées : un défilement synthétisé ne peut donc pas ajouter un second panoramique ou zoom.

## Déplacer et faire pivoter depuis la barre de la fenêtre graphique

Lorsque les poignées Move ou Rotate sont actives, maintenez **Shift** pendant que vous faites glisser une poignée pour vous caler sur le pas **Snap** de la barre. Le pas de déplacement initial est de 1 mm ; le pas de rotation initial est de 90 degrés. Modifiez Snap selon le travail à effectuer. Les distances de déplacement suivent les unités affichées du document ; les angles sont en degrés.

Pour saisir une valeur, choisissez X, Y ou Z dans la barre de la fenêtre graphique, entrez une distance ou un angle avec son signe, puis appuyez sur **Enter** ou choisissez **Set**. Lorsque les deux jeux de poignées sont visibles, choisissez d'abord **Move value** ou **Rotate value**. La valeur est un déplacement ou une rotation relative, et non une coordonnée en système absolu. Une entrée valide utilise la même commande annulable que le glissement d'une poignée. Une saisie non valide ou non finie est refusée sans que la pièce soit déplacée.

## Touches de modification pour la sélection

Dans les modes Face, Edge et Vertex, les éléments sélectionnés dans la fenêtre graphique s'ajoutent à la géométrie de l'opération ouverte. Un simple clic remplace la sélection.

| Action | Windows/Linux | macOS |
|---|---|---|
| Remplacer la sélection par cet élément | Clic | Clic |
| Ajouter une face, un sommet ou une arête à la sélection | Ctrl+clic ou Shift+clic | Cmd+clic ou Shift+clic |
| Ajouter une arête, ou la retirer si elle est déjà sélectionnée (mode Edge) | Ctrl+clic ou Shift+clic | Cmd+clic ou Shift+clic |
| Sélectionner toute la boucle de face sur laquelle se trouve l'arête (mode Edge) | Double-clic sur l'arête | Double-clic sur l'arête |
| Sélectionner un seul segment de maillage au lieu de toute la chaîne (mode Edge, limites) | Alt+clic | Option+clic |
| Retirer une arête de la sélection | Ctrl+clic ou Shift+clic sur l'arête sélectionnée | Cmd+clic ou Shift+clic sur l'arête sélectionnée |

Ce sont les gestes de sélection de SolidCraft.

Dans une limite, Ctrl ou Shift (Cmd ou Shift sous macOS) sélectionne ou désélectionne un élément, un double-clic sur une arête ferme la sélection en suivant la boucle de sa face, et Alt prend un seul segment, avec les mêmes touches que ci-dessus. Un double-clic sur une face prend les faces tangentes. Un Ctrl+clic, Cmd+clic ou Shift+clic sur une face ou un sommet déjà sélectionné le retire de la sélection, comme pour une arête.

Sous macOS, la touche de sélection est Cmd (la touche de commande de la plateforme) ; Control reste ainsi disponible pour sa fonction de clic secondaire.

## Sélectionner des faces ou des arêtes avec un cadre

Ouvrez une opération et choisissez le mode de sélection Face ou Edge. Maintenez Ctrl ou Shift (Cmd ou Shift sous macOS) et faites glisser avec le bouton gauche pour ajouter des éléments à sa géométrie. Avec une configuration de souris partagée avec SolidCraft (toutes sauf celle propre à CamCraft et OpenSCAD), un simple glissement avec le bouton gauche sur une zone vide trace aussi le cadre, et le bouton gauche ne déplace aucune caméra, comme dans SolidCraft. Avec la configuration propre à CamCraft, un simple glissement avec le bouton gauche fait tourner la vue en orbite. Ce geste n'est pas disponible lorsqu'un autre sélecteur de géométrie est actif : pendant la sélection d'un point de départ ou de sortie (Start/Exit), ou pendant qu'un autre sélecteur attend des éléments, un glissement ne trace pas de cadre et ne remplace jamais la géométrie d'usinage de l'opération.

Faites glisser vers la droite pour sélectionner les éléments entièrement contenus dans le cadre. Faites glisser vers la gauche pour sélectionner les éléments contenus dans le cadre ou qui le touchent. Les éléments masqués sont exclus, sauf si **Pick through** est activé. La sélection ajoute une seule étape d'annulation.

## Menus du clic droit

| Action | Windows/Linux | macOS |
|---|---|---|
| Opération dans le navigateur : son menu (les actions et la liste de changement de type) | Clic droit sur la ligne | Control-clic ou clic à deux doigts |
| Modèle dans le navigateur : l'utiliser comme montage ou cesser de l'utiliser comme tel | Clic droit sur la ligne | Identique |
| La ligne Operations d'un réglage : Paste | Clic droit sur la ligne | Identique |
| Un bouton d'opération du ruban : l'épingler ou le désépingler | Clic droit sur le bouton | Identique |
| Une ligne de message d'erreur dans une page ou une boîte de dialogue : Copy message | Clic droit sur la ligne | Identique |

## Lecteurs d'écran et ordre des champs

Chaque champ de saisie des pages d'opération possède un nom accessible aux lecteurs d'écran : le libellé de sa ligne. Les champs d'une page d'opération suivent l'ordre de parcours avec Tab et Enter. Cela comprend le nombre de pattes et l'angle de conicité en électroérosion à fil, les vecteurs et les tours d'orbite en électroérosion par enfonçage, les conditions d'électroérosion, le nombre de passes d'ébavurage et la charge optimale.

Dans un volet Properties étroit, par exemple en 1280 x 720, le bouton **Set** du budget de facettes STEP et le bouton **Edit** de la liste des outils du réglage restent à portée.

<a id="not-bound-yet"></a>

## Pas encore attribués

Les actions suivantes n'ont actuellement aucune affectation au clavier ou à la souris dans l'application :

- Ctrl avec les touches fléchées pour le panoramique.
- Un raccourci pour Paths et Deviate, ou pour les commandes du groupe Setup (réglage : Setup, Stock, Origin, Tools).
- Tout sélectionner (Cmd+A ou Ctrl+A) en dehors d'un champ de texte.
- Dans la configuration de souris par défaut : le panoramique par glissement avec Ctrl, Shift ou Alt, ou avec le seul bouton du milieu. D'autres configurations le permettent.
- Escape ou Enter dans l'éditeur de machine et dans l'éditeur de forme d'outil. Tous deux contiennent un brouillon que vous saisissez, aucune touche ne l'applique donc ni ne l'abandonne : utilisez **Apply**, **Revert to mounted** ou le bouton de fermeture.
- Un clic du milieu sans glissement (il ne fait rien).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
