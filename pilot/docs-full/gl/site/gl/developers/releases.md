+++
title = "Versións"
description = "Números de versión, incidencias, pull requests e o corte de versión."
weight = 4
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Números de versión

Os números de versión seguen o versionado semántico e derívanse dos commits do intervalo do corte (Conventional Commits: `feat:`, `fix:`, `docs:` etc.). O intervalo vai desde a etiqueta anterior ata o punto de división, máis as correccións copiadas no corte:

| Commits do intervalo do corte | Versión |
|---|---|
| un cambio que rompe a compatibilidade (`feat!:`, `fix!:` ou un pé `BREAKING CHANGE:`) | maior (menor mentres o número maior sexa 0) |
| calquera `feat` | menor |
| só `fix`, `perf` ou `refactor` | sen versión propia; inclúese na seguinte versión menor |
| só `docs`, `test`, `ci`, `build` ou `chore` | ningunha versión |

Só se fai o corte de versións menores e maiores, como etiquetas `vX.Y.0`.

## Da incidencia a main

O traballo rexístrase como incidencias de GitHub, que se escollen por prioridade de `P1` a `P9`, primeiro as de número máis baixo (`P1` saída non segura ou incorrecta, un peche inesperado ou perda de datos; `P2` unha rama `main` rota ou unha regresión sen solución alternativa; `P3` comportamento incorrecto cunha solución alternativa; de `P4` a `P9` traballo planificado, melloras, acabados de detalle e ideas para máis adiante), e ponderadas polo esforzo (de `effort:low` a `effort:max`).

1. **Reclamar** a incidencia cun comentario antes de escribir código.
2. **Crear unha rama** a partir do `main` máis recente (`issue/<N>-<short-name>`).
3. **Corrixir** a incidencia cunha proba que fixe o cambio, e rexistrar calquera decisión tomada en `docs/decisions/<N>-<slug>.md`.
4. **Pasar o control** con `cargo xtask gate quick`.
5. **Abrir un pull request en borrador** que diga que cambiou, como se probou e que non se exercitou, cunha liña `Changelog:`, e que remate con `Fixes #N` (ou `Refs #N` para un traballo parcial).
6. O PR márcase como listo cando pasa os seus controis, e despois é **revisado** por un revisor que non o escribiu. `main` está protexida: todo cambio chega a ela mediante un pull request, só con commits de fusión.

Un PR de tipo `fix`, `perf`, `refactor` ou `feat` fusiónase cando a súa revisión queda limpa, tamén se rompe a compatibilidade. Algúns cambios agardan ademais polo mantedor, como un que relaxe unha regra dos axentes, e tamén algúns pull requests externos.

## O corte de versión

Un corte segue estes pasos: dividir, pasar o control, etiquetar e fusionar de volta. `main` segue recibindo fusións mentres dura.

1. **Lista do corte.** O mantedor decide que incidencias abertas e que pull requests inclúe o corte. Cada pull request da lista polo que o corte agarda, incluídos os que rompen a compatibilidade, fusiónase primeiro en `main`.
2. **Punto de división.** A rama `release/vX.Y.0` comeza nun commit de `main`. Recibe os commits da versión e as copias das correccións do corte. Os commits da versión: `cargo xtask decisions --version X.Y.0` reúne os ficheiros de decisións en `RECOMMENDED.md`; escríbense as notas da versión, as filas de `CHANGELOG.md`, o manifesto de colaboradores e as capturas de referencia; despois `cargo xtask release --version X.Y.0 --no-tag --skip-gate` fai o commit do cambio de número de versión. Unha corrección que o corte necesite fusiónase primeiro en `main` e cópiase con `git cherry-pick -x`.
3. **Control de publicación.** O fluxo de traballo `cut.yml`, fase `gate`, executa o nivel release do control na rama da versión nun executor autoaloxado.
4. **PR de versión** `chore(release): X.Y.0`, desde a rama de versión cara a `main`. Revísase antes de crear a etiqueta e queda retido ata que a etiqueta exista.
5. **Etiqueta.** `cut.yml`, na fase `tag`, etiqueta como `vX.Y.0` o último commit, xa validado, da rama de versión e como `split/vX.Y.0` o punto onde se dividiu a rama, e inicia `release.yml`. Ese fluxo de traballo compila os paquetes da versión, publica a versión en GitHub cos seus ficheiros adxuntos, e xera e publica este sitio web a partir da mesma árbore etiquetada.
6. **Fusión de volta.** Despois de crear a etiqueta, o pull request da versión fusiónase en `main` cun commit de fusión.

Cada versión sobrescribe o sitio web, de modo que este sempre documenta a última versión; as versións anteriores seguen na [páxina de versións](https://github.com/NeoTech/Camcraft/releases).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
