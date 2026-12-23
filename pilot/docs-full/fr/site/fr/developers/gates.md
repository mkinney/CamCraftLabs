+++
title = "Barrières de test"
description = "Trois niveaux de barrières, exécutés en local avec cargo xtask gate."
weight = 3
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Les tests s'exécutent en local, sur n'importe quel système d'exploitation, avec une seule commande de la crate `xtask/` de l'espace de travail : `cargo xtask gate <tier>`. Il y a trois niveaux, de sorte qu'une modification n'est jamais retardée par des heures de tests sans rapport. Une voie allégée distincte sert à la revue.

| Niveau | Quand | Ce qu'il exécute | Objectif |
|---|---|---|---|
| `quick` | à chaque modification | uniquement les binaires de test et les fonctions de test touchés par le diff, en mode debug | 5 minutes au maximum |
| `batch` | avant un lot de commits | toutes les suites en mode debug sauf les lentes, ainsi que les suites de l'interface et clippy | 20 minutes au maximum |
| `release` | lors de la préparation d'une version | tout, y compris les voies lourdes ignorées, celles-ci en mode release | le temps qu'il faut |

`cargo xtask gate light` exécute en mode release les versions allégées des tests lourds (jeux d'essai plus petits ou ensembles réduits), au moment de la revue et de la fusion.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Les journaux sont écrits dans `gate-logs/<tier>-<timestamp>/`. Les scripts `scripts/gate.ps1` (PowerShell) et `scripts/gate.sh` (bash) sont de simples enveloppes qui transmettent à `cargo xtask gate`. La commande `cargo xtask gate` elle-même est identique sous Windows, macOS et Linux.

## Tester la modification, pas tout

Une correction est prouvée par les tests qui la verrouillent, exécutés un par un. Une suite entière n'est exécutée que si la modification touche ce que cette suite couvre ; l'en-tête de chaque suite nomme les modules qu'elle couvre (sa carte de barrière), et `quick` choisit les suites d'après ces cartes.

## Où se trouvent les tests

- `crates/app/tests/` : tests de l'application et des commandes, avec les jeux d'essai partagés dans `tests/common/`.
- `crates/ui/tests/` : tests d'interface qui démarrent la véritable application ; exécutez-les avec `crates/ui` comme répertoire de travail.
- Chacune des autres crates a ses propres tests. Les sorties de référence des trajectoires d'outil et du G-code se trouvent sous `tests/golden/`.
- Les tests qui durent plus d'environ une minute en mode debug sont marqués `#[ignore]` avec l'indication de leur voie lourde, et s'exécutent au niveau release.
- Les captures d'écran de l'interface comparées au pixel près ne s'exécutent qu'au niveau release. Une pull request ne modifie jamais le PNG d'une capture ; des tests structurels vérifient ce que chaque capture protège, sous forme de texte valable sur tous les systèmes d'exploitation.

## GitHub Actions

Les minutes Actions sont soumises à un budget, et une pull request ne déclenche à elle seule aucune exécution. Chaque push vers `main` exécute le niveau batch sur un runner auto-hébergé (`post-merge.yml`). `release.yml` compile et publie une version (ainsi que ce site) à partir d'un tag `vX.Y.0`. Une exécution ordinaire lancée à la main sur une branche compile à titre de vérification et ne publie rien ; une exécution lancée à la main sur un tag `vX.Y.0` publie, comme le fait l'étape tag de `cut.yml`. Une exécution `site_only` depuis une branche `site/*` déploie le site sans publier de version. Le workflow de préparation de version (`cut.yml`) et le lanceur de tests des pull requests (`pr-test.yml`) sont lancés à la main et utilisent des runners auto-hébergés.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
