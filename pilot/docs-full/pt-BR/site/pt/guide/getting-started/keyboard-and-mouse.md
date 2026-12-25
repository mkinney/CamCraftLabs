+++
title = "Teclado e mouse"
description = "Todos os atalhos de teclado e gestos do ponteiro, para Windows, Linux e macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página lista as teclas e os gestos do ponteiro que o CamCraft associa hoje. Cada linha foi conferida com o código. Os atalhos usam a tecla de comando da plataforma: Ctrl no Windows e no Linux, Cmd no macOS. Onde uma linha diz **Control**, trata-se da tecla Control física em todas as plataformas, não da tecla Cmd. O que não está em nenhuma tabela está em [Ainda sem atalho](#not-bound-yet).

## Arquivo e edição

| Ação | Windows/Linux | macOS |
|---|---|---|
| Novo documento | Ctrl+N | Cmd+N |
| Abrir um modelo | Ctrl+I | Cmd+I |
| Abrir um projeto | Ctrl+O | Cmd+O |
| Salvar | Ctrl+S | Cmd+S |
| Salvar como | Ctrl+Shift+S | Cmd+Shift+S |
| Pós-processe o programa | Ctrl+P | Cmd+P |
| Sair | Ctrl+Q | Cmd+Q (o item Quit do menu do aplicativo faz o mesmo) |
| Desfazer | Ctrl+Z | Cmd+Z |
| Refazer | Ctrl+Y ou Ctrl+Shift+Y | Cmd+Y ou Cmd+Shift+Y |
| Copiar a operação selecionada | Ctrl+C | Cmd+C |
| Colar a operação copiada | Ctrl+V | Cmd+V |
| Excluir o item selecionado | Delete | Fn+Delete (a tecla de exclusão para a frente; não verificado em hardware) |
| Confirmar um valor digitado (campos de parâmetros e de limite de passos) | Enter | Enter (Return) |

Novo, abrir, salvar, pós-processar, sair, copiar, colar e excluir não fazem nada enquanto um campo de texto está com o foco do teclado, portanto uma letra digitada nunca abre uma caixa de diálogo. Desfazer e refazer funcionam em qualquer lugar.

As teclas que alteram o documento atrás de uma janela (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P e I) também não fazem nada enquanto está aberta uma janela de biblioteca, de editor, de configurações ou de pergunta, como a Tool library, e a linha de status informa qual janela está retendo a tecla; as teclas de arquivo (New, Open, Save, Post, Quit) continuam funcionando.

## Janelas e avisos

Escape fecha a janela superior de uma pilha: **Tips**, **Keyboard shortcuts**, **Panel setups**, a entrada **Set API key** e janelas semelhantes. Cada pressionamento fecha uma janela, nunca a que está abaixo dela, e Escape aguarda enquanto um aviso está aberto. Fechar a entrada **Set API key** não armazena nada.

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
| Enquadrar a cena inteira | F | F |
| Alternar entre perspectiva e ortográfica | P | P |
| Girar a vista em 15 graus | Teclas de seta: esquerda, direita, para cima ou para baixo | Igual |
| Girar a vista em 90 graus | Shift com uma tecla de seta | Igual |
| Aproximar ou afastar o zoom por um fator de 1.25, em torno do centro da vista | PageUp ou PageDown | Igual |
| Medir elementos: ativar ou fechar (fora de um campo de texto) | I | I |
| Aumentar a escala da interface | Ctrl+Plus ou Ctrl+Equals | Cmd+Plus ou Cmd+Equals |
| Diminuir a escala da interface | Ctrl+Minus | Cmd+Minus |
| Redefinir a escala da interface | Ctrl+0 | Cmd+0 |

## Mouse na viewport

| Ação | Windows/Linux | macOS |
|---|---|---|
| Orbitar | Arrastar com o botão esquerdo (após um deslocamento de 4 px) ou arrastar com o botão do meio | Igual. Arrastar com o botão do meio exige um botão do meio |
| Pan | Arrastar com o botão direito | Igual |
| Zoom | Roda do mouse por linha ou por página, em direção ao cursor (veja abaixo as configurações da roda) | Igual |
| Selecionar (um modelo, ou uma face, aresta ou vértice nesses modos) | Clicar com o botão esquerdo sem arrastar | Clicar com o botão esquerdo sem arrastar |
| Ir para uma vista padrão pela bússola de vista | Clicar com o botão esquerdo na ponta de um eixo (clique novamente para o lado oposto) | Igual |
| Enquadrar tudo pela bússola de vista | Clicar com o botão esquerdo em **Home** | Igual |
| Orbitar pela bússola de vista | Arrastar sobre a bússola | Igual |

