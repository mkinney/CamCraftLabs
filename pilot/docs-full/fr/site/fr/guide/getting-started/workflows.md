+++
title = "Procédures de travail courantes"
description = "Des recettes par tâche, du surfaçage d'un bloc au nouveau post-traitement pour une autre machine."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

De courtes recettes pratiques, une par tâche. Ce n'est pas un manuel de référence : chacune comporte un lien vers la page qui explique l'écran en détail. Chaque recette se termine de la même façon : {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, puis {{ <icon name="act-post" /> }} **Post**, qui refuse en nommant l'élément en cause si quelque chose n'est pas sûr (voir [Lire un refus](@/guide/reference/refusals.md)). Un post-traitement réussi n'est pas une garantie ; lisez le programme et exécutez-le à vide ([Post-traitement](@/guide/check-and-post/posting.md)).

Les recettes utilisent une pièce d'exemple : `testdata/models/Milling-test.step` dans le dépôt, un petit modèle STEP. Toute pièce STEP à vous convient tout aussi bien.

Toutes les recettes commencent de la même façon : {{ <icon name="folder-open" /> }} **Model** pour importer la pièce, {{ <icon name="tree-stock" /> }} **Stock** pour décrire le bloc, {{ <icon name="tree-wcs" /> }} **Origin** pour placer le décalage d'origine, {{ <icon name="tools" /> }} **Tools** > **New tool…** pour créer les outils de coupe ([Première utilisation](@/guide/getting-started/first-run.md)).

## Surfacer le dessus du brut

1. Sur la page **Stock**, choisissez Box, puis utilisez **Fit to Models** pour que le bloc recouvre la pièce. Fit to Models applique d'abord l'axe, la forme, la position et la rotation du brut que vous avez saisis en brouillon sur la page : il n'est donc pas nécessaire de cliquer sur Apply auparavant. Chaque face de la boîte a sa propre surépaisseur : donnez au dessus la matière supplémentaire que vous voulez enlever au surfaçage.
2. Créez une fraise à bout plat ou une fraise à surfacer sous **Tools** > **New tool…**, plus grande que la largeur de passe souhaitée.
3. Ajoutez **Face** dans l'onglet **2D**. L'opération coupe depuis le dessus du brut jusqu'au dessus de la pièce, par paliers de 0.5 mm. Pour modifier cela, utilisez **Cut Z** et, sous **Levels**, **Stepdown** dans **Heights**. Dans **Passes**, réglez **Stepover (Y spacing)**.
4. Cliquez sur **Generate**, puis sur **Simulate** : l'outil doit dégager tout le dessus du brut. **Deviate** montre la matière restante éventuelle.

Pour en savoir plus : [Opérations](@/guide/operations/_index.md).

## Équarrir un bloc en deux réglages

1. Réglez le premier côté comme ci-dessus : **Face**, puis **Contour** autour de l'extérieur, en laissant la surépaisseur que vous voulez conserver pour la dernière passe.
2. Setup > **Setups** > **New setup**, avec **Carry stock and WCS over** coché. Le nouveau réglage part d'une copie du brut et du décalage d'origine du premier.
3. Replacez le brut et le décalage d'origine pour décrire le bloc retourné (la page Settings du réglage propose l'alignement, y compris des retournements tels que **Flip over X**).
4. Sur la page Settings du nouveau réglage, définissez comme source du brut ce que laisse le premier réglage, afin que la vérification voie le bloc surfacé et contourné.
5. Ajoutez **Face** jusqu'à l'épaisseur finale. **Generate**, **Simulate**.
6. **Post** écrit le programme de chaque réglage. CamCraft refuse un brut reporté qu'il ne peut pas vérifier, par exemple entre des réglages sur des machines différentes.

Pour en savoir plus : [Réglages](@/guide/set-up/setups.md).

## Usiner la poche et le contour d'une pièce 2D

1. Importez le modèle STEP et définissez le brut comme ci-dessus.
2. Ajoutez **Pocket** dans l'onglet **2D**. Dans **Geometry**, sélectionnez la face de fond de la poche ou sa boucle dans la fenêtre graphique (un clic sélectionne la face entière).
3. Dans **Heights**, réglez **Bottom Z** au fond de la poche, et réglez **Stepdown** sous **Levels**. Dans **Passes**, réglez **Stepover** et **Stock to leave** pour que le dégrossissage laisse de la matière pour une passe de finition.
4. Cliquez sur **Generate**. Ajoutez un second **Pocket** ou un **Contour** sur la même géométrie avec **Stock to leave** à zéro pour la passe de finition, et procédez de même avec **Contour** autour de l'extérieur. Pour une finition de paroi avec un seul outil, vous pouvez aussi activer **Finish in this operation** dans **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** et **Spring passes**) au lieu d'ajouter une seconde opération ; conservez des opérations d'ébauche et de finition séparées chaque fois que vous avez besoin d'un outil différent, d'une stratégie d'entrée différente ou d'une passe de finition **Pocket** séparée.
5. **Simulate** et **Deviate** ; les boutons **Frame gouge** et **Frame rest** amènent la vue sur les endroits les plus critiques.

## Percer et tarauder un motif de trous

