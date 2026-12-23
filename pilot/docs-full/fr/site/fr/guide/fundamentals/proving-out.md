+++
title = "Mettre au point un programme"
description = "La simulation, la vérification et la signification de ses refus, l'essai à vide, le mode bloc par bloc et le contrôle de la première pièce."
weight = 7
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

Un programme est l'affirmation qu'une trajectoire est sûre et enlève la bonne matière. Prouvez-le par étapes, chacune moins coûteuse qu'une collision :

1. **Simulate** la coupe du brut et comparez le résultat avec le modèle.
2. **Faites un essai à vide** sur la machine, broche arrêtée et outil bien au-dessus de la pièce (par exemple avec le décalage Z relevé), en surveillant toute la trajectoire pour repérer tout imprévu.
3. **Passez en bloc par bloc** pour les premières coupes : une ligne à la fois, avec les potentiomètres d'avance et d'avance rapide réduits, une main sur le bouton d'arrêt, en surveillant la distance restant à parcourir.
4. **Première pièce.** Coupez une pièce, mesurez-la, et alors seulement lancez la série.

Le logiciel vérifie les données du modèle, du brut, de l'outil et de la machine qui lui ont été fournies. Il ne peut pas voir une bride que vous avez oublié de saisir ni une longueur d'outil erronée.

## Ce que fait CamCraft

- **Simulate** exécute le programme sur le brut. **Deviate** colore les endroits où il reste de la matière ou ceux où le programme a coupé dans la pièce, et **Frame rest** et **Frame gouge** amènent au pire endroit de chaque catégorie. **Paths** affiche ensemble les trajectoires d'outil en cache.
- **Verify** s'exécute au moment de **Post**. Il n'écrit le programme que si chaque opération est générée et à jour, qu'aucune ne porte d'avertissement bloquant et que le programme entier est validé : aucune entaille dans la pièce, aucun mouvement ne heurte un montage, aucune avance rapide ne traverse le brut et aucun mouvement ne dépasse une limite indiquée pour la machine montée. Voir [Post-traitement](@/guide/check-and-post/posting.md).
- **Ce que signifie un refus.** Le message nomme l'opération et le problème. Un refus pour entaille signifie que la fraise simulée a enlevé de la matière du modèle ; un refus pour avertissement nomme les mouvements signalés, qui sont marqués dans la fenêtre de visualisation. La table des messages courants se trouve dans [Comprendre un refus](@/guide/reference/refusals.md) et [Dépannage](@/guide/reference/troubleshooting.md).
- **Pourquoi refuser plutôt qu'avertir.** Un avertissement dans une boîte de dialogue est validé d'un clic sans être lu, et le programme est tout de même post-traité. Lorsque le fichier de sortie pourrait envoyer l'outil dans la pièce ou dans un montage, CamCraft n'écrit rien et laisse intact tout fichier existant. Les remarques indicatives s'affichent sur l'opération sans bloquer le post-traitement. Elles portent par exemple sur la qualité des crêtes, la distance de recherche du palpeur, la portée des goujures, le choix de l'entrée et l'engagement. Lisez ces remarques avant de couper ; une remarque ne remplace pas les contrôles de collision.
- **« Non évalué » ne veut pas dire « correct ».** Une recherche de matière cachée qui atteint son budget est signalée comme non évaluée et bloque le post-traitement. Elle n'est jamais comptée comme une matière restante nulle. Si la simulation du brut pour le programme ne peut pas aboutir, elle en indique la raison. Le post-traitement ne peut se poursuivre que si les contrôles à jour des opérations couvrent le programme et si les autres contrôles requis réussissent ; sinon, il est refusé. En mode Envelope, une coupe droite, outil vertical, à la fraise en bout plate ou à la fraise torique est contrôlée contre le solide du modèle pour détecter les surcoupes ; tout arc ou toute coupe inclinée avec ces outils est refusé par sécurité, comme une surcoupe. Pour une finition 3D Finish Waterline avec ces fraises, Envelope mesure ensuite le brut restant : les marques en escalier entre les niveaux apparaissent comme une remarque sur les crêtes, et le brut resté dans un coin plus serré que la fraise est désigné (type MCP `rest_unformed`) et bloque le post-traitement. Pour toute autre coupe à la fraise plate ou torique, Envelope ne mesure pas le brut restant. Une fois terminé le contrôle géométrique avec outil vertical, il signale `flat or bull-nose rest unmeasured from move <n>` (type MCP `rest_unjudged`) et bloque le post-traitement au lieu de considérer le brut restant comme nul. Un arc ou une coupe inclinée impossible à évaluer signale à la place une surcoupe, sans cet avertissement sur le reste. (3D Finish n'accepte une fraise en bout plate ou une fraise torique que dans son motif Waterline ; les autres opérations de fraisage en mode Envelope exigent toujours des outils à bout sphérique.)
- **Brut qu'une fraise à bout hémisphérique ne peut pas atteindre.** Lors d'une passe avec la fraise hémisphérique verticale, le brut caché sous la matière de la pièce elle-même - un alésage transversal fermé, une contre-dépouille - qu'aucune position de la fraise venant du dessus ne peut toucher sans couper la pièce située au-dessus est désigné avec sa profondeur et son emplacement (type MCP `beyond_reach`) et ne bloque pas le post-traitement : un autre réglage ou une fraise pour contre-dépouille doit le couper. Lors d'une passe inclinée, ce brut reste compté comme brut restant de la passe et bloque le post-traitement ; avec une fraise hémisphérique à col, la portée s'arrête au col, de sorte que le brut situé sous un surplomb sous lequel le col pourrait passer bloque aussi le post-traitement.
- **Les fiches de réglage** énumèrent, pour l'opérateur, les outils de chaque réglage dans l'ordre des changements d'outil, avec le temps estimé.

