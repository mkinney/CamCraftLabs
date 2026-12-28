+++
title = "Porte-pièce et montages"
description = "Étaux, plaques, accessoires, mandrins et montages importés, et ce que les contrôles en font."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un montage est de l'acier que la machine ne doit pas heurter. CamCraft le conserve dans les contrôles de collision : le contrôle avant post-traitement lit les montages en direct, de sorte qu'un outil ou un porte-outil qui heurterait un mors d'étau ou une bride est refusé, avec un message qui le nomme, avant que quoi que ce soit ne soit post-traité. C'est en modélisant le porte-pièce qu'une simulation devient digne de confiance. Un montage n'est jamais usiné ; une opération dont la source est un montage est refusée.

Tout ce qui suit s'ajoute au nœud {{ <icon name="tree-fixture" /> }} **Fixtures** du réglage dans le navigateur (chaque réglage a les siens), et chaque placement ou modification constitue une seule étape d'annulation. Chaque action dispose aussi d'un outil MCP, nommé sous chaque type.

## Étaux intégrés

**Add built-in vise…** ouvre une boîte de dialogue avec une liste de tailles (largeur des mors) et une liste **5-axis self-centering**. Un étau standard a un mors fixe et un mors mobile ; un étau autocentrant ferme les deux mors sur son centre, de sorte que le brut est centré. **Place** le pose sur la machine, ajusté au brut du réglage : avant le placement, la boîte de dialogue montre où l'étau se positionne et de combien les mors s'ouvrent, ou indique que le réglage n'a pas encore de brut (elle propose **Open the Stock page**). Quand **Fit to the stock** est coché, **Turn about Z (yaw)** accepte des quarts de tour (`0`, `90`, `180` ou `270` degrés) pour que les mors serrent suivant Y ou X ; si le brut est trop large à l'angle actuel et qu'une rotation de 90 degrés permettrait de l'ajuster, le message de refus indique cette rotation.

Sur la ligne de l'étau, **Jaw opening** avec **Set opening** modifie l'ouverture, et **Open to stock** ferme le mors mobile contre le brut. MCP : `add_builtin_vise` (avec `turn_deg` en option quand `fit_to_stock` est vrai), `set_vise`.

## Accessoires

**Add accessory…** ajoute des cales parallèles, un bloc 1-2-3, un bloc étagé, une bride de serrage ou un mors doux, chacun généré à partir de quelques cotes que vous pouvez modifier plus tard. MCP : `add_accessory`, `set_accessory`.

Un mors doux peut partir de l'un des neuf préréglages standard : des mors de 4 in de 4 x 2 x 1 et 4 x 1.5 x 1, un mors de 5 in de 5.2 x 2 x 1, des mors de 6 in de 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 et 6 x 2.5 x 1, et des mors de 8 in de 8 x 3 x 1 et 8 x 3 x 1.5 (longueur x hauteur x épaisseur, en pouces). La liste est une commodité, pas un catalogue de fournisseur. Un mors enregistre aussi l'entraxe de ses boulons, sa vis (texte simple de 40 caractères au maximum) et son matériau, `aluminum` ou `steel`. L'entraxe des boulons doit être positif et inférieur à la largeur du mors. Rien ne lit encore le matériau. L'outil MCP `add_accessory` accepte `preset` ; `add_accessory` et `set_accessory` acceptent `bolt_centres`, `screw` et `material`. Les anciens projets se chargent sans changement.

