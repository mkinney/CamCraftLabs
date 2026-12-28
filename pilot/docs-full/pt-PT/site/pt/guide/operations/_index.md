+++
title = "Operações"
description = "Os tipos de operação, os respetivos separadores de definições e a geração de trajetórias do utensílio."
sort_by = "weight"
weight = 3
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Uma operação é um passo de maquinagem: uma ferramenta, uma área a cortar e a forma de fazer o corte. O friso mostra os grupos de operações que a máquina montada pode executar; por isso, um documento de fresadora não tem operações de torneamento e um documento de torno não tem fresagem 3D. Um torno-fresa (um torno com ferramentas motorizadas) mostra ambos.

## Tipos de operação

| Grupo | Operações |
|---|---|
| Fresagem 2D | Faceamento, Contorno, Bolsão, Ranhura, Ranhura trocoidal, Contradesmolde de ranhura, Traçado, Adaptativo, Offset, Gravação, Entalhe em V, Chanfro, Circular, Rosca |
| Fresagem 3D | Bolsão 3D, Acabamento 3D, Rebarbação |
| Furação | Furação com broca, Mandrilagem, Sonda |
| Eixos múltiplos | Contorno em 5 eixos, Paralelo em 5 eixos, Swarf, Swarf avançado, Contorno rotativo, Paralelo rotativo, Offset rotativo, Fluxo rotativo, Guiado rotativo, Desbaste em eixos múltiplos, Fluxo em 5 eixos, Contorno em eixos múltiplos, Rebarbação em eixos múltiplos |
| Torneamento | Faceamento, Desbaste de perfil, Acabamento de perfil, Desbaste de canal, Acabamento de canal, Separação da peça, Roscagem, Chanfro, Cone, Multipasse, Forma, Mandrilagem |
| Plasma | Perfil a plasma, Marcação de centro |
| Máquina de eletroerosão a fio | Contorno a fio |
| Eletroerosão por penetração | Queima por penetração, Queima lateral |
| Jato de água | Perfil a jato de água |
| Laser | Perfil a laser |

Cada tipo de fresagem 3D tem a sua própria secção, com as respetivas definições, valores predefinidos e recusas comuns, em [Operações de fresagem 3D](@/guide/operations/operations-3d.md).

Alguns tipos oferecem várias estratégias. Os tipos 3D abrangem desbaste adaptativo por nível, linha de água, paralelo, crista constante, radial, espiral, morph, fluxo, lápis e acabamento de zonas íngremes e planas. A operação de furação com broca abrange ciclos de furação de centro, furação, furação com avanço intermitente (peck), furação profunda, roscagem com macho e mandrilagem, e **Detect holes** localiza por si os furos no modelo. As operações de fresagem também podem ser indexadas (3+2) num plano inclinado numa máquina que permita a inclinação.

