+++
title = "Validação de um programa"
description = "Simulação, verificação e o que significam as suas recusas, execução a seco, execução bloco a bloco e a inspeção da primeira peça."
weight = 7
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

Um programa é uma afirmação de que uma trajetória é segura e remove o material certo. Comprove isso em etapas, cada uma mais barata que uma batida:

1. **Simulate** o corte da matéria-prima e compare o resultado com o modelo.
2. **Execução a seco** na máquina, com o fuso desligado e a ferramenta bem acima da peça (por exemplo, com o deslocamento em Z elevado), observando toda a trajetória em busca de qualquer coisa inesperada.
3. **Bloco a bloco** nos primeiros cortes: uma linha de cada vez, com os ajustes manuais (override) de avanço e de avanço rápido reduzidos, uma mão no botão de parada e atenção à distância que falta percorrer.
4. **Primeira peça.** Faça o corte de uma peça, meça-a e só então rode o lote.

O software verifica os dados de modelo, matéria-prima, ferramenta e máquina que recebeu. Ele não consegue ver um grampo que você esqueceu de informar nem um comprimento de ferramenta errado.

## O que o CamCraft faz

- **Simulate** executa o programa sobre a matéria-prima. **Deviate** mostra em cores onde sobrou material ou onde o programa cortou para dentro da peça, e **Frame rest** e **Frame gouge** vão até o pior ponto de cada caso. **Paths** mostra juntas as trajetórias da ferramenta armazenadas em cache.
- **Verify** é executado ao acionar **Post**. Ele grava o programa somente quando todas as operações estão geradas e atualizadas, nenhuma tem um aviso impeditivo e o programa inteiro é aprovado: nenhuma invasão na peça, nenhum movimento atinge um dispositivo de fixação da peça, nenhum avanço rápido atravessa a matéria-prima e nenhum movimento ultrapassa um limite informado pela máquina montada. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).
- **O que significa uma recusa.** A mensagem cita o nome da operação e o problema. Uma recusa por invasão significa que a fresa simulada removeu material do modelo; uma recusa por aviso cita os movimentos sinalizados, que ficam marcados na janela de visualização. A tabela de mensagens comuns está em [Como ler uma recusa](@/guide/reference/refusals.md) e em [Solução de problemas](@/guide/reference/troubleshooting.md).
- **Por que recusar em vez de avisar.** Um aviso em uma caixa de diálogo é dispensado com um clique, e o programa é pós-processado mesmo assim. Quando a saída puder levar a ferramenta contra a peça ou um dispositivo de fixação da peça, o CamCraft não grava nada e deixa intacto qualquer arquivo existente. As notas informativas aparecem na operação sem impedir o pós-processamento. Exemplos incluem a qualidade das cristas, a distância de busca do apalpador, o alcance dos canais, a escolha da entrada e o engajamento. Leia essas notas antes de cortar; uma nota não substitui as verificações de colisão.
- **"Não avaliado" não é "aprovado".** Uma varredura de material oculto que esgota o seu limite de processamento é informada como não avaliada e retém o pós-processamento. Ela nunca é contada como zero de material remanescente. Se a simulação da matéria-prima do programa não puder ser concluída, ela informa o motivo. O pós-processamento só pode continuar quando as verificações atuais das operações cobrem o programa e as demais verificações obrigatórias são aprovadas; caso contrário, ele é recusado. No modo Envelope, um corte reto, com fresa de topo reto ou toroidal em posição vertical, é verificado quanto a invasões em relação ao sólido do modelo; qualquer corte em arco ou inclinado com essas ferramentas é reprovado por precaução, como invasão. Para um 3D Finish Waterline com essas fresas, o Envelope mede então o material remanescente: marcas de degrau entre níveis aparecem como uma observação de crista, e o material em um canto mais fechado que a fresa é indicado (tipo MCP `rest_unformed`) e retém o pós-processamento. Para qualquer outro corte com fresa de topo reto ou toroidal, o Envelope não mede o material remanescente. Depois que a verificação da geometria do corte com a ferramenta em posição vertical é concluída, ele informa `flat or bull-nose rest unmeasured from move <n>` (tipo MCP `rest_unjudged`) e retém o pós-processamento, em vez de tratar o material remanescente como zero. Um corte em arco ou inclinado que não possa ser avaliado informa uma invasão, sem esse aviso de material remanescente. (O 3D Finish aceita uma fresa de topo reto ou toroidal somente no seu padrão Waterline; as demais operações de fresagem em Envelope ainda exigem ferramentas do tipo fresa esférica.)
- **Matéria-prima que uma fresa esférica não alcança.** Em um passe com a fresa esférica em posição vertical, a matéria-prima escondida sob o material da própria peça (um furo transversal fechado, um contradesmolde), que nenhuma posição da esfera vinda de cima consegue tocar sem cortar a peça acima dela, é indicada com a sua profundidade e localização (tipo MCP `beyond_reach`) e não retém o pós-processamento: ela deve ser cortada em outra preparação ou com uma fresa para contradesmolde. Em um passe com a ferramenta inclinada, essa matéria-prima continua sendo material remanescente do passe e retém o pós-processamento; em uma fresa esférica com pescoço, o alcance termina no pescoço, portanto a matéria-prima sob um teto por baixo do qual o pescoço poderia passar também retém o pós-processamento.
- **As folhas de preparação** listam as ferramentas de cada preparação na ordem de troca, com o tempo estimado, para o operador.

