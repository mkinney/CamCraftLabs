+++
title = "Primeira execução"
description = "A janela, a faixa de opções e uma primeira trajetória da ferramenta."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Experimente primeiro no navegador

Quando a versão publicada deste site tem uma versão para navegador, [CamCraft no navegador](@/app.md) a abre sem nada para instalar (é necessário um navegador com WebGL2: uma versão atual do Chrome, Firefox, Edge ou Safari), para que você possa explorar a janela descrita abaixo; se não tiver, essa página informa isso, e a página inicial diz qual é o caso. A versão para navegador abre um modelo ou um projeto com o seletor de arquivos do navegador. Save e Save As baixam o projeto. Post baixa o programa quando Output está definido como um único programa combinado; um arquivo para cada operação é recusado. A folha de preparação, a lista de ferramentas, o STL do material usinado e a exportação da biblioteca de ferramentas também são baixados como arquivos. Os comandos de arquivo que precisam de uma pasta ou de um seletor que o navegador ainda não tem (arquivos recentes, arquivos de tema, arquivos de dispositivos de fixação da peça e a biblioteca desses dispositivos, e algumas exportações, como o arquivo de inspeção Agie, o DXF de perfil e os arquivos de porta-ferramentas) aparecem esmaecidos, ou então são recusados com o motivo na linha de status. Para trabalhos reais, instale uma [versão para desktop](@/guide/getting-started/install.md).

## A janela

Os atalhos desta página são escritos com Ctrl. No macOS, pressione Cmd no lugar (Cmd+N, Cmd+O e assim por diante): nesse sistema, o CamCraft os associa à tecla Command.

