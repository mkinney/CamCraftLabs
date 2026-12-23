+++
title = "Regenerar todo desde un agente"
description = "Reconstruir todas las trayectorias de la herramienta del programa mediante MCP, como un solo paso de deshacer."
weight = 4
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un agente conectado al [servidor MCP](@/guide/automate/mcp.md) puede reconstruir el programa completo, como **Regenerate all** en la aplicación:

```
generate { "all": true }
```

- Cada operación de mecanizado del programa se regenera según el orden de operaciones del programa, esté actualizada o no.
- Toda la llamada es un solo paso de deshacer: un único `undo` recupera todos los resultados anteriores.
- Una operación de mecanizado rechazada no detiene la llamada. El error nombra cada operación de mecanizado rechazada, una por línea, y después `generated: A, B` con las operaciones de mecanizado que se generaron.
- `all` no se puede indicar junto con `name`. `all: false` equivale a un `generate` sin más, que omite las operaciones de mecanizado que ya están actualizadas.

En el modo **Sin interfaz** (`camcraft-cli mcp`), la llamada se ejecuta en el proceso en segundo plano, una operación de mecanizado cada vez, y no escribe nada hasta que termina la última:

- Un `notifications/cancelled` para la llamada deja el documento como estaba.
- Una edición o un deshacer mientras se ejecuta descarta toda la llamada (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un segundo `generate` se rechaza mientras se ejecuta.

En el modo conectado (`--connect`), la llamada se ejecuta de forma síncrona.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
