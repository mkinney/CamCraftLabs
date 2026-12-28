+++
title = "Teclado e rato"
description = "Todos os atalhos de teclado e gestos do ponteiro, para Windows, Linux e macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página apresenta as teclas e os gestos do ponteiro que o CamCraft associa atualmente. Cada linha foi verificada com o código. Os atalhos usam a tecla de comando da plataforma: Ctrl no Windows e no Linux, Cmd no macOS. Quando uma linha diz **Control**, trata-se da tecla Control física em todas as plataformas, não da tecla Cmd. O que não está em nenhuma tabela encontra-se em [Ainda sem atalho](#not-bound-yet).

## Ficheiro e edição

| Ação | Windows/Linux | macOS |
|---|---|---|
| Novo documento | Ctrl+N | Cmd+N |
| Abrir um modelo | Ctrl+I | Cmd+I |
| Abrir um projeto | Ctrl+O | Cmd+O |
| Guardar | Ctrl+S | Cmd+S |
| Guardar como | Ctrl+Shift+S | Cmd+Shift+S |
| Pós-processe o programa | Ctrl+P | Cmd+P |
| Sair | Ctrl+Q | Cmd+Q (o item Quit do menu da aplicação faz o mesmo) |
| Anular | Ctrl+Z | Cmd+Z |
| Refazer | Ctrl+Y ou Ctrl+Shift+Y | Cmd+Y ou Cmd+Shift+Y |
| Copiar a operação selecionada | Ctrl+C | Cmd+C |
| Colar a operação copiada | Ctrl+V | Cmd+V |
| Eliminar o item selecionado | Delete | Fn+Delete (a tecla de eliminação para a frente; não verificado em hardware) |
| Confirmar um valor introduzido (campos de parâmetros e de limite de facetas STEP) | Enter | Enter (Return) |

Novo, abrir, guardar, pós-processar, sair, copiar, colar e eliminar não fazem nada enquanto um campo de texto tem o foco do teclado, pelo que uma letra escrita nunca abre uma caixa de diálogo. Anular e refazer funcionam em qualquer lado.

As teclas que alteram o documento por trás de uma janela (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P e I) também não fazem nada enquanto está aberta uma janela de biblioteca, de editor, de definições ou de pedido de informação, como a biblioteca de ferramentas, e a linha de estado indica que janela retém a tecla; as teclas File (New, Open, Save, Post, Quit) continuam a funcionar.

## Janelas e avisos

Escape fecha a janela superior de uma pilha: **Tips**, **Keyboard shortcuts**, **Panel setups**, a entrada **Set API key** e janelas semelhantes. Cada pressão fecha uma janela, nunca a que está por baixo dela, e Escape aguarda enquanto houver um aviso aberto. Fechar a entrada **Set API key** não guarda nada.

Enter nunca responde a um aviso que pede uma decisão. Em **Unsaved changes**, clique em **Save**, **Don't Save** ou **Cancel**; no aviso de substituição, clique em **Save As**, **Overwrite** ou **Cancel**. Escape e o botão de fechar equivalem a **Cancel**.

## Operações

| Ação | Windows/Linux | macOS |
|---|---|---|
| Gerar a operação selecionada | Ctrl+G | Cmd+G |
| Simular | Ctrl+M | Cmd+M |
| Pesquisar comandos (fora de um campo de texto) | S | S |

## Vista

| Ação | Windows/Linux | macOS |
|---|---|---|
| Enquadrar toda a cena | F | F |
| Alternar entre perspetiva e ortográfica | P | P |
| Rodar a vista 15 graus | Teclas de seta: esquerda, direita, para cima ou para baixo | Igual |
| Rodar a vista 90 graus | Shift com uma tecla de seta | Igual |
| Ampliar ou reduzir por um fator de 1.25, em torno do centro da vista | PageUp ou PageDown | Igual |
| Medir elementos: ativar ou fechar (fora de um campo de texto) | I | I |
| Aumentar a escala da interface | Ctrl+Plus ou Ctrl+Equals | Cmd+Plus ou Cmd+Equals |
| Diminuir a escala da interface | Ctrl+Minus | Cmd+Minus |
| Repor a escala da interface | Ctrl+0 | Cmd+0 |

## Rato na área de visualização

| Ação | Windows/Linux | macOS |
|---|---|---|
| Orbitar | Arrastar com o botão esquerdo (após um deslocamento de 4 px) ou arrastar com o botão do meio | Igual. Arrastar com o botão do meio exige um botão do meio |
| Deslocar (pan) | Arrastar com o botão direito | Igual |
| Zoom | Roda do rato por linha ou por página, em direção ao cursor (consulte abaixo as definições da roda) | Igual |
| Selecionar (um modelo, ou uma face, aresta ou vértice nesses modos) | Clicar com o botão esquerdo sem arrastar | Clicar com o botão esquerdo sem arrastar |
| Ir para uma vista padrão através da bússola de vista | Clicar com o botão esquerdo na ponta de um eixo (clique novamente para o lado oposto) | Igual |
| Enquadrar tudo através da bússola de vista | Clicar com o botão esquerdo em **Home** | Igual |
| Orbitar através da bússola de vista | Arrastar sobre a bússola | Igual |

