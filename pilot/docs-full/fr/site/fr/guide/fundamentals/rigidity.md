+++
title = "Rigidité, broutage et flexion"
description = "Pourquoi les outils longs, les parois minces et les réglages mal serrés coupent mal, et ce qu'il faut changer."
weight = 4
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**Rapport longueur/diamètre de l'outil.** Un outil fléchit comme une poutre en porte-à-faux : la flexion croît avec le cube de son porte-à-faux et décroît avec la puissance quatrième de son diamètre. Au-delà d'un porte-à-faux d'environ quatre fois son diamètre, un outil exige des coupes plus légères, et au-delà de six environ, des coupes beaucoup plus légères. Un outil qui fléchit coupe une paroi en dépouille, et la pièce reste plus large en bas qu'en haut.

**Parois et fonds minces.** Une paroi mince fléchit en s'écartant de l'outil, revient par élasticité puis est de nouveau coupée, ce qui provoque du broutage, des cotes imprécises et une finition rugueuse. Un fond mince se comporte de la même façon sous une charge axiale.

**Laissez du brut pour la rigidité, et faites sa finition en dernier.** Faites l'ébauche tant que la pièce est encore un bloc épais et rigide. Laissez une surépaisseur de finition, et mettez à la cote les éléments minces par une dernière passe légère, de préférence en plusieurs passes peu profondes, afin que la paroi soit soutenue par de la matière non coupée sous l'outil.

**Déformation de la pièce.** La coupe libère des contraintes dans la matière, et le serrage peut déformer une pièce mince. Le dégrossissage des deux côtés avant la finition de l'un ou de l'autre, ainsi que le desserrage puis le resserrage léger avant une passe de finition, sont des moyens courants de laisser la pièce se détendre.

**En cas de broutage.** Le broutage est une vibration auto-entretenue : un son de hauteur régulière et une surface ondulée. Changez une seule chose à la fois : réduisez l'engagement radial, raccourcissez le porte-à-faux, vérifiez le porte-pièce, puis augmentez ou diminuez un peu la vitesse de broche (la vitesse qui évite une résonance se trouve par essais). Réduire l'avance en gardant la même vitesse aggrave généralement le phénomène, car le copeau devient trop mince.

## Ce que fait CamCraft

- **Stock to leave**, sur l'onglet Passes, est la surépaisseur de finition : le dégrossissage s'arrête à cette distance du modèle, et une opération ultérieure assure la finition. Placez la finition en dernier dans l'ordre ; voir [Ordre des opérations](@/guide/check-and-post/order-of-operations.md).
- **Les pattes de contournage** (nombre, largeur et hauteur des pattes) maintiennent une pièce détourée attachée au brut pendant la coupe de son contour.
- **La prise de passe latérale, la profondeur de passe et l'engagement** sont définis par opération ; une passe de finition légère sur une paroi mince est donc une opération distincte avec ses propres paramètres.
- **Les porte-outils et le porte-à-faux** sont enregistrés avec l'outil, et les collisions avec eux sont contrôlées ([Choix de l'outil](@/guide/fundamentals/tool-selection.md)).
- **Workholding** (porte-pièce) et les montages font partie du réglage, et les collisions avec les montages sont contrôlées ; voir [Porte-pièce](@/guide/set-up/workholding.md).

CamCraft ne modélise ni la flexion de l'outil, ni la déformation de la pièce, ni le broutage. Il ne peut pas vous avertir qu'une paroi est trop mince ou qu'un outil est trop long pour une coupe. Ce jugement, ainsi que le contrôle de la première coupe, vous reviennent.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
