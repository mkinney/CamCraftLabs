+++
title = "Avances et vitesses"
description = "Vitesse de coupe, avance par dent, engagement et amincissement du copeau, et où CamCraft les enregistre et les limite."
weight = 1
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

L'avance et la vitesse sont les deux nombres qui décident si une coupe est rapide, propre et sans casse : à quelle vitesse l'outil tourne et à quelle vitesse il se déplace.

## Les principes

**Surface speed** est la vitesse à laquelle l'arête de coupe se déplace dans la matière au diamètre extérieur de l'outil. Elle dépend de la matière usinée et du matériau de l'outil, pas de la taille de l'outil. **L'avance par dent** (`fz`) est la quantité de matière que chaque goujure enlève par tour. Trop faible, l'outil frotte au lieu de couper et provoque l'usure de l'arête ; trop forte, elle surcharge l'arête.

Les deux formules qui les convertissent en réglages de la machine :

- vitesse de broche : `n = Vc x 1000 / (pi x D)`, avec `Vc` en m/min, `D` en mm et `n` en rpm (en unités en pouces, `n = Vc x 12 / (pi x D)` avec `Vc` en pieds par minute et `D` en pouces) ;
- vitesse d'avance : `vf = fz x z x n`, où `z` est le nombre de goujures.

**Engagement.** L'engagement radial (`ae`, la prise de passe latérale) est la part du diamètre engagée latéralement dans la coupe ; l'engagement axial (`ap`, la profondeur de passe) est la profondeur. Une grande profondeur axiale avec un faible engagement radial est la manière habituelle d'utiliser toute la longueur taillée.

**Amincissement du copeau.** Lorsque l'engagement radial est inférieur à la moitié du diamètre, chaque goujure quitte la coupe avant d'avoir pris un copeau de pleine épaisseur. Le copeau réel est plus mince que `fz`. Pour une coupe d'épaulement à l'équerre, le rapport est `2 x sqrt(r - r^2)`, avec `r = ae / D`. Pour conserver l'épaisseur de copeau voulue avec de faibles valeurs de prise de passe latérale, augmentez l'avance programmée de l'inverse de ce rapport. La compensation a une limite : avec une prise de passe latérale très faible, le facteur s'emballe, il est donc plafonné.

**Avances de plongée et de rampe.** La plongée charge l'outil axialement, là où une fraise en bout est la plus faible et où les copeaux ne peuvent pas s'évacuer ; l'avance de plongée est donc bien plus faible que l'avance de coupe. Une entrée en rampe ou en hélice répartit la descente sur une trajectoire plus longue.

**Interpréter la coupe.** Un son régulier et uniforme est bon signe. Un sifflement aigu ou un broutage signifie que la vitesse ou l'engagement ne convient pas. Les copeaux doivent sortir en boucles nettes, de couleur uniforme. Des copeaux bleus ou foncés dans l'acier, ou des copeaux fondus et soudés dans l'aluminium, signifient qu'il y a trop de chaleur pour l'avance. Ce sont des repères pour les premières coupes, pas des valeurs chiffrées.

**Sur une machine moins rigide**, il faut réduire l'engagement et l'avance avant de réduire la vitesse. Diminuer l'engagement radial est généralement le premier changement à faire.

## Ce que fait CamCraft

Dans l'onglet **Feeds** d'une opération :

- **Spindle speed** est affichée et modifiable en tr/min, ou sous forme de vitesse de coupe au diamètre de l'outil : en m/min dans un document en millimètres, en pieds de surface par minute (SFM) dans un document en pouces. La vitesse est enregistrée avec l'outil.
- **Feed** et **Plunge feed** sont des valeurs distinctes sur l'opération.
- **Climb milling** est une case à cocher (voir [Stratégie de trajectoire d'outil](@/guide/fundamentals/toolpath-strategy.md)).
- Le groupe **Cutting data** contient la matière de la pièce à usiner du document, le matériau de l'arête de l'outil (HSS ou carbure) et le nombre de goujures. Lorsque les trois sont indiqués, **Suggested** affiche une vitesse de rotation et une avance de départ calculées avec les formules ci-dessus. Rien ne change tant que vous ne cliquez pas sur **Apply suggestion**, et l'application s'annule en une seule étape.
- `camcraft-tools speeds` refuse un diamètre d'outil nul, négatif, non fini ou supérieur à 1000 mm, ainsi qu'un diamètre si petit que la vitesse de broche ou l'avance provoque un dépassement de capacité. Aucun chiffre n'est alors affiché. Le message de refus indique le matériau de l'outil et le diamètre. La commande accepte un diamètre supérieur à 0 et allant jusqu'à 1000 mm. La fonction **Suggest feeds and speeds** de la bibliothèque d'outils refuse aussi un diamètre qui n'est pas supérieur à zéro.
- Les valeurs suggérées proviennent d'une petite table intégrée de groupes de matières de pièce à usiner, comprenant les métaux, les plastiques et les matériaux à base de bois pour défonceuse, avec des valeurs de départ prudentes. Ce sont des points de départ, pas des limites. La suggestion respecte la limite de broche de la machine du réglage. Si aucune machine n'est montée, elle respecte la limite du fichier machine par défaut, qui est celui avec lequel le post-processeur contrôle le réglage, de sorte que la vitesse de rotation suggérée est acceptée au post-traitement. Les notes le signalent alors ("no machine is mounted on this setup: the post checks it against the default machine file", soit : aucune machine n'est montée sur ce réglage, le post-processeur le contrôle avec le fichier machine par défaut). La table ne couvre pas tous les types d'outils : lorsqu'elle ne peut rien suggérer, elle le dit en nommant le type.
- La compensation de l'amincissement du copeau n'est appliquée que lorsque l'opération indique une charge d'engagement optimale. L'évidement adaptatif le fait.
- Les outils de tour peuvent indiquer une vitesse de coupe constante et une avance par tour ; le post-processeur écrit alors une vitesse de coupe constante avec une limitation de la vitesse de rotation maximale.

**Limites imposées par CamCraft.** La suggestion est bornée par la plage de broche et le plafond d'avance indiqués pour la machine montée, et chaque bornage est nommé dans la suggestion. Indépendamment de cela, le contrôle du programme refuse de post-traiter une opération dont l'outil tourne au-dessus ou au-dessous de la vitesse de rotation indiquée pour la machine, ainsi qu'une opération dont la puissance de broche estimée dépasse la puissance indiquée pour la machine (seulement lorsque la machine, le matériau, les goujures et l'engagement sont tous indiqués ; CamCraft n'affirme rien à partir d'une valeur non indiquée).

Un réglage qui fait tourner la pièce à usiner peut aussi indiquer une **limite de vitesse de rotation du porte-pièce** (la valeur admissible du mandrin ou de la pince). À vitesse de coupe constante, le plafond de vitesse de rotation devient la plus basse des limites de la machine, de l'outil et du porte-pièce. À vitesse de rotation constante, une opération qui dépasse cette limite est refusée, avec un message qui la nomme, et sa vitesse n'est pas plafonnée, car la coupe a été prévue à cette vitesse. Cela inclut le tournage avec la pièce dans la broche sur une fraiseuse, qui exige la valeur admissible de la pince. Le fraisage ordinaire ne fait pas tourner la pièce à usiner. Voir [Réglages](@/guide/set-up/setups.md) et [Porte-pièce](@/guide/set-up/workholding.md).

CamCraft ne mesure ni le son ni la couleur des copeaux, et ne modélise pas la rigidité de la machine. C'est à la première coupe que vous apprenez si les valeurs conviennent.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
