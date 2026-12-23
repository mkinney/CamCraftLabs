+++
title = "Versions publiées"
description = "Numéros de version, issues, pull requests et préparation d'une version."
weight = 4
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Numéros de version

Les numéros de version suivent la gestion sémantique de version et sont déduits des commits de la plage de la version préparée (Conventional Commits : `feat:`, `fix:`, `docs:`, etc.). La plage va du tag précédent au point de séparation, plus les correctifs copiés dans la version préparée :

| Commits de la plage de la version préparée | Version publiée |
|---|---|
| une rupture de compatibilité (`feat!:`, `fix!:` ou un pied de message `BREAKING CHANGE:`) | majeure (mineure tant que le numéro majeur est 0) |
| au moins un `feat` | mineure |
| uniquement `fix`, `perf` ou `refactor` | pas de version à part ; livré dans la prochaine version mineure |
| uniquement `docs`, `test`, `ci`, `build` ou `chore` | aucune version |

Seules les versions mineures et majeures sont produites, sous forme de tags `vX.Y.0`.

## De l'issue à la branche principale

Le travail est suivi sous forme d'issues GitHub, choisies selon leur priorité, de `P1` à `P9`, le plus petit numéro d'abord (`P1` résultat dangereux ou faux, plantage ou perte de données ; `P2` une branche `main` cassée ou une régression sans solution de contournement ; `P3` un comportement erroné avec une solution de contournement ; `P4` à `P9` travaux planifiés, améliorations, finitions et idées pour plus tard), et pondérées selon l'effort (`effort:low` à `effort:max`).

1. **Réservez** l'issue par un commentaire avant d'écrire du code.
2. **Créez une branche** à partir de la dernière version de `main` (`issue/<N>-<short-name>`).
3. **Corrigez** le problème avec un test qui verrouille la modification, et consignez toute décision prise dans `docs/decisions/<N>-<slug>.md`.
4. **Validez** la correction avec `cargo xtask gate quick`.
5. **Ouvrez une pull request en brouillon** qui indique ce qui a changé, comment cela a été testé, ce qui n'a pas été essayé, comporte une ligne `Changelog:` et se termine par `Fixes #N` (ou `Refs #N` pour un travail partiel).
6. La PR est marquée prête une fois ses barrières franchies, puis **relue** par un relecteur qui ne l'a pas écrite. `main` est protégée : toute modification y arrive par une pull request, uniquement avec des commits de fusion.

Une PR `fix`, `perf`, `refactor` ou `feat` est fusionnée dès que sa revue ne relève plus de problème, même si elle rompt la compatibilité. Certaines modifications attendent en plus le mainteneur, par exemple celle qui assouplit une règle imposée aux agents, de même que certaines pull requests venant de l'extérieur.

## La préparation d'une version

La préparation d'une version passe par la séparation, la barrière, le tag, puis la fusion en retour. `main` continue de recevoir des fusions pendant ce temps.

1. **Liste du contenu.** Le mainteneur décide quelles issues et pull requests ouvertes la version inclut. Chaque pull request de la liste que la version attend, y compris celles qui rompent la compatibilité, est d'abord fusionnée dans `main`.
2. **Point de séparation.** La branche `release/vX.Y.0` part d'un commit de `main`. Elle reçoit les commits de publication et les copies des correctifs retenus pour la version. Les commits de publication : `cargo xtask decisions --version X.Y.0` rassemble les fichiers de décision dans `RECOMMENDED.md` ; les notes de version, les lignes de `CHANGELOG.md`, le manifeste des contributeurs et les captures de référence sont écrits ; puis `cargo xtask release --version X.Y.0 --no-tag --skip-gate` valide le changement de numéro de version dans un commit. Un correctif dont la version a besoin est d'abord fusionné dans `main`, puis copié avec `git cherry-pick -x`.
3. **Barrière de version.** Le workflow `cut.yml`, étape `gate`, exécute le niveau de barrière release sur la branche de version, sur un runner auto-hébergé.
4. **PR de version** `chore(release): X.Y.0`, de la branche de version vers `main`. Elle est relue avant le tag et retenue jusqu'à ce que le tag existe.
5. **Tag.** `cut.yml`, étape `tag`, pose le tag `vX.Y.0` sur la tête validée de la branche de version et le tag `split/vX.Y.0` sur le point de séparation, puis lance `release.yml`. Ce workflow compile les paquets de la version, publie la version GitHub avec ses fichiers joints, puis compile et publie ce site à partir de la même arborescence taguée.
6. **Fusion en retour.** Après la pose du tag, la pull request de version est fusionnée dans `main` avec un commit de fusion.

Chaque version écrase le site, qui documente donc toujours la dernière version ; les versions plus anciennes restent sur la [page des versions](https://github.com/NeoTech/Camcraft/releases).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
