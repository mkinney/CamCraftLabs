+++
title = "Ordre des opérations"
description = "Comment ordonner les opérations d'une tâche d'usinage, et comment CamCraft vous aide à vérifier l'ordre."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

L'ordre d'un programme est une décision d'usinage, et c'est l'une des principales compétences en FAO. Les mêmes opérations dans un ordre différent peuvent couper plus vite, mieux tenir la pièce, laisser une plus belle finition ou casser un outil. CamCraft post-traite les opérations dans l'ordre affiché par le navigateur : l'ordre que vous choisissez est donc celui que la machine exécute.

## Les principes et leurs raisons

- **Dressez d'abord la face.** Le dressage crée une face de référence plane et un Z connu. Chaque profondeur qui suit est mesurée à partir d'une surface que vous avez coupée, et non d'une coupe de scie brute.
- **L'ébauche avant la finition.** Le dégrossissage enlève la plus grande partie de la matière et laisse une surépaisseur régulière. La passe de finition coupe ensuite avec une charge légère et constante, ce qui maintient stables la flexion et l'usure de l'outil, et garde la surface homogène.
- **Les grosses coupes tant que la pièce est rigide.** Enlevez le gros de la matière tant que le brut est encore un bloc solide. Les parois minces, les nervures hautes et les petits bossages passent en dernier, car une fois isolés, ils fléchissent, broutent et peuvent bouger sous la coupe.
- **D'abord les gros outils, puis les petits pour ce qu'ils ont laissé.** Une grosse fraise dégage vite la matière, mais ne peut pas entrer dans les coins serrés. Une plus petite nettoie ensuite uniquement ce qui reste : elle passe donc peu de temps à couper et subit moins d'usure.
- **Les trous par étapes.** Pointez ou centrez d'abord pour que le foret démarre bien centré, puis percez, puis passez l'alésoir, faites un alésage, taraudez ou filetez à la fraise. Le choix de percer avant ou après une poche au même endroit dépend de l'évacuation des copeaux et du débouchage : si vous percez d'abord, la fraise de la poche dispose d'un avant-trou ; si vous percez ensuite, le foret rencontre un fond plat au lieu d'un fond interrompu.
- **Les chanfreins et l'ébavurage en dernier.** Cassez une arête seulement après la finition des faces qui la forment, sinon la passe suivante laisse une nouvelle bavure ou supprime le chanfrein.
- **Changements d'outil ou regroupement par fonction.** Faire ensemble toutes les opérations d'un même outil économise des changements d'outil. Faire ensemble toutes les opérations d'une même fonction peut éviter des repositionnements et rapproche dans le temps le dégrossissage et la finition de cette fonction. Aucune des deux méthodes ne l'emporte toujours : préférez moins de changements, sauf si la pièce bouge ou refroidit entre les passes qui doivent correspondre.
- **Regroupez par réglage.** Faites dans le premier réglage tout ce dont le second a besoin pour tenir et positionner la pièce : une face de référence propre, un chant d'équerre, un alésage de positionnement. Voir [Réglages](@/guide/set-up/setups.md).
- **Tournage.** Dressez l'extrémité, faites l'ébauche de l'extérieur, puis sa finition, taillez les gorges, filetez, puis tronçonnez la pièce. Effectuez les travaux intérieurs (perçage et alésage) avant que la pièce ne soit affaiblie par des gorges profondes ou un long porte-à-faux.
- **Multiaxe.** Regroupez les passes qui partagent une même inclinaison ou un même angle d'indexage, et choisissez l'ordre des indexages de façon que la course de l'axe rotatif soit la plus faible possible.

Ce sont des habitudes, pas des lois. Pour une pièce mince et longue, il peut être préférable de la finir au milieu du programme afin qu'elle reste rigide, et une matière tendre peut n'avoir besoin d'aucune finition séparée. Choisissez en fonction de la pièce que vous avez devant vous.

## Comment CamCraft prend en charge l'ordre

### Changer l'ordre

Faites glisser une opération dans le navigateur pour la déplacer, ou appelez l'outil MCP `reorder_operation` pour en déplacer une avant ou après une autre opération du même réglage. Les deux exécutent la même commande annulable : une seule annulation défait donc le déplacement. Le déplacement d'une opération vers un autre réglage est refusé : l'opération appartient à un seul réglage, créez-la donc plutôt dans cet autre réglage.

L'ordre est enregistré avec le projet et constitue l'unique ordre du programme. Le post-traitement le lit, tout comme la simulation et le calcul de la matière restante : ce que vous voyez dans le navigateur est donc ce qui est post-traité et simulé. Voir [Post-traitement](@/guide/check-and-post/posting.md).

### Les opérations suivantes voient les précédentes

Pour les types d'opérations eux-mêmes, voir [Opérations](@/guide/operations/_index.md).

CamCraft coupe le brut en avançant dans l'ordre du programme, de sorte qu'une opération voit la matière laissée par les précédentes :

- **3D Pocket** a une option **Rest roughing** : une série finale de passes étagées qui coupe ce que les passes de niveau ont laissé en place, à la moitié du pas.
- Les vérifications de portée et de porte-outil de l'opération **Drill** lisent la surface que laissent les opérations précédentes du réglage. Un perçage après une poche est jugé par rapport au fond de la poche, et non par rapport au dessus d'origine du brut.
- Un nouveau réglage peut prendre comme brut ce que laisse le réglage précédent, de sorte que la vérification, l'usinage des restes et les contrôles du montage de ce réglage voient la pièce usinée. Voir [Reporter le brut au réglage suivant](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

