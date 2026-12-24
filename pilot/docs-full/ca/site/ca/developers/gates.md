+++
title = "Portes de proves"
description = "Tres nivells de porta, executats localment amb cargo xtask gate."
weight = 3
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Les proves s'executen localment, en qualsevol sistema operatiu, amb una sola ordre del crate `xtask/` de l'espai de treball: `cargo xtask gate <tier>`. Hi ha tres nivells, de manera que un canvi no queda mai aturat per hores de proves que no hi tenen relació. Una via lleugera separada serveix per a la revisió.

| Nivell | Quan | Què executa | Objectiu |
|---|---|---|---|
| `quick` | cada canvi | només els binaris de prova i les funcions de prova que el diff toca, en mode de depuració | 5 minuts o menys |
| `batch` | abans d'un lot de commits | totes les bateries de proves en mode de depuració (excepte les lentes), a més de les bateries de la interfície i clippy | 20 minuts o menys |
| `release` | en fer el tall d'una versió | tot, incloses les vies pesades marcades com a ignorades, que s'executen en mode release | el temps que calgui |

`cargo xtask gate light` executa les versions lleugeres de les proves pesades (dades de prova més petites o conjunts reduïts) en mode release, en el moment de la revisió i de la fusió.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Els registres van a `gate-logs/<tier>-<timestamp>/`. Els scripts `scripts/gate.ps1` (PowerShell) i `scripts/gate.sh` (bash) són embolcalls prims que reenvien a `cargo xtask gate`. L'ordre `cargo xtask gate` en si és la mateixa a Windows, macOS i Linux.

## Proveu el canvi, no pas tot

Una correcció es demostra amb les proves que la fixen, executades una per una. Una bateria sencera només s'executa quan el canvi toca allò que la bateria cobreix; la capçalera de cada bateria indica els mòduls que cobreix (el seu mapa de porta), i `quick` tria les bateries a partir d'aquests mapes.

## On són les proves

- `crates/app/tests/`: proves de l'aplicació i de les ordres, amb les dades de prova compartides a `tests/common/`.
- `crates/ui/tests/`: proves de la interfície que arrenquen l'aplicació real; executeu-les amb el directori de treball `crates/ui`.
- Cadascun dels altres crates porta les seves pròpies proves. Les sortides de referència de trajectòries de l'eina i de codi G són a `tests/golden/`.
- Les proves que triguen més d'un minut aproximadament en mode de depuració es marquen amb `#[ignore]`, indicant-ne la via pesada, i s'executen al nivell release.
- Les captures de píxels de la interfície només s'executen al nivell release. Una pull request no canvia mai un PNG de captura; les proves estructurals verifiquen allò que cada captura protegeix, en forma de text que és vàlid en tots els sistemes operatius.

## GitHub Actions

Els minuts d'Actions estan pressupostats, i una pull request no inicia cap execució per si sola. Cada push a `main` executa el nivell batch en un executor autoallotjat (`post-merge.yml`). `release.yml` construeix i publica una versió (i aquest lloc web) a partir d'una etiqueta `vX.Y.0`. Una execució normal iniciada a mà en una branca construeix a tall de comprovació i no publica res; una execució iniciada a mà sobre una etiqueta `vX.Y.0` sí que publica, igual que ho fa l'etapa tag de `cut.yml`. Una execució `site_only` des d'una branca `site/*` desplega el lloc web sense cap versió. El flux de treball del tall (`cut.yml`) i l'executor de proves de les pull requests (`pr-test.yml`) s'inicien a mà i fan servir executors autoallotjats.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