1. Ajoutez **Drill** dans l'onglet **Drill**. Cliquez sur **Detect holes** pour trouver les trous du modèle, ou sélectionnez les trous vous-même : cliquez sur **Pick holes** dans l'onglet Geometry, puis cliquez sur la paroi ou l'arête circulaire d'un trou dans la vue pour l'ajouter, et cliquez sur un trou de la liste pour le retirer. Chaque sélection constitue une étape d'annulation. Les clics fonctionnent dans le mode de sélection par défaut Models, et le second clic d'un double-clic ne retire pas le trou aussitôt ajouté. Cliquez sur **Stop picking holes** lorsque vous avez terminé. L'alésage (Bore) et le filetage (Thread) ont le même bouton ; via MCP, `add_picked_hole` et `remove_picked_hole` font la même chose.
2. Choisissez le cycle fixe (**Cycle**) : pointage, perçage, débourrage, perçage profond ou taraudage. Pour le débourrage, réglez **Peck depth**.
3. Ajoutez une opération par outil : d'abord un foret à pointer, puis le foret, puis un taraud (ou une opération **Thread** sur l'onglet **2D** pour fraiser le filetage).
4. **Generate** pour chacune, **Simulate**, puis **Post**. Le taraudage rigide nécessite une machine qui déclare le prendre en charge ; une machine qui ne le fait pas est refusée, et le message la nomme.

## Chanfreiner et ébavurer des arêtes

1. Ajoutez **Chamfer** sur l'onglet **2D** pour les arêtes que vous sélectionnez, ou **Deburr** sur l'onglet **3D** pour casser toutes les arêtes.
2. Utilisez un outil à chanfreiner ou une petite fraise à bout hémisphérique ; réglez sa taille sous **Tools**.
3. **Generate**, puis **Deviate** pour comparer l'arête cassée au modèle.

## Ébauche et finition 3D d'une surface

1. Ajoutez **Adaptive** sur l'onglet **2D** ou une stratégie de dégrossissage 3D sous **3D Pocket**, avec **Stock to leave** dans **Passes** pour la finition.
2. Ajoutez **3D Finish** et choisissez une stratégie (passes parallèles, à crête constante, waterline, crayon et d'autres). Utilisez une fraise à bout hémisphérique.
3. Pour la reprise de matière, utilisez le réglage **Rest roughing** de l'opération d'ébauche afin qu'elle travaille sur ce que l'opération précédente a laissé.
4. **Generate** pour chacune, **Simulate**, **Deviate** : cherchez d'abord le surusinage, puis la matière restante.

## Tourner une pièce simple sur un tour

1. Cliquez sur le bouton du mode machine à côté des onglets du ruban et choisissez **Turning**. Le ruban comprend maintenant l'onglet **Turn**.
2. Définissez le brut comme un cylindre et le décalage d'origine au mandrin ou sur la face.
3. Ajoutez **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** et **Part**, dans cet ordre, chacune avec son propre outil.
4. **Generate** pour chacune dans l'ordre, **Simulate**, puis **Post** avec le post-processeur Fanuc Lathe.

## Couper une pièce dans un matériau en feuille

Sur une défonceuse : suivez le pas à pas complet dans [Votre première pièce à la défonceuse](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, coin `G54`, `Drill`, `2D Pocket` et `2D Contour` avec des pattes de maintien — **Tab count**, **Tab width** et **Tab height** sous **Passes** — ainsi que des notes sur la commande RichAuto DSP A11 de la défonceuse d'atelier).

Sur une table plasma : cliquez sur le bouton du mode machine et choisissez **Plasma cutting**, ajoutez une opération **Plasma Profile**, puis réglez **Compensation** et **Direction** sur sa page. Créez l'outil torche avec **Kerf width** ; **Pierce height** se trouve sur la page de l'opération.

**Simulate** et **Post** comme d'habitude.

## Relancer le post-traitement d'une tâche d'usinage pour une autre machine

1. Ouvrez la page **Machine** du réglage et **Load machine (.mch)**, ou choisissez une autre machine, puis choisissez son post-processeur sur la page **Post**.
2. Régénérez les opérations périmées (**Regenerate all stale**, ou **Generate** pour chacune).
3. **Post**. Lisez ce qui est refusé : un refus lié à une limite de la machine nomme l'axe ou le paramètre et la limite. Corrigez le réglage, pas la limite.

## Utiliser la bibliothèque d'outils

**Tools** permet d'exporter une bibliothèque d'outils (**Export library…**) et **Import library…** en relit une, ce qui permet de réutiliser les outils d'une tâche d'usinage à l'autre.

## Enregistrer une disposition des panneaux

Ouvrez **View > Panels > Panel setups...** après avoir disposé les panneaux. Saisissez un nom et choisissez **Save current setup**. Choisissez **Load** à côté d'une disposition enregistrée pour la restaurer, ou **Delete** pour la supprimer. **Reset layout** revient à la disposition par défaut.

La disposition enregistrée conserve les panneaux ouverts, les tailles des divisions, l'ordre des onglets, les onglets actifs, les panneaux repliés et les positions des fenêtres flottantes.

Vous n'avez pas besoin d'un réglage enregistré pour que les panneaux restent là où vous les avez placés. À sa fermeture, CamCraft conserve la disposition du moment, et le démarrage suivant s'ouvre avec elle : un volet Properties que vous avez déplacé à gauche, sous le Browser, y est toujours. **Open with the panels as they were at the last close** est activé par défaut. Désactivez-le pour démarrer avec la présentation par défaut. Une réinitialisation (**Reset layout**, ou **Reset to default** dans cette fenêtre) avant la fermeture donne la présentation par défaut au démarrage suivant. Si la disposition de la dernière fermeture ne peut pas être lue, le dernier réglage que vous avez enregistré ou chargé est utilisé, sinon la présentation par défaut, et la barre d'état en indique la raison.

Les réglages de panneaux sont des paramètres de l'application enregistrés dans `panel-setups.json`, séparément du projet. Le chargement d'une disposition modifie l'état de la vue et n'entre pas dans l'historique d'annulation.

## Pas encore

L'importation d'une bibliothèque d'outils depuis un autre système et un mode machine pour défonceuse (les pattes fonctionnent aujourd'hui sur un Contour de fraiseuse) ne sont pas décrits ici, car ils ne sont pas encore sur `main`.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