As configurações da roda ficam em **Settings > Navigation**, abaixo do mapeamento do mouse:

- **Reverse zoom direction**: desativada por padrão. Ela inverte o zoom pela roda, por pinça e por arrasto. **SolidWorks** a ativa quando você escolhe esse mapeamento.
- **Zoom to the cursor**: ativada por padrão. Desativada, o zoom é feito em torno do centro da vista.
- **Mouse wheel zoom speed**: 1.00x por padrão, de 0.25x a 4.00x. Ela define a escala de cada passo da roda.
- **Smooth wheel zoom**: ativada por padrão. Desativada, cada passo da roda é aplicado em um único quadro.

As teclas de seta e as teclas PageUp e PageDown atuam somente quando o ponteiro está sobre a vista, nenhum campo ou comando está com o foco do teclado e nenhum menu ou pop-up está aberto. Uma simulação em reprodução fica com as teclas de seta. Uma simulação aberta fica com PageUp e PageDown.

As linhas Orbitar e Pan descrevem o mapeamento de mouse do próprio CamCraft, que é o padrão. Para mudar o que os botões do meio e direito fazem, abra **Settings > Navigation** e escolha um **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ou HFSS. A lista é a mesma do SolidCraft, portanto os dois programas podem usar um mesmo mapeamento. A linha abaixo da lista informa o que o mouse faz, e a linha de dica na vista acompanha o mapeamento. Arrastar com o botão esquerdo orbita em todos os mapeamentos, a menos que o mapeamento atribua a esse arrasto outra ação com Shift ou Alt pressionado. A escolha é guardada para você, não no projeto.

Os botões Orbit, Pan e Zoom travam uma ferramenta para um **mouse físico**. A ferramenta assume o arrasto do mouse com qualquer botão do mouse. O toque direto e os gestos de um trackpad de precisão não usam essa ferramenta de mouse travada.

Um clique simples em um espaço vazio no modo de modelo limpa a seleção. Um clique com o botão direito na viewport não abre um menu; ele inicia o arrasto com o botão direito do mapeamento do mouse (um pan, por padrão), portanto um clique direito sem movimento não faz nada.

## Tela sensível ao toque e touchpad

Em uma tela sensível ao toque, um toque seleciona e um arrasto com um dedo orbita, como faz o botão esquerdo. Dois dedos deslocam a vista (pan), e uma pinça aplica zoom em torno do centro do gesto. Um gesto de toque mantém o controle da vista até o último dedo ser levantado, portanto levantar um dedo nunca inicia por engano uma órbita ou uma seleção.

Em um touchpad de precisão do Windows, um movimento com dois dedos desloca a vista (pan), e uma pinça aplica zoom em direção ao ponteiro. A roda do mouse continua aplicando zoom, como antes.

Enquanto um gesto está em andamento, a linha de dica na vista mostra os comandos de toque ou de touchpad no lugar dos comandos do mouse ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Esses movimentos alteram somente a vista: não são passos de desfazer.

Uma ferramenta de mouse travada não altera essas ações de toque e de touchpad. Uma roda do mouse que chega como rolagem por linha ou por página mantém a ação de Zoom do mouse. O toque direto detém a entrada enquanto há dedos na tela, portanto uma rolagem sintetizada não pode acrescentar um segundo pan ou zoom.

## Mover e girar na barra da viewport

Com as alças de Move ou Rotate ativas, mantenha **Shift** pressionado enquanto arrasta uma alça para ajustar ao passo **Snap** da barra. O passo inicial de movimento é 1 mm; o passo inicial de rotação é de 90 graus. Altere o Snap conforme o trabalho. As distâncias de movimento seguem as unidades exibidas no documento; os ângulos usam graus.

Para digitar um valor, escolha X, Y ou Z na barra da viewport, informe uma distância ou um ângulo com sinal e pressione **Enter** ou escolha **Set**. Com os dois conjuntos de alças visíveis, escolha primeiro **Move value** ou **Rotate value**. O valor é um movimento ou giro relativo, não uma coordenada absoluta. Uma entrada válida usa o mesmo comando, que pode ser desfeito, do arrasto de uma alça. Uma entrada inválida ou não finita é recusada sem mover a peça.

## Modificadores de seleção

As seleções na viewport são acrescentadas à geometria da operação aberta nos modos Face, Edge e Vertex. Um clique simples substitui as seleções.

