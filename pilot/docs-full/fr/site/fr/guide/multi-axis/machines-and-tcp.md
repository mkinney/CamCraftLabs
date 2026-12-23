+++
title = "Machines, cinématique et TCP"
description = "Machines table-table, tête-tête et à tête inclinable, quelles limites de course d'axes s'appliquent et ce que chaque post-processeur fait des mouvements inclinés."
weight = 1
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Ce qu'un fichier machine indique à CamCraft

L'arborescence `parts` du fichier machine déclare chaque axe dans l'ordre dans lequel il se déplace. Une pièce rotative de la machine porte une direction `axis` (la droite autour de laquelle elle tourne), une `travel` en degrés et les pièces situées en dessous d'elle. Trois choses en découlent :

- **La machine incline-t-elle l'outil ?** CamCraft répond à cette question par la géométrie. Une machine peut incliner si un axe rotatif déclare une direction qui n'est pas la colonne Z. Une table C (axe selon Z) n'incline rien. Un axe rotatif sans direction déclarée compte comme n'inclinant rien : la capacité doit être déclarée, elle n'est jamais supposée.
- **L'axe rotatif fait-il tourner la pièce à usiner ou l'outil ?** Un axe rotatif qui a la tête en dessous de lui dans l'arborescence fait tourner l'outil ; sans elle, il fait tourner la pièce à usiner. La [vérification du débattement à l'indexage](@/guide/multi-axis/checks.md) s'applique seulement aux axes rotatifs qui font tourner la pièce à usiner.
- **Quelles limites de course s'appliquent ?** La course de chaque axe rotatif est évaluée à chaque mouvement, et les axes linéaires sont évalués par rapport à leurs propres courses.

## Machines à table, à tête et à tête inclinable

- **Table-table ou table seule (un tourillon ou une table de 4e axe).** La table rotative fait tourner la pièce à usiner. Les fichiers fournis `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` et `haas-vf2-hrt210.mch` ont chacun une table A autour de X. Le tourillon d'exemple `ac-trunnion-mach4.mch` a un axe A autour de X qui porte un plateau C ; ses valeurs sont inventées. La pièce est posée sur la table rotative, le décalage d'origine doit donc se trouver sur l'axe de la table rotative (voir [Travail indexé](@/guide/multi-axis/indexed.md)).
- **Tête-tête ou tête inclinable.** Les axes rotatifs portent la broche, la pièce reste donc immobile. `tilthead.mch` est de ce type : A autour de X, puis B autour de Y, puis la tête, chacun limité à -120..120 degrés.
- **Fraisage-tournage (outil motorisé).** `millturn.mch` a un axe C autour de Z. C'est un axe rotatif de broche pour le travail avec outil motorisé et le travail rotatif, pas une inclinaison.

Pourquoi c'est important :

- **Portée.** La vérification machine évalue les angles rotatifs résolus par rapport à leurs courses et les mouvements linéaires par rapport à leurs courses.
- **Quelles limites de course s'appliquent.** Une machine dont le seul axe rotatif est autour de X est évaluée au moyen de l'axe d'outil : une pose indiquée telle que A0 B180 est lue comme son A180. Pour une chaîne prise en charge avec A autour de X et B autour de Y, CamCraft résout les angles des articulations dans l'ordre déclaré par le fichier machine. Le post-processeur, la vérification des courses et la relecture utilisent cette même solution.
- **Singularités et changements de branche.** Le solveur A/B pris en charge conserve l'état précédent des articulations et refuse un mouvement de coupe qui exige un basculement de branche. Ce n'est pas un modèle de la dynamique rotative de chaque commande. Validez le programme dans la simulation de la commande et vérifiez les limites de course réelles de la machine.

## TCP, RTCP et sans TCP

Le TCP (aussi appelé RTCP ou TCPM) est le mode de la commande dans lequel le point programmé est la pointe de l'outil, et la commande déplace les axes linéaires pour maintenir la pointe sur la trajectoire pendant que les axes rotatifs tournent. Sans lui, le programme doit contenir les mouvements linéaires de compensation. `tormach.cps` et `haas.cps` les calculent pour une table A autour de X. `mach4.cps` prend en charge le travail indexé sur tourillon AC ; il refuse tout mouvement rotatif simultané.

Le post-processeur lit `machine.rtcp` dans le fichier machine (true lorsqu'un axe rotatif déclare une direction hors de Z) et fait ce qui suit :

| Post-traitement | Mouvements inclinés |
|---|---|
| `fanuc.cps` | Lorsque `machine.rtcp` vaut true, active `G43.4 H<tool>` une fois par outil et écrit les mots d'axe rotatif, de façon modale. Refuse (avertissement compté, post-traitement bloqué) une inclinaison sur une machine sans axe rotatif inclinable, une lettre pour laquelle la machine ne déclare aucun axe rotatif, une inclinaison à l'intérieur d'un groupe de cycle fixe, et un axe rotatif unique déclaré selon -X. |
| `doosan-dnm.cps` | Le même mode `G43.4` lorsque `machine.rtcp` vaut true. Lorsqu'il vaut false, un mode sans TCP permet seulement d'indexer une table A : il exige des codes de blocage et de déblocage de la table rotative déclarés par la machine ou par les options du post-processeur, et refuse les mots B ou C. |
| `tormach.cps` | Pas de TCP. Une table A autour de X est indexée entre les opérations ; un axe A qui tourne pendant une opération est écrit en `G93` avec les mouvements X Y Z que calcule le post-processeur. Voir [Usinage indexé](@/guide/multi-axis/indexed.md) et [4 axes continu](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Pas de TCP. Une table A autour de X est indexée entre les opérations ; un axe A qui tourne pendant une opération est écrit en `G93` avec les mouvements X Y Z que calcule le post-processeur ; toute autre inclinaison est refusée. Voir [Usinage indexé](@/guide/multi-axis/indexed.md) et [4 axes continu](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Pas de TCP. Permet d'indexer un tourillon AC table-table avec des données de pivot mesurées. Refuse les mouvements simultanés de table rotative. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Refusent tout mouvement incliné : ces post-processeurs n'ont pas de sortie RTCP. |
| `carvera.cps` | Refuse tout mouvement incliné : le post-processeur est à 3 axes. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Post-processeurs de tournage ; `fanuc-lathe.cps` gère les sections à outil tournant sur l'axe C et refuse les mots A/B. |

Une inclinaison refusée est un avertissement compté qui bloque le post-traitement ; elle ne peut donc pas se glisser dans un fichier sans qu'on le remarque.

### Lorsque votre commande n'a pas le TCP

Utilisez un post-processeur qui prend en charge la configuration réelle de la machine. Sans TCP, `tormach.cps` et `haas.cps` prennent en charge l'usinage continu avec A autour de X, tandis que `mach4.cps` prend en charge uniquement l'usinage AC en indexage. N'étendez pas ces modes à une autre disposition d'axes rotatifs.

Dans le mode sans TCP de `doosan-dnm.cps`, le premier indexage est explicite même lorsqu'il est à A0, y compris après un changement d'outil. Le post-processeur exige que des codes de blocage et de déblocage de la table rotative soient déclarés. Vérifiez les exigences du post-processeur sélectionné avant d'utiliser sa sortie.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
