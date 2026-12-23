+++
title = "Palpage"
description = "L'opération Probe : ce qu'elle trouve, ses réglages et valeurs par défaut, ce qu'elle écrit dans le programme et les protections autour du stylet."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page est la référence pour **Probe**, dans le groupe **Drilling** du ruban des [opérations](@/guide/operations/_index.md). Pour les onglets eux-mêmes et ce qu'un clic sélectionne, voyez la page des opérations ; pour ce que signifie un refus en général, voyez [Lire un refus](@/guide/reference/refusals.md).

Les longueurs sont en mm (en pouces dans un document en pouces), les avances en mm/min (in/min).

Le bleu montre la course de l'opération ; l'orange en tirets montre l'approche et le retrait ; le gris montre la pièce à usiner. Ces schémas ne sont pas des trajectoires CN générées et ne sont pas à l'échelle.

## Probe

<!-- catalog:examples:start -->
**Exemples de cas**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vue d'un palpeur qui s'approche d'une surface, mesure et recule.](../../../operation-paths.svg#Probe)

**Usage :** mesurer la pièce sur la machine avec un palpeur à déclenchement monté dans la broche, puis soit définir un décalage d'origine d'après ce qu'il trouve, soit contrôler la pièce par rapport au modèle. L'opération ne coupe rien et n'enlève pas de brut.

**L'outil.** Un palpeur à déclenchement ; tout autre outil est refusé : "a probe operation mounts a touch probe, not a ..." (une opération de palpage monte un palpeur à déclenchement, et non un ...). Le diamètre de la bille du stylet est le diamètre de l'outil.

**Sélections.** Un élément sélectionné dans l'onglet Geometry initialise l'opération ; la sélection écrit le mode, les directions et le contact attendu, et une seule annulation la défait :

- une face plane : un palpage **Face** contre sa normale sortante ;
- une arête rectiligne : un palpage **Edge** sur la face latérale située sous elle ;
- un coin : un **Outside corner**, avec un palpage en X et un palpage en Y ;
- une paroi verticale ronde ou un bord rond : un **Bore centre** ou un **Boss centre**.

Ce que le palpeur ne peut pas toucher de façon fiable est refusé : "the picked face is not planar - a face touch needs a flat face" (la face sélectionnée n'est pas plane - un palpage de face exige une face plane) ; "the picked face looks down - the stylus only descends in Z; probe it from a side" (la face sélectionnée est orientée vers le bas - en Z, le stylet ne palpe qu'en descendant ; palpez-la par un côté) ; "the picked face stands ... off X, Y and Z - a probe touches along an axis" (la face sélectionnée est écartée de ... des axes X, Y et Z - un palpeur touche suivant un axe) ; "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (la paroi sélectionnée n'est pas verticale (cône, congé de raccordement ou paroi inclinée) - le centre d'un alésage ou d'un bossage se trouve sur une paroi ronde verticale).

