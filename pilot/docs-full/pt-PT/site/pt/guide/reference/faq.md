+++
title = "Perguntas frequentes"
description = "Respostas rápidas e onde encontrar ajuda."
weight = 7
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## O CamCraft não arranca no Windows, ou o meu PC bloqueia. O que devo experimentar?

Comece por [Resolução de problemas no Windows](@/guide/reference/windows-troubleshooting.md). Essa página explica as opções de backend gráfico, as verificações para um PC que bloqueia e o que incluir num relatório de problema. Se o CamCraft mostrar uma mensagem de recusa, procure-a em [Resolução de problemas](@/guide/reference/troubleshooting.md).

## O meu programa pós-processado parece errado num visualizador de código G online

Primeiro, compare o programa com a vista da trajetória do utensílio no CamCraft. Se a vista da trajetória do utensílio estiver correta, verifique as definições do seu visualizador antes de comunicar um erro do pós-processador:

- **Modo de torno ou de diâmetro**: desative o modo de torno/diâmetro para programas de fresagem (por exemplo, **Diameter Mode (Lathe)** no NC Viewer divide os valores de X ao meio e distorce os arcos).
- **Unidades**: faça corresponder as unidades do visualizador (`mm` ou `inch`) à saída do seu pós-processador.
- **Modo de centro de arco**: faça corresponder `G90.1` (absoluto) ou `G91.1` (incremental) ao que o pós-processador emite.

Se o programa continuar a parecer errado depois de verificar essas definições, inclua no seu relatório de erro o nome do pós-processador, o ficheiro do projeto e o código G pós-processado.

<a id="support-camcraft"></a>

## Apoie o CamCraft

Apoie o CamCraft através do [GitHub Sponsors](https://github.com/sponsors/NeoTech) ou faça um [donativo no Ko-fi](https://ko-fi.com/camcraft).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