De ce fait, déplacer une opération peut changer ce que fait une autre. Après un changement d'ordre, régénérez les opérations qui la suivent et vérifiez le résultat.

### Les refus qui dépendent de l'ordre

CamCraft préfère refuser plutôt que de couper avec un mauvais programme (voir [Lire un refus](@/guide/reference/refusals.md)). Certains refus découlent de l'ordre, car ils jugent l'outil par rapport à la matière présente à ce stade :

- Un foret dont la goujure n'atteint pas le fond du trou est refusé avec un message tel que "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (la goujure de l'outil atteint ... mm ; au-delà, la queue avance dans le brut non usiné, ce qui est une collision). Comme la vérification lit le brut laissé par les opérations précédentes, déplacer le perçage après une poche qui a abaissé la surface peut lever le refus, et le replacer avant la poche peut le faire réapparaître.
- Une queue ou un porte-outil qui se trouve dans le vide, parce qu'une opération précédente du réglage y a enlevé la matière, n'est pas mis en cause. CamCraft réexamine chaque mise en cause d'une queue ou d'un porte-outil d'après ce que les opérations précédentes ont laissé en place, comme il le fait pour les déplacements rapides et les plongées. La mise en cause est maintenue pour une avance rapide, un mouvement incliné et le premier mouvement d'un cycle fixe, ainsi que partout où la matière précédente ne peut pas être lue. Un porte-outil au-dessus d'une matière encore en place est toujours refusé.
- Un taraud est jugé au noyau de son filetage. Un taraud dont le pas est trop grand pour laisser un noyau est refusé par un message qui le nomme ("tap leaves no thread core", le taraud ne laisse aucun noyau de filetage).

L'ordre est lui aussi jugé. Un taraud ou une fraise à fileter est vérifié par rapport au brut que laisse la partie du programme qui précède : un trou qu'aucune opération antérieure du réglage n'a ouvert assez profondément est refusé par un message qui le désigne ("the hole at (x, y) is not drilled yet", le trou en (x, y) n'est pas encore percé). Placez dans l'ordre le pointage, le perçage au foret, puis le filetage ou le taraudage, et confirmez avec la simulation.

Un trou débouchant peut sortir à l'air libre sous la pièce. Lorsque le foret a traversé une patte pour déboucher dans un espace vide, comme l'espace entre les deux pattes d'une chape ou le vide sous un porte-à-faux, le taraud ou la fraise à fileter peut descendre dans cet espace. La vérification lit la matière que les opérations précédentes ont réellement laissée au-dessus du trou, et pas seulement la surface supérieure. Un brut qu'aucun foret n'a ouvert est toujours refusé.

### La simulation comme vérification

Parcourez **Simulate** pas à pas dans l'ordre du programme avant le post-traitement, et utilisez **Deviate** pour voir où il reste de la matière ou où le programme a coupé dans la pièce. Un mauvais ordre s'y révèle souvent en premier : un outil en passe à vide, une passe de finition qui rencontre un épaulement épais, un foret qui entre dans un brut non usiné.

## Un exemple détaillé

Une petite plaque, 80 x 50 x 20 mm, avec une poche, quatre trous débouchants et une arête extérieure chanfreinée. Un premier jet, dans l'ordre où les opérations ont été créées :

| # | Opération | Outil |
|---|---|---|
| 1 | Chanfreiner l'arête extérieure | Fraise conique à 90 degrés |
| 2 | Poche (finition, pleine profondeur) | Fraise en bout de 6 mm |
| 3 | Percer quatre trous | Foret de 8 mm |
| 4 | Dresser le dessus | Fraise à dresser de 50 mm |
| 5 | Poche (ébauche) | Fraise en bout de 12 mm |

Après réorganisation avec le navigateur (ou `reorder_operation`) :

| # | Opération | Outil |
|---|---|---|
| 1 | Dresser le dessus | Fraise à dresser de 50 mm |
| 2 | Poche (ébauche) | Fraise en bout de 12 mm |
| 3 | Poche (finition) | Fraise en bout de 6 mm |
| 4 | Percer quatre trous | Foret de 8 mm |
| 5 | Chanfreiner l'arête extérieure | Fraise conique à 90 degrés |

Pourquoi le second ordre est meilleur :

- Le dressage passe au début : chaque profondeur suivante se mesure ainsi à partir du dessus déjà coupé.
- La poche est divisée en une ébauche puis une finition. La grande fraise enlève le gros de la matière et la petite ne fait que nettoyer et assurer la finition, au lieu que la petite fraise fasse tout.
- Les trous viennent après la poche : le foret n'est donc pas interrompu par une paroi de poche à l'état d'ébauche, et sa portée est contrôlée par rapport à la surface qui existe désormais.
- Le chanfrein vient en dernier, après la finition de la face supérieure et des arêtes de la poche qu'il casse, afin qu'aucune passe ultérieure n'y laisse de bavure.
- Les gros outils passent en premier, et la finition délicate passe en dernier.

Pour passer de la première liste à la seconde, placez "Face top" (dresser le dessus) et la poche d'ébauche en tête, puis la poche de finition et le foret, et mettez "Chamfer outer edge" (chanfrein de l'arête extérieure) à la fin. Ensuite, simulez et vérifiez le résultat avant le post-traitement.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