As definições da roda estão em **Settings > Navigation**, abaixo do mapeamento do rato:

- **Reverse zoom direction**: desativada por predefinição. Inverte o zoom com a roda, por gesto de pinça e por arrastamento. **SolidWorks** ativa-a quando escolhe esse mapeamento.
- **Zoom to the cursor**: ativada por predefinição. Quando desativada, o zoom é feito em torno do centro da vista.
- **Mouse wheel zoom speed**: 1.00x por predefinição, de 0.25x a 4.00x. Define a escala de cada passo da roda.
- **Smooth wheel zoom**: ativada por predefinição. Quando desativada, cada passo da roda é aplicado num único fotograma.

As teclas de seta e as teclas PageUp e PageDown só atuam quando o ponteiro está sobre a vista, nenhum campo ou comando tem o foco do teclado e nenhum menu ou janela pop-up está aberto. Uma simulação em reprodução fica com as teclas de seta. Uma simulação aberta fica com PageUp e PageDown.

As linhas Orbitar e Deslocar (pan) descrevem o mapeamento do rato do próprio CamCraft, que é o predefinido. Para mudar o que os botões do meio e direito fazem, abra **Settings > Navigation** e escolha um **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ou HFSS. A lista é a mesma do SolidCraft, pelo que os dois programas podem usar um mesmo mapeamento. A linha abaixo da lista indica o que o rato faz, e a linha de sugestão na vista acompanha o mapeamento. Arrastar com o botão esquerdo orbita em todos os mapeamentos, a menos que o mapeamento atribua a esse arrastamento outra ação com Shift ou Alt premido. A escolha é guardada para si, não no projeto.

Os botões Orbit, Pan e Zoom fixam uma ferramenta para um **rato físico**. A ferramenta assume o arrastamento do rato com qualquer botão do rato. O toque direto e os gestos de um painel tátil de precisão não usam esta ferramenta de rato fixada.

Um clique simples num espaço vazio no modo de modelo limpa a seleção. Um clique com o botão direito na área de visualização não abre um menu; inicia o arrastamento com o botão direito do mapeamento do rato (um pan, por predefinição), pelo que um clique direito sem movimento não faz nada.

## Ecrã tátil e painel tátil

Num ecrã tátil, um toque seleciona e um arrastamento com um dedo orbita, como faz o botão esquerdo. Dois dedos deslocam a vista (pan), e um gesto de pinça aplica zoom em torno do centro do gesto. Um gesto de toque mantém o controlo da vista até o último dedo ser levantado, pelo que levantar um dedo nunca inicia por engano uma órbita ou uma seleção.

Num painel tátil de precisão do Windows, um movimento com dois dedos desloca a vista (pan), e um gesto de pinça aplica zoom em direção ao ponteiro. A roda do rato continua a aplicar zoom, como antes.

Enquanto um gesto está em curso, a linha de sugestão na vista mostra os comandos de toque ou de painel tátil em vez dos comandos do rato ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Estes movimentos alteram apenas a vista: não são passos que se possam anular.

Uma ferramenta de rato mantida ativa não altera estas ações de toque e de touchpad. Uma roda do rato que chega como deslocamento por linha ou por página mantém a ação de Zoom do rato. O toque direto tem o controlo exclusivo da entrada enquanto há dedos no ecrã, pelo que um deslocamento sintetizado não pode acrescentar um segundo movimento de vista nem um segundo zoom.

## Mover e rodar na barra da viewport

Com as pegas de Move ou Rotate ativas, mantenha **Shift** premido enquanto arrasta uma pega para ajustar ao passo **Snap** da barra. O passo inicial de movimento é 1 mm; o passo inicial de rotação é de 90 graus. Altere o Snap conforme o trabalho. As distâncias de movimento seguem as unidades apresentadas no documento; os ângulos usam graus.

Para um valor digitado, escolha X, Y ou Z na barra da viewport, introduza uma distância ou um ângulo com sinal e prima **Enter** ou escolha **Set**. Com os dois conjuntos de pegas visíveis, escolha primeiro **Move value** ou **Rotate value**. O valor é um movimento ou uma rotação relativa, não uma coordenada absoluta. Uma entrada válida usa o mesmo comando, que pode ser anulado, que o arrastamento de uma pega. Uma entrada inválida ou não finita é recusada sem mover a peça.

## Modificadores de seleção

As seleções na viewport são acrescentadas à geometria da operação aberta nos modos Face, Edge e Vertex. Um clique simples substitui as seleções.

