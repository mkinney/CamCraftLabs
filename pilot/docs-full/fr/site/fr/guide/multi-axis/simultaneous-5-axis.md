+++
title = "5 axes simultanés"
description = "Swarf, flux, contournage et dégrossissage avec l'axe d'outil en mouvement : angle d'avance, inclinaison latérale et limite d'inclinaison."
weight = 4
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

En usinage 5 axes simultané, **l'axe d'outil se déplace par rapport à la pièce** pendant que les axes linéaires suivent. La machine peut faire pivoter la tête, la pièce ou les deux. CamCraft propose huit opérations pour cela : Contournage 5 axes, Passes parallèles 5 axes, Flux 5 axes, Swarf, Swarf avancé, Ébauche multiaxe, Contournage multiaxe et Ébavurage multiaxe, toutes dans le groupe **Multi-axis**. Les paramètres, les valeurs par défaut, l'angle d'avance, l'inclinaison latérale, l'inclinaison maximale, l'évitement de la queue et les refus de chaque opération se trouvent dans la référence [Opérations multiaxes](@/guide/multi-axis/operations-multiaxis.md). Cette page traite ce que cette référence ne couvre pas : ce que la machine et le post-processeur doivent offrir, les vérifications et une recette.

## Ce qu'il faut

- Une machine qui s'incline dans deux directions : `tilthead.mch` est le seul fichier fourni avec deux axes rotatifs inclinables. La machine à tourillon d'exemple `ac-trunnion-mach4.mch` s'incline avec A et fait tourner la pièce avec C, mais son post-processeur `mach4.cps` refuse un mouvement simultané. Les fichiers Doosan et microARC 4 ont une seule table A, qui n'a à sa portée que les orientations situées dans le plan perpendiculaire à A ; la vérification machine refuse une orientation hors de portée.
- Un post-processeur qui écrit le TCP : `fanuc.cps` ou `doosan-dnm.cps`. Aucun autre post-processeur fourni n'a ce mode 5 axes simultané. Les post-processeurs Tormach et Haas prennent en charge l'usinage continu avec A autour de X, qui est un mode différent. Le post-processeur Mach4 ne prend en charge que l'usinage AC indexé. Le post-processeur Haas écrit aussi une section simultanée sur un tourillon A B sans TCP : il calcule lui-même les positions des axes de la machine et les écrit en temps inverse G93 (voir [Post-traitement](@/guide/check-and-post/posting.md)).

## Checks

Voir [Vérifications](@/guide/multi-axis/checks.md). En bref : la vérification machine contrôle les mouvements orientés par rapport à la course des axes rotatifs, les règles de portée de l'outil incliné contrôlent la queue et le porte-outil par rapport à la pièce et aux montages, et la simulation du brut ne contrôle pas les programmes à axe d'outil orienté.

## Recette : finition d'une paroi réglée avec Swarf

1. Montez `tilthead.mch` avec `fanuc.cps` ou `doosan-dnm.cps`.
2. Importez une pièce avec une paroi réglée (une paroi latérale en forme d'aube ou conique).
3. Ajoutez **Swarf** avec un outil à bout sphérique. Laissez l'angle d'avance et l'inclinaison latérale à zéro, réglez Max tilt sur 90 et laissez **Stepover** vide pour que Cusp height détermine sa valeur.
4. Lancez l'opération. Si le modèle est à double courbure, le message de refus le désigne ; utilisez alors plutôt **5-Axis Parallel**.
5. Lancez le post-traitement, puis lisez la vérification machine et les éventuels avertissements avant de couper.

## Non implémenté

- L'évitement général des singularités pour des configurations de machine quelconques. Le solveur de positions des axes A/B pris en charge conserve son état précédent et refuse les changements de branche pendant la coupe, mais il ne modélise pas la dynamique des axes rotatifs de chaque commande numérique.
- Une simulation complète des collisions avec le corps de la machine. Un corps de broche déclaré participe aux vérifications avec les montages ; cela ne prouve pas qu'il existe un dégagement pour chaque tête de machine, table, câble ou autre composant.
- Le contrôle d'un programme à axe d'outil orienté dans la simulation du brut.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