Cada tipo de fresagem 2D e de furo tem a sua própria secção, com as respetivas definições, valores predefinidos e recusas comuns, em [Operações de fresagem 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Os separadores de definições

A página de uma operação agrupa as suas definições em separadores. Um tipo mostra apenas os separadores para os quais tem definições. O Contorno 2D é a exceção: a sua página é uma única coluna de grupos recolhíveis com uma barra de estado no topo (consulte [Contorno 2D](@/guide/operations/operations-2d.md#2d-contour)).

Os separadores são:

- **Geometry:** a ferramenta e o que cortar. Selecione faces, arestas ou laços na janela de visualização e, em seguida, defina a contenção, o offset, a extensão e os limites adicionais ou abertos quando o tipo tiver uma área. Com **Source** definido como Selection, o botão **Align WCS (3-2-1)** só aparece nos tipos que aceitam seleções de elementos de referência (uma face plana, uma cadeia de arestas retas e um vértice ou furo). Fluxo rotativo, Guiado rotativo, Contorno em eixos múltiplos, Contorno a fio, Queima por penetração e Queima lateral por penetração não aceitam essas seleções, pelo que não mostram o botão.
- **Heights:** as alturas de distância de segurança, de retirada, superior e inferior, e a partir de onde cada uma é medida.
- **Passes:** largura de corte, profundidade de corte, sobremetal e as definições de estratégia próprias do tipo.
- **Lead in / Lead out:** como a ferramenta entra, se move entre os níveis e faz a saída do contorno ao abandonar o corte, e as ligações entre os cortes.
- **Feeds:** velocidade de rotação do fuso e velocidades de avanço.
- **Machine:** apenas nos poucos tipos que acionam uma função da máquina específica deles.

As alterações numa página ficam pendentes até clicar em **Apply** ou em {{ <icon name="act-generate" /> }} **Generate**. **Close** e a mudança para outra página também as aplicam; **Discard edits**, no menu de mais opções da página, descarta-as. As alterações aplicadas podem ser anuladas com Ctrl+Z (Cmd+Z no macOS).

Cada tipo de torneamento tem a sua própria secção, com as respetivas definições, valores predefinidos e recusas comuns, em [Operações de torneamento](@/guide/operations/operations-turning.md).

## O que um clique seleciona

Os botões **Pick** usam um leve tom de seleção quando estão inativos. Um botão ativado usa a cor de seleção plena e um contorno. Isto indica o alvo de seleção ativo. Passe o ponteiro do rato sobre uma face, aresta ou canto selecionado na janela de visualização para realçar a linha correspondente no separador Geometry.

Todas as páginas que recebem uma seleção feita na janela de visualização (geometria da operação, limites, alinhamento da preparação, relações de posicionamento do dispositivo de fixação da peça, origem de trabalho) seguem a mesma regra:

- **Uma face é a face inteira.** Clicar em qualquer ponto de uma face plana, ou de uma parede curva suave, seleciona-a por inteiro, e nunca um dos triângulos com que o modelo é desenhado.
- **Um clique seleciona uma face; um duplo clique seleciona as faces tangentes.** Um clique simples seleciona a única face sob o cursor. Um duplo clique acrescenta as faces que lhe dão continuidade sem vinco (um arredondamento e as paredes que este une), no mesmo passo de anulação do primeiro clique. A sugestão do modo Face indica isso: "Click: one face · Double-click: tangent faces". Uma seleção por caixa toma um item por cada face plana ou curva. **Do not touch** segue a mesma regra: um clique protege uma face e um duplo clique protege a faixa tangente.
- **Uma aresta é uma aresta real do modelo:** onde duas faces se encontram num vinco, ou o bordo aberto de um corpo de superfície (sem espessura). As linhas entre os triângulos no interior de uma face, ou em volta de uma parede suave, nunca podem ser selecionadas.
- **Um ponto é um canto** onde se encontram arestas do modelo, ou a extremidade de uma aresta aberta. Um vértice no interior de uma face ou ao longo de uma aresta redonda não é um ponto.
- **Apenas o que se consegue ver.** Um clique seleciona a superfície que está à frente, e uma aresta ou um canto apenas quando está visível nesse local. Nada atrás da peça é selecionado através dela; rode a vista para o alcançar.
- **Apenas o que a página pede.** Perto de um elemento, um canto tem prioridade sobre uma aresta e uma aresta sobre uma face, mas apenas entre os tipos que a página aceita: um plano é selecionado através de uma face, pelo que nunca se ajusta a uma aresta.

O modo de aresta seleciona a face entre as arestas quando não há nenhuma aresta sob o cursor; Alt+clique (Option+clique no macOS) seleciona um único segmento de aresta em vez da cadeia inteira. A mesma regra aplica-se às seleções que um agente de IA faz através de MCP por id de elemento: um id que um clique não poderia ter selecionado é recusado, e a mensagem indica esse id.

## Ordem

As operações são pós-processadas pela ordem em que o navegador as apresenta. A ordem a escolher, e o motivo, são explicados em [Ordem das operações](@/guide/check-and-post/order-of-operations.md).

## Receitas de corte

Uma receita de corte guarda as definições de uma operação que cortou bem, para que possam ser usadas novamente noutra geometria. Contém o tipo da operação, a sua ferramenta, todos os parâmetros (profundidades, profundidade de corte, avanços, pontes de fixação, entradas e saídas, rampas) e o material da peça em vigor. As receitas são mantidas na biblioteca de receitas do próprio utilizador, não no documento.

- **Guardar:** clique com o botão direito numa operação no navegador e escolha **Save as Cut Recipe** (guardar como receita de corte). Escreva um **Recipe name** e clique em **Save**. Se o nome já existir na biblioteca, é pedida confirmação antes de substituir essa receita.
- **Aplicar:** clique com o botão direito na linha **Operations** e escolha **Apply Cut Recipe…** (aplicar receita de corte). Escolha uma receita e depois clique em **Apply to Current Pick** para adicionar a operação no modelo ou na geometria que selecionou antes de abrir a lista, ou em **Apply to Stock**. A nova operação é um único passo de anulação e só é gerada quando a gerar.

Uma receita é recusada, e a mensagem indica o nome dela, quando a sua ferramenta já não está no documento ou quando o seu material não é o material em vigor; aplicam-se também todas as verificações de uma nova operação. Através de MCP, `save_cut_recipe`, `list_cut_recipes` e `apply_cut_recipe` fazem o mesmo. Na janela aberta, `save_cut_recipe`, `rename_cut_recipe` ou `delete_cut_recipe` de um agente aguarda até que permita a escrita do ficheiro.

Esta receita não é o mesmo que os dados de corte de uma ferramenta de jato de água ou laser (por material e espessura) na página [Máquinas](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Geração

{{ <icon name="act-generate" /> }} **Generate** calcula a trajetória do utensílio e verifica-a. Uma operação pode estar num de três estados (indicados pelo respetivo ícone no navegador):

- {{ <icon name="badge-never" /> }} **Never generated:** a trajetória do utensílio nunca foi gerada.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** algo de que depende (o modelo, a matéria-prima, a ferramenta, a deslocação do zero peça ou as suas próprias definições) mudou desde que foi gerada. Gere-a novamente.
- {{ <icon name="badge-ok" /> }} **Up to date:** a trajetória do utensílio em cache corresponde às suas entradas.

Na aplicação para computador, a trajetória do utensílio é gerada em segundo plano. Enquanto isso decorre, um cartão no centro superior da viewport mostra **Geração** com o nome da operação, "(2 of 5)" quando há mais operações a aguardar a sua vez, os segundos decorridos, uma barra de progresso e um botão **Cancel generation**. O cartão desaparece quando a trajetória do utensílio fica pronta, quando a geração é recusada (o motivo permanece no cartão **Issues**) ou quando cancela. O cancelamento mantém a trajetória do utensílio antiga e retira da fila de geração as operações que estão a aguardar.

Entretanto, a janela continua utilizável: pode rodar a vista, selecionar e editar. Se editar, anular ou eliminar a operação enquanto está a ser gerada, o resultado é descartado e uma mensagem pede que a gere novamente, para que um resultado antigo nunca substitua definições mais recentes. **Regenerate all stale** usa o mesmo processo em segundo plano e o mesmo cartão de progresso. O lote é aplicado como um único passo que pode ser anulado. **Cancel generation** interrompe o lote sem substituir as trajetórias do utensílio antigas. Um Generate individual que inicie entretanto aguarda até o lote terminar.

Quando o CamCraft não consegue calcular uma trajetória segura para alguma parte de uma operação {{ <icon name="badge-warning" /> }}, não fornece uma trajetória parcial nem presumida: a geração para com uma mensagem que indica a definição ou a geometria com problema. Os movimentos que as verificações assinalam como inseguros são marcados na viewport, e pode clicar numa mensagem que indique um local para o enquadrar.

### Estado de falha, progresso e cancelamento

Uma geração recusada produz um quarto estado, **Failed**: a operação armazena o motivo e o local, mostra o motivo onde mostra o estado da operação e nunca é pós-processada. Consulte [Como ler uma recusa](@/guide/reference/refusals.md) para saber o que remove esse estado.

Enquanto uma tarefa está em execução, a página da operação e o cartão de progresso mostram o quanto já avançou. Uma operação 3D mostra uma percentagem, ou "step 7" quando apenas são contados os passos. Uma operação 2D não mostra percentagem: o cartão no topo da vista mostra a operação, os segundos decorridos e uma barra vazia, e a linha de estado da página da operação indica apenas "Generating". A barra preenche-se, e é apresentada uma percentagem, apenas quando o gerador conhece o total. A percentagem nunca recua, e só indica 100 % quando a trajetória do utensílio fica pronta.

**Cancel generation** na sobreposição para o processo de geração na verificação seguinte deste. Uma tarefa cancelada não grava nenhuma trajetória do utensílio nem nenhuma entrada no histórico; assim, uma operação que nunca foi gerada continua por gerar, e uma trajetória do utensílio antiga mantém a sua própria indicação, atual ou desatualizada. O cancelamento também remove as tarefas que aguardam na fila e uma ronda de Regenerate All. Um gerador 2D só é interrompido nas suas duas verificações: um cancelamento após a segunda descarta o resultado, mas o cálculo pode terminar em segundo plano. Os problemas em aberto de uma operação, incluindo uma com falha, também são mostrados em [O cartão Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Verificação

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} quando ocultas) mostra de uma só vez todas as trajetórias do utensílio em cache.
- {{ <icon name="act-simulate" /> }} **Simulate** executa o programa sobre a matéria-prima. O cartão de reprodução na parte inferior da vista tem os botões de recuar, reproduzir ou colocar em pausa e avançar, uma linha de tempo com um segmento identificado pelo nome para cada operação, o tempo, a velocidade e **Stop**, que sai da simulação. Clique ou arraste na linha de tempo para mover o cursor de reprodução; clique no nome de uma operação para ir para o início dela. Mantenha o rato sobre o troço de uma operação na linha de tempo para ler o nome, o tempo, o início e o fim dela. A soma dos tempos de todas as operações dá o tempo total. A linha de tempo não conta mudanças de ferramenta, pausas nem mudanças de preparação. Estes são tempos de simulação: usam as velocidades da máquina, e o avanço rápido até uma operação é contado nessa operação. Diferem das estimativas da lista de ferramentas, da página da operação, da folha de preparação e do MCP, que contam a trajetória própria de cada operação com um avanço rápido de 100 mm/s e acrescentam 20 s por cada mudança de ferramenta. Numa janela demasiado baixa para o cartão, Pause e Stop permanecem numa pequena faixa no canto inferior direito da vista. **Next op** (Page Down) e **Previous op** (Page Up) colocam a reprodução em pausa no início de uma operação, com a matéria-prima que as operações anteriores deixam. O mostrador indica a operação e a ferramenta que está em corte, com o respetivo número T. Uma marca fina na linha de tempo assinala cada mudança de ferramenta, e a dica de cada segmento indica o número T da respetiva operação. Quando a janela é demasiado baixa para os controlos de reprodução, uma pequena faixa no canto inferior direito da vista mantém **Pause** (ou **Play**) e **Stop**, para que seja sempre possível parar a reprodução.
- {{ <icon name="tree-stock" /> }} **Deviate** compara a matéria-prima maquinada com o modelo e colore os pontos onde sobrou material ou onde o programa fez um corte para dentro da peça. **Frame rest** e **Frame gouge** levam a vista ao pior ponto de cada caso.

Os tipos de eixos múltiplos, Sonda, Perfil de plasma, Perfil de jato de água, Perfil a laser e os tipos de EDM (Contorno a fio, Penetração, Penetração lateral) têm cada um a sua própria referência, com definições, predefinições e recusas comuns: [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md), [Apalpação](@/guide/operations/operations-probing.md), [Corte a plasma](@/guide/operations/operations-plasma.md), [Corte por jato de água](@/guide/operations/operations-waterjet.md), [Corte a laser](@/guide/operations/operations-laser.md) e [EDM a fio e por penetração](@/guide/operations/operations-edm.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
