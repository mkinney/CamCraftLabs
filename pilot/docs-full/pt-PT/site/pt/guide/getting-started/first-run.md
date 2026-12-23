+++
title = "Primeira execução"
description = "A janela, o friso e uma primeira trajetória do utensílio."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Experimentar primeiro no navegador

Quando a versão publicada deste site tem uma versão para navegador, [CamCraft no navegador](@/app.md) abre-a sem nada para instalar (é necessário um navegador com WebGL2: uma versão atual do Chrome, Firefox, Edge ou Safari), para que possa explorar a janela descrita abaixo; se não tiver, essa página informa disso, e a página inicial indica qual é o caso. A versão para navegador abre um modelo ou um projeto com o seletor de ficheiros do navegador. Save e Save As transferem o projeto. Post transfere o programa quando Output está definido como um único programa combinado; um ficheiro para cada operação é recusado. A folha de preparação, a lista de ferramentas, o STL da matéria-prima maquinada e a exportação da biblioteca de ferramentas também são transferidos como ficheiros. Os comandos de ficheiro que precisam de uma pasta ou de um seletor que o navegador ainda não tem (ficheiros recentes, ficheiros de tema, ficheiros de dispositivos de fixação da peça e a biblioteca desses dispositivos, e algumas exportações, como o ficheiro de inspeção Agie, o DXF de perfil e os ficheiros de porta-ferramentas) aparecem esbatidos, ou então são recusados com o motivo na linha de estado. Para trabalhos reais, instale uma [versão para computador](@/guide/getting-started/install.md).

## A janela

Os atalhos desta página são escritos com Ctrl. No macOS, prima Cmd em vez disso (Cmd+N, Cmd+O e assim por diante): nesse sistema, o CamCraft associa-os à tecla Command.

