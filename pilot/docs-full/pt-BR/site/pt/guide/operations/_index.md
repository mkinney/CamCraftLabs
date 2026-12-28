+++
title = "Operações"
description = "Os tipos de operação, suas abas de configurações e a geração de trajetórias da ferramenta."
sort_by = "weight"
weight = 3
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Uma operação é uma etapa de usinagem: uma ferramenta, uma área a cortar e a forma de fazer o corte. A faixa de opções mostra os grupos de operações que a máquina montada pode executar; por isso, um documento de fresadora não tem operações de torneamento e um documento de torno não tem fresagem 3D. Um torno-fresa (um torno com ferramentas acionadas) mostra ambos.

## Tipos de operação

| Grupo | Operações |
|---|---|
| Fresagem 2D | Faceamento, Contorno, Bolsão, Ranhura, Ranhura trocoidal, Contradesmolde de ranhura, Traçado, Adaptativo, Offset, Gravação, Entalhe em V, Chanfro, Circular, Rosca |
| Fresagem 3D | Bolsão 3D, Acabamento 3D, Rebarbação |
| Furação | Furação, Mandrilamento, Sonda |
| Eixos múltiplos | Contorno 5 eixos, Paralelo 5 eixos, Swarf, Swarf avançado, Contorno rotativo, Paralelo rotativo, Offset rotativo, Fluxo rotativo, Guiado rotativo, Desbaste em eixos múltiplos, Fluxo 5 eixos, Contorno em eixos múltiplos, Rebarbação em eixos múltiplos |
| Torneamento | Faceamento, Desbaste de perfil, Acabamento de perfil, Desbaste de canal, Acabamento de canal, Separação da peça, Rosqueamento, Chanfro, Cone, Multipasses, Forma, Mandrilamento |
| Plasma | Perfil a plasma, Marcação de centro |
| Máquina de eletroerosão a fio | Contorno a fio |
| Eletroerosão por penetração | Queima por penetração, Queima lateral |
| Jato d'água | Perfil a jato d'água |
| Laser | Perfil a laser |

Cada tipo de fresagem 3D tem sua própria seção, com suas configurações, valores padrão e recusas comuns, em [Operações de fresagem 3D](@/guide/operations/operations-3d.md).

Alguns tipos oferecem várias estratégias. Os tipos 3D abrangem desbaste adaptativo por nível, linha d'água, paralelo, crista constante, radial, espiral, morph, fluxo, lápis e acabamento de áreas íngremes e planas. A operação de furação abrange ciclos de pontoteamento, furação, furação intermitente (pica-pau), furação profunda, rosqueamento com macho e mandrilamento, e **Detect holes** localiza para você os furos no modelo. As operações de fresagem também podem ser indexadas (3+2) em um plano inclinado em uma máquina que permita a inclinação.

