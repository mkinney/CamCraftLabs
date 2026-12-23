+++
title = "Finition de surface et tolérance"
description = "Prise de passe latérale et hauteur de crête, surépaisseur de finition, réglages de tolérance et tenue des cotes d'un réglage à l'autre."
weight = 6
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**Hauteur de crête.** Un outil hémisphérique ou à bout arrondi qui se décale sur une surface courbe laisse une crête entre les passes. Pour un bout sphérique de rayon `R` et une prise de passe latérale `s`, la hauteur de crête est `h = R - sqrt(R^2 - (s/2)^2)`, soit environ `s^2 / (8R)`. Pour atteindre une hauteur visée, la prise de passe latérale est d'environ `sqrt(8 R h)`. Diviser par deux la prise de passe latérale réduit la crête au quart, pour un temps de coupe double. Sur un fond plat avec une fraise en bout plate, la prise de passe latérale ne laisse aucune crête, mais il faut tout de même un recouvrement.

**Surépaisseur de finition.** Laissez une couche mince et régulière pour la passe de finition et coupez-la avec une charge légère et constante. S'il y en a trop peu, l'outil de finition frotte sur un dégrossissage irrégulier ; s'il y en a trop, il fléchit.

**Tolérance du modèle et tolérance de la trajectoire d'outil.** Le modèle a des tolérances dimensionnelles (ce que le plan autorise). La trajectoire d'outil a sa propre tolérance : l'erreur maximale due à l'approximation des courbes par des mouvements courts. Gardez la tolérance de la trajectoire d'outil nettement inférieure à la tolérance de la pièce, par exemple une fraction de celle-ci. Une valeur plus serrée produit des programmes plus gros et des mouvements plus lents sur la machine.

**Tenir une tolérance d'un réglage à l'autre.** Chaque nouveau bridage de la pièce ajoute une erreur de position. Pour les éléments qui doivent respecter une relation précise entre eux, il vaut mieux les couper dans le même réglage, ou les positionner à partir d'une référence commune, telle qu'un trou alésé ou une face usinée.

## Ce que fait CamCraft

- **Cusp height** est un paramètre des opérations de fraisage. Dans les types de finition 3D, c'est le budget de finition : l'espacement des lignes et des niveaux en est déduit, de sorte que la crête est à peu près égale à la valeur de Cusp height (un peu plus pour une valeur grossière). Lorsque la prise de passe latérale est sur **Auto**, CamCraft la calcule à partir de Cusp height et de l'outil selon la loi des crêtes ; une prise de passe latérale indiquée la remplace.
- Le réglage de tolérance **Chord tolerance** est disponible sur les motifs de finition 3D qui proposent des lignes et des arcs ajustés. Il limite l'erreur de corde lorsque ces mouvements suivent le modèle. **Auto** utilise un quart de la valeur de Cusp height. Ce paramètre régit l'approximation des courbes, indépendamment de la hauteur de crête entre les passes.
- **Un contrôle des crêtes** sur la finition 3D signale une crête qui sort de la tolérance. Elle est affichée et nommée sur l'opération, mais c'est une remarque sur la qualité et elle ne bloque jamais le post-traitement (ce n'est ni un surcreusement ni une collision).
- **Stock to leave** est la surépaisseur de finition.
- **Setups** : le brut et le décalage d'origine peuvent être reportés d'un réglage à l'autre (**Carry stock and WCS over**), et un réglage ultérieur peut voir la matière laissée par un réglage précédent. Voir [Réglages](@/guide/set-up/setups.md).

CamCraft ne lit pas les tolérances dans le modèle et ne compare pas une cote programmée à un plan. Le programme est une trajectoire vers la géométrie du modèle ; c'est en mesurant la pièce que l'on détermine si elle respecte le plan. La précision du réglage d'un serrage à l'autre dépend de votre porte-pièce et de votre prise d'origine, et CamCraft ne peut pas la vérifier.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