- **A barra do aplicativo** é a faixa escura no topo da janela. À esquerda, ela tem o nome CamCraft e os menus **File**, **Edit**, **View**, **Operations**, **Window** e **Help**; depois, as ações rápidas **Save**, **Undo** e **Redo**, o botão **Home** (a página inicial, abaixo) e uma aba para o documento aberto, com um botão de fechar. À direita ficam **Donate**, **Feedback**, **Help** e **Settings**. Cada menu é montado a partir da mesma tabela de comandos que a faixa de opções, de modo que um comando está em um único menu, e uma linha que abre uma caixa de diálogo termina com "…". **Operations** lista Setups, Stock e Origin, um submenu para cada seção de operações, Generate, e também Simulate, Paths e Deviate. **View** tem o submenu **Panels** (mostrar ou ocultar os painéis de navegador, propriedades, máquinas e AI Chat, configurações de painéis, redefinir o layout) e o submenu **Theme** (os temas, **Browse…** e os modos de visão de cores). Quando a janela é estreita demais, os menus que não cabem passam para dentro de um menu **More**.
- **A faixa de opções** é um cartão abaixo da barra do aplicativo. Suas abas seguem a ordem do trabalho: **Setup**, uma aba para cada seção de operações que a máquina pode executar, **Simulate** e **Post**. Uma máquina de fresagem tem Setup, 2D, 3D, Drill, Multi-axis, Simulate e Post; um torno tem Setup, Drill, Turn, Simulate e Post. Abrir uma operação seleciona a aba da seção dela. Cada grupo tem o nome abaixo dos botões (na aba Setup, File, Setup, Edit e View; em uma aba de seção, Create, Toolpath, Inspect e Output; em Simulate, Playback, Stock e View; em Post, Output e File). Clique no nome de um grupo para abrir um menu com todos os comandos do grupo. Em uma janela com pelo menos 800 pontos de altura, os botões têm rótulos; em uma janela mais baixa, a linha mostra apenas ícones, e a dica de cada botão informa o comando. Em uma janela estreita, os botões ficam mais estreitos, depois um grupo se recolhe em um único botão e, por fim, no menu **»** no final da linha; nenhum comando é descartado. As teclas Left e Right alternam entre as abas.
  - **Setup:** o grupo File tem {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importar um modelo, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (um projeto, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) e **Save As** (Ctrl+Shift+S). O grupo Setup tem {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (o deslocamento de ponto zero) e {{ <icon name="tools" /> }} **Tools**. O grupo Edit tem **Undo** (Ctrl+Z) e **Redo** (Ctrl+Y). O grupo View tem **Panels** e **Theme**. **Panels** mostra ou oculta Browser, Properties, Machines e AI Chat. **Panel setups...** salva arranjos de painéis; **Reset layout** restaura o layout padrão.
  - **O modo de máquina** (Fresamento, Torneamento, Fresamento-torneamento) é um único botão à esquerda da linha de abas. Clique nele e depois em uma linha para trocar o espaço de trabalho.
  - **As abas de operação** dependem do modo de máquina. O fresamento tem **2D**, **3D**, **Drill** e **Multi-axis**; um torno tem **Turn**. O grupo Create lista as operações. Clique com o botão direito em uma operação para fixá-la (até quatro itens fixados). O grupo Toolpath tem {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) e **Delete**. Inspect tem {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) e {{ <icon name="act-frame-all" /> }} **Frame** (F). Output tem **Post** (Ctrl+P).
  - Uma aba de seção mostra suas operações em uma linha. Se a aba for estreita demais, as últimas se recolhem atrás de uma entrada **More** que lista todas elas. Uma operação esmaecida informa o motivo na dica de ferramenta.
  - **Simulate:** reproduza a trajetória da ferramenta com **Simulate**, compare o material bruto usinado com **Deviate**, mostre **Paths** ou use **Frame** para enquadrar a cena.
  - **Post:** {{ <icon name="act-post" /> }} **Post** grava o programa; **Save** e **Save As** salvam o projeto.
  - **Search commands** é o campo na extremidade direita da linha de abas. Pressione **S** (quando nenhum campo de texto estiver com o teclado) ou clique nele, digite parte de um nome, de uma aba, de um grupo ou de um caminho de menu e pressione Enter ou clique em uma linha para executar o comando, em qualquer aba em que ele esteja. Um comando que não pode ser executado agora aparece esmaecido na lista.
  - **Fold** recolhe a faixa de opções até a linha de abas, para que a vista ganhe a linha de comandos; **Open** a traz de volta. O CamCraft mantém a escolha para a próxima inicialização.
- **O navegador** lista o documento: {{ <icon name="tree-part" /> }} modelos, {{ <icon name="tree-setup" /> }} preparações com seu {{ <icon name="tree-stock" /> }} material bruto, {{ <icon name="tree-machine" /> }} máquina, {{ <icon name="act-post" /> }} pós-processador, {{ <icon name="tree-fixture" /> }} dispositivos de fixação da peça e {{ <icon name="tools" /> }} ferramentas, e as {{ <icon name="tree-op-group" /> }} operações.
  - Cada linha de operação tem uma palavra de estado: **current**, **never** (ainda não gerada), **stale**, **review**, **refused** (o pós-processador a recusa) ou **blocked**. Uma linha sem alerta ou com aviso mostra sua palavra no final da linha; uma linha stale ou review, ou uma com avisos, também exibe uma marca de aviso. Uma linha refused ou blocked, ou uma cuja geração falhou, exibe uma marca de erro e um botão "Show ... in Issues" (com o nome da operação) no lugar da palavra. O botão abre o cartão Issues na linha correspondente, onde o motivo é informado. O texto exibido ao passar o mouse começa com a palavra de estado e o tipo da operação, e contém os avisos da linha.
  - As linhas se recolhem com suas setas, e o olho em uma linha a oculta ou mostra. O botão de opção em uma linha de preparação a torna a preparação ativa. Arraste uma operação para mudar a ordem do programa: soltar nos 30 por cento superiores de uma linha a coloca antes dessa linha, e soltar no restante a coloca depois.
  - O teclado funciona na árvore: as teclas de seta percorrem as linhas, Left e Right recolhem e expandem, Enter abre uma linha como um clique, e F2 renomeia um grupo de modelos.
  - As ferramentas do documento ficam na janela **Tool library** - a célula Tools da faixa de opções ou o menu View deste navegador: ela lista todas as ferramentas e abre, edita e exclui uma delas. Sob uma preparação, **Tools in this setup** lista as ferramentas que as operações da preparação usam, com seus números de ferramenta.
  - A linha Machine mostra **not set** com uma marca de aviso quando a preparação não tem máquina; um clique abre a página da máquina.
  - Enquanto o programa não tem nenhuma operação, uma dica no rodapé do navegador mostra "Setup first: machine, stock and work zero, then the operations in program order." (Primeiro a preparação: máquina, material bruto e ponto zero da peça, depois as operações na ordem do programa.)
  - O mesmo estado, a contagem de avisos e a contagem de recusas do pós-processador aparecem na faixa Properties, nas pílulas, na linha do navegador e na linha de status. Uma operação que o pós-processador recusa nunca mostra "OK" nem "up to date" (atualizada).
- **O painel de propriedades** mostra a página daquilo que você selecionou. Para uma ferramenta, mostra as configurações dessa ferramenta; a navegação pela biblioteca de ferramentas é feita na janela separada **Tool library** (consulte [Ferramentas](@/guide/set-up/tools.md)).
- **A janela de visualização** mostra o modelo, o material bruto, as trajetórias da ferramenta e a simulação. Ela é o espaço que os cartões do navegador e das propriedades deixam livre, e é desenhada por baixo deles. Ela não tem barra de abas.
- **As mensagens** aparecem como pequenos avisos no canto inferior direito da janela de visualização. Uma mensagem comum desaparece após alguns segundos; uma recusa ou um aviso permanece até que você o feche. Um pós-processamento recusado e uma importação com falha também permanecem no cartão **Issues**.
- **A barra de status**, na parte inferior, mostra três indicadores à direita: as **unidades**, o **deslocamento de ponto zero** que o pós-processador da preparação usa (por exemplo G54, ou `preset 1` em um pós-processador Heidenhain) e o **pós-processador**. Passe o mouse sobre um indicador para ler o que ele é. A barra não mostra uma contagem de operações. **Regenerate all stale** é executado em segundo plano com um cartão de progresso e **Cancel**, e a janela continua utilizável.

### Cartões, recolhimentos e pílulas

O navegador, o painel de propriedades e os outros painéis são cartões com cantos arredondados, um pequeno espaço entre eles e uma sombra suave. A área de trabalho funciona sobre o host de painéis do SolidCraft: você pode abrir, fechar, recolher, redimensionar, empilhar e deixar flutuante um cartão, e salvar o layout como uma configuração de painéis (**View > Panels**). Configurações de painéis salvas por uma versão mais antiga são convertidas quando são carregadas. Uma configuração que não pode ser convertida é recusada, com uma mensagem que cita o nome dela, e o layout padrão permanece; o carregamento nunca regrava o arquivo salvo, portanto uma versão mais antiga ainda consegue lê-lo.

Recolha um cartão lateral e ele permanece em seu lugar na forma da faixa de cabeçalho: a alça, o título com seu estado em texto e uma seta de expansão, no topo de sua coluna e com a largura do cartão aberto. O restante da coluna fica para a vista. Um clique na seta abre o cartão novamente no mesmo lugar e com o mesmo tamanho. Clicar ou arrastar em uma faixa recolhida não seleciona nem orbita na vista. O recolhimento é um estado de exibição: não é um comando e não acrescenta nada ao Undo.

### Na janela de visualização

- **A pílula Display**, na parte inferior central, é a barra de ferramentas da janela de visualização. Ela contém **Display** e, por padrão, os controles de vista: as vistas frontal, superior, direita e isométrica, orbitar, deslocar, zoom e ajuste de tudo. As trajetórias da ferramenta e o botão de alternância de estrutura de arame não estão na barra padrão. Mostre as trajetórias da ferramenta com **Paths** no grupo Inspect da faixa de opções, e escolha a aparência de estrutura de arame no menu Display, em **Display mode**. Você pode colocar os dois botões de volta na barra. Clique com o botão direito na barra de ferramentas, ou abra **Settings > Viewport toolbar**, para adicionar um botão (outras vistas, projeção, trajetórias da ferramenta, estrutura de arame, Generate, Simulate, Post), remover um, mover um para a esquerda ou para a direita, ou restaurar os botões padrão. A barra comporta até 12 botões. A escolha é guardada para você, não no projeto. As outras ferramentas (mover, girar, selecionar através, orbitar, deslocar, zoom, eixos globais, projeção) estão no menu Display, no grupo **Tools** no topo dele. Em uma vista estreita, a pílula se reduz apenas ao botão Display, e o menu dele lista os botões da barra de ferramentas como linhas. Ela permanece visível até uma vista com 128 pontos de largura e 260 pontos de altura; abaixo disso, a vista não mostra nem a pílula nem a bússola de vista.
- **Measure features** (uma linha do grupo **Look at** no menu Display, a tecla **I** ou **Measure** em Search commands) abre o painel **Measure**. A linha fica marcada enquanto a ferramenta está ativa; escolha-a ou pressione **I** novamente para fechar a ferramenta. Clique em uma face, uma aresta ou um ponto de uma peça, de um dispositivo de fixação da peça ou do material bruto: uma seleção lê o respectivo elemento (a altura, a área e a normal de uma face, o diâmetro e a profundidade de um furo, o comprimento de uma aresta, o X Y Z de um ponto), e uma segunda seleção acrescenta dX, dY, dZ, a distância em linha reta e, para duas faces planas paralelas, o vão entre elas. As leituras são dadas no sistema de coordenadas da peça da preparação ativa (o padrão) ou em World, e informam o grau de exatidão da malha do modelo. Medir não altera nada e não acrescenta nenhum passo de desfazer. Via MCP, `measure` fornece as mesmas leituras.
- **A linha de dicas** sob a pílula informa a entrada ativa. Em repouso, ela lista as ações do mouse. Um gesto em tela sensível ao toque mostra tocar, orbitar com um dedo, deslocar com dois dedos e zoom por pinça. Um gesto em touchpad de precisão mostra deslocar e zoom por pinça. A linha também informa o modo da câmera enquanto se arrasta.
- **A legenda de alturas**, no canto superior esquerdo, lista as alturas da operação aberta, cada uma com sua cor e seu valor. Uma altura Z aparece na vista como um plano. Em uma operação rotativa, uma altura que é um raio aparece como um cilindro transparente em torno do eixo de rotação, e seu valor começa com "R".
- **A legenda Move types** no canto superior esquerdo lista os tipos de movimento das trajetórias da ferramenta que a vista mostra (Feed (avanço), Plunge (mergulho), Rapid (avanço rápido)), cada um com a cor da sua trajetória. Ela aparece quando as trajetórias são mostradas e na aba Simulate. Ela dá lugar à legenda de alturas enquanto o grupo Heights de uma operação está aberto, de modo que os dois cartões nunca aparecem juntos.
- **As setas de direção** em uma trajetória são pequenas setas preenchidas em uma segunda cor (azul-petróleo na área de visualização escura). O tamanho delas permanece aproximadamente o mesmo em qualquer nível de zoom, e uma trajetória longa tem uma seta para um longo trecho de avanço.
- **A bússola de vista** no canto superior direito da vista tem seis pontas de eixo. Clique em uma ponta para olhar ao longo desse eixo; clique nela novamente para olhar do lado oposto. **Home** enquadra a cena inteira, e arrastar sobre a bússola orbita a vista. A vista isométrica é o botão **Iso** da barra de ferramentas. Uma legenda abaixo da bússola indica o deslocamento de ponto zero ativo e a vista.
- **A vista padrão** olha a partir do lado do operador, de frente e de cima (+X, -Y, +Z).
- A **WCS page** (a página do sistema de coordenadas da peça) informa, no texto exibido ao passar o mouse sobre um botão de um quarto de volta desativado (em cinza), por que ele está desativado. As linhas Flip X, Flip Y e Flip Z parecem botões.

### Aparência e contraste

A interface usa a paleta do SolidCraft, as fontes IBM Plex e a sua regra de contraste: nos temas integrados, o texto principal tem contraste de pelo menos 4.5:1 e os rótulos secundários, de pelo menos 3:1. A aba de operação aberta e os botões primários habilitados usam um preenchimento de destaque mais escuro para que seus rótulos atendam a essa regra. A pílula **Donate** é um controle simples da barra do aplicativo, no mesmo tom da barra, para que **Generate** continue sendo a única ação principal. Avisos, erros e sucesso mantêm suas próprias cores. Janelas, diálogos e menus têm uma borda muito fina, cantos mais arredondados e uma sombra, e os controles de formulário (caixas de seleção, botões, listas suspensas, campos numéricos) são os do kit; um campo numérico do qual você sai sem digitar mantém seu valor exato.

Passe o mouse sobre qualquer botão da faixa de opções para ler o que ele faz. Uma operação desativada (em cinza) informa o motivo na dica de ferramenta, por exemplo "No tool yet - add one (Setup > Tools)" (ainda não há ferramenta: adicione uma) ou "No stock yet - set up stock first (Setup > Stock)" (ainda não há matéria-prima: configure-a primeiro).

Todos os atalhos de teclado e gestos do mouse, para Windows, Linux e macOS, estão na página [Teclado e mouse](@/guide/getting-started/keyboard-and-mouse.md).

### A página inicial

Quando você inicia o CamCraft sem indicar nenhum arquivo, ele reabre o projeto que estava aberto no último encerramento normal, se **Reopen the last project at start** estiver ativado (Settings > Appearance). Caso contrário, ele mostra a página inicial no lugar dos painéis. A página lista seus projetos recentes, os mais novos primeiro. Clique em um projeto para abri-lo. Um arquivo de projeto que não está mais no local aparece em cinza e marcado como **(missing)**; passe o mouse sobre ele para ver onde estava. A página também tem **Open project…**, **New project** e **Back to the project**.

O botão **Home** na barra do aplicativo mostra a página novamente a qualquer momento. Pressione-o outra vez, ou escolha **Back to the project**, para voltar ao seu documento. A página se fecha sozinha quando o documento muda, por exemplo quando um projeto é aberto. Se houver alterações não salvas, abrir um projeto a partir da página pede confirmação primeiro, como acontece em qualquer abertura de projeto. A faixa de opções mostra o número da versão quando há espaço.

### Abrir um projeto de exemplo

Um pacote de lançamento traz projetos de exemplo em uma pasta `examples` ao lado do programa. Escolha {{ <icon name="file-import" /> }} **Open** no grupo File da aba **Setup**, depois **Open example**, e selecione um projeto. A lista mostra os arquivos de projeto (`.cc` e `.camproj`) dessa pasta em ordem de nome. Se a pasta não contiver nenhum, o item mostra **No example projects**. O item não aparece quando a pasta está ausente nem na versão para navegador. Se houver alterações não salvas, abrir um exemplo pede confirmação primeiro, como acontece em qualquer abertura de projeto.

### Abrir um arquivo pela linha de comando

O executável para desktop aceita um arquivo na linha de comando:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Um arquivo de modelo é importado; um arquivo de projeto é aberto. Opções podem acompanhar o caminho. Um arquivo ilegível, uma extensão desconhecida ou vários caminhos de arquivo produzem uma mensagem de status `open refused` e deixam um projeto vazio. Consulte [Linha de comando](@/guide/automate/cli.md#open-a-file-in-the-window) para ver as extensões aceitas e a diferença em relação à ferramenta sem interface gráfica. Uma abertura sem interface gráfica de um projeto cujo arquivo de modelo vinculado mudou desde o último salvamento ainda abre o projeto: o arquivo alterado é importado novamente, e a abertura não é contada como falha.

### O que você vê depois de abrir um documento

Abrir um documento enquadra a câmera na peça e na matéria-prima abertas, de modo que orbitar gira em torno da peça e não em torno do alvo da vista anterior. Pressione F para enquadrar novamente a qualquer momento. Em um torno, a área de visualização dispõe o eixo do fuso da esquerda para a direita, com o carro transversal para cima (um mill-turn, que é um torno com ferramentas acionadas, mantém a vista de fresagem). Isso altera apenas a vista, não o deslocamento de ponto zero nem o programa pós-processado.

### Avisos de atualização

O aplicativo para desktop consulta o GitHub Releases na inicialização, no máximo uma vez a cada 24 horas. Quando encontra uma versão mais nova, **Update available: vX.Y.Z** aparece na faixa de opções. Selecione-o para abrir as notas de versão no seu navegador. Para desativar as verificações na inicialização, desmarque **Check for updates** em **Settings**.

### Sobre

**Settings** tem uma seção **Sobre**: o que é o CamCraft, os links do mantenedor e do repositório, a **Version**, o **Build time** e o **Source commit** da compilação, links para os avisos de terceiros e a licença do CamCraft, e uma lista **Contributors** com logins públicos do GitHub. A lista é armazenada na compilação e é exibida offline; uma compilação sem ela informa isso. Bots, o mantenedor e os logins da lista de exclusão voluntária (opt-out) não são listados. O CamCraft é independente da Autodesk, proprietária da marca registrada HSMWorks.

### Temas e leitores de tela

A faixa de opções, as legendas dos seus grupos, as abas de operação e a árvore do navegador obtêm seus tamanhos e cores do tema, de modo que o texto e os glifos são lidos com clareza tanto no Horizon Day quanto no Teal Night. As linhas do navegador, seus botões de olho e as linhas do menu de contexto têm rótulos de acessibilidade, para que um leitor de tela ou um teste automatizado possa nomeá-los.

A lista de temas na página **Appearance** de **Settings** tem primeiro **Dark** e **Light**, depois os temas integrados com a aparência do SolidCraft, como Nord, Gruvbox, Tokyo Night e SolidCraft 95. As listas curtas de temas (**View > Theme** e o botão de tema da faixa de opções) terminam em **More themes…**, que abre essa página. Um tema altera as janelas, os menus e os painéis; a vista 3D mantém o fundo de Dark ou Light, de modo que as trajetórias da ferramenta, os movimentos e os avisos são lidos da mesma forma em todos os temas. **Browse…** carrega um arquivo de tema no formato do próprio CamCraft ou no formato de tema do SolidCraft. Um tema que o modo de visão de cores ativo não consegue ler é recusado no momento da escolha, com uma mensagem que cita o nome dele ("theme not selected: ..."), e nada muda.

### Espessura de linha e antisserrilhamento

Abra **Settings** na barra do aplicativo e selecione **Graphics** para definir como a área de visualização desenha:

- **Line width** (1, 1.5, 2 ou 3 pt; 1.5 é o padrão) define a espessura das trajetórias da ferramenta, dos planos de altura, dos contornos e dos eixos. Essas linhas sempre têm bordas suaves.
- **Anti-aliasing** (Off, 2x ou 4x; 4x é o padrão) suaviza as bordas dos modelos e da matéria-prima. 4x usa a maior quantidade de memória gráfica; reduza esse ajuste em um chip gráfico integrado lento. Um valor que o dispositivo gráfico não oferece é mostrado, mas não pode ser escolhido.

As duas escolhas são mantidas para a próxima inicialização.

A janela **Settings** tem uma lista de páginas à esquerda e um campo de pesquisa que encontra um ajuste em qualquer página. Uma escolha é mostrada imediatamente, mas só é gravada quando você clica em **Apply** ou **OK**. **Cancel**, ou Esc, desfaz todas as alterações. **Restore page defaults** restaura os padrões da página aberta. Os ajustes não entram no histórico de desfazer.

## O cartão Issues

O **Issues card** é a janela de informações e erros abaixo da vista. É um cartão do hospedeiro de painéis como os outros, portanto você pode encaixá-lo, recolhê-lo e deixá-lo flutuante. Um layout novo começa com ele fechado, e um cartão fechado aparece como uma pílula. Sua linha de abas tem três abas: **Issues**, com o número de problemas em aberto; **Jobs**, com o número de gerações em execução e em espera; e **Checks**. O cartão abre em Issues.

### Issues

A aba Issues tem uma linha para cada problema em aberto. Cada linha é um cartão de relatório: o título é a causa em uma frase, o subtítulo é a palavra que indica o nível (failed, stale, review ou note), e há um único botão de correção. Expanda uma linha para ver os detalhes; **Copy details** copia a causa completa, e a causa também está no texto exibido ao passar o mouse sobre a linha. O botão **Report** do cartão abre a janela para relatar um problema. Seu botão **Delete** não exclui nada: um problema desaparece quando sua causa é corrigida, e a linha de status informa isso. As linhas com falha vêm primeiro, e o número na aba conta todas as linhas.

| A causa | O botão | O que faz |
|---|---|---|
| A ferramenta não é adequada para a operação | **Choose tool** | Abre a página da operação na linha Tool (ferramenta) |
| O pós-processador recusa a operação | **Show warnings** | Abre a página da operação |
| A última geração da operação falhou (um estado Failed armazenado, consulte [Como ler uma recusa](@/guide/reference/refusals.md)) | **Regenerate** | Gera a operação novamente, como faz o botão Generate dela |
| Há uma janela **Post refused** aberta | **Show refusal** | Traz essa janela para a frente |
| A trajetória da ferramenta está desatualizada | **Regenerate** | Gera a operação novamente, como faz o botão Generate dela |
| A operação tem avisos para ler | **Show warnings** | Abre a página da operação |
| A operação tem apenas notas de entrada | **Show warnings** | Abre a página da operação |
| Uma preparação não tem máquina | **Choose machine** | Abre a página Machine dessa preparação |

Uma operação que nunca foi gerada não tem linha; o navegador a mostra como **never**. As linhas leem o mesmo estado da operação que o navegador, a faixa Properties e a linha de status, de modo que os quatro nunca divergem. O cartão é o único lugar que informa o motivo de uma falha: uma geração que falhou abre o cartão na linha correspondente, e a faixa e a linha do navegador apontam para ela. Uma linha de recusa permanece depois que você edita o documento e acrescenta "The document has changed since." (o documento foi alterado desde então). A linha desaparece quando um pós-processamento é bem-sucedido, quando você fecha a janela **Post refused** ou quando abre ou inicia outro documento.

### Jobs

A aba Jobs tem uma linha para a geração em execução: a operação, o tempo que ela está em execução, o quanto já avançou (uma porcentagem, ou uma etapa quando o gerador não informa um total), uma barra e **Cancel**. Cada tarefa em espera também tem uma linha com **Cancel**. O Cancel de uma linha para somente aquela tarefa, e a fila continua; **Cancel generation** na sobreposição da vista ainda para a tarefa em execução e descarta a fila. Abaixo delas, a aba lista as operações que falharam e as recusadas (cada uma diz "see Issues" (consulte Issues)), uma falha que nenhum estado de operação registra, com a causa completa, e os términos recentes, gerados e cancelados. O rótulo da aba conta separadamente as que falharam e as recusadas, por exemplo "Jobs 0 · 1 failed". Um pós-processamento em execução fica na primeira linha.

### Checks

A aba Checks tem três linhas: **Collision**, **Machine travel** e **Fixture**. Cada uma indica aprovada, reprovada ou não executada. Uma verificação só é aprovada quando todas as operações têm uma trajetória da ferramenta atualizada e nada foi encontrado; caso contrário, ela não foi executada e informa quantas. Sem máquina, as verificações de curso e de dispositivo de fixação da peça não são executadas. A linha Fixture conta seus corpos. Se ela não encontrar nenhuma colisão e ignorar um corpo, mostra **partly checked** e "Not checked: ghost (no geometry to read)." (não verificado: ghost, sem geometria para ler). Uma verificação reprovada aparece no rótulo da aba ("Checks · 1 failed"). O bloqueio do pós-processamento continua valendo.

### A pílula Issues

Recolha ou feche o cartão e ele se torna a **Issues pill** no canto inferior esquerdo da vista. A pílula mostra "Issues" (problemas) e, em seguida, um símbolo e as contagens em texto, por exemplo "1 failed · 1 note". Uma janela **Post refused** aberta é contada separadamente como "refused" (recusada), de modo que a contagem "failed" (falhas) é igual à das operações que falharam e das recusadas na pílula do navegador. Um clique na pílula abre o cartão novamente. O botão de fechar da pílula não a limpa ("Issues cannot be cleared" (os problemas não podem ser limpos)): os problemas desaparecem quando suas causas são corrigidas.

<a id="a-first-toolpath"></a>

## Uma primeira trajetória da ferramenta

1. **Importe um modelo.** Clique em {{ <icon name="folder-open" /> }} **Model** e escolha um arquivo STL, OBJ ou STEP. Se uma malha importada tiver buracos (falhas na superfície), a página do modelo terá **Repair mesh**, que solda vértices, preenche esses buracos e informa o que alterou. Cascas STL e OBJ fechadas com orientação das faces para dentro são viradas para fora na importação, para que suas verificações de sólido usem o exterior da peça. Uma casca fechada STEP cuja malha é gerada com paredes faltando pode ser carregada como **Incomplete** para visualização e preparação. A página dela indica o buraco na malha; todas as operações sobre ela são recusadas no pós-processamento. Exporte novamente um modelo íntegro ou importe um STL; aumentar o limite de facetas não repara paredes faltantes.
2. **Defina a matéria-prima.** Clique em {{ <icon name="tree-stock" /> }} **Stock**. A matéria-prima é uma caixa, um cilindro ou uma cópia de um modelo.
3. **Posicione o deslocamento de ponto zero.** Clique em {{ <icon name="tree-wcs" /> }} **Origin** para definir o sistema de coordenadas da peça (WCS) no qual o programa é escrito.
4. **Adicione uma ferramenta.** Clique em {{ <icon name="tools" /> }} **Tools** e depois em **New tool…**. Preencha o tipo e o tamanho da fresa e escolha **Add tool**. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) para saber sobre porta-ferramentas, números de ferramenta e a importação e exportação de bibliotecas `.camtools`.
5. **Adicione uma operação.** Escolha uma em um grupo de operações, por exemplo {{ <icon name="op-face" /> }} **Face** na aba **2D**. A página dela se abre com abas: Geometry, Heights, Passes, Lead in / Lead out, Feeds (e Machine para alguns tipos). Cada tipo mostra somente as abas para as quais tem configurações.
6. **Gere.** Clique em {{ <icon name="act-generate" /> }} **Generate** na parte inferior da página. **Apply** confirma as configurações editadas sem gerar; **Clear toolpath** remove a trajetória, mas mantém a operação.
7. **Verifique.** Use {{ <icon name="act-simulate" /> }} **Simulate** para reproduzir o programa sobre a matéria-prima e {{ <icon name="tree-stock" /> }} **Deviate** para comparar a matéria-prima usinada com o modelo.
8. Use {{ <icon name="device-floppy" /> }} **Save** para salvar o projeto (`.cc`) e {{ <icon name="act-post" /> }} para [pós-processá-lo](@/guide/check-and-post/posting.md).

Mais tarefas: [Fluxos de trabalho comuns](@/guide/getting-started/workflows.md).

Primeiras peças completas, cada uma em uma máquina: [Sua primeira peça na router](@/guide/getting-started/first-router-part.md) (um trabalho em chapas em uma router) e [Sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md) (usinagem 3+1 indexada em uma Tormach 770MX com um microARC 4). Na mesma máquina, [Seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md) pós-processa e executa como corte em vazio um programa que gira o eixo A durante os movimentos de avanço.

## Desfazer

Cada alteração no documento é um comando, portanto Ctrl+Z e Ctrl+Y (Cmd+Z e Cmd+Y no macOS) percorrem as importações, a matéria-prima, as ferramentas, as configurações de operação e as preparações. Mudanças de tema, a movimentação da vista, a passagem do cursor e a posição de reprodução da simulação não fazem parte do histórico.

Antes de importar um modelo, leia [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md): um arquivo STL ou OBJ não tem unidade, e é fácil não perceber um erro de 25.4 vezes.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