Cada tipo de fresagem 2D e de furo tem sua própria seção, com suas configurações, valores padrão e recusas comuns, em [Operações de fresagem 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## As abas de configurações

A página de uma operação agrupa suas configurações em abas. Um tipo mostra apenas as abas para as quais tem configurações. O Contorno 2D é a exceção: sua página é uma única coluna de grupos recolhíveis com uma faixa de status no topo (consulte [Contorno 2D](@/guide/operations/operations-2d.md#2d-contour)).

As abas são:

- **Geometry:** a ferramenta e o que cortar. Selecione faces, arestas ou laços na janela de visualização e depois defina a contenção, o offset, a extensão e os limites extras ou abertos quando o tipo tiver uma área. Com **Source** definido como Selection, o botão **Align WCS (3-2-1)** aparece apenas nos tipos que aceitam seleções de ponto zero (uma face plana, uma cadeia de arestas retas e um vértice ou furo). Fluxo rotativo, Guiado rotativo, Contorno em eixos múltiplos, Contorno a fio, Queima por penetração e Queima lateral por penetração não aceitam essas seleções e, por isso, não mostram o botão.
- **Heights:** as alturas de distância de segurança, de retirada, superior e inferior, e a partir de onde cada uma é medida.
- **Passes:** largura de corte, profundidade de corte, sobremetal e as configurações de estratégia próprias do tipo.
- **Lead in / Lead out:** como a ferramenta entra, se move entre os níveis e faz a saída do contorno ao deixar o corte, e as ligações entre os cortes.
- **Feeds:** velocidade de rotação do fuso e taxas de avanço.
- **Machine:** apenas nos poucos tipos que têm uma função da máquina específica deles para acionar.

As alterações em uma página ficam pendentes até você clicar em **Apply** ou em {{ <icon name="act-generate" /> }} **Generate**. **Close** e a mudança para outra página também as aplicam; **Discard edits**, no menu de mais opções da página, as descarta. As alterações aplicadas podem ser desfeitas com Ctrl+Z (Cmd+Z no macOS).

Cada tipo de torneamento tem sua própria seção, com suas configurações, valores padrão e recusas comuns, em [Operações de torneamento](@/guide/operations/operations-turning.md).

## O que um clique seleciona

Os botões **Pick** usam um leve tom de seleção quando inativos. Um botão ativado usa a cor de seleção plena e um contorno. Isso indica o alvo de seleção ativo. Passe o mouse sobre uma face, aresta ou canto selecionado na janela de visualização para destacar a linha correspondente na aba Geometry.

Toda página que recebe uma seleção feita na janela de visualização (geometria da operação, limites, alinhamento da preparação, posicionamentos do dispositivo de fixação da peça, origem de trabalho) segue a mesma regra:

- **Uma face é a face inteira.** Clicar em qualquer ponto de uma face plana, ou de uma parede curva suave, seleciona-a por inteiro, nunca um dos triângulos com que o modelo é desenhado.
- **Um clique pega uma face; um duplo clique pega as faces tangentes.** Um clique simples seleciona a única face sob o cursor. Um duplo clique acrescenta as faces que dão continuidade a ela sem vinco (um arredondamento e as paredes que ele concorda), na mesma etapa de desfazer do primeiro clique. A dica do modo Face informa isso: "Click: one face · Double-click: tangent faces". Uma seleção por caixa pega um item para cada face plana ou curva. **Do not touch** segue a mesma regra: um clique protege uma face, e um duplo clique protege a faixa tangente.
- **Uma aresta é uma aresta real do modelo:** onde duas faces se encontram em um vinco, ou a borda aberta de um corpo de superfície (sem espessura). As linhas entre os triângulos dentro de uma face, ou ao redor de uma parede suave, nunca podem ser selecionadas.
- **Um ponto é um canto** onde arestas do modelo se encontram, ou a extremidade de uma aresta aberta. Um vértice dentro de uma face ou ao longo de uma aresta redonda não é um ponto.
- **Somente o que você pode ver.** Um clique pega a superfície que está à frente, e uma aresta ou um canto somente quando está visível ali. Nada atrás da peça é selecionado através dela; gire a vista para alcançá-lo.
- **Somente o que a página pede.** Perto de um recurso, um canto tem prioridade sobre uma aresta, e uma aresta sobre uma face, mas somente entre os tipos que a página aceita: um plano é selecionado por meio de uma face, portanto nunca se ajusta a uma aresta.

O modo de aresta seleciona a face entre as arestas quando não há nenhuma aresta sob o cursor; Alt+clique (Option+clique no macOS) seleciona um único segmento de aresta em vez da cadeia inteira. A mesma regra vale para as seleções que um agente de IA faz via MCP por id de recurso: um id que um clique não poderia ter selecionado é recusado, e a mensagem cita esse id.

## Ordem

As operações são pós-processadas na ordem em que o navegador as lista. Qual ordem escolher, e por quê, está explicado em [Ordem das operações](@/guide/check-and-post/order-of-operations.md).

## Receitas de corte

Uma receita de corte guarda as configurações de uma operação que cortou bem, para que você possa usá-las novamente em outra geometria. Ela contém o tipo da operação, sua ferramenta, todos os parâmetros (profundidades, profundidade de corte, avanços, pontes de fixação, entradas e saídas, rampas) e o material da peça em vigor. As receitas são mantidas em sua própria biblioteca de receitas, não no documento.

- **Salvar:** clique com o botão direito em uma operação no navegador e escolha **Save as Cut Recipe** (salvar como receita de corte). Digite um **Recipe name** e clique em **Save**. Se o nome já existir na biblioteca, é pedida uma confirmação antes de substituir essa receita.
- **Aplicar:** clique com o botão direito na linha **Operations** e escolha **Apply Cut Recipe…** (aplicar receita de corte). Escolha uma receita e depois clique em **Apply to Current Pick** para adicionar a operação no modelo ou na geometria que você selecionou antes de abrir a lista, ou em **Apply to Stock**. A nova operação é uma única etapa de desfazer e só é gerada quando você a gera.

Uma receita é recusada, com o nome dela citado na mensagem, quando sua ferramenta não está mais no documento ou quando seu material não é o material em vigor; todas as verificações de uma nova operação também se aplicam. Via MCP, `save_cut_recipe`, `list_cut_recipes` e `apply_cut_recipe` fazem o mesmo. Na janela aberta, `save_cut_recipe`, `rename_cut_recipe` ou `delete_cut_recipe` de um agente aguarda até que você permita a gravação do arquivo.

Esta receita não é a mesma coisa que os dados de corte de uma ferramenta de jato d'água ou laser (por material e espessura) na página [Máquinas](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Geração

{{ <icon name="act-generate" /> }} **Generate** calcula a trajetória da ferramenta e a verifica. Uma operação pode estar em um de três estados (indicados pelo seu ícone no navegador):

- {{ <icon name="badge-never" /> }} **Never generated:** nunca foi gerada.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** algo de que ela depende (o modelo, a matéria-prima, a ferramenta, o deslocamento de ponto zero ou suas próprias configurações) mudou desde que foi gerada. Gere-a novamente.
- {{ <icon name="badge-ok" /> }} **Up to date:** a trajetória da ferramenta em cache corresponde às suas entradas.

No aplicativo para desktop, a trajetória da ferramenta é gerada em segundo plano. Enquanto isso, um cartão no centro superior da viewport mostra **Geração** com o nome da operação, "(2 of 5)" quando há mais operações aguardando a vez, os segundos decorridos, uma barra de progresso e um botão **Cancel generation**. O cartão desaparece quando a trajetória da ferramenta fica pronta, quando a geração é recusada (o motivo permanece no cartão **Issues**) ou quando você cancela. O cancelamento mantém a trajetória da ferramenta antiga e descarta as operações que estão aguardando.

Enquanto isso, a janela continua utilizável: você pode girar a vista, selecionar e editar. Se você editar, desfazer ou excluir a operação enquanto ela está sendo gerada, o resultado é descartado e uma mensagem pede que você a gere novamente, de modo que um resultado antigo nunca sobrescreve configurações mais novas. **Regenerate all stale** usa o mesmo processo em segundo plano e o mesmo cartão de progresso. O lote é aplicado como uma única etapa que pode ser desfeita. **Cancel generation** interrompe o lote sem substituir as trajetórias de ferramenta antigas. Um Generate individual que você iniciar nesse meio-tempo aguarda até o lote terminar.

Quando o CamCraft não consegue calcular uma trajetória segura para alguma parte de uma operação {{ <icon name="badge-warning" /> }}, ele não entrega uma trajetória parcial nem presumida: a geração para com uma mensagem que indica a configuração ou a geometria com problema. Os movimentos que as verificações marcam como inseguros são destacados na viewport, e uma mensagem que indica um local pode ser clicada para enquadrá-lo.

### Estado de falha, progresso e cancelamento

Uma geração recusada produz um quarto estado, **Failed**: a operação armazena o motivo e o local, mostra o motivo onde mostra o estado da operação e nunca é pós-processada. Consulte [Como ler uma recusa](@/guide/reference/refusals.md) para saber o que remove esse estado.

Enquanto uma tarefa está em execução, a página da operação e o cartão de progresso mostram o quanto ela avançou. Uma operação 3D mostra uma porcentagem, ou "step 7" quando apenas etapas são contadas. Uma operação 2D não mostra porcentagem: o cartão no topo da vista mostra a operação, os segundos decorridos e uma barra vazia, e a linha de status da página da operação diz apenas "Generating". A barra se preenche, e uma porcentagem aparece, somente quando o gerador conhece o total. A porcentagem nunca volta atrás, e só indica 100 % quando a trajetória da ferramenta fica pronta.

**Cancel generation** na sobreposição interrompe o processo de geração na próxima verificação dele. Uma tarefa cancelada não grava nenhuma trajetória da ferramenta nem entrada no histórico; assim, uma operação que nunca foi gerada continua assim, e uma trajetória da ferramenta antiga mantém sua própria indicação, atual ou desatualizada. O cancelamento também remove as tarefas que aguardam na fila e uma rodada de Regenerate All. Um gerador 2D só é interrompido nas suas duas verificações: um cancelamento após a segunda descarta o resultado, mas o cálculo pode terminar em segundo plano. Os problemas em aberto de uma operação, inclusive de uma com falha, também aparecem em [O cartão Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Verificação

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} quando ocultas) mostra de uma vez todas as trajetórias de ferramenta em cache.
- {{ <icon name="act-simulate" /> }} **Simulate** executa o programa sobre a matéria-prima. O cartão de reprodução na parte inferior da vista tem os botões de voltar, reproduzir ou pausar e avançar, uma linha do tempo com um segmento nomeado para cada operação, o tempo, a velocidade e **Stop**, que sai da simulação. Clique ou arraste na linha do tempo para mover o cursor de reprodução; clique no nome de uma operação para ir ao início dela. Mantenha o mouse sobre o trecho de uma operação na linha do tempo para ler o nome, o tempo e o início e o fim dela. Os tempos de todas as operações somados dão o tempo total. A linha do tempo não conta trocas de ferramenta, pausas nem mudanças de preparação. Esses são tempos de simulação: eles usam as velocidades da máquina, e o avanço rápido até uma operação é contado nessa operação. Eles diferem das estimativas da lista de ferramentas, da página da operação, da folha de preparação e do MCP, que contam a trajetória própria de cada operação com um avanço rápido de 100 mm/s e acrescentam 20 s para cada troca de ferramenta. Em uma janela baixa demais para o cartão, Pause e Stop permanecem em uma pequena faixa no canto inferior direito da vista. **Next op** (Page Down) e **Previous op** (Page Up) pausam a reprodução no início de uma operação, com a matéria-prima que as operações anteriores deixam. O mostrador indica a operação e a ferramenta que está em corte, com seu número T. Uma marca fina na linha do tempo mostra cada troca de ferramenta, e a dica de cada segmento informa o número T da respectiva operação. Quando a janela é baixa demais para os controles de reprodução, uma pequena faixa no canto inferior direito da vista mantém **Pause** (ou **Play**) e **Stop**, para que você sempre possa parar a reprodução.
- {{ <icon name="tree-stock" /> }} **Deviate** compara a matéria-prima usinada com o modelo e colore os pontos onde sobrou material ou onde o programa fez um corte que invadiu a peça. **Frame rest** e **Frame gouge** levam a vista ao pior ponto de cada caso.

Os tipos de eixos múltiplos, Sonda, Perfil de plasma, Perfil de jato de água, Perfil a laser e os tipos de EDM (Contorno a fio, Penetração, Penetração lateral) têm cada um sua própria referência, com configurações, padrões e recusas comuns: [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md), [Apalpação](@/guide/operations/operations-probing.md), [Corte a plasma](@/guide/operations/operations-plasma.md), [Corte por jato de água](@/guide/operations/operations-waterjet.md), [Corte a laser](@/guide/operations/operations-laser.md) e [EDM a fio e por penetração](@/guide/operations/operations-edm.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
