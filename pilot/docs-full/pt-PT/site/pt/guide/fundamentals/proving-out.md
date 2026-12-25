+++
title = "Validação de um programa"
description = "Simulação, verificação e o que significam as suas recusas, ensaio em seco, execução bloco a bloco e a verificação da primeira peça."
weight = 7
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

Um programa é uma afirmação de que uma trajetória é segura e remove o material certo. Comprove-o por etapas, cada uma mais barata do que uma colisão:

1. **Simulate** o corte da matéria-prima e compare o resultado com o modelo.
2. **Ensaio em seco** na máquina, com o fuso desligado e a ferramenta bem acima da peça (por exemplo, com o deslocamento em Z elevado), observando toda a trajetória à procura de algo inesperado.
3. **Bloco a bloco** nos primeiros cortes: uma linha de cada vez, com os ajustes manuais (override) de avanço e de avanço rápido reduzidos, uma mão no botão de paragem e atenção à distância que falta percorrer.
4. **Primeira peça.** Faça o corte de uma peça, meça-a e só então execute o lote.

O software verifica os dados de modelo, matéria-prima, ferramenta e máquina que recebeu. Não consegue ver um grampo que se esqueceu de introduzir nem um comprimento de ferramenta errado.

## O que o CamCraft faz

- **Simulate** executa o programa sobre a matéria-prima. **Deviate** mostra a cores onde sobrou material ou onde o programa fez um corte para dentro da peça, e **Frame rest** e **Frame gouge** vão até ao pior ponto de cada caso. **Paths** mostra em conjunto as trajetórias do utensílio guardadas em cache.
- **Verify** é executado ao acionar **Post**. Só escreve o programa quando todas as operações estão geradas e atualizadas, nenhuma tem um aviso impeditivo e o programa inteiro é aprovado: nenhuma invasão na peça, nenhum movimento atinge um dispositivo de fixação da peça, nenhum avanço rápido atravessa a matéria-prima e nenhum movimento ultrapassa um limite indicado pela máquina montada. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).
- **O que significa uma recusa.** A mensagem indica o nome da operação e o problema. Uma recusa por invasão significa que a fresa simulada removeu material do modelo; uma recusa por aviso indica os movimentos assinalados, que ficam marcados na janela de visualização. A tabela das mensagens comuns está em [Como ler uma recusa](@/guide/reference/refusals.md) e em [Resolução de problemas](@/guide/reference/troubleshooting.md).
- **Porquê recusar em vez de avisar.** Um aviso numa caixa de diálogo é dispensado com um clique, e o programa é pós-processado mesmo assim. Quando o resultado puder levar a ferramenta contra a peça ou contra um dispositivo de fixação da peça, o CamCraft não grava nada e deixa intacto qualquer ficheiro existente. As notas informativas aparecem na operação sem impedir o pós-processamento. São exemplos a qualidade das cristas, a distância de procura do apalpador, o alcance do canelado, a escolha da entrada e o envolvimento da fresa. Leia estas notas antes de cortar; uma nota não substitui as verificações de colisão.
- **"Não avaliado" não é "aprovado".** Uma pesquisa de material oculto que esgota o seu limite de processamento é comunicada como não avaliada e retém o pós-processamento. Nunca é contada como zero de material remanescente. Se a simulação da matéria-prima do programa não puder ser concluída, o motivo é comunicado. O pós-processamento só pode continuar quando as verificações atuais das operações cobrem o programa e as restantes verificações obrigatórias são aprovadas; caso contrário, é recusado. No modo Envelope, um corte reto, com fresa de topo reto ou toroidal em posição vertical, é verificado quanto a invasões em relação ao sólido do modelo; qualquer corte em arco ou inclinado com essas ferramentas é reprovado por precaução, como invasão. Para um 3D Finish Waterline com essas fresas, o Envelope mede depois o material remanescente: as marcas de degrau entre níveis aparecem como uma nota de crista, e o material num canto mais apertado do que a fresa é indicado (tipo MCP `rest_unformed`) e retém o pós-processamento. Para qualquer outro corte com fresa de topo reto ou toroidal, o Envelope não mede o material remanescente. Depois de concluída a verificação da geometria do corte com a ferramenta em posição vertical, comunica `flat or bull-nose rest unmeasured from move <n>` (tipo MCP `rest_unjudged`) e retém o pós-processamento, em vez de tratar o material remanescente como zero. Um corte em arco ou inclinado que não possa ser avaliado comunica antes uma invasão, sem este aviso de material remanescente. (O 3D Finish aceita uma fresa de topo reto ou toroidal apenas no seu padrão Waterline; as outras operações de fresagem em Envelope continuam a exigir ferramentas do tipo fresa esférica.)
- **Matéria-prima que uma fresa esférica não alcança.** Num passe com a fresa esférica em posição vertical, a matéria-prima escondida sob o material da própria peça (um furo transversal fechado, um contradesmolde), que nenhuma posição da esfera vinda de cima consegue tocar sem cortar a peça acima dela, é indicada com a sua profundidade e localização (tipo MCP `beyond_reach`) e não retém o pós-processamento: tem de ser cortada noutra preparação ou com uma fresa para contradesmolde. Num passe com a ferramenta inclinada, essa matéria-prima continua a ser material remanescente do passe e retém o pós-processamento; numa fresa esférica com pescoço, o alcance termina no pescoço, pelo que a matéria-prima sob um teto por baixo do qual o pescoço poderia passar também retém o pós-processamento.
- **As folhas de preparação** apresentam as ferramentas de cada preparação pela ordem de troca, com o tempo estimado, para o operador.

