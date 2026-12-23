+++
title = "Puertas de prueba"
description = "Tres niveles de puerta, que se ejecutan en local con cargo xtask gate."
weight = 3
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Las pruebas se ejecutan en local, en cualquier sistema operativo, mediante un solo comando del crate `xtask/` del workspace: `cargo xtask gate <tier>`. Hay tres niveles, para que un cambio nunca quede retenido por horas de pruebas que no tienen relación con él. Una vía ligera aparte sirve para la revisión.

| Nivel | Cuándo | Qué ejecuta | Objetivo |
|---|---|---|---|
| `quick` | en cada cambio | solo los binarios de prueba y las funciones de prueba afectados por el diff, en modo debug | 5 minutos o menos |
| `batch` | antes de un lote de commits | todas las suites en modo debug excepto las lentas, las suites de la interfaz y clippy | 20 minutos o menos |
| `release` | en un corte de versión | todo, incluidas las vías pesadas ignoradas, que se ejecutan en modo release | el tiempo que haga falta |

`cargo xtask gate light` ejecuta las versiones ligeras de las pruebas pesadas (con datos de prueba más pequeños o conjuntos reducidos) en modo release, en el momento de la revisión y de la fusión.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Los registros se guardan en `gate-logs/<tier>-<timestamp>/`. Los scripts `scripts/gate.ps1` (PowerShell) y `scripts/gate.sh` (bash) son envoltorios mínimos que reenvían a `cargo xtask gate`. El propio comando `cargo xtask gate` es el mismo en Windows, macOS y Linux.

## Pruebe el cambio, no todo

Una corrección se demuestra con las pruebas que la fijan, ejecutadas una por una. Una suite entera se ejecuta solo cuando el cambio afecta a lo que esa suite cubre; la cabecera de cada suite indica los módulos que cubre (su mapa de puerta), y `quick` elige las suites según esos mapas.

## Dónde están las pruebas

- `crates/app/tests/`: pruebas de la capa app y de los comandos, con datos de prueba compartidos en `tests/common/`.
- `crates/ui/tests/`: pruebas de la interfaz que arrancan la aplicación real; ejecútelas con el directorio de trabajo `crates/ui`.
- Cada uno de los demás crates contiene sus propias pruebas. Las salidas de referencia de trayectorias de la herramienta y de código G están en `tests/golden/`.
- Las pruebas que tardan más de aproximadamente un minuto en modo debug se marcan con `#[ignore]`, indicando su vía pesada, y se ejecutan en el nivel release.
- Las capturas de píxeles de la interfaz se ejecutan solo en el nivel release. Un pull request nunca cambia un PNG de captura; las pruebas estructurales verifican lo que protege cada captura, en forma de texto que es válido en todos los sistemas operativos.

## GitHub Actions

Los minutos de Actions están sujetos a un presupuesto, y un pull request no inicia ninguna ejecución por sí solo. Cada push a `main` ejecuta el nivel batch en un runner autoalojado (`post-merge.yml`). `release.yml` compila y publica una versión (y este sitio) a partir de una etiqueta `vX.Y.0`. Una ejecución normal iniciada a mano en una rama compila a modo de comprobación y no publica nada; una ejecución iniciada a mano sobre una etiqueta `vX.Y.0` sí publica, como lo hace la etapa de etiquetado de `cut.yml`. Una ejecución `site_only` desde una rama `site/*` despliega el sitio sin una versión. El workflow de corte (`cut.yml`) y el ejecutor de pruebas de pull requests (`pr-test.yml`) se inician a mano y usan runners autoalojados.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