Un contrôle au vert n'est pas une garantie. Pour tout nouveau programme, effectuez les étapes ci-dessus : essai à vide, exécution bloc par bloc et contrôle de la première pièce.

## Simulation du brut dans CamCraft

Les points suivants décrivent ce que fait la simulation du brut dans cette version :

- Lorsque la ligne Stock du réglage actif est masquée dans le Browser, la ligne située sous les commandes de lecture de la simulation indique : "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Le brut est masqué, l'enlèvement de matière n'est donc pas affiché. Affichez la ligne Stock dans le Browser pour le voir.)
- Lorsque le programme comporte plusieurs réglages, la simulation montre le brut non usiné. Il ne s'agit que d'un affichage. La carte de lecture indique "Uncut stock shown (display only)" (brut non usiné affiché, affichage seulement), et la ligne au-dessus de la vue désigne le brut qu'utilisent les opérations, par exemple "the operations of Setup2 use what Setup1 leaves behind". La page des paramètres d'un tel réglage l'indique aussi.
- Le moteur à champ coupe par tronçons les longues passes et les plongées profondes d'un outil large. Un mouvement court d'un outil large coupe aussi. Auparavant, le moteur à champ refusait des mouvements que le moteur à colonnes coupait.
- Un côté du brut qui dépasse un nombre entier de cellules de seulement quelques incréments en virgule flottante ne reçoit ni colonne, ni tranche, ni cellule de verdict supplémentaire.
- Un fond coupé situé sur le réseau d'échantillonnage donne, par la méthode des tétraèdres marchants, un maillage formant un solide fermé valide, même lorsque ses échantillons ont des valeurs minuscules des deux signes.
- Le contrôle de fermeture du maillage refuse une arête appartenant à quatre facettes ou plus, et pas seulement à un nombre impair de facettes. Pour un tel maillage, le logiciel se rabat sur les tétraèdres marchants.
- L'export du brut écrit le maillage d'un brut usiné sous forme de solide fermé, même là où ses sommets sont plus rapprochés que la précision en virgule flottante du fichier STL. Avant d'écrire, il soude et vérifie les sommets qui se confondent dans le fichier.
- Une avance rapide verticale en fraisage qui traverse la pièce finie est bloquée. Les anciens caches de finition doivent être générés à nouveau.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