| Onglet | Réglage | Par défaut |
|---|---|---|
| Géométrie | Recherche | Face (Arête, Coin extérieur, Centre d'alésage, Centre de bossage, Bossage rectangulaire / âme, Poche rectangulaire / rainure) |
| Géométrie | Palper vers | -Z (un coin : directions de palpage X et Y, +Y pour Y) |
| Géométrie | Rayon (alésage / bossage) | 10 |
| Géométrie | Longueur en X / Largeur en Y (rectangle) | 0 / 0 (0 ignore cet axe) |
| Géométrie | Contact attendu X / Y / Z | 0, 0, 0 (la sélection le définit) |
| Hauteurs | Dégagement (plan de sécurité) | 25 au-dessus du dessus du brut |
| Passes | Distance d'approche | 5 |
| Passes | Distance de palpage | 1 |
| Passes | Recul | 1 |
| Passes | Profondeur sous l'arête / Retrait depuis le coin | 3 / 5 |
| Avances | Avance de recherche / Avance de mesure | 300 / 30 |
| Machine | Résultat | Définir G54 (Signaler et arrêter, Définir G54 à G59) |
| Machine | Tolérance | 0.5 |

Chaque palpage est une recherche rapide, un recul puis un second palpage lent de mesure ; un centre est la moyenne de palpages sur des parois opposées. Un **bossage rectangulaire** (ou une âme) est palpé de l'extérieur vers l'intérieur, avec deux palpages en X et deux en Y ; on entre dans une **poche rectangulaire** (ou une rainure) en son centre et on la palpe vers l'extérieur. Une dimension de 0 ignore son axe, de sorte qu'une âme ou une rainure n'est palpée que suivant un seul axe. Un rectangle donne aussi l'erreur de dimension sur chaque axe palpé : la distance entre les deux déclenchements moins la distance nominale (l'effet de la bille du stylet s'annule). Une valeur positive correspond à un élément plus grand. L'erreur de dimension est seulement signalée ; **Tolerance** s'applique au centre. La **Probe distance** est une limite de recherche au-delà du contact attendu, et non une destination : le palpeur s'arrête là où il touche et déclenche une alarme si rien ne l'a déclenché d'ici là.

**Ce qu'elle écrit.** Le post-processeur écrit chaque palpage comme un déplacement de palpage (skip), le recul comme un déplacement incrémental à partir de l'endroit, quel qu'il soit, où le stylet s'est déclenché, et les déplacements entre les palpages comme des déplacements protégés qui s'arrêtent en cas de contact imprévu. Vient ensuite le résultat : avec **Set G54..G59**, la position trouvée est écrite dans ce décalage d'origine ; avec **Report and stop**, rien n'est défini. Dans les deux cas, une position trouvée qui s'écarte du modèle de plus de **Tolerance** arrête le programme avec un message, et un palpage qui ne trouve rien déclenche une alarme.

**Les valeurs que communique un programme Tormach (PathPilot).** Toutes les valeurs sont dans l'unité du programme (pouces dans un programme G20, mm dans un programme G21). Chaque valeur a une ligne `DEBUG` dans l'affichage d'état, qui indique l'unité ; le programme ne s'arrête pas pour elle.

| Paramètre | Recherche | Valeur |
|---|---|---|
| `#190`, `#191` | tous les modes | l'écart de chaque axe trouvé, dans l'ordre X, Y, Z : la position trouvée moins la position attendue. Un alésage ou un bossage donne l'erreur de centre en X (`#190`) et en Y (`#191`) |
| `#192` | Centre d'alésage, centre de bossage, rectangle palpé en X et en Y | l'erreur de diamètre (ou de taille) en X : le diamètre mesuré entre les touches en X moins deux fois le **Radius**, ou, pour un rectangle, la longueur mesurée moins **Length in X** |
| `#193` | Centre d'alésage, centre de bossage, rectangle palpé en X et en Y | l'erreur de diamètre (ou de taille) en Y, de même entre les touches en Y |

Une erreur de diamètre positive correspond à un alésage ou à un bossage plus grand que sa dimension nominale. Le diamètre est la distance entre les deux déclenchements opposés, plus le diamètre de la bille du stylet (alésage) ou moins ce diamètre (bossage). Le diamètre de la bille est le diamètre de l'outil palpeur. L'erreur de diamètre est seulement signalée : aucune tolérance ne s'y applique et elle ne modifie jamais un décalage d'origine. L'erreur de taille d'un rectangle est la même valeur entre ses deux touches opposées, et sa ligne `DEBUG` indique elle aussi `DIA ERROR`. Un rectangle palpé sur un seul axe (une nervure ou une rainure) a un seul axe trouvé : son écart est `#190` et son erreur de taille est `#191`.

Les post-processeurs Fanuc, Haas, Sinumerik, Mazak, Doosan DNM et Tormach écrivent le palpage. Les post-processeurs Heidenhain et Carvera refusent le palpage. Un script de post-processeur qui ne peut pas écrire un mouvement de palpage est refusé, et le message le nomme ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (palpage : ce script de post-processeur ne définit pas onProbeMove ; il ne peut pas écrire un mouvement de palpage (skip), l'opération de palpeur est donc refusée). Le post-processeur Tormach rapporte les erreurs de taille d'un alésage, d'un bossage et d'un rectangle. Les autres post-processeurs ne définissent ou ne vérifient que le centre.

**Les protections.**

- Chaque mouvement du stylet est évalué par rapport au modèle : une bille qui s'approche de la pièce à une distance inférieure à son rayon, à n'importe quel endroit avant ou après le contact attendu, correspond à un stylet forcé à travers la matière ; cela est signalé comme une entaille dans la pièce et le post-traitement est bloqué. Un corps de palpeur modélisé est lui aussi évalué au-dessus du stylet.
- Une distance de palpage supérieure à 2 mm est signalée ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)") (la recherche du palpeur peut aller aussi loin au-delà du contact attendu, plus loin que la surcourse admise pour un stylet ; le post-traitement n'est pas bloqué).

**Refus courants :** "the back-off must not exceed the approach clearance" (le recul ne doit pas dépasser la distance d'approche) ; "probe feeds must be positive and the measuring feed no faster than the seek" (les avances du palpeur doivent être positives et l'avance de mesure ne doit pas être plus rapide que celle de recherche) ; "an edge is probed along X or Y, not Z" (une arête se palpe selon X ou Y, pas selon Z) ; "a corner takes one X touch and one Y touch" (un coin demande une touche en X et une touche en Y) ; "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (un alésage de ce rayon n'a pas la place pour la bille du stylet et son recul) ; "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un bossage ou une poche rectangulaire exige une taille en X ou en Y ; une valeur nulle ignore un axe) ; "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (une poche de cette largeur en X n'a pas la place pour la bille du stylet et son recul) ; "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (le plan de sécurité en Z ne dégage pas l'élément palpé de la valeur de la bille du stylet et de l'approche) ; "the probe tolerance must be positive" (la tolérance du palpeur doit être positive) ; "the work offset to set must be one of G54..G59" (le décalage d'origine à définir doit être l'un de ceux de la plage indiquée).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
