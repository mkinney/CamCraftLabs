+++
title = "Versiones publicadas"
description = "Números de versión, issues, pull requests y el corte de versión."
weight = 4
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Números de versión

Los números de versión siguen el versionado semántico y se derivan de los commits del rango del corte (Conventional Commits: `feat:`, `fix:`, `docs:`, etc.). El rango va desde la etiqueta anterior hasta el punto de separación, más las correcciones copiadas en el corte:

| Commits del rango del corte | Versión |
|---|---|
| un cambio incompatible (`feat!:`, `fix!:` o un pie `BREAKING CHANGE:`) | mayor (menor mientras el número mayor sea 0) |
| cualquier `feat` | menor |
| solo `fix`, `perf` o `refactor` | ninguna versión propia; se incluye en la siguiente versión menor |
| solo `docs`, `test`, `ci`, `build` o `chore` | ninguna versión |

Solo se hace el corte de las versiones menores y mayores, como etiquetas `vX.Y.0`.

## De la issue a main

El trabajo se registra como issues de GitHub, que se eligen por prioridad de `P1` a `P9`, primero las de número más bajo (`P1` salida insegura o errónea, un cierre inesperado o pérdida de datos; `P2` una rama `main` rota o una regresión sin solución alternativa; `P3` comportamiento erróneo con una solución alternativa; de `P4` a `P9` trabajo planificado, mejoras, acabado y detalles, e ideas para más adelante), y se ponderan según el esfuerzo (de `effort:low` a `effort:max`).

1. **Reserve** la issue con un comentario antes de escribir código.
2. **Cree una rama** a partir de la última `main` (`issue/<N>-<short-name>`).
3. **Corríjala** con una prueba que fije el cambio, y anote cualquier decisión tomada en `docs/decisions/<N>-<slug>.md`.
4. **Pásela por la puerta** con `cargo xtask gate quick`.
5. **Abra un pull request en borrador** que diga qué ha cambiado, cómo se ha probado, qué no se ha ejercitado, una línea `Changelog:`, y que termine con `Fixes #N` (o con `Refs #N` si el trabajo es parcial).
6. El PR se marca como listo cuando supera sus puertas, y después lo **revisa** un revisor que no lo ha escrito. `main` está protegida: todos los cambios llegan a ella mediante un pull request, solo con commits de fusión.

Un PR `fix`, `perf`, `refactor` o `feat` se fusiona cuando su revisión no deja observaciones pendientes, también si es incompatible. Algunos cambios esperan además al responsable del mantenimiento, como uno que relaje una regla de los agentes, y también algunos pull requests externos.

## El corte de versión

Un corte sigue estos pasos: separación, puerta, etiquetado y fusión de vuelta. `main` sigue recibiendo fusiones mientras se realiza.

1. **Lista del corte.** El responsable del mantenimiento decide qué issues y pull requests abiertos incluye el corte. Cada pull request de la lista al que el corte espera, incluidos los incompatibles, se fusiona primero en `main`.
2. **Punto de separación.** La rama `release/vX.Y.0` parte de un commit de `main`. Recibe los commits de la versión y las copias de las correcciones del corte. Los commits de la versión: `cargo xtask decisions --version X.Y.0` reúne los archivos de decisiones en `RECOMMENDED.md`; se escriben las notas de la versión, las filas de `CHANGELOG.md`, el manifiesto de colaboradores y las capturas de referencia; después, `cargo xtask release --version X.Y.0 --no-tag --skip-gate` hace el commit del cambio de número de versión. Una corrección que el corte necesita se fusiona primero en `main` y se copia con `git cherry-pick -x`.
3. **Puerta de la versión.** El workflow `cut.yml`, etapa `gate`, ejecuta el nivel release de la puerta sobre la rama de la versión en un runner autoalojado.
4. **PR de publicación** `chore(release): X.Y.0`, de la rama de publicación a `main`. Se revisa antes de crear la etiqueta y queda retenida hasta que la etiqueta exista.
5. **Etiquetado.** `cut.yml`, en la fase `tag`, etiqueta como `vX.Y.0` la punta de la rama de publicación que ha superado las comprobaciones y como `split/vX.Y.0` el punto de separación, e inicia `release.yml`. Ese flujo de trabajo compila los paquetes de la versión, publica la versión en GitHub con sus archivos adjuntos, y compila y publica este sitio a partir del mismo árbol etiquetado.
6. **Fusión de vuelta.** Una vez creada la etiqueta, la pull request de publicación se fusiona en `main` con un commit de fusión.

Cada versión sobrescribe el sitio, por lo que este siempre documenta la versión más reciente; las versiones anteriores siguen en la [página de versiones](https://github.com/NeoTech/Camcraft/releases).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
