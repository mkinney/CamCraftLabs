+++
title = "Preguntas frecuentes"
description = "Respostas rápidas e onde atopar axuda."
weight = 7
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## CamCraft non arrinca en Windows, ou o meu PC queda bloqueado. Que debo probar?

Comece por [Resolución de problemas en Windows](@/guide/reference/windows-troubleshooting.md). Explica as opcións do motor gráfico, as comprobacións para un PC que se bloquea e que incluír nun informe de problema. Se CamCraft mostra unha mensaxe de rexeitamento, búsquea en [Resolución de problemas](@/guide/reference/troubleshooting.md).

## O meu programa posprocesado vese mal nun visor de código G en liña

Primeiro compare o programa coa vista da traxectoria da ferramenta en CamCraft. Se a vista da traxectoria se ve ben, comprobe os axustes do visor antes de informar dun erro do posprocesador:

- **Modo torno ou diámetro**: desactive o modo torno/diámetro para os programas de fresado (por exemplo, **Diameter Mode (Lathe)** en NC Viewer reduce á metade os valores de X e deforma os arcos).
- **Unidades**: faga coincidir as unidades do visor (`mm` ou `inch`) coa saída do seu posprocesador.
- **Modo de centro de arco**: faga coincidir `G90.1` (absoluto) ou `G91.1` (incremental) co que emite o posprocesador.

Se o programa segue a verse mal despois de comprobar eses axustes, inclúa no informe de erro o nome do posprocesador, o ficheiro do proxecto e o código G posprocesado.

<a id="support-camcraft"></a>

## Apoiar CamCraft

Apoie CamCraft a través de [GitHub Sponsors](https://github.com/sponsors/NeoTech) ou faga unha [doazón en Ko-fi](https://ko-fi.com/camcraft).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
