+++
title = "Preguntas frecuentes"
description = "Respuestas rápidas y dónde encontrar ayuda."
weight = 7
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## CamCraft no se inicia en Windows, o mi PC se bloquea. ¿Qué debo probar?

Empiece por [Solución de problemas en Windows](@/guide/reference/windows-troubleshooting.md). Explica las opciones del motor gráfico, las comprobaciones para un PC que se bloquea y qué incluir en un informe de problema. Si CamCraft muestra un mensaje de rechazo, búsquelo en [Solución de problemas](@/guide/reference/troubleshooting.md).

## Mi programa postprocesado se ve mal en un visor de código G en línea

Compare primero el programa con la vista de la trayectoria de la herramienta en CamCraft. Si esa vista se ve bien, compruebe la configuración de su visor antes de notificar un error del postprocesado:

- **Modo torno o diámetro**: desactive el modo torno/diámetro para los programas de fresado (por ejemplo, **Diameter Mode (Lathe)** en NC Viewer reduce a la mitad los valores de X y distorsiona los arcos).
- **Unidades**: haga coincidir las unidades del visor (`mm` o `inch`) con la salida de su postprocesado.
- **Modo de centro de arco**: haga coincidir `G90.1` (absoluto) o `G91.1` (incremental) con lo que emite el postprocesado.

Si el programa sigue viéndose mal después de comprobar esos ajustes, incluya en su informe de error el nombre del postprocesado, el archivo del proyecto y el código G generado por el postprocesado.

<a id="support-camcraft"></a>

## Apoye CamCraft

Apoye CamCraft mediante [GitHub Sponsors](https://github.com/sponsors/NeoTech) o haga una [donación en Ko-fi](https://ko-fi.com/camcraft).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