Uma aprovação com sinal verde não é uma garantia. Em todo programa novo, execute as etapas descritas acima: teste a seco, bloco a bloco e primeira peça.

## Simulação da matéria-prima no CamCraft

Estes pontos descrevem o que a simulação da matéria-prima faz nesta versão:

- Quando a linha Stock da preparação ativa está oculta no Browser, a linha abaixo dos controles de reprodução da simulação mostra: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (A matéria-prima está oculta, portanto a remoção de material não é exibida. Exiba a linha Stock no Browser para vê-la.)
- Quando o programa tem mais de uma preparação, a simulação mostra a matéria-prima sem cortes. Isso serve apenas para visualização. O cartão de reprodução mostra "Uncut stock shown (display only)" (matéria-prima sem cortes exibida, apenas para visualização), e a linha acima da vista indica a matéria-prima que as operações usam, por exemplo "the operations of Setup2 use what Setup1 leaves behind" (as operações da segunda preparação usam o que a primeira deixa). A página de configurações dessa preparação também informa isso.
- O mecanismo de campo corta em partes os passes longos e os mergulhos profundos de uma ferramenta larga. Um movimento curto de uma ferramenta larga também corta. Antes, o mecanismo de campo recusava movimentos que o mecanismo de colunas cortava.
- Um lado da matéria-prima que seja alguns incrementos de ponto flutuante mais longo que um número inteiro de células não recebe coluna, camada ou célula de veredito adicional.
- Um fundo de corte situado sobre o reticulado de amostragem gera, por marching tetrahedra, uma malha que forma um sólido fechado válido, mesmo quando as suas amostras apresentam valores minúsculos de ambos os sinais.
- A verificação de malha fechada recusa uma aresta compartilhada por quatro ou mais facetas, e não apenas uma contagem ímpar. Nesse caso, a malha passa a ser gerada por marching tetrahedra.
- A exportação da matéria-prima grava a malha da matéria-prima usinada como um sólido fechado, mesmo quando os seus cantos estão mais próximos entre si que a precisão de ponto flutuante do arquivo STL. Antes de gravar, ela une e verifica os cantos que se fundem no arquivo.
- Um avanço rápido vertical de fresagem que atravesse a peça acabada é bloqueado. Caches de acabamento antigos precisam ser gerados novamente.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
