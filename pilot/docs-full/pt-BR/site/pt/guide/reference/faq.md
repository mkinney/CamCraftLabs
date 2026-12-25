+++
title = "Perguntas frequentes"
description = "Respostas rápidas e onde encontrar ajuda."
weight = 7
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## O CamCraft não inicia no Windows, ou meu PC trava. O que devo tentar?

Comece por [Solução de problemas no Windows](@/guide/reference/windows-troubleshooting.md). Essa página explica as opções de backend gráfico, as verificações para um PC que trava e o que incluir em um relato de problema. Se o CamCraft mostrar uma mensagem de recusa, procure-a em [Solução de problemas](@/guide/reference/troubleshooting.md).

## Meu programa pós-processado parece errado em um visualizador de código G online

Primeiro, compare o programa com a vista da trajetória da ferramenta no CamCraft. Se a vista da trajetória da ferramenta estiver correta, verifique as configurações do seu visualizador antes de relatar um erro do pós-processador:

- **Modo torno ou diâmetro**: desative o modo torno/diâmetro para programas de fresamento (por exemplo, **Diameter Mode (Lathe)** no NC Viewer divide os valores de X pela metade e distorce os arcos).
- **Unidades**: faça as unidades do visualizador (`mm` ou `inch`) corresponderem à saída do seu pós-processador.
- **Modo de centro de arco**: faça `G90.1` (absoluto) ou `G91.1` (incremental) corresponder ao que o pós-processador emite.

Se o programa ainda parecer errado depois de verificar essas configurações, inclua no seu relato de erro o nome do pós-processador, o arquivo do projeto e o código G pós-processado.

<a id="support-camcraft"></a>

## Apoie o CamCraft

Apoie o CamCraft pelo [GitHub Sponsors](https://github.com/sponsors/NeoTech) ou faça uma [doação no Ko-fi](https://ko-fi.com/camcraft).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
