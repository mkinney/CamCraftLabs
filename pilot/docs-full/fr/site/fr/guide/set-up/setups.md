+++
title = "Réglages"
description = "Brut, décalages d'origine, machines, post-processeurs et montages, pour chaque réglage."
weight = 1
aliases = ["guide/setups/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un réglage contient le brut, le décalage d'origine, la machine, le post-processeur, les montages et les outils d'un seul serrage. **Create first setup** (Setup > Setups) fait du brut et du décalage d'origine du document un réglage explicite. **New setup** en ajoute un autre. Un réglage vide sans machine héritée utilise la machine définie par **Set as default** dans la bibliothèque de machines. Les opérations en échec et les opérations désactivées comptent. **Issues** explique les valeurs par défaut ignorées ou refusées tant que le réglage se trouve dans le projet ouvert et n'a pas de machine.

## Le réglage dans le navigateur

Chaque réglage apparaît dans le navigateur. Cliquez sur la ligne propre au réglage {{ <icon name="tree-setup" /> }} pour ouvrir sa page **Settings** : elle indique s'il s'agit du réglage actif, d'où provient son brut, comment la pièce est alignée et le libellé du système de coordonnées pièce (WCS) que le post-processeur écrit. En dessous se trouvent les lignes du réglage :

- {{ <icon name="tree-wcs" /> }} **WCS:** le décalage d'origine du réglage.
- {{ <icon name="tree-stock" /> }} **Stock:** le brut du réglage.
- {{ <icon name="tree-op-group" /> }} **Operations:** les opérations du réglage.
- {{ <icon name="tree-machine" /> }} **Machine:** la machine du réglage. Elle peut suivre la machine du document ou avoir la sienne. **Load machine (.mch)** charge un fichier de machine. Dans le navigateur, un fichier de machine ou de post-processeur que vous chargez est conservé pendant la session et porte la mention **(this session)** dans les listes. Le chargement d'un fichier dont le nom de machine est déjà pris, avec un texte différent, est refusé et l'original reste disponible. Un fichier de machine ou de post-processeur qui dépasse à lui seul 32 MiB est refusé avant que le navigateur le lise. Sur une machine qui fait tourner la pièce sur une table rotative, cette page indique aussi l'origine du système de coordonnées pièce (WCS) du réglage par rapport au pivot rotatif, dont le post-processeur a besoin : voir [Débattement lors de l'indexage](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** le post-processeur avec lequel le réglage écrit : un post-processeur intégré, ou **Load post (.cps)** pour votre propre script.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** étaux, brides et autres porte-pièces, importés ou placés depuis la bibliothèque de montages. Voir [Porte-pièces et montages](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** les outils utilisés par les opérations de ce réglage, dans l'ordre des changements d'outil.

![Vue d'ensemble d'un réglage CamCraft montrant l'arborescence du navigateur, la pièce, le contour du brut, le décalage d'origine et les trajectoires d'outil 2D générées](../../../images/guide/setup-overview.png)

## Groupes dans le navigateur

Dans le navigateur, les modèles peuvent être organisés en **groupes de modèles** persistants. Un groupe possède une clé stable (`ModelGroup1`, `ModelGroup2`, ...) qui ne change jamais et un libellé d'affichage que vous pouvez renommer. Un modèle appartient au plus à un groupe, et un groupe ne contient aucune géométrie : il n'est jamais la source d'une opération, et il ne modifie ni le brut, ni la simulation, ni le code issu du post-traitement.

Faites un clic droit sur un modèle et, sous **Group**, choisissez **Add to group…** (cette commande propose **New model group…** et les groupes existants), **Move to group…** ou **Remove from group**. Faites un clic droit sur la ligne d'un groupe pour accéder à **Rename**, **Add models…**, **Hide group** ou **Show group**, et **Delete group (keep models)**. La ligne d'un groupe ouvre la page Model Group ; elle sélectionne le groupe et non ses membres. Un bouton de développement sur la ligne affiche ou masque les membres. **Hide group** masque les membres dans la vue en plus de l'œil propre à chaque modèle : un modèle que vous aviez masqué reste donc masqué quand le groupe est de nouveau affiché. La suppression d'un groupe conserve ses modèles, et l'annulation de la suppression d'un modèle le remet à sa place dans son groupe.

Les groupes sont enregistrés dans le fichier de projet, et un fichier sans groupes reste inchangé. Les outils MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` et `remove_model_from_group` font la même chose que le navigateur, chacun en une seule étape d'annulation. Les transformations, les copies et les répétitions de groupes, ainsi que les groupes imbriqués, ne font pas partie de cette version.

<a id="place-a-dxf-profile"></a>

## Placer un profil DXF

Un dessin DXF est un profil sur le brut d'un seul réglage, et non un modèle solide. Créez d'abord le brut. Sur la page **Stock**, ouvrez **DXF profiles** et choisissez **Add DXF profile…**. Dans l'application de bureau, vous pouvez aussi déposer un seul fichier `.dxf` sur la fenêtre pour l'importer sur le brut du réglage actif. Un dépôt sans brut est refusé : "make a stock first (Setup > Stock)" (créez d'abord un brut). Les dépôts dans le navigateur sont refusés ; utilisez l'application de bureau pour cette procédure.

Les commandes d'automatisation `import_dxf` (MCP) et `cam.importDxf(path, { setup, units, join_tol, name })` (script) le placent sur le dessus du brut, à l'origine du brut. Pour un brut parallélépipédique ou cylindrique, cette origine est le centre en XY. Un brut déplacé ou redimensionné emporte son profil.

Chaque ligne de profil comporte **Profile X**, **Profile Y** et **Profile angle (deg)**. Choisissez **Place profile** pour appliquer le placement, **Hide profile** ou **Show profile** pour modifier la visibilité, ou **Delete profile** pour le supprimer. Par exemple, X 10 mm, Y 5 mm et un angle de 90 placent le dessin à 10 mm en travers et 5 mm en longueur sur la face du brut, tourné d'un quart de tour. L'équivalent en automatisation est `move_dxf_profile`. Le profil reste sur cette face ; il n'a pas de déplacement indépendant en Z. L'importation, le placement et la suppression peuvent être annulés ; le masquage est un état de la vue.

Un dessin sans unités reste en attente dans **DXF units**, qui affiche sa largeur et sa hauteur selon les deux interprétations. Choisissez **Millimeters** ou **Inches** d'après les unités prévues pour le dessin. **Cancel** ne place rien ; CamCraft ne devine jamais les unités. L'automatisation refuse l'importation tant que les unités ne sont pas indiquées. Lisez le résumé de l'importation pour connaître les éléments DXF ignorés.

Deux défauts de dessin ne font plus perdre tout le contour. Un sommet de polyligne répété (un segment de longueur nulle) est ignoré et compté dans le résumé de l'importation sous "zero-length polyline segment" (segment de polyligne de longueur nulle), alors qu'auparavant il entraînait le refus du dessin. Une ligne ou un arc dont les extrémités sont comprises dans la tolérance de jonction est refusé à lui seul, et le message le nomme ; ses voisins ne se raccordent que si leurs propres extrémités sont comprises dans la tolérance, de sorte que le reste d'un contour fermé conserve sa boucle et qu'un écart plus grand reste ouvert.

**Modifier les chaînes d'un profil.** Chaque ligne de profil DXF ou SVG de la page Stock propose deux actions, qui sont les mêmes commandes annulables que les outils MCP. Cochez des chaînes, saisissez un calque cible et choisissez **Move chains to layer** : un nouveau nom de calque crée le calque. **Split into parts** transforme le profil en un profil pour chaque pièce. Un refus ("DXF profile chains not moved: ..." ou "DXF profile not split: ...") s'affiche sur la page et ne modifie rien : par exemple un nom de calque vide, aucune chaîne cochée ou un profil d'une seule pièce.

L'importation DXF développe les blocs. Chaque INSERT place les lignes, arcs, cercles, splines et ellipses de son bloc. Le placement peut déplacer, faire tourner, mettre à l'échelle et mettre en miroir le bloc, et peut le répéter en lignes et en colonnes. Les blocs imbriqués sont lus jusqu'à 8 niveaux. Les échelles inégales, ainsi que les splines et les ellipses à chaque taille placée, deviennent des arcs tangents à 1 µm près. Un bloc qui se contient lui-même, un bloc manquant et un nombre excessif de copies sont refusés, et le message les nomme. Un fichier endommagé qui cache un enregistrement MPOLYGON ou de surface 3D dans une section sans géométrie est refusé, et n'est pas lu sans cet enregistrement.

**Opérations prises en charge :** Contour 2D, Chanfrein 2D, Tracé et Graver peuvent générer à partir d'un profil entier ou de chaînes ou calques sélectionnés. Le chanfrein exige des chaînes fermées. Poche 2D, Adaptatif 2D et Décalage 2D exigent des chaînes fermées ou des calques sélectionnés et refusent un profil entier comme source. Rainure et Rainure trochoïdale exigent une seule chaîne sélectionnée ; Contour au fil exige une seule chaîne fermée sélectionnée. Chaque type conserve ses propres contrôles d'outil, de brut et de géométrie. Les autres types refusent la génération à partir d'un profil, et le message les nomme. Voir [Profils DXF](@/guide/operations/operations-2d.md#dxf-profiles) pour les autres limitations de fraisage. Une opération 3D nécessite un modèle solide. Les hauteurs haut du modèle et bas du modèle n'ont pas de valeur pour un profil ; utilisez des références au brut ou fixes.

**Changement de fichier incompatible :** les profils exigent la version 71 ou ultérieure du format de projet. Une compilation qui ne lit que la version 70 ou antérieure refuse un fichier plus récent au lieu d'ouvrir le réglage sans ses profils. Conservez une copie plus ancienne pour le cas où vous devriez revenir à une compilation plus ancienne.

## Texte saisi sous forme de contours

Le texte en contours crée des formes de lettres fermées dans une police **TrueType**. Il est différent des traits à ligne unique utilisés pour graver du texte. La boucle intérieure d'une lettre, comme le trou du O, reste un trou. Les formes sont enregistrées dans le projet sous forme de profil sur le dessus du brut du réglage ; la police n'est pas nécessaire pour rouvrir ce profil.

L'application de bureau n'a pas encore de boîte de dialogue pour les polices de contour ni de sélecteur de police. Créez d'abord le brut, puis utilisez un [agent MCP](@/guide/automate/mcp.md) connecté à l'application pour appeler `insert_outline_text`. Par exemple, les arguments d'outil ci-dessous placent l'extrémité gauche de la ligne de base à 10 mm en largeur et 5 mm en longueur sur le dessus du brut, à partir de son origine. Remplacez le chemin de la police par un fichier de l'ordinateur sur lequel CamCraft s'exécute :

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` est la hauteur des capitales de la police en mm, de 0.5 à 1000. `angle` fait tourner la ligne de base dans le sens antihoraire, en degrés, en vue de dessus. `letter_spacing` ajoute un espace en mm entre les lettres. Utilisez un fichier `.ttf` ou un fichier `.otf` avec des contours TrueType. Les contours CFF, les collections de polices, les caractères manquants, les contours qui se croisent ou se touchent et le texte vide sont refusés avec un message qui les nomme. Le réglage doit avoir un brut.

Le résultat apparaît avec les autres **DXF profiles** sur la page Stock (brut). Utilisez **Profile X**, **Profile Y**, **Profile angle (deg)** et **Place profile** pour le déplacer comme décrit ci-dessus. L'insertion constitue une seule étape d'annulation. L'enregistrement du projet conserve les formes fermées. Les opérations sur profil prises en charge et leurs restrictions indiquées ci-dessus s'appliquent aussi au texte en contours, y compris la règle de recouvrement des régions échantillonnées pour le chanfrein (2D Chamfer). Par exemple, le contournage (2D Contour) peut suivre le contour d'une lettre, ou 2D Chamfer peut casser son bord fermé par un chanfrein ; aucune de ces deux opérations ne traite le contour comme une pièce solide ni n'autorise à couper une pièce conservée. Une opération 2D de poche (Pocket), adaptative (Adaptive) ou de décalage (Offset) évide les chaînes fermées sélectionnées des lettres. La boucle intérieure d'une lettre (par exemple dans "O") n'est un îlot que si elle est aussi sélectionnée.

## Texte saisi pour la gravure

Saisissez le texte sur la page de l'opération Engrave (graver) : voir [Engrave : texte saisi](../../operations/operations-2d/#typed-text). Sur la page **Stock** (brut), dans le groupe des profils, **Add text…** ouvre le même formulaire. **Insert text** crée un profil annulable ; choisissez-le comme **Source** d'une opération Engrave. La commande est désactivée tant que le réglage n'a pas de brut, et un texte refusé reste dans le formulaire pour que vous le corrigiez. L'ouverture ou la création d'un autre projet efface le brouillon de texte.

## Modèles liés

L'importation d'un modèle à partir d'un fichier dans l'application de bureau enregistre un lien vers ce fichier source. Quand ce fichier change, CamCraft l'importe à nouveau au moyen de la commande d'importation normale. Cela conserve l'identité du modèle et rend obsolètes les trajectoires d'outil qui en dépendent. Régénérez et vérifiez la tâche d'usinage après une modification de la source. Par défaut, rien n'est généré ni post-traité automatiquement. L'importation constitue une seule étape d'annulation. L'annulation conserve l'ancien modèle jusqu'à ce que le fichier change à nouveau. Si le fichier est absent ou illisible, le modèle est conservé et le problème est signalé sur la ligne d'état.

Pour que les trajectoires d'outil suivent sans un clic, activez **Regenerate toolpaths when a linked model changes** sur la page **Tools and import** de **Settings**. Cette option est désactivée par défaut. Quand elle est activée, CamCraft attend que le fichier n'ait pas changé pendant environ une seconde, l'importe à nouveau, puis régénère les opérations que la modification a rendues Stale (obsolètes), comme le fait **Regenerate all stale**. Une opération qui était Stale avant la modification vous est laissée. Une opération qui ne peut pas être régénérée garde son ancienne trajectoire d'outil, reste Stale et est nommée sur la ligne d'état. Rien n'est post-traité ni enregistré. La régénération constitue sa propre étape d'annulation après l'importation. Si le fichier change pendant une régénération, CamCraft la laisse se terminer, puis importe le fichier et régénère à nouveau.

Un modèle issu d'un fichier SolidCraft `.sc` conserve ses sélections lors d'une telle réimportation, quand c'est possible. Une sélection de face ou de zone (patch) suit la face qui porte le même nom SolidCraft, et une sélection de chaîne d'arêtes suit la chaîne qui passe entre les mêmes faces nommées de chaque côté. Une sélection ne suit que si les noms ne laissent aucun doute. Une sélection qui ne peut pas suivre reste telle quelle, le rapport de réimportation la nomme (une arête, par exemple, sous la forme `edge 'F2:bottom | F2:side:a'`), l'opération est signalée comme à revoir, et la génération refuse toujours la sélection perdue avec un message qui la nomme.

**Save As** vers un autre dossier conserve chaque lien relatif sur le même fichier. Avant l'enregistrement, CamCraft réécrit chaque lien relatif par rapport au nouveau dossier (`parts/x.stl` enregistré depuis `old/` dans `new/` devient `../old/parts/x.stl`), sous la forme d'une seule étape d'annulation qui n'entre dans l'historique que si l'enregistrement réussit. Un enregistrement qui échoue rétablit les liens. Les liens absolus et un enregistrement dans le même dossier ne changent pas, pas plus que le premier enregistrement d'un projet jamais enregistré. Un lien qui ne peut pas être écrit sous forme relative (un fichier sur un autre lecteur, ou un dossier illisible) devient le chemin absolu. La fenêtre, le script `cam.save` et `save_project` de MCP font tous cela, et la ligne d'état indique combien de liens ont été réécrits.

Pour arrêter les mises à jour, faites un clic droit sur le modèle dans le navigateur et choisissez **Unlink from** suivi de son nom de fichier. L'annulation rétablit le lien. Avec MCP, `set_model_link` peut créer un lien vers un autre chemin ou effacer le lien. Un fichier source déplacé a besoin d'un nouveau lien ; il n'y a pas encore de commande Link to file dans la fenêtre. Voir [ouvrir un fichier depuis la ligne de commande](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Décalage d'origine

Chaque réglage possède un seul {{ <icon name="tree-wcs" /> }} système de coordonnées pièce. G54 à G59 n'est que l'étiquette que le post-processeur écrit pour lui. Les hauteurs mesurées à partir du décalage d'origine lisent le décalage du réglage.

Sur la page WCS (système de coordonnées pièce), **Pick markers in viewport** accepte les repères de la boîte, les coins de la pièce et les centres des arêtes circulaires. En cas de recouvrement de points, un repère de la boîte a la priorité. Un clic sur un coin de la pièce y place l'origine ; une arête circulaire fournit son centre.

Sur un réglage de fraisage, la page WCS (système de coordonnées pièce) désactive **Tilt about X (roll)**, **Tilt about Y (pitch)** et les boutons **Turn X+**, **Turn X-**, **Turn Y+** et **Turn Y-**, parce que le fraisage coupe suivant l'axe Z de la machine et que la génération refuse un décalage d'origine incliné par rapport à Z. Une indication renvoie à **Part alignment** sur la page Setup, qui fait tourner la pièce à la place. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** et **Level** restent actifs. Une valeur saisie s'applique quand vous quittez son champ, en une seule étape d'annulation. Sur un tour, les champs d'inclinaison et les six boutons de rotation restent actifs. Si un décalage d'origine de fraisage existant est déjà incliné, la page avertit que la génération le refusera : cliquez sur **Level**, puis tournez la pièce avec Part alignment.

Les commandes d'alignement du réglage peuvent aligner une pièce à partir de faces, d'axes, de trois points ou d'une paroi cylindrique. Pour un cylindre, choisissez **Pick wall**, sélectionnez sa paroi courbe, choisissez l'axe cible et, en option, un angle ou une inversion, puis choisissez **Apply cylinder**. **Place origin** peut utiliser une boîte du brut, une boîte du modèle ou un sommet sélectionné, tout en conservant la rotation du WCS (système de coordonnées pièce). Ces modifications sont annulables. MCP propose les mêmes commandes de cylindre et d'origine.

Quand un axe du décalage d'origine est inversé, la page WCS (système de coordonnées pièce) affiche le refus du post-processeur pour cette inversion, si le post-processeur la refuse. C'est seulement quand le post-processeur autorise l'inversion que la page indique que le programme est mis en miroir. Sans axe inversé, la page n'affiche aucune note d'inversion.

Les opérations de dressage (Face), de contournage (Contour), de poche (Pocket) et adaptative (2D Adaptive) peuvent générer des entités sélectionnées dans un réglage de fraisage aligné. **3D Pocket**, **3D Adaptive** et **3D Finish** y fonctionnent aussi, y compris les commandes de zone et les limites sélectionnées dans le repère du réglage. Les commandes de zone supplémentaires sur les types 2D, l'inclinaison combinée à des sélections et les types d'opérations non vérifiés reçoivent toujours un refus qui les nomme. Gardez chaque sélection avec le réglage auquel elle est destinée ; une modification de l'alignement rend obsolètes les trajectoires concernées.

<a id="carrying-stock-to-the-next-setup"></a>

## Report du brut sur le réglage suivant

**New setup** avec **Carry stock and WCS over** coché démarre le nouveau réglage à partir d'une copie du brut et du positionnement du décalage d'origine du réglage actif ; repositionnez la copie pour décrire comment la pièce est rebridée.

La copie est faite une seule fois. Si le brut du premier réglage est agrandi plus tard et que le nouveau réglage utilise toujours sa propre copie non modifiée, le post-traitement est bloqué : le message nomme les deux réglages et indique de combien le brut agrandi dépasse la copie. Définissez à nouveau le brut du nouveau réglage, ou laissez-le prendre ce que le réglage précédent laisse. Une copie d'une copie est comparée au premier brut dont elle provient. Un brut que vous définissez vous-même n'est pas comparé.

Sur la page Settings de tout réglage après le premier, la source du brut peut être à la place ce que le réglage précédent laisse. La vérification, la reprise d'usinage et les contrôles de montage de ce réglage voient alors la matière laissée par le réglage antérieur, et non le brut initial. CamCraft refuse ce choix avec un message qui le nomme quand il ne peut pas vérifier le report, par exemple entre des réglages sur des machines différentes.

Un réglage où la pièce est tournée sur le côté peut reporter le brut précédent à travers n'importe quelle rotation autour de X, Y ou Z, et pas seulement un quart de tour (90 degrés) : une inclinaison de 30 degrés sur un tourillon et une rotation oblique sont aussi reportées. Restent refusés, avec un message qui les nomme, un report entre des réglages sur des machines différentes, une rotation qui met la pièce en miroir, un report sur une machine qui n'est pas une fraiseuse, et une rotation inclinée sur un brut que conserve le moteur à champ. Pour un report vers un tel réglage, la simulation par colonnes conserve une enveloppe prudente : elle peut garder de la matière en trop, mais n'enlève jamais de matière du seul fait que le réglage a tourné. Lisez la note de report dans le rapport de vérification.

Lorsque l'historique des coupes est trop volumineux pour être lu exactement (le nombre de colonnes multiplié par le nombre de coupes dépasse dix millions), comme après une ébauche du modèle entier, un réglage sur le côté est reporté sous la forme de l'enveloppe des colonnes et n'est pas refusé. L'enveloppe n'est jamais plus petite que le corps et dépasse celui-ci d'au plus une cellule sur une face ayant subi la rotation, et les coupes faites après la rotation s'inscrivent dans les colonnes. Le réglage suivant n'est plus jugé par rapport au bloc brut, de sorte que ses contrôles du porte-outil et de la queue ne signalent pas le brut non coupé comme étant la pièce. Tout autre refus de la lecture exacte, par exemple pour une géométrie non finie, continue de donner lieu à un refus qui en nomme la cause.

Un brut en forme de boîte qui conserve son historique des coupes conserve aussi les parois et les cavités usinées à travers une rotation sur le côté, d'un quart de tour ou non, et pas seulement les hauteurs des colonnes. Le report conserve la géométrie balayée par l'outil et lit des intervalles de matière distincts le long des nouvelles colonnes, et les coupes ultérieures, les rognages du brut et les rotations suivantes les conservent. Les contrôles des montages utilisent ces intervalles, de sorte qu'un montage peut toucher une paroi finie ou se loger dans une cavité sans fausse collision. Une coupe ultérieure à travers la pièce est toujours détectée.

Le verdict conserve une entaille coupée avant la rotation, même si cette enveloppe la masque dans la nouvelle vue. Avant de retenir les entailles, il admet les chanfreins, les ébavurages et les marquages déclarés du réglage que l'on quitte, y compris lorsque le réglage suivant part d'un nouveau bloc. Une coupe plus profonde que la finition déclarée reste une entaille ; un réglage ultérieur ne peut pas l'effacer.

## Brut seulement

Un brut créé à partir d'un modèle peut être une pièce de fonderie ou une ébauche qui se trouve déjà sous la pièce à son arrivée. Cochez **The source model is raw stock only (not judged as the part)** sur la page Stock lorsque le modèle source est cette ébauche et que la pièce finie a son propre modèle. Le contrôle des entailles du post-processeur ne juge alors pas le modèle source comme étant la pièce. Une opération qui usine le modèle source le juge de nouveau. Lorsqu'une marque ne correspond plus à son modèle, CamCraft le signale en la nommant.

Lorsque la marque est activée, un brut qui est déjà sous la pièce à ses hauteurs d'arrivée bloque toujours le post-traitement, en tant qu'entaille. Pour accepter ce brut pour la session, validez les manques de matière hérités : le post-processeur compare alors le brut qu'il reçoit avec le brut que le programme laisse, sur la même grille de simulation, et indique dans une note le nombre de cellules qui restent à leurs hauteurs d'arrivée, la profondeur la plus défavorable et son emplacement. Un manque nouveau ou plus profond bloque toujours le post-traitement. Cette validation est disponible via MCP : `set_raw_stock_only` avec `report_inherited_deficits`. Elle ne dure que le temps de la session ; l'ouverture du projet l'efface et conserve la marque.

La validation a une portée étroite. Elle signale les manques inchangés uniquement pour un seul réglage droit sur le moteur de brut à colonnes. Elle ne les lève pas dans les cas suivants :

- le parcours du brut couvre plus d'un réglage ;
- une opération prévue utilise une fraise pour contre-dépouille ;
- le programme comporte une torche : la torche enlève de la matière que le brut à colonnes ne voit jamais ;
- un palpeur à contact est exécuté dans un autre réglage.

Un programme à fil ne lit jamais la note. La simulation du brut refuse dans tous les cas une coupe au fil et nomme les lois du fil, car ce sont les lois du fil qui la vérifient.

Un programme composé uniquement de palpeurs à contact ou de torches ne coupe rien, de sorte que ses opérations ne jugent aucun brut. Le parcours du brut juge ce programme, et le post-processeur le refuse, en le nommant, lorsque le parcours ne peut pas reporter son brut d'un réglage à l'autre.

En dehors de cette portée, le contrôle complet des entailles reste en vigueur.

## Réglage guidé : nouveau réglage

Sur la page **Setups** (**Setup > Setups**), cliquez sur **Guided setup…** pour ouvrir la fenêtre **Réglage guidé : nouveau réglage**. Elle vous guide en quatre étapes (ou deux lorsque **Set stock and WCS now** est désactivé), puis crée et active le nouveau réglage en une seule étape d'annulation :

1. **Machine** : choisissez la **Machine** et le **Post processor** pour ce réglage sans modifier la machine du document ni aucun autre réglage. La liste **Post processor** contient les post-processeurs qui conviennent à la machine choisie et propose au départ celui du fichier machine (lorsqu'il s'agit d'un post-processeur intégré qui convient à la machine et diffère de celui du document). Décochez **Set stock and WCS now** (activé par défaut) pour sauter les pages du brut (Stock) et de l'origine (Work origin) : le réglage utilise alors les valeurs par défaut, et un bloc ou une origine saisis auparavant ne sont pas appliqués.
2. **Stock** : cochez **Replace stock with a block** (premier réglage) ou **Define a block** (réglage ultérieur) pour placer un bloc aligné sur les axes au moyen de **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** et **Bottom Z**.
3. **Work origin** : cochez **Place the origin at XYZ** pour définir **Origin X**, **Origin Y** et **Origin Z** tout en conservant l'orientation existante (utilisez l'éditeur normal pour les sélections dans la fenêtre graphique ou les changements d'orientation).
4. **Review** : vérifie le résumé du réglage avant **Finish**. Lorsque vous créez le premier réglage alors qu'il existe des opérations non affectées, cochez **I understand these changes affect unassigned operations** pour continuer.

La fenêtre de l'assistant garde une hauteur de corps et une zone d'état fixes, de sorte que **Back**, **Next**, **Finish** et **Cancel** restent sur une seule ligne. Toute raison qui vous empêche de continuer apparaît sous la forme d'une simple indication, et non d'une erreur, et **Next** et **Finish** sont les boutons principaux. L'assistant de l'outil MCP ne définit pas le post-processeur.

<a id="machines"></a>

## Machines

Le bouton d'espace de travail du groupe Setup (réglage) monte une machine intégrée pour le fraisage, le tournage, le tournage-fraisage, la découpe plasma, l'électro-érosion à fil, l'électro-érosion par enfonçage ou la découpe laser, et le ruban n'affiche que les opérations que cette machine peut exécuter. Le tournage-fraisage désigne un tour avec outil motorisé, et non du tournage sur une fraiseuse : voir [Tournage-fraisage](@/guide/check-and-post/machines.md#mill-turn). CamCraft fournit aussi des fichiers machine pour plusieurs fraiseuses Tormach. La fenêtre **Machines**, qui s'ouvre depuis le nœud Machine d'un réglage dans le Browser, permet de choisir et de modifier la machine. Sa page **Library** permet de parcourir, de valider et de modifier les fichiers machine `.mch`. Voir [Types de machines](@/guide/check-and-post/machines.md) pour savoir ce que permet chaque type.

La fenêtre **Machines** comporte deux pages : **This setup** et **Library**. Elle s'ouvre sur **This setup**. La page Library comporte un champ de recherche et les boutons de source **All**, **Shipped**, **My machines**, **In project** et **Favourites**. Le tableau situé en dessous contient un groupe pour chaque type de machine : fraiseuse, tour, tournage-fraisage, plasma, jet d'eau, laser, électro-érosion à fil et électro-érosion par enfonçage. **My machines** liste les fichiers machine que vous avez ajoutés. Un fichier machine que vous ajoutez (nouveau, copie, importation) reçoit une étoile, que vous pouvez retirer. **Favourites** liste les machines marquées d'une étoile ; la page s'ouvre sur cette source lorsqu'une machine a une étoile, sinon sur **All**. La machine que le réglage utilise reste dans la liste sous chaque bouton. Une recherche ou un bouton de source ouvre chaque groupe qui contient un résultat. La fiche détaillée affiche les propriétés de la machine sélectionnée. **New...** dans le pied de page liste les types et crée un nouveau fichier machine du type choisi. Le pied de page reste visible pendant que vous faites défiler le tableau ou la fiche.

Un simple clic sélectionne une machine pour l'examiner et ne modifie pas le réglage. La liste **Use for** en haut de la page nomme le réglage actif, et le bouton du pied de page affiche **Use for <setup>** avec ce nom. Cliquez sur le bouton, ou double-cliquez sur une ligne valide et non montée du tableau, pour affecter la machine sélectionnée au réglage actif en une seule étape d'annulation (Ctrl+Z ou Cmd+Z rétablit la machine précédente). La fenêtre peut afficher un réglage qui n'est pas le réglage actif. La page Library indique alors `<setup> is not the active setup`, et le bouton ainsi que le double-clic écrivent toujours la machine du réglage actif. Si la machine sélectionnée est déjà montée, le bouton est désactivé et `Cannot assign:` l'indique. Une machine qui échoue à la validation affiche `Cannot assign - fails validation` ; ses refus sont des lignes Issues.

La liste des machines, la liste des porte-outils de la fenêtre de la bibliothèque d'outils, les listes de matériaux des lignes de conditions de coupe et les listes des outils et des porte-outils sources de l'assistant d'outil comportent un champ de texte en haut de la liste ouverte. La saisie filtre les entrées (sans tenir compte de la casse, sur n'importe quelle partie du nom) ; les touches fléchées permettent de se déplacer, Enter sélectionne et Escape ferme la liste en conservant l'ancienne valeur.

Un fichier machine déclare des caractéristiques telles que la course des axes, la plage de vitesse de broche et la prise en charge du taraudage rigide. CamCraft vérifie un programme par rapport aux caractéristiques déclarées par la machine montée avant de le post-traiter. Un fichier machine ne garantit pas qu'une machine réelle puisse fonctionner sans danger : vérifiez ses valeurs dans le manuel de votre machine.

## Réglages sur des machines différentes

Les réglages peuvent être sur des machines ou des post-processeurs différents. Chacun de ces groupes est généré sur sa propre machine, et Post écrit un fichier NC par machine et par post-processeur, chacun vérifié par rapport à sa propre machine.

<a id="setup-sheets"></a>

## Fiches de réglage

La page Setups liste les outils de chaque réglage dans l'ordre des changements, avec les longueurs de coupe et d'avance rapide et le temps estimé. **Export setup sheets…** écrit une page de texte par réglage. Le post-traitement ne les écrit pas.

Chaque opération générée affiche aussi son propre temps estimé : sur sa ligne du Browser ("est 2:06"), sur le bandeau d'état de sa page Properties et sur sa ligne sous son outil dans la Tool list, avec le temps de coupe et le temps en avance rapide séparés (le temps de coupe comprend les temporisations des cycles fixes). Une opération périmée, en échec, bloquée ou jamais générée n'affiche aucun temps ("stale" ou "-"), jamais 0. Chaque ligne d'outil de la Tool list est la somme de ses opérations plus 20 s pour chaque chargement de l'outil ; ce temps de chargement est affiché sur sa propre ligne "tool change". Tant qu'une opération est périmée, son ancienne trajectoire compte toujours dans la ligne de l'outil ; la somme des lignes d'opération n'est donc pas égale à la ligne de l'outil tant que vous n'avez pas généré à nouveau l'opération. Via MCP, `get_job` donne pour chaque opération à jour `est_s`, `est_cut_s` et `est_rapid_s` en secondes.

Sous la ligne d'une opération dont **Entry positions (pre-drilled)** est activé, la fiche indique à l'opérateur de percer d'abord les trous d'entrée. Avec une trajectoire d'outil à jour qui descend dans des trous percés, elle énumère chaque entrée : sa position, le Z le plus bas de la plongée à cet endroit, le diamètre du foret ainsi que le nom et l'outil de l'opération Drill. Si la trajectoire ne descend dans aucun trou percé (par exemple parce que le foret est trop étroit), la fiche le signale et indique que l'entrée de l'opération est conservée. Si la trajectoire d'outil n'est pas à jour, la fiche indique que les positions d'entrée ne sont pas connues : générez l'opération. Les positions sont les endroits où une descente rectiligne en avance de travail de l'opération rencontre une descente d'une opération Drill antérieure du même réglage, à 0.001 mm près. Une opération sans cette option activée n'imprime rien.

Pour savoir quelle unité et quelle origine chaque nombre utilise, voir [Unités et coordonnées](@/guide/reference/units-and-coordinates.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
