+++
title = "Particularités du post-processeur et de la machine"
description = "Le bloc de début, les unités, la sortie au point centre-outil et la vérification du premier programme sur une nouvelle machine."
weight = 8
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**Un post-processeur est un dialecte.** La même trajectoire d'outil s'écrit différemment selon les commandes numériques : la façon d'appeler un changement d'outil, la façon d'écrire un cycle fixe, les mots qu'une commande accepte sur une même ligne.

**Un bloc de début sûr.** Un programme ne doit pas dépendre de ce que le précédent a laissé. Le premier bloc indique explicitement les modes : positionnement absolu (G90), compensation du rayon de l'outil désactivée (G40), compensation de longueur d'outil annulée (G49), cycles fixes annulés (G80), le décalage d'origine (G54 et ses équivalents) et le plan. Viennent ensuite le changement d'outil et la correction de longueur.

**Pouce ou millimètre.** Une commande laissée en pouces par le dernier programme lit les valeurs en millimètres comme des pouces, soit une erreur d'un facteur 25. L'unité est indiquée par G20 (pouce) ou G21 (millimètre), dans un bloc qui lui est propre avant tout mouvement, conformément à RS-274.

**Point centre-outil (TCP) ou non.** Sur une machine à axes inclinables, soit la commande maintient la pointe de l'outil au point programmé pendant que les axes s'inclinent (TCP, aussi appelé RTCP ou TCPM, avec un mot tel que G43.4), soit le programme est écrit en positions des axes. Une machine à trois axes n'a ni l'un ni l'autre.

**Le premier programme d'une nouvelle machine.** Faites d'abord une passe à vide. Vérifiez les unités, les valeurs de décalage d'origine et de longueur d'outil par rapport à ce que contient la machine, le sens de rotation de la broche et la façon dont elle gère un changement d'outil. Passez ensuite à la [mise au point](@/guide/fundamentals/proving-out.md).

## Ce que fait CamCraft

- **Les post-processeurs intégrés** sont des scripts. On trouve par exemple Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera et Fanuc Lathe. Vous pouvez aussi charger le vôtre. Le réglage choisit son post-processeur et sa machine ; voir [Réglages](@/guide/set-up/setups.md) et [Types de machines](@/guide/check-and-post/machines.md).
- **Blocs de début.** À chaque opération, le post-processeur de la famille Fanuc écrit le mode absolu, le décalage d'origine, la compensation du rayon de l'outil désactivée, la correction de longueur annulée et les cycles fixes annulés, puis le changement d'outil et la correction de longueur. Les post-processeurs Fanuc et Haas indiquent tous deux le plan XY.
- **Unités.** Le réglage **Program units** du document choisit les millimètres ou les pouces pour l'affichage et le programme post-traité. Le fichier machine ne les choisit pas. Les post-processeurs Fanuc et Haas écrivent G21 (millimètres) ou G20 (pouces) dans un bloc qui lui est propre avant tout mouvement. Le post-processeur Carvera refuse un document en pouces, car son micrologiciel n'accepte que les millimètres. Vérifiez que le premier bloc correspond aux unités attendues par votre commande.
- **Sortie inclinée.** Le post-processeur Fanuc active son mode point centre-outil (G43.4) lorsque la trajectoire incline l'outil. Le flux intermédiaire est spécifié de telle sorte qu'un post-processeur qui maintient la machine en mode prismatique refuse un enregistrement incliné au lieu de le réinterpréter ([la spécification du flux](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Voir [Types de machines](@/guide/check-and-post/machines.md) et [Opérations multiaxes](@/guide/multi-axis/operations-multiaxis.md).
- **Les fichiers machine** indiquent des données (course des axes, plage de broche, changeur d'outils, taraudage rigide, codes de liquide de coupe), et le programme est contrôlé par rapport aux données indiquées. Un fichier machine ne garantit pas qu'une machine réelle est sûre : vérifiez ses valeurs avec le manuel. La documentation d'une nouvelle machine est expliquée dans le [guide d'intégration d'une machine](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

La sortie du post-processeur est toujours une première version à vérifier. Lisez le premier programme ligne par ligne avec le manuel de votre commande avant de l'exécuter. Voir [Post-traitement](@/guide/check-and-post/posting.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