| Ação | Windows/Linux | macOS |
|---|---|---|
| Substituir as seleções por esta | Clique | Clique |
| Acrescentar uma face, um vértice ou uma aresta às seleções | Ctrl+clique ou Shift+clique | Cmd+clique ou Shift+clique |
| Acrescentar uma aresta, ou removê-la se já estiver selecionada (modo Edge) | Ctrl+clique ou Shift+clique | Cmd+clique ou Shift+clique |
| Selecionar todo o contorno de face em que a aresta se encontra (modo Edge) | Duplo clique na aresta | Duplo clique na aresta |
| Selecionar um único segmento da malha em vez da cadeia inteira (modo Edge, limites) | Alt+clique | Option+clique |
| Remover uma aresta das seleções | Ctrl+clique ou Shift+clique na aresta selecionada | Cmd+clique ou Shift+clique na aresta selecionada |

Estes são os gestos de seleção do SolidCraft.

Num limite, Ctrl ou Shift (Cmd ou Shift no macOS) alterna uma seleção, um duplo clique numa aresta fecha as seleções à volta do contorno de face dessa aresta, e Alt seleciona um único segmento, com as mesmas teclas descritas acima. Um duplo clique numa face seleciona as faces tangentes. Clicar com Ctrl, Cmd ou Shift numa face ou num vértice já selecionado retira-o da seleção, tal como no caso de uma aresta.

No macOS, o modificador de seleção é Cmd (a tecla de comando da plataforma), pelo que Control fica livre para a sua função de clique secundário.

## Selecionar faces ou arestas com uma caixa

Abra uma operação e escolha o modo de seleção Face ou Edge. Mantenha Ctrl ou Shift (Cmd ou Shift no macOS) premido e arraste com o botão esquerdo para acrescentar elementos à geometria da operação. Num mapeamento do rato partilhado com o SolidCraft (todos, exceto o do próprio CamCraft e o OpenSCAD), um arrastamento simples com o botão esquerdo num espaço vazio também desenha a caixa, e o botão esquerdo não move nenhuma câmara, tal como no SolidCraft. No mapeamento do próprio CamCraft, um arrastamento simples com o botão esquerdo orbita. Este gesto não está disponível enquanto outro seletor de geometria está ativo: enquanto a seleção de um ponto Start/Exit ou qualquer outro seletor está a recolher seleções, um arrastamento não desenha uma caixa e nunca substitui a geometria de maquinagem da operação.

Arraste para a direita para selecionar os elementos totalmente dentro da caixa. Arraste para a esquerda para selecionar os elementos dentro dela ou que lhe tocam. Os elementos ocultos ficam excluídos, a menos que **Pick through** esteja ativado. A seleção acrescenta um passo de anulação.

## Menus do botão direito

| Ação | Windows/Linux | macOS |
|---|---|---|
| Operação no navegador: o respetivo menu (ações e a lista de mudança de tipo) | Clique com o botão direito na linha | Control+clique ou clique com dois dedos |
| Modelo no navegador: usar ou deixar de usar como dispositivo de fixação da peça | Clique com o botão direito na linha | Igual |
| Linha Operations de uma preparação: Paste | Clique com o botão direito na linha | Igual |
| Um botão de operação do friso: afixar ou desafixar | Clique com o botão direito no botão | Igual |
| Uma linha de mensagem de erro numa página ou caixa de diálogo: Copy message | Clique com o botão direito na linha | Igual |

## Leitores de ecrã e ordem dos campos

Cada campo de entrada nas páginas de operação tem um nome acessível para leitores de ecrã: o rótulo da respetiva linha. Os campos de uma página de operação seguem a ordem dos campos do Tab e do Enter. Isto inclui o número de pontes de fixação e o ângulo de conicidade do fio, os vetores e as voltas de orbitação da eletroerosão por penetração, a condição de EDM, o número de passes da rebarbação e a carga ideal.

Num painel Properties estreito, por exemplo a 1280 x 720, o botão **Set** do limite de facetas STEP e o botão **Edit** da lista de ferramentas da preparação continuam acessíveis.

<a id="not-bound-yet"></a>

## Ainda sem atalho

Os seguintes ainda não têm atalho de teclado ou de rato na aplicação:

- Ctrl com as teclas de seta para deslocar a vista (pan).
- Um atalho para Paths e Deviate, ou para os comandos do grupo Setup (preparação) (Setup, Stock, Origin, Tools).
- Selecionar tudo (Cmd+A ou Ctrl+A) fora de um campo de texto.
- No mapeamento predefinido do rato: deslocar a vista (pan) arrastando com Ctrl, Shift ou Alt, ou apenas com o botão do meio. Outros mapeamentos têm estas funções.
- Escape ou Enter no editor de máquina e no editor de forma da ferramenta. Ambos mantêm um rascunho que o utilizador digita, por isso nenhuma tecla o aplica nem o descarta: use **Apply**, **Revert to mounted** ou o botão de fechar.
- Um clique com o botão do meio sem arrastar (não faz nada).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
