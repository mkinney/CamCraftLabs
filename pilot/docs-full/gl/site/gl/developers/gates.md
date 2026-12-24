+++
title = "Controis de probas"
description = "Tres niveis de control, executados en local con cargo xtask gate."
weight = 3
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

As probas execútanse en local, en calquera sistema operativo, cun só comando do crate `xtask/` do espazo de traballo: `cargo xtask gate <tier>`. Hai tres niveis, de xeito que un cambio nunca queda retido por horas de probas sen relación con el. Un carril lixeiro á parte serve para a revisión.

| Nivel | Cando | Que executa | Obxectivo |
|---|---|---|---|
| `quick` | en cada cambio | só os binarios de proba e as funcións de proba que o diff toca, en modo de depuración | 5 minutos ou menos |
| `batch` | antes dun lote de commits | todos os conxuntos de probas de depuración (agás os lentos), máis os conxuntos da interface e clippy | 20 minutos ou menos |
| `release` | no corte dunha versión | todo, incluídos os carrís pesados ignorados en modo release | o tempo que faga falta |

`cargo xtask gate light` executa as versións lixeiras das probas pesadas (casos de proba máis pequenos ou conxuntos reducidos) en modo release, no momento da revisión e da fusión.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Os rexistros van a `gate-logs/<tier>-<timestamp>/`. Os scripts `scripts/gate.ps1` (PowerShell) e `scripts/gate.sh` (bash) son simples envoltorios que redirixen a `cargo xtask gate`. O propio comando `cargo xtask gate` é o mesmo en Windows, macOS e Linux.

## Probar o cambio, non todo

Unha corrección demóstrase coas probas que a fixan, executadas unha a unha. Un conxunto de probas enteiro só se executa cando o cambio toca o que ese conxunto cobre; a cabeceira de cada conxunto indica os módulos que cobre (o seu mapa de control), e `quick` escolle os conxuntos a partir deses mapas.

## Onde están as probas

- `crates/app/tests/`: probas da aplicación e dos comandos, con datos e utilidades de proba compartidos en `tests/common/`.
- `crates/ui/tests/`: probas da interface que inician a aplicación real; hai que executalas co directorio de traballo `crates/ui`.
- Cada un dos demais crates leva as súas propias probas. As saídas de referencia de traxectorias da ferramenta e de código G están en `tests/golden/`.
- As probas que tardan máis dun minuto aproximadamente en modo de depuración márcanse con `#[ignore]`, co nome do seu carril pesado, e execútanse no nivel release.
- As capturas de píxeles da interface só se executan no nivel release. Un pull request nunca cambia o PNG dunha captura; as probas estruturais verifican o que protexe cada captura, en forma de texto que se cumpre en todos os sistemas operativos.

## GitHub Actions

Os minutos de Actions están suxeitos a un orzamento, e un pull request non inicia por si só ningunha execución. Cada push a `main` executa o nivel batch nun executor autoaloxado (`post-merge.yml`). `release.yml` compila e publica unha versión (e este sitio) a partir dunha etiqueta `vX.Y.0`. Unha execución normal iniciada a man nunha rama compila a modo de comprobación e non publica nada; unha execución iniciada a man nunha etiqueta `vX.Y.0` publica, como fai a fase de etiquetado de `cut.yml`. Unha execución `site_only` desde unha rama `site/*` desprega o sitio sen unha versión. O fluxo de traballo do corte (`cut.yml`) e o executor de probas dos pull requests (`pr-test.yml`) inícianse a man e usan executores autoaloxados.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