| Ação | Windows/Linux | macOS |
|---|---|---|
| Substituir as seleções por esta | Clique | Clique |
| Acrescentar uma face, um vértice ou uma aresta às seleções | Ctrl+clique ou Shift+clique | Cmd+clique ou Shift+clique |
| Acrescentar uma aresta, ou removê-la se já estiver selecionada (modo Edge) | Ctrl+clique ou Shift+clique | Cmd+clique ou Shift+clique |
| Selecionar todo o contorno de face em que a aresta está (modo Edge) | Clique duplo na aresta | Clique duplo na aresta |
| Selecionar um único segmento da malha em vez da cadeia inteira (modo Edge, limites) | Alt+clique | Option+clique |
| Remover uma aresta das seleções | Ctrl+clique ou Shift+clique na aresta selecionada | Cmd+clique ou Shift+clique na aresta selecionada |

Esses são os gestos de seleção do SolidCraft.

Em um limite, Ctrl ou Shift (Cmd ou Shift no macOS) alterna uma seleção, um clique duplo em uma aresta fecha as seleções ao redor do contorno de face dela, e Alt seleciona um único segmento, com as mesmas teclas descritas acima. Um clique duplo em uma face seleciona as faces tangentes. Clicar com Ctrl, Cmd ou Shift em uma face ou um vértice já selecionado o remove da seleção, como no caso de uma aresta.

No macOS, o modificador de seleção é Cmd (a tecla de comando da plataforma), portanto Control fica livre para sua função de clique secundário.

## Selecionar faces ou arestas com uma caixa

Abra uma operação e escolha o modo de seleção Face ou Edge. Mantenha Ctrl ou Shift (Cmd ou Shift no macOS) pressionado e arraste com o botão esquerdo para acrescentar elementos à geometria da operação. Em um mapeamento de mouse compartilhado com o SolidCraft (todos, exceto o do próprio CamCraft e o OpenSCAD), um arrasto simples com o botão esquerdo em um espaço vazio também desenha a caixa, e o botão esquerdo não move nenhuma câmera, como no SolidCraft. No mapeamento do próprio CamCraft, um arrasto simples com o botão esquerdo orbita. Esse gesto não está disponível enquanto outro seletor de geometria está ativo: enquanto a seleção de um ponto Start/Exit ou qualquer outro seletor está coletando, um arrasto não desenha uma caixa e nunca substitui a geometria de usinagem da operação.

Arraste para a direita para selecionar os elementos totalmente dentro da caixa. Arraste para a esquerda para selecionar os elementos dentro dela ou que a tocam. Os elementos ocultos ficam fora da seleção, a menos que **Pick through** esteja ativada. A seleção acrescenta um passo de desfazer.

## Menus do botão direito

| Ação | Windows/Linux | macOS |
|---|---|---|
| Operação no navegador: seu menu (ações e a lista de troca de tipo) | Clique com o botão direito na linha | Control+clique ou clique com dois dedos |
| Modelo no navegador: usar ou deixar de usar como dispositivo de fixação da peça | Clique com o botão direito na linha | Igual |
| Linha Operations de uma preparação: Paste | Clique com o botão direito na linha | Igual |
| Um botão de operação da faixa de opções: fixar ou desafixar | Clique com o botão direito no botão | Igual |
| Uma linha de mensagem de erro em uma página ou caixa de diálogo: Copy message | Clique com o botão direito na linha | Igual |

## Leitores de tela e ordem dos campos

Cada entrada nas páginas de operação tem um nome acessível para leitores de tela: o rótulo da sua linha. Os campos de uma página de operação seguem a ordem de campos do Tab e do Enter. Isso inclui o número de pontes de fixação e o ângulo de conicidade do fio, os vetores e as voltas de orbitação da eletroerosão por penetração, a condição de EDM, o número de passes da rebarbação e a carga ideal.

Em um painel Properties estreito, por exemplo em 1280 x 720, o botão **Set** do limite de facetas STEP e o botão **Edit** da lista de ferramentas da preparação continuam ao alcance.

<a id="not-bound-yet"></a>

## Ainda sem atalho

Estes ainda não têm atalho de teclado ou de mouse no aplicativo:

- Ctrl com as teclas de seta para deslocar a vista (pan).
- Um atalho para Paths e Deviate, ou para os comandos do grupo Setup (Setup, Stock, Origin, Tools).
- Selecionar tudo (Cmd+A ou Ctrl+A) fora de um campo de texto.
- No mapeamento padrão do mouse: deslocar a vista (pan) arrastando com Ctrl, Shift ou Alt, ou somente com o botão do meio. Outros mapeamentos têm esses recursos.
- Escape ou Enter no editor de máquina e no editor de formato de ferramenta. Os dois mantêm um rascunho que você digita, por isso nenhuma tecla o aplica nem o descarta: use **Apply**, **Revert to mounted** ou o botão de fechar.
- Um clique com o botão do meio sem arrastar (não faz nada).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