- **A barra da aplicação** é a faixa escura no topo da janela. À esquerda, tem o nome CamCraft e os menus **File**, **Edit**, **View**, **Operations**, **Window** e **Help**; depois, as ações rápidas **Save**, **Undo** e **Redo**, o botão **Home** (a página inicial, abaixo) e um separador para o documento aberto, com um botão de fechar. À direita ficam **Donate**, **Feedback**, **Help** e **Settings**. Cada menu é construído a partir da mesma tabela de comandos que o friso, pelo que um comando está num único menu, e uma linha que abre uma caixa de diálogo termina com "…". **Operations** apresenta Setups, Stock e Origin, um submenu para cada secção de operações, Generate, e ainda Simulate, Paths e Deviate. **View** tem o submenu **Panels** (mostrar ou ocultar os painéis de navegador, propriedades, máquinas e AI Chat, configurações de painéis, repor a disposição) e o submenu **Theme** (os temas, **Browse…** e os modos de visão de cores). Quando a janela é demasiado estreita, os menus que não cabem passam para dentro de um menu **More**.
- **O friso** é um cartão abaixo da barra da aplicação. Os seus separadores seguem a ordem do trabalho: **Setup**, um separador para cada secção de operações que a máquina pode executar, **Simulate** e **Post**. Uma máquina de fresagem tem Setup, 2D, 3D, Drill, Multi-axis, Simulate e Post; um torno tem Setup, Drill, Turn, Simulate e Post. Abrir uma operação seleciona o separador da respetiva secção. Cada grupo tem o nome por baixo dos botões (no separador Setup, File, Setup, Edit e View; num separador de secção, Create, Toolpath, Inspect e Output; em Simulate, Playback, Stock e View; em Post, Output e File). Clique no nome de um grupo para abrir um menu com todos os comandos do grupo. Numa janela com pelo menos 800 pontos de altura, os botões têm etiquetas; numa janela mais baixa, a linha mostra apenas ícones, e a descrição de cada botão indica o comando. Numa janela estreita, os botões ficam mais estreitos, depois um grupo recolhe-se num único botão e, por fim, no menu **»** no final da linha; nenhum comando é eliminado. As teclas Left e Right alternam entre os separadores.
  - **Setup:** o grupo File tem {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importar um modelo, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (um projeto, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) e **Save As** (Ctrl+Shift+S). O grupo Setup tem {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (a deslocação do zero peça) e {{ <icon name="tools" /> }} **Tools**. O grupo Edit tem **Undo** (Ctrl+Z) e **Redo** (Ctrl+Y). O grupo View tem **Panels** e **Theme**. **Panels** mostra ou oculta Browser, Properties, Machines e AI Chat. **Panel setups...** guarda disposições de painéis; **Reset layout** repõe a disposição predefinida.
  - **O modo de máquina** (Fresagem, Torneamento, Fresagem-torneamento) é um único botão à esquerda da linha de separadores. Clique nele e depois numa linha para mudar de espaço de trabalho.
  - **Os separadores de operação** dependem do modo de máquina. A fresagem tem **2D**, **3D**, **Drill** e **Multi-axis**; um torno tem **Turn**. O grupo Create apresenta as operações. Clique com o botão direito numa operação para a afixar (até quatro itens afixados). O grupo Toolpath tem {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) e **Delete**. Inspect tem {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) e {{ <icon name="act-frame-all" /> }} **Frame** (F). Output tem **Post** (Ctrl+P).
  - Um separador de secção mostra as suas operações numa linha. Se o separador for demasiado estreito, as últimas recolhem-se atrás de uma entrada **More** que apresenta todas elas. Uma operação esbatida indica o motivo na sua descrição.
  - **Simulate:** reproduza a trajetória do utensílio com **Simulate**, compare a matéria-prima maquinada com **Deviate**, mostre **Paths** ou use **Frame** para enquadrar a cena.
  - **Post:** {{ <icon name="act-post" /> }} **Post** escreve o programa; **Save** e **Save As** guardam o projeto.
  - **Search commands** é o campo na extremidade direita da linha de separadores. Prima **S** (quando nenhum campo de texto estiver a receber o teclado) ou clique nele, escreva parte de um nome, de um separador, de um grupo ou de um caminho de menu e prima Enter ou clique numa linha para executar o comando, seja qual for o separador em que se encontra. Um comando que não pode ser executado neste momento aparece esbatido na lista.
  - **Fold** recolhe o friso até à linha de separadores, para que a vista ganhe a linha de comandos; **Open** volta a mostrá-lo. O CamCraft mantém a escolha para o próximo arranque.
- **O navegador** apresenta o documento: {{ <icon name="tree-part" /> }} modelos, {{ <icon name="tree-setup" /> }} preparações com a respetiva {{ <icon name="tree-stock" /> }} matéria-prima, {{ <icon name="tree-machine" /> }} máquina, {{ <icon name="act-post" /> }} pós-processador, {{ <icon name="tree-fixture" /> }} dispositivos de fixação da peça e {{ <icon name="tools" /> }} ferramentas, e as {{ <icon name="tree-op-group" /> }} operações.
  - Cada linha de operação tem uma palavra de estado: **current**, **never** (ainda não gerada), **stale**, **review**, **refused** (o pós-processador recusa-a) ou **blocked**. Uma linha sem alertas ou com aviso mostra a sua palavra no final da linha; uma linha stale ou review, ou uma com avisos, apresenta também uma marca de aviso. Uma linha refused ou blocked, ou uma cuja geração falhou, apresenta uma marca de erro e um botão "Show ... in Issues" (com o nome da operação) no lugar da palavra. O botão abre o cartão Issues na linha correspondente, onde o motivo é indicado. O texto apresentado ao passar o rato começa com a palavra de estado e o tipo da operação, e contém os avisos da linha.
  - As linhas recolhem-se com as respetivas setas, e o olho numa linha oculta-a ou mostra-a. O botão de opção numa linha de preparação torna-a a preparação ativa. Arraste uma operação para alterar a ordem do programa: largar nos 30 por cento superiores de uma linha coloca-a antes dessa linha, e largar no restante coloca-a depois.
  - O teclado funciona na árvore: as teclas de seta percorrem as linhas, Left e Right recolhem e expandem, Enter abre uma linha tal como um clique, e F2 muda o nome de um grupo de modelos.
  - As ferramentas do documento ficam na janela **Tool library** - a célula Tools do friso ou o menu View deste navegador: apresenta todas as ferramentas e abre, edita e elimina uma delas. Sob uma preparação, **Tools in this setup** apresenta as ferramentas que as operações da preparação utilizam, com os respetivos números de ferramenta.
  - A linha Machine mostra **not set** com uma marca de aviso quando a preparação não tem máquina; um clique abre a página da máquina.
  - Enquanto o programa não tiver nenhuma operação, uma sugestão no rodapé do navegador mostra "Setup first: machine, stock and work zero, then the operations in program order." (Primeiro a preparação: máquina, matéria-prima e ponto zero da peça, depois as operações pela ordem do programa.)
  - O mesmo estado, a contagem de avisos e a contagem de recusas do pós-processador aparecem na faixa Properties, nas pílulas, na linha do navegador e na linha de estado. Uma operação que o pós-processador recusa nunca mostra "OK" nem "up to date" (atualizada).
- **O painel de propriedades** mostra a página daquilo que selecionou. Para uma ferramenta, mostra as definições dessa ferramenta; a navegação pela biblioteca de ferramentas é feita na janela separada **Tool library** (consulte [Ferramentas](@/guide/set-up/tools.md)).
- **A janela de visualização** mostra o modelo, a matéria-prima, as trajetórias do utensílio e a simulação. É o espaço que os cartões do navegador e das propriedades deixam livre, e é desenhada por baixo deles. Não tem barra de separadores.
- **As mensagens** aparecem como pequenas notificações no canto inferior direito da janela de visualização. Uma mensagem comum desaparece após alguns segundos; uma recusa ou um aviso permanece até que o feche. Um pós-processamento recusado e uma importação falhada também permanecem no cartão **Issues**.
- **A barra de estado**, na parte inferior, mostra três indicadores à direita: as **unidades**, a **deslocação do zero peça** que o pós-processador da preparação utiliza (por exemplo G54, ou `preset 1` num pós-processador Heidenhain) e o **pós-processador**. Passe o rato sobre um indicador para ler o que é. A barra não mostra uma contagem de operações. **Regenerate all stale** é executado em segundo plano com um cartão de progresso e **Cancel**, e a janela continua utilizável.

### Cartões, recolhimentos e pílulas

O navegador, o painel de propriedades e os outros painéis são cartões com cantos arredondados, um pequeno espaço entre eles e uma sombra suave. A área de trabalho funciona sobre o anfitrião de painéis do SolidCraft: pode abrir, fechar, recolher, redimensionar, empilhar e colocar a flutuar um cartão, e guardar a disposição como uma configuração de painéis (**View > Panels**). As configurações de painéis guardadas por uma versão mais antiga são convertidas quando são carregadas. Uma configuração que não pode ser convertida é recusada, com uma mensagem que indica o nome dela, e a disposição predefinida mantém-se; o carregamento nunca reescreve o ficheiro guardado, pelo que uma versão mais antiga continua a conseguir lê-lo.

Recolha um cartão lateral e ele permanece no seu lugar sob a forma da faixa de cabeçalho: a pega, o título com o seu estado em texto e uma seta de expansão, no topo da sua coluna e com a largura do cartão aberto. O resto da coluna fica para a vista. Um clique na seta volta a abrir o cartão no mesmo lugar e com o mesmo tamanho. Um clique ou um arrastamento numa faixa recolhida não seleciona nem orbita na vista. O recolhimento é um estado de apresentação: não é um comando e não acrescenta nada ao Undo.

### Na janela de visualização

- **A pílula Display**, na parte inferior central, é a barra de ferramentas da janela de visualização. Contém **Display** e, por predefinição, os controlos de vista: as vistas frontal, superior, direita e isométrica, orbitar, deslocar, zoom e ajuste de tudo. As trajetórias do utensílio e o botão de alternância da estrutura de arame não estão na barra predefinida. Mostre as trajetórias do utensílio com **Paths** no grupo Inspect do friso e escolha o aspeto de estrutura de arame no menu Display, em **Display mode**. Pode voltar a colocar os dois botões na barra. Clique com o botão direito na barra de ferramentas, ou abra **Settings > Viewport toolbar**, para adicionar um botão (outras vistas, projeção, trajetórias do utensílio, estrutura de arame, Generate, Simulate, Post), remover um, mover um para a esquerda ou para a direita, ou repor os botões predefinidos. A barra comporta até 12 botões. A escolha é guardada para si, não no projeto. As outras ferramentas (Mover, Rodar, selecionar através, Orbitar, Deslocar, Zoom, eixos globais, projeção) estão no menu Display, no grupo **Tools** no topo do mesmo. Numa vista estreita, a pílula reduz-se apenas ao botão Display, e o respetivo menu apresenta os botões da barra de ferramentas como linhas. Permanece visível até uma vista com 128 pontos de largura e 260 pontos de altura; abaixo disso, a vista não mostra a pílula nem a bússola de vista.
- **Measure features** (uma linha do grupo **Look at** no menu Display, a tecla **I** ou **Measure** em Search commands) abre o painel **Measure**. A linha fica assinalada enquanto a ferramenta está ativa; escolha-a ou prima **I** novamente para fechar a ferramenta. Clique numa face, numa aresta ou num ponto de uma peça, da matéria-prima ou de um dispositivo de fixação da peça: uma seleção lê o respetivo elemento (a altura, a área e a normal de uma face, o diâmetro e a profundidade de um furo, o comprimento de uma aresta, o X Y Z de um ponto), e uma segunda seleção acrescenta dX, dY, dZ, a distância em linha reta e, para duas faces planas paralelas, a folga entre elas. As leituras são dadas no sistema de coordenadas da peça da preparação ativa (a predefinição) ou em World, e indicam o grau de exatidão da grelha do modelo. Medir não altera nada e não acrescenta nenhum passo de anulação. Através de MCP, `measure` fornece as mesmas leituras.
- **A linha de sugestões** sob a pílula indica a entrada ativa. Em repouso, apresenta as ações do rato. Um gesto num ecrã tátil mostra tocar, orbitar com um dedo, deslocar com dois dedos e zoom com os dedos em pinça. Um gesto num painel tátil de precisão mostra deslocar e zoom com os dedos em pinça. A linha também indica o modo da câmara enquanto se arrasta.
- **A legenda de alturas**, no canto superior esquerdo, apresenta as alturas da operação aberta, cada uma com a sua cor e o seu valor. Uma altura Z aparece na vista como um plano. Numa operação rotativa, uma altura que é um raio aparece como um cilindro transparente em torno do eixo de rotação, e o seu valor começa por "R".
- **A legenda Move types**, no canto superior esquerdo, apresenta os tipos de movimento das trajetórias do utensílio que a vista mostra (Feed (avanço), Plunge (mergulho), Rapid (avanço rápido)), cada um com a cor da respetiva trajetória. Aparece quando as trajetórias são mostradas e no separador Simulate. Dá lugar à legenda de alturas enquanto o grupo Heights de uma operação está aberto, pelo que os dois cartões nunca aparecem juntos.
- **As setas de direção** numa trajetória são pequenas setas preenchidas numa segunda cor (azul-petróleo na janela de visualização escura). O seu tamanho mantém-se aproximadamente igual em qualquer nível de zoom, e uma trajetória longa tem uma seta para um troço longo de avanço.
- **A bússola de vista**, no canto superior direito da vista, tem seis pontas de eixo. Clique numa ponta para olhar ao longo desse eixo; clique nela novamente para olhar do lado oposto. **Home** enquadra a cena inteira, e arrastar sobre a bússola orbita a vista. A vista isométrica é o botão **Iso** da barra de ferramentas. Uma legenda por baixo da bússola indica a deslocação do zero peça ativa e a vista.
- **A vista predefinida** olha a partir do lado do operador, de frente e de cima (+X, -Y, +Z).
- A **WCS page** (a página do sistema de coordenadas da peça) indica, no texto apresentado ao passar o rato sobre um botão de um quarto de volta esbatido, por que motivo está esbatido. As linhas Flip X, Flip Y e Flip Z têm o aspeto de botões.

### Aspeto e contraste

A interface utiliza a paleta do SolidCraft, os tipos de letra IBM Plex e a respetiva regra de contraste: nos temas integrados, o texto principal tem um contraste de pelo menos 4.5:1 e os rótulos secundários, de pelo menos 3:1. O separador de operação aberto e os botões primários ativados utilizam um preenchimento de destaque mais escuro para que os seus rótulos cumpram essa regra. A pílula **Donate** é um controlo simples da barra da aplicação, no próprio tom da barra, para que **Generate** continue a ser a única ação principal. Os avisos, os erros e o sucesso mantêm as suas próprias cores. As janelas, as caixas de diálogo e os menus têm um contorno muito fino, cantos mais arredondados e uma sombra, e os controlos de formulário (caixas de verificação, botões, listas pendentes, campos numéricos) são os do kit; um campo numérico do qual saia sem escrever mantém o seu valor exato.

Passe o rato sobre qualquer botão do friso para ler o que faz. Uma operação esbatida indica o motivo na sua descrição, por exemplo "No tool yet - add one (Setup > Tools)" (ainda não há ferramenta: adicione uma) ou "No stock yet - set up stock first (Setup > Stock)" (ainda não há matéria-prima: configure-a primeiro).

Todos os atalhos de teclado e gestos do rato, para Windows, Linux e macOS, estão na página [Teclado e rato](@/guide/getting-started/keyboard-and-mouse.md).

### A página inicial

Quando inicia o CamCraft sem indicar nenhum ficheiro, este reabre o projeto que estava aberto no último encerramento normal, se **Reopen the last project at start** estiver ativado (Settings > Appearance). Caso contrário, mostra a página inicial no lugar dos painéis. A página apresenta os seus projetos recentes, os mais novos primeiro. Clique num projeto para o abrir. Um ficheiro de projeto que já não esteja no local aparece esbatido e marcado como **(missing)**; passe o rato sobre ele para ver onde estava. A página também tem **Open project…**, **New project** e **Back to the project**.

O botão **Home** na barra da aplicação mostra novamente a página em qualquer momento. Prima-o outra vez, ou escolha **Back to the project**, para voltar ao seu documento. A página fecha-se sozinha quando o documento muda, por exemplo quando é aberto um projeto. Se houver alterações não guardadas, abrir um projeto a partir da página pede primeiro confirmação, como acontece em qualquer abertura de projeto. O friso mostra o número da versão quando há espaço.

### Abrir um projeto de exemplo

Um pacote de distribuição inclui projetos de exemplo numa pasta `examples` junto ao programa. Escolha {{ <icon name="file-import" /> }} **Open** no grupo File do separador **Setup**, depois **Open example**, e selecione um projeto. A lista mostra os ficheiros de projeto (`.cc` e `.camproj`) dessa pasta por ordem de nome. Se a pasta não contiver nenhum, a entrada apresenta **No example projects**. A entrada não aparece quando a pasta está em falta nem na versão para navegador. Se houver alterações não guardadas, abrir um exemplo pede primeiro confirmação, como acontece em qualquer abertura de projeto.

### Abrir um ficheiro a partir da linha de comandos

O executável para computador aceita um ficheiro na linha de comandos:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Um ficheiro de modelo é importado; um ficheiro de projeto é aberto. Podem acompanhar o caminho algumas opções. Um ficheiro ilegível, uma extensão desconhecida ou vários caminhos de ficheiro produzem uma mensagem de estado `open refused` e deixam um projeto vazio. Consulte [Linha de comandos](@/guide/automate/cli.md#open-a-file-in-the-window) para ver as extensões suportadas e a diferença em relação à ferramenta sem interface gráfica. Uma abertura sem interface gráfica de um projeto cujo ficheiro de modelo associado mudou desde a última gravação abre o projeto na mesma: o ficheiro alterado é importado novamente, e a abertura não é contada como falhada.

### O que vê depois de abrir um documento

Abrir um documento enquadra a câmara na peça e na matéria-prima abertas, para que orbitar rode em torno da peça e não em torno do alvo da vista anterior. Prima F para voltar a enquadrar em qualquer momento. Num torno, a janela de visualização dispõe o eixo da árvore da esquerda para a direita, com o carro transversal para cima (um mill-turn, que é um torno com ferramentas acionadas, mantém a vista de fresagem). Isto altera apenas a vista, não a deslocação do zero peça nem o programa pós-processado.

### Avisos de atualização

A aplicação para computador consulta o GitHub Releases no arranque, no máximo uma vez em cada 24 horas. Quando encontra uma versão mais recente, **Update available: vX.Y.Z** aparece no friso. Selecione-o para abrir as notas de versão no seu navegador. Para desativar as verificações no arranque, desmarque **Check for updates** em **Settings**.

### Acerca de

**Settings** tem uma secção **Acerca de**: o que é o CamCraft, as ligações do responsável pela manutenção e do repositório, a **Version**, o **Build time** e o **Source commit** da compilação, ligações para os avisos de terceiros e para a licença do CamCraft, e uma lista **Contributors** com nomes de utilizador públicos do GitHub. A lista é armazenada na compilação e é apresentada offline; uma compilação sem ela indica isso. Os bots, o responsável pela manutenção e os nomes de utilizador da lista de exclusão voluntária (opt-out) não são apresentados. O CamCraft é independente da Autodesk, proprietária da marca registada HSMWorks.

### Temas e leitores de ecrã

O friso, as legendas dos seus grupos, os separadores de operação e a árvore do navegador obtêm os tamanhos e as cores do tema, pelo que o texto e os glifos se leem com clareza tanto no Horizon Day como no Teal Night. As linhas do navegador, os respetivos botões de olho e as linhas do menu de contexto têm etiquetas de acessibilidade, para que um leitor de ecrã ou um teste automatizado os possa nomear.

A lista de temas na página **Appearance** de **Settings** tem primeiro **Dark** e **Light**, depois os temas integrados com o aspeto do SolidCraft, como Nord, Gruvbox, Tokyo Night e SolidCraft 95. As listas curtas de temas (**View > Theme** e o botão de tema do friso) terminam em **More themes…**, que abre essa página. Um tema altera as janelas, os menus e os painéis; a vista 3D mantém o fundo de Dark ou Light, pelo que as trajetórias do utensílio, os movimentos e os avisos se leem da mesma forma em todos os temas. **Browse…** carrega um ficheiro de tema no formato do próprio CamCraft ou no formato de tema do SolidCraft. Um tema que o modo de visão de cores ativo não consegue ler é recusado no momento da escolha, com uma mensagem que indica o nome dele ("theme not selected: ..."), e nada muda.

### Espessura de linha e suavização de serrilhado

Abra **Settings** na barra da aplicação e selecione **Graphics** para definir a forma como a área de visualização desenha:

- **Line width** (1, 1.5, 2 ou 3 pt; 1.5 é a predefinição) define a espessura das trajetórias do utensílio, dos planos de altura, dos contornos e dos eixos. Estas linhas têm sempre arestas suaves.
- **Anti-aliasing** (Off, 2x ou 4x; 4x é a predefinição) suaviza as arestas dos modelos e da matéria-prima. 4x utiliza a maior quantidade de memória gráfica; reduza este valor num chip gráfico integrado lento. Um valor que o dispositivo gráfico não disponibiliza é apresentado, mas não pode ser escolhido.

As duas escolhas são mantidas para o próximo arranque.

A janela **Settings** tem uma lista de páginas à esquerda e um campo de pesquisa que encontra uma definição em qualquer página. Uma escolha é apresentada de imediato, mas só é gravada quando clica em **Apply** ou **OK**. **Cancel**, ou Esc, anula todas as alterações e volta aos valores anteriores. **Restore page defaults** repõe as predefinições da página aberta. As definições não entram no histórico de anulação.

## O cartão Issues

O **Issues card** é a janela de informações e erros por baixo da vista. É um cartão do anfitrião de painéis como os outros, pelo que o pode ancorar, recolher e pôr a flutuar. Um esquema novo começa com ele fechado, e um cartão fechado aparece como uma pílula. A sua linha de separadores tem três separadores: **Issues**, com o número de problemas em aberto; **Jobs**, com o número de gerações em execução e em espera; e **Checks**. O cartão abre em Issues.

### Issues

O separador Issues tem uma linha para cada problema em aberto. Cada linha é um cartão de relatório: o título é a causa numa frase, o subtítulo é a palavra que indica o nível (failed, stale, review ou note) e tem um único botão de correção. Expanda uma linha para ver os detalhes; **Copy details** copia a causa completa, e a causa também está no texto apresentado ao passar o rato sobre a linha. O botão **Report** do cartão abre a janela para comunicar um problema. O respetivo botão **Delete** não elimina nada: um problema desaparece quando a sua causa é corrigida, e a linha de estado informa disso. As linhas com falha surgem primeiro, e o número no separador conta todas as linhas.

| A causa | O botão | O que faz |
|---|---|---|
| A ferramenta não é adequada para a operação | **Choose tool** | Abre a página da operação na linha Tool (ferramenta) |
| O pós-processador recusa a operação | **Show warnings** | Abre a página da operação |
| A última geração da operação falhou (um estado Failed armazenado, consulte [Como ler uma recusa](@/guide/reference/refusals.md)) | **Regenerate** | Gera novamente a operação, tal como o respetivo botão Generate |
| Há uma janela **Post refused** aberta | **Show refusal** | Traz essa janela para a frente |
| A trajetória do utensílio está desatualizada | **Regenerate** | Gera novamente a operação, tal como o respetivo botão Generate |
| A operação tem avisos para ler | **Show warnings** | Abre a página da operação |
| A operação tem apenas notas de entrada | **Show warnings** | Abre a página da operação |
| Uma preparação não tem máquina | **Choose machine** | Abre a página Machine dessa preparação |

Uma operação que nunca foi gerada não tem linha; o navegador apresenta-a como **never**. As linhas leem o mesmo estado da operação que o navegador, a faixa Properties e a linha de estado, pelo que os quatro nunca divergem. O cartão é o único local que indica o motivo de uma falha: uma geração que falhou abre o cartão na linha respetiva, e a faixa e a linha do navegador apontam para ela. Uma linha de recusa mantém-se depois de editar o documento e acrescenta "The document has changed since." (o documento foi alterado desde então). A linha desaparece quando um pós-processamento é bem-sucedido, quando fecha a janela **Post refused** ou quando abre ou inicia outro documento.

### Jobs

O separador Jobs tem uma linha para a geração em execução: a operação, o tempo há que está em execução, o quanto já avançou (uma percentagem, ou um passo quando o gerador não indica um total), uma barra e **Cancel**. Cada tarefa em espera também tem uma linha com **Cancel**. O Cancel de uma linha para apenas essa tarefa, e a fila continua; **Cancel generation** na sobreposição da vista continua a parar a tarefa em execução e a descartar a fila. Por baixo delas, o separador apresenta as operações que falharam e as recusadas (cada uma diz "see Issues" (consulte Issues)), uma falha que nenhum estado de operação regista, com a causa completa, e as conclusões recentes, geradas e canceladas. A etiqueta do separador conta separadamente as que falharam e as recusadas, por exemplo "Jobs 0 · 1 failed". Um pós-processamento em execução fica na primeira linha.

### Checks

O separador Checks tem três linhas: **Collision**, **Machine travel** e **Fixture**. Cada uma indica aprovada, reprovada ou não executada. Uma verificação só é aprovada quando todas as operações têm uma trajetória do utensílio atualizada e nada foi encontrado; caso contrário, não foi executada e indica quantas. Sem máquina, as verificações de curso e de dispositivo de fixação da peça não são executadas. A linha Fixture conta os seus corpos. Se não encontrar nenhuma colisão e ignorar um corpo, apresenta **partly checked** e "Not checked: ghost (no geometry to read)." (não verificado: ghost, sem geometria para ler). Uma verificação reprovada aparece na etiqueta do separador ("Checks · 1 failed"). O bloqueio do pós-processamento continua a aplicar-se.

### A pílula Issues

Recolha ou feche o cartão e ele passa a ser a **Issues pill** no canto inferior esquerdo da vista. A pílula apresenta "Issues" (problemas) e, em seguida, um glifo e as contagens em texto, por exemplo "1 failed · 1 note". Uma janela **Post refused** aberta é contada separadamente como "refused" (recusada), pelo que a contagem "failed" (falhas) é igual à das operações que falharam e das recusadas na pílula do navegador. Um clique na pílula volta a abrir o cartão. O botão de fechar da pílula não a limpa ("Issues cannot be cleared" (não é possível limpar os problemas)): os problemas desaparecem quando as suas causas são corrigidas.

<a id="a-first-toolpath"></a>

## Uma primeira trajetória do utensílio

1. **Importe um modelo.** Clique em {{ <icon name="folder-open" /> }} **Model** e escolha um ficheiro STL, OBJ ou STEP. Se uma grelha importada tiver buracos, a página do modelo tem **Repair mesh**, que faz a soldadura de vértices, preenche os buracos e informa o que alterou. As cascas STL e OBJ fechadas com orientação das faces para dentro são viradas para fora na importação, para que as respetivas verificações de sólido utilizem o exterior da peça. Uma casca fechada STEP cuja grelha é gerada com paredes em falta pode ser carregada como **Incomplete** para visualização e preparação. A página dela indica o buraco; todas as operações sobre ela são recusadas no pós-processamento. Volte a exportar um modelo íntegro ou importe um STL; aumentar o limite de facetas não repara paredes em falta.
2. **Defina a matéria-prima.** Clique em {{ <icon name="tree-stock" /> }} **Stock**. A matéria-prima é uma caixa, um cilindro ou uma cópia de um modelo.
3. **Posicione a deslocação do zero peça.** Clique em {{ <icon name="tree-wcs" /> }} **Origin** para definir o sistema de coordenadas da peça (WCS) no qual o programa é escrito.
4. **Adicione uma ferramenta.** Clique em {{ <icon name="tools" /> }} **Tools** e depois em **New tool…**. Preencha o tipo e o tamanho da fresa e escolha **Add tool**. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) para saber mais sobre porta-ferramentas, números de ferramenta e a importação e exportação de bibliotecas `.camtools`.
5. **Adicione uma operação.** Escolha uma num grupo de operações, por exemplo {{ <icon name="op-face" /> }} **Face** no separador **2D**. A respetiva página abre com separadores: Geometry, Heights, Passes, Lead in / Lead out, Feeds (e Machine para alguns tipos). Cada tipo mostra apenas os separadores para os quais tem definições.
6. **Gere.** Clique em {{ <icon name="act-generate" /> }} **Generate** na parte inferior da página. **Apply** confirma as definições editadas sem gerar; **Clear toolpath** remove a trajetória, mas mantém a operação.
7. **Verifique.** Use {{ <icon name="act-simulate" /> }} **Simulate** para reproduzir o programa sobre a matéria-prima e {{ <icon name="tree-stock" /> }} **Deviate** para comparar a matéria-prima maquinada com o modelo.
8. Use {{ <icon name="device-floppy" /> }} **Save** para guardar o projeto (`.cc`) e {{ <icon name="act-post" /> }} para o [pós-processar](@/guide/check-and-post/posting.md).

Mais tarefas: [Fluxos de trabalho comuns](@/guide/getting-started/workflows.md).

Primeiras peças completas, cada uma numa máquina: [A sua primeira peça na router](@/guide/getting-started/first-router-part.md) (um trabalho em chapas numa router) e [A sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md) (maquinagem 3+1 indexada numa Tormach 770MX com um microARC 4). Na mesma máquina, [O seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md) pós-processa e executa em corte em vazio um programa que roda o eixo A durante os movimentos de avanço.

## Anular

Cada alteração ao documento é um comando, pelo que Ctrl+Z e Ctrl+Y (Cmd+Z e Cmd+Y no macOS) percorrem as importações, a matéria-prima, as ferramentas, as definições de operação e as preparações. As mudanças de tema, a movimentação da vista, a passagem do cursor e a posição de reprodução da simulação não fazem parte do histórico.

Antes de importar um modelo, leia [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md): um ficheiro STL ou OBJ não tem unidade, e é fácil não dar por um erro de 25.4 vezes.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