Uma aprovação com luz verde não é uma garantia. Em qualquer programa novo, execute os passos acima: ensaio em vazio, bloco a bloco e primeira peça.

## Simulação da matéria-prima no CamCraft

Estes pontos descrevem o que a simulação da matéria-prima faz nesta versão:

- Quando a linha Stock da preparação ativa está oculta no Browser, a linha por baixo dos controlos de reprodução da simulação indica: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (A matéria-prima está oculta, pelo que a remoção de material não é mostrada. Mostre a linha Stock no Browser para a ver.)
- Quando o programa tem mais do que uma preparação, a simulação mostra a matéria-prima sem cortes. Isto serve apenas para visualização. O cartão de reprodução indica "Uncut stock shown (display only)" (matéria-prima sem cortes mostrada, apenas para visualização), e a linha acima da vista indica a matéria-prima que as operações utilizam, por exemplo "the operations of Setup2 use what Setup1 leaves behind" (as operações da segunda preparação utilizam o que a primeira deixa). A página de definições dessa preparação também o indica.
- O motor de campo corta por partes os passes longos e os mergulhos profundos de uma ferramenta larga. Um movimento curto de uma ferramenta larga também corta. Antes, o motor de campo recusava movimentos que o motor de colunas cortava.
- Um lado da matéria-prima que seja alguns incrementos de vírgula flutuante mais comprido do que um número inteiro de células não recebe nenhuma coluna, camada ou célula de veredicto adicional.
- Um fundo de corte situado sobre o reticulado de amostragem gera, por marching tetrahedra, uma grelha que forma um sólido fechado válido, mesmo quando as suas amostras apresentam valores minúsculos de ambos os sinais.
- A verificação de grelha fechada recusa uma aresta partilhada por quatro ou mais facetas, e não apenas um número ímpar. Uma grelha assim passa a ser gerada por marching tetrahedra.
- A exportação da matéria-prima grava a grelha da matéria-prima maquinada como um sólido fechado, mesmo quando os seus cantos estão mais próximos entre si do que a precisão de vírgula flutuante do ficheiro STL. Antes de gravar, une e verifica os cantos que se fundem no ficheiro.
- Um avanço rápido vertical de fresagem que atravesse a peça acabada é bloqueado. As caches de acabamento mais antigas têm de ser geradas novamente.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
