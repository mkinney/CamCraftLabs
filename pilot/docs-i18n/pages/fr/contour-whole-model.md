> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Contournage 2D sur un modèle entier

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un **2D Contour** sans aucune face ni arête sélectionnée coupe tout autour de la pièce entière. Quand la pièce s'élargit vers l'extérieur sous Top Z (un épaulement, un gradin, un chanfrein), le contournage suit chaque contour inférieur plus large jusqu'à Bottom Z.

## Un nouveau contour descend par paliers depuis Top Z

Le contournage ne connaît pas le contour du brut. Il considère la matière à l'extérieur de la pièce comme montant jusqu'à Top Z, ou jusqu'au sommet du brut quand le brut dépasse Top Z. Un contour qui s'étend à l'extérieur de toutes les passes coupées avant lui est coupé depuis Top Z vers le bas, une profondeur de passe à la fois. La première passe du nouveau contour n'est jamais enterrée au niveau où ce contour apparaît.

## La mince bande d'un chanfrein lent

Un contour qui s'étend de moins de 0.05 mm à l'extérieur des passes coupées avant lui n'est pas descendu par paliers depuis Top Z. Il n'est coupé qu'à son propre niveau. Cette passe coupe aussi la mince bande à l'extérieur des passes précédentes, sur toute la hauteur depuis Top Z jusqu'à la passe, en une seule coupe.

Cela se produit sur un chanfrein lent ou une légère dépouille : chaque bande de profondeur grandit alors de moins de 0.05 mm. Cas mesuré : un chanfrein circulaire qui grandit de 0.02 mm par mm de profondeur, avec une profondeur de passe de 2 mm, laisse de minces bandes de 0.04 mm de large. La dernière bande de profondeur coupe sa mince bande sur 20 mm de haut, de Top Z jusqu'à Bottom Z.

L'engagement radial d'une telle coupe est inférieur à 0.05 mm, comme sur une passe de finition légère, mais sur toute la longueur taillée engagée dans la coupe. Si votre outil ou votre matière ne peut pas le supporter, utilisez une profondeur de passe plus petite, ou coupez le chanfrein dans sa propre opération.

## Remarques que donne le contournage

- "the outline changes between Z a and Z b but has no floor level there" (le contour change entre Z a et Z b mais n'a pas de niveau de fond à cet endroit) : une paroi entre deux bandes de profondeur n'a aucun niveau où l'outil peut se dégager de la pièce. Cette paroi n'est pas coupée. Utilisez une profondeur de passe plus petite.
- "the ring at (x, y) has no floor level between Z a and Z b" (l'anneau en (x, y) n'a pas de niveau de fond entre Z a et Z b) : même chose pour un contour d'une bande qui coupe d'autres contours.
- "stock stays near (x, y) between the sweeps of two outlines" (du brut reste près de (x, y) entre les balayages de deux contours) : le contournage ne dégage pas le brut entre les passes autour de deux contours.
- "levels below skipped" (niveaux inférieurs ignorés) : un contour se termine sur de la matière solide de la pièce, et aucune bande suivante ne coupe les niveaux en dessous. Là où la pièce ne peut pas être sectionnée, le contournage s'arrête et nomme cet endroit, au lieu de donner cette remarque. Un alésage qui se rétrécit vers le bas ne donne pas une telle remarque : l'alésage plus étroit est coupé dans la bande suivante.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