![Étau intégré de six pouces maintenant le brut sur des cales parallèles, avec des trajectoires d'outil pour dresser la face et suivre le contour qui évitent les mors](../../../images/guide/workholding-vise-toolpath.png)

La même boîte de dialogue ajoute un mandrin de tour : un mandrin à 3 mors, un mandrin à 4 mors ou un mandrin à pince. Quand **Fit to the stock** est coché, le mandrin se ferme sur le brut rond du réglage, sa face contre le dessous du brut ; la case est cochée à l'ouverture quand le brut est rond. Un mandrin à mors offre deux choix de plus :

- **Grip** : **Outside** (les mors se ferment sur la pièce) ou **Inside (in a bore)** (les mors s'ouvrent dans l'alésage de la pièce ; le diamètre de serrage est celui de cet alésage et les mors s'étendent vers l'intérieur à partir de celui-ci). Un serrage intérieur se place par sa position, car le brut n'indique pas son alésage.
- **Step height** et **Step depth** : mors étagés. La pièce repose sur le gradin, de sorte que la face d'un mandrin ajusté se trouve sous le brut, à une distance égale à la hauteur du gradin. Laissez les deux à 0 pour des mors lisses.

## Plaques de bridage et étaux modulaires

**Add fixture plate…** ajoute une plaque à grille (plaque d'outillage) : taille, pas des trous, décalage du premier trou et filetage. Les emplacements de la grille sont nommés comme les cellules d'un tableur. La ligne d'une plaque propose **Add mod vise pair…** : un bloc à mors fixe et un bloc réglable, boulonnés dans des trous choisis de la grille, avec **Place pair**. **Edit jaw block…** contient **Set figures** et **Re-fit to stock**. La grille d'une plaque importée peut être détectée. Les plaques intégrées sont dessinées en solide plein (trous bouchés), ce qui est le choix le plus sûr pour les contrôles. MCP : `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Montages importés et bibliothèque

**Import fixture…** lit un fichier de maillage ou STEP en tant que montage. Les étapes pour un modèle de fournisseur (vérification des unités, orientation, placement) figurent sur la [page des montages de fournisseurs](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** conserve un montage (une confirmation est demandée avant de remplacer une entrée de même nom) et **Insert from library…** place un montage enregistré dans un autre réglage ou document. MCP : `add_fixture`.

Les fenêtres de la bibliothèque affichent le fichier de bibliothèque en haut et gardent leurs boutons dans un pied de page fixe. **Save fixture to library** comporte une case à cocher pour chaque montage du réglage, un choix **Placed by** (**Model origin** ou **Bottom centre**) et une **Note** facultative. **Insert from library** liste les montages enregistrés avec leur nombre de facettes et leur note, et demande le repère (X, Y, Z et trois rotations) où le montage se place dans le réglage. Les questions **Replace in the library** et **Delete from the library** s'ouvrent par-dessus la fenêtre : une suppression modifie le fichier de bibliothèque et ne peut pas être annulée. La touche Enter ne répond à aucune des deux questions ; cliquez sur **Replace** ou sur **Delete**, et Cancel ou Escape garde la fenêtre et ferme seulement la question.

Placez un montage depuis sa ligne avec **Place…** (X, Y, Z et lacet) ou **Locate part…**, qui contraint une face ou un sommet de la pièce sur une face ou un sommet du montage (une à trois contraintes, par exemple un fond, un mors et une butée). Un placement qui met la pièce, ou le brut, à l'intérieur du montage produit un avertissement qui nomme les deux et indique un point proche du recouvrement. C'est un avertissement, pas un refus, car un étau est souvent dessiné fermé sur une pièce nominale.

## Porte-pièce de tournage

Un mandrin est un accessoire intégré (ci-dessus) ou un montage importé ou issu de la bibliothèque. Laissez **Fixed (does not turn with the part)** décoché pour un mandrin, qui tourne avec la pièce. Cochez-le pour une poupée mobile ou une table, qui reste immobile pendant qu'une table rotative fait tourner la pièce, et qui est contrôlée dans le repère de la machine.

Un réglage de tour ou de tournage-fraisage (outil motorisé) a aussi **Workholding max rpm** sur la page Setups (**Apply rpm** / **Clear rpm**), c'est-à-dire le maximum nominal du mandrin ou de la pince. Cette limite est appliquée ainsi :

- La vitesse de coupe constante (G96) est limitée au plus bas des maximums de la machine, de l'outil et du porte-pièce.
- Une opération à régime constant (G97) qui dépasse cette limite est refusée au post-traitement, jamais plafonnée en silence : la coupe a été prévue à ce régime, c'est donc à vous de corriger.
- La rotation de la pièce sur l'axe C (outil motorisé) est évaluée en comparant à la limite la vitesse de l'axe C de la machine.

MCP : `set_workholding_max_rpm`.

Le corps d'un porte-outil de tour est aussi évalué par rapport au porte-pièce du réglage : les mors du mandrin, qui tournent avec la pièce, et l'acier qui reste immobile, comme une poupée mobile ou une lunette. Quand un 4e axe qui fait tourner la pièce autour de X effectue un indexage, le post-processeur vérifie que la pièce en rotation passe sans toucher la face sur laquelle la table rotative est boulonnée ni les montages fixes le long de celle-ci. Un choc fait refuser le post-traitement avec un message qui le nomme, et l'acier immobile que le contrôle de rotation ne peut pas lire est nommé comme non évalué.

## Défonceuse et plasma

CamCraft n'a aucun modèle de table à dépression ni de table à lattes. Pour une tôle plane sur une défonceuse, [Travail sur tôle](@/guide/check-and-post/machines.md) indique la tôle, l'emplacement du point zéro en Z (le dessus de la tôle ou le martyr), le dépassement de la coupe débouchante dans le martyr et le dégagement par rapport aux brides. Les montages sont de l'acier à éviter : une vis ou une bride peut donc être modélisée comme un montage importé ou un accessoire, et rien ne maintient la tôle à votre place.

## Quand le brut change

Un montage est ajusté au brut une seule fois. Il ne se déplace pas quand vous changez ensuite la taille ou la position du brut. Si un étau, des cales, une plaque, un bloc ou un mandrin se trouve alors à distance du brut ou à l'intérieur de celui-ci, la carte Issues indique lequel et de combien, et la sortie du post-processeur est bloquée. Appuyez sur **Seat on the stock**, ou sur **Part hangs here** si rien ne porte la pièce et que les mors la tiennent. Quand le brut s'est déplacé complètement hors du seul étau ou du seul bloc, la ligne donne la distance : ajustez de nouveau le montage au brut, ou déplacez-le à cet endroit. Un mandrin qui ne peut pas se fermer sur le nouveau brut, par exemple sur un bloc rectangulaire, bloque aussi la sortie du post-processeur : utilisez un mandrin ou un brut qui convient, ou représentez les mors réels avec un montage importé. L'appui d'un montage importé ou dessiné n'est pas vérifié ici : vérifiez-le vous-même.

## Montages posés les uns sur les autres

Sur la machine, un bloc ou un étau repose sur ce qui se trouve dessous. Quand le modèle montre un jour entre un montage sous la pièce et le montage situé en dessous, celui du bas est plus haut sur la machine que dans le modèle, et une coupe pourrait l'atteindre. La sortie du post-processeur est alors bloquée : "is modelled 2.000 mm over fixture ... and stands on nothing" (le montage est modélisé au-dessus d'un autre et ne repose sur rien). **Issues** affiche la même ligne. Corrigez les hauteurs avec **Place…**. Si le jour existe aussi sur la machine, appuyez sur **Gap is right**. Cette réponse ne vaut que pour cette distance : un autre jour redemande confirmation. Quand un maillage a trop de faces pour être lu, le message nomme chaque montage qui n'a pas été évalué : comparez ces hauteurs avec la machine avant de confirmer. Le montage le plus bas repose sur la table et n'a besoin d'aucune réponse. Une goupille, un boulon ou un écrou qui ne fait que pendre dans la plaque ne porte rien : le message indique alors que le montage "rests only on" (repose seulement sur) cet élément, "which is not shown to stand" (dont il n'est pas montré qu'il repose sur quelque chose). Seul un contact plan et horizontal compte. Une barre ronde, un vé ou une cale en coin "touches ... on a line or a slope only" (ne touche que sur une ligne ou une pente) ou affiche une distance, même quand sa hauteur est juste : comparez-la avec la machine et appuyez sur **Gap is right**. Une bride de serrage avec du vide dessous n'est pas évaluée. MCP : `confirm_fixture_gap`.

## Deuxièmes réglages

**New setup** avec **Carry stock and WCS over** coché copie le brut et le décalage d'origine ; repositionnez la copie pour décrire le nouveau serrage. Un réglage dont le brut est ce que le réglage précédent a laissé contrôle ses montages par rapport à ce corps reporté. Un mors d'étau ou une bride situé à l'intérieur de la matière laissée en place par le réglage précédent est refusé : le montage du réglage "stands inside the stock carried from" (se trouve à l'intérieur du brut reporté depuis) le réglage précédent ; déplacez donc le montage ou revérifiez le maintien.

**Fit to the stock**, **Open to stock** et les ajustements des cales, du mandrin et de l'étau mod utilisent aussi ce corps reporté. Quand le premier réglage a surfacé le dessus et que le second retourne la pièce, l'étau se trouve sous le côté surfacé et les mors se ferment sur ce qui se trouve entre eux. Si une opération du réglage précédent n'est pas à jour, l'ajustement est refusé avec un message qui la nomme : générez-la d'abord, ou placez l'étau par sa position.

Un étau intégré dans un tel réglage doit se trouver au niveau de ce brut. La pièce doit reposer sur le fond de l'étau, ou sur des cales qui reposent sur le fond, et les deux mors doivent la toucher. Sinon, la carte Issues indique ce qui ne va pas et de combien, le contrôle Fixture n'est pas réussi, et la sortie du post-processeur est bloquée. Il y a deux réponses :

- **Seat on the stock** déplace l'étau avec ses cales et ferme les mors, en une seule étape d'annulation. Rien ne bouge avant que vous appuyiez dessus.
- **Part hangs here** indique que rien ne porte la pièce et que les mors la tiennent à cette hauteur, par exemple parce que vous avez retiré les cales. Cela ne couvre que la hauteur. Quand le brut, les mors, les cales ou l'étau changent, CamCraft redemande confirmation.

Une pièce qui repose sur une plaque, un bloc ou des cales sans étau doit toucher l'un d'eux. Une bride de serrage ou une butée sur la plaque n'y change rien. Le fond du logement d'un mors doux compte aussi. CamCraft ne vérifie pas encore sur quoi reposent les montages : quand un étau ou un bloc se trouve au-dessus d'une plaque avec un jour, le post-processeur vous demande de vérifier ces hauteurs.

Quand le réglage précédent a détaché la pièce de son cadre, seul le morceau contenant la pièce est tenu. Le cadre est toujours dans le brut du réglage : donnez au réglage son propre brut pour pouvoir le serrer là où se trouvait le cadre. L'appui d'un étau importé n'est pas vérifié, et le post-processeur le signale. Comparez le modèle avec la machine et appuyez sur **I checked the seat** : la ligne disparaît jusqu'à ce que le brut, une pièce ou un montage change. Une barre ronde couchée qui a été coupée dans un réglage précédent demande la même réponse, parce que ses flancs ronds ne sont connus qu'à environ un demi-millimètre près. Pour tout écart plus grand, la sortie du post-processeur est bloquée et le message donne la distance. MCP : `seat_fixture`.

Les mors doux pour l'op 2 sont un accessoire du deuxième réglage. Voir [Réglages](@/guide/set-up/setups.md).

## Refus courants

| Votre action | Vous voyez | Solution |
|---|---|---|
| Un outil ou un porte-outil atteint un montage | la ligne de problème `<operation>: <hit>` de la vérification bloquante, qui nomme le mouvement et l'acier heurté | déplacez le montage, ou changez la trajectoire d'outil ou l'outil |
| Un montage ne peut pas être évalué (maillage ouvert) | le montage est évalué d'après sa boîte englobante, ce qui, dans le doute, fait pencher vers une collision | réparez le maillage, ou acceptez la boîte |
| Montage placé à l'intérieur de la pièce ou du brut | avertissement : la pièce "would sit inside the fixture" (se trouverait à l'intérieur du montage), ou le brut "would sink into the fixture" (s'enfoncerait dans le montage) | replacez-le ou refaites son assemblage |
| Post-traité avec un montage dessiné à l'intérieur de la pièce ou du brut non coupé | le montage "is drawn inside" (est dessiné à l'intérieur de) la pièce ou le brut, avec un point | placez le montage là où il se trouve sur la machine, ou corrigez sa taille, le modèle ou le brut |
| Montage d'un réglage ultérieur dessiné dans un brut qu'un réglage précédent a pu couper | "not checked for steel inside the work" (présence d'acier à l'intérieur de la pièce non vérifiée), avec le montage et le brut | assurez-vous que le montage se trouve là où le brut est coupé et enlevé |
| Mors de mandrin à l'intérieur du brut repris dans un réglage | le montage "stands inside the stock carried from" (se trouve à l'intérieur du brut repris de) le réglage précédent | déplacez le montage |
| Un montage est modélisé au-dessus d'un jour | le montage "is modelled N mm over fixture ... and stands on nothing" (est modélisé au-dessus d'un autre montage et ne repose sur rien) | corrigez les hauteurs, ou appuyez sur **Gap is right** dans Issues |
| Étau ajusté avant que le réglage précédent ait surfacé son côté d'appui | "the stock that 'NAME' leaves starts N mm over its floor" (le brut laissé commence au-dessus de son fond) | **Seat on the stock** sur sa ligne dans Issues |
| Brut modifié après que vous avez ajusté l'étau | "the stock starts N mm over the parallels" (le brut commence au-dessus des cales), ou "a jaw stands N mm off the stock" (un mors est à distance du brut) | **Seat on the stock** sur sa ligne dans Issues |
| Ajustement dans un réglage dont les opérations précédentes ne sont pas à jour | le brut laissé par le réglage précédent "is not known" (n'est pas connu) | générez cette opération, puis ajustez de nouveau |
| G97 au-delà du maximum admissible du mandrin | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (fait tourner la pièce à N rpm, au-delà du maximum de M rpm du porte-pièce du réglage NAME) | réduisez les rpm de l'outil, ou indiquez le maximum admissible réel du mandrin |
| Rotation sur l'axe C au-delà du maximum admissible, ou aucune vitesse de l'axe C indiquée | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (fait tourner la pièce sur l'axe C ... au-delà du maximum du porte-pièce du réglage NAME), ou "the machine states no C rate" (la machine n'indique aucune vitesse de l'axe C) | indiquez le maximum admissible réel du mandrin ou la vitesse de l'axe C de la machine |
| Ouverture d'un montage importé modifiée | "is not a built-in vise (an imported fixture has a fixed shape)" (n'est pas un étau intégré : un montage importé a une forme fixe) | modélisez l'ouverture que vous utiliserez, ou utilisez un étau intégré |
| Une limite inférieure à 1 rpm ou supérieure au plafond | "a workholding maximum must be at least 1 rpm" (le maximum d'un porte-pièce doit être d'au moins un tour par minute) | saisissez un maximum admissible réel |

## Omis

L'usinage des mors doux et les pointes de contre-poupée n'ont pas de modèle propre dans CamCraft. Un porte-à-faux plus court que la profondeur d'un étau n'apparaît que sous la forme d'une collision du porte-outil ou de l'outil avec le mors, et non sous la forme d'un message spécifique.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
