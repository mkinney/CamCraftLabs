+++
title = "Ferramentas e bibliotecas de ferramentas"
description = "Crie ferramentas, defina porta-ferramentas e números de ferramenta e importe, exporte e partilhe bibliotecas de ferramentas do CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

<a id="create-and-edit-a-tool"></a>

## Criar e editar uma ferramenta

Abra {{ <icon name="tools" /> }} **Tools** à esquerda do friso. Escolha **New...**, depois **New tool…**, dê à ferramenta um nome exclusivo e selecione o respetivo tipo. Introduza os valores de fresa, canelado, encabadouro, porta-ferramenta, velocidade e avanço. Escolha **Add tool** para a guardar.

**Tools** abre a janela separada **Tool library**, e não um painel ancorado. Pode mantê-la aberta ao lado da área de visualização enquanto Properties mostra outro assunto. O antigo separador ancorado Tool library já não existe. **View > Tool library…** também abre a janela. Em **Cutting tools**, escolha **Document** para as ferramentas do trabalho ou **Catalog** para as ferramentas integradas. Os filtros de tipo e de nome de ferramenta aplicam-se a ambas as origens. **My library** mostra os seus próprios componentes de ferramenta (consulte [Componentes e montagens de ferramenta](#tool-components-and-stacks)).

A janela tem um cabeçalho e um rodapé em cada página. O cabeçalho tem o caminho de regresso, o nome da página e os separadores **Cutting tools** e **Holders**. O rodapé mostra uma sugestão e os botões da página: **Close** numa lista, ou **Duplicate**, **More**, **Revert** e **Apply** numa ferramenta aberta. Uma ferramenta nova tem aí **Cancel** e **Add tool**.

**Duplicate** está desativado enquanto o editor contiver um rascunho que não aplicou: os campos da ferramenta, a escolha de um porta-ferramenta ou um contorno de porta-ferramenta Custom, um corpo importado ou reposicionado, ou uma pilha de componentes diferente da armazenada. O texto apresentado ao passar o rato indica cada rascunho com alterações por aplicar. **Apply** efetiva-os todos. Um clique no botão desativado não faz nada e mantém o rascunho. Depois de aplicar o rascunho, Duplicate volta a funcionar. **Export…** e **Save to My tools**, em **More**, ficam à espera pela mesma razão: escrevem a ferramenta armazenada, e não os valores que introduziu.

A lista de ferramentas tem uma linha de cabeçalho com uma caixa de pesquisa, **Search tools**. A pesquisa lê o nome, o tipo, o diâmetro, o porta-ferramenta, o número da ferramenta, o número de peça e o fornecedor. O cabeçalho mostra "N of M tools". A barra à esquerda mostra cada categoria de ferramenta. A lista tem uma coluna **Recipes** e uma coluna **in document**.

Clique no cabeçalho de uma coluna para ordenar a lista: o primeiro clique ordena de A a Z, o seguinte de Z a A, e o terceiro regressa à ordem em que estava apresentada. Os cabeçalhos de **T** a **Recipes** ordenam; as colunas do desenho e das marcas não. A ordenação altera apenas a vista: não altera nenhuma ferramenta e não acrescenta nada ao Undo.

Na lista Document, a coluna **Holder** indica que porta-ferramenta uma ferramenta tem:

| Porta-ferramenta | A ferramenta tem | Comprimento de referência |
|---|---|---|
| Um nome, por exemplo "BT40 ER32 x 115" | um porta-ferramenta da biblioteca | o comprimento de referência mais a saliência |
| **Drawn** | um perfil de porta-ferramenta desenhado | **Unknown** |
| **Body** e um nome de ficheiro | um corpo importado | **Unknown**, ou um travessão para um corpo de torno |
| **Assembly** | uma pilha de componentes | um travessão: abra a ferramenta para ver a respetiva pilha |
| **No holder** | nenhum porta-ferramenta | um travessão |

Um perfil desenhado e um corpo importado não declaram nenhum comprimento de referência, e o CamCraft não o deduz a partir do contorno. Aponte para a célula Holder para ver o que as verificações de colisão utilizam. Para uma ferramenta de fresagem com **No holder**, utilizam o cilindro de porta-ferramenta definido pelas dimensões da ferramenta, e o texto indica o respetivo tamanho.

Para alterar uma ferramenta do documento nesta janela, selecione-a na lista Document e escolha **Edit...**. A ferramenta ocupa toda a janela, com o seu desenho ao lado dos campos; **‹ List** regressa à lista. Os campos estão nas secções **Tool**, **Geometry**, **Holder**, **Cutting data** e **Details** (o grupo de material e os dados de catálogo). Altere os campos e escolha **Apply**: os números, o porta-ferramenta e o nome são um único passo de anulação. Se um deles for recusado, nada é armazenado e todos os valores introduzidos se mantêm. Quando sai da ferramenta por **‹ List**, por outra página ou por **Close**, as suas alterações também são aplicadas. **Revert** descarta-as. A janela mantém o seu próprio rascunho; o que escrever aí não substitui um rascunho separado de Properties. Selecionar uma ferramenta na janela não muda o alvo de Properties.

Uma ferramenta aberta mostra o nome, o número da ferramenta, os canelados, o ângulo de hélice, o material da ferramenta e o corte ao centro. Também mostra a saliência e o comprimento de referência que dela resulta. Uma verificação da gama de aperto avisa quando o encabadouro está fora da gama de aperto do porta-ferramenta. A saliência segue o comprimento da ferramenta fora do porta-ferramenta (canelados e encabadouro em conjunto) até introduzir a sua própria medida. Nunca pode ser superior a esse comprimento: a página indica-o quando uma ferramenta mais curta a reduz. A vista predefinida é um desenho lateral da ferramenta à escala.

Quando adiciona uma ferramenta numa máquina com posições reservadas no armazém de ferramentas, a janela mostra o mesmo número de ferramenta seguinte que **Add tool** atribui. Uma máquina cujas posições de apalpador estejam todas ocupadas recebe uma recusa que indica o que fazer. Se a velocidade de rotação da ferramenta estiver fora da gama do fuso da máquina montada, a janela e a ferramenta MCP `add_tool` avisam de imediato. A verificação da máquina indica a correção: edite a velocidade da ferramenta ou aplique dados de corte.

Pode continuar a selecionar uma ferramenta do documento no navegador para editar as respetivas definições em Properties. **Edit tool shape** abre a janela de forma existente; se Properties mostrar outra ferramenta, passa primeiro para esta ferramenta para a edição da forma. As edições e as importações entram no histórico de anulação. Uma alteração de geometria pode tornar desatualizadas as operações que utilizam a ferramenta. Gere essas operações novamente antes de pós-processar.

A fonte **Catalog** na janela Tool library disponibiliza ferramentas integradas. Escolha **Add** ao lado de uma entrada disponível para a copiar para o documento. A cópia pode depois ser editada. A secção **Details** do editor guarda o grupo de material, o número de peça, o fornecedor, o revestimento e as notas; o ângulo de hélice está na secção **Geometry**. Acompanham a ferramenta num projeto e numa biblioteca. A importação faz corresponder as ferramentas pelo nome, e não pelo número de peça.

Um macho de roscar guarda o seu sentido (mão). O editor de machos tem uma caixa de verificação **Left-hand tap**. A sugestão da linha indica que um pós-processador que não declare `leftHandTapping` recusa este macho no pós-processamento. As ferramentas mais antigas são à direita. O pós-processador Haas escreve uma roscagem rígida à esquerda como G74 sob M04. Nenhum dos outros pós-processadores integrados escreve um ciclo de roscagem à esquerda, pelo que o CamCraft recusa neles um macho à esquerda no pós-processamento, antes de ser escrito qualquer ficheiro NC. A mensagem indica o nome da operação: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. O código gerado para machos à direita não se altera. O sentido acompanha a ferramenta nos projetos, nas bibliotecas de ferramentas e na anulação.

Uma ferramenta de corte também guarda o seu sentido (mão). Cada tipo de ferramenta que faz rodar um fuso tem uma linha **Left-hand cutter (M4)**. Uma ferramenta de corte à esquerda produz `M4` no pós-processamento. Um pós-processador que não consiga inverter o fuso recusa uma ferramenta de corte à esquerda, indicando o nome dela, na criação e no pós-processamento. Uma mudança do sentido torna desatualizadas as operações que utilizam a ferramenta. Um projeto com uma ferramenta de corte à esquerda necessita da versão 83 ou posterior do ficheiro de projeto.

Escolha **Edit tool shape** para abrir `Tool shape: <name>`. A biblioteca de porta-ferramentas vem primeiro, seguida dos separadores **Body** e **Profile**. As importações de corpo e os perfis desenhados são editados aí; Properties mantém as definições da ferramenta. **Close** fecha a janela de forma e mantém a ferramenta.

A pré-visualização lateral desenha as faixas do porta-ferramenta utilizadas pela verificação de colisão. Para um porta-ferramenta predefinido da máquina que não tenha alterado, inclui o cilindro paramétrico conservador que as verificações utilizam como limite mínimo. A vista 3D do corpo aparece enquanto um botão Pick está ativo para selecionar uma ponta ou um eixo.

A pré-visualização 3D da janela Tool library desenha canelados helicoidais em cada ferramenta com uma parte de corte: as fresas de topo reto, de topo esférico e toroidais, a fresa cónica (de chanfro), as fresas para rasgos de chaveta, para ranhuras em T, em rabo de andorinha e do tipo chupa-chupa, a fresa de forma, as fresas de roscar, a broca helicoidal e o macho de roscar. O número de canelados e o ângulo de hélice vêm da ferramenta. As ferramentas de torno, o apalpador, o elétrodo e as ferramentas de feixe e de fio mantêm um modelo de revolução simples. Os canelados são apenas uma imagem: as verificações de colisão, de invasão (gouge) e do Verify, a simulação e as trajetórias do utensílio mantêm o envelope de revolução completo da ferramenta. Um tema atribui cores ao porta-ferramenta, ao encabadouro e aos canelados com as chaves `tool_model_holder`, `tool_model_shank` e `tool_model_flute`.

Um **Waterjet nozzle** é um tipo de ferramenta para máquinas de jato de água (consulte [Tipos de máquina](@/guide/check-and-post/machines.md)).

**As fresas para ranhuras em T, para rasgos de chaveta e em rabo de andorinha** fazem o corte de um contradesmolde, com uma operação [Slot Undercut (contradesmolde em ranhura)](@/guide/operations/operations-2d.md#slot-undercut). O diâmetro é o da cabeça, o comprimento dos canelados é a altura da cabeça, e o diâmetro e o comprimento do encabadouro são os do pescoço. Uma fresa em rabo de andorinha tem também um **Flank angle**, o ângulo entre a face inferior e o flanco, e um **Corner radius**, o raio do canto da ponta. A cabeça tem a largura máxima no equador desse canto, um raio de canto acima da ponta; um raio de canto de 0 é um canto vivo. A geometria do contradesmolde, as verificações de invasão (gouge) e a simulação da matéria-prima leem o raio de canto, e o editor de ferramentas mostra-o.

Uma **Lollipop cutter** tem uma cabeça esférica sobre um pescoço mais estreito. O diâmetro é o da esfera. O comprimento da ranhura indica onde o pescoço deixa a esfera, e não a altura da esfera: a esfera continua até um diâmetro acima da ponta. Uma esfera de 10 mm com um pescoço de 4 mm aceita um comprimento da ranhura de 5 mm até cerca de 9.583 mm (nove vírgula quinhentos e oitenta e três milímetros); um comprimento da ranhura de 10 mm é recusado. O diâmetro e o comprimento do encabadouro são os do pescoço, e a fresa indicada tem de conter a esfera inteira. As verificações de invasão (gouge) e a simulação da matéria-prima avaliam a esfera inteira.

**Centre cutting** indica se a fresa pode mergulhar no material. Defina esta opção de acordo com a especificação da ferramenta real. As ferramentas de torneamento também têm definições de orientação ou de canto referenciado por toque. Estas descrevem o ponto referenciado por toque na máquina; consulte [Torneamento](@/guide/operations/operations-turning.md).

### Ferramentas de torno do catálogo

As cinco ferramentas de torno do catálogo integrado (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` e `TD-1732-60`) indicam metal duro como material da ferramenta, pelo que as sugestões de dados de corte funcionam para elas. `TN-1600-0R8` começa a 2500 rpm, o que está dentro do limite do fuso da Tormach 15L Slant-PRO, pelo que uma primeira operação Facing (faceamento) nessa máquina é pós-processada.

## Dados de corte para madeira e plásticos

No separador **Feeds** de uma operação, abra **Cutting data** e selecione **Workpiece material**. As opções incluem **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** e **HDPE**. A lista tem também o metal **Copper (C11000)**, com as suas próprias linhas de dados de corte. Indique também **Tool material** e **Flutes** da ferramenta. A sugestão mostra a velocidade de corte, o avanço por dente, a rotação do fuso em rpm e o avanço. **Apply suggestion** escreve a rotação do fuso e o avanço como uma única alteração que pode ser anulada; antes, aplique ou reverta quaisquer outras edições na página da operação.

Por exemplo, para um bolsão em contraplacado com uma fresa de topo de metal duro, selecione Plywood, Carbide e o número real de canelados da fresa. Leia as rpm e o avanço sugeridos e quaisquer notas sobre limites da máquina antes de aplicar. As tabelas de materiais para router utilizam o diâmetro da fresa para escolher o avanço por dente. Um limite do fuso altera as rpm sugeridas e recalcula o avanço a essas rpm para manter o avanço por dente; a leitura indica quando o faz. Estas são sugestões iniciais: confira-as com as especificações da fresa e da máquina.

A falta do material, do material da ferramenta ou do número de canelados produz **No suggestion** com o motivo. Forneça o dado indicado; o CamCraft não tenta adivinhá-lo. O grupo **Cutting data** do editor de ferramentas tem também **Add material row** para guardar as suas próprias rpm e o seu próprio avanço para cada material. **Apply** guarda essas linhas. Um material repetido, ou um valor de rpm ou de avanço não positivo, é recusado com uma mensagem que indica o nome da ferramenta. As linhas e a escolha do material acompanham o projeto.

## Receitas

Na janela Tool library, a secção **Cutting data** de uma ferramenta aberta contém uma receita para cada material da peça. Uma receita é a velocidade de rotação do fuso e o avanço da ferramenta para esse material. A secção explica isto na parte superior. A linha do material da matéria-prima tem uma estrela. Cada linha mostra também a velocidade de corte e o avanço por dente que resultam da respetiva velocidade de rotação e do respetivo avanço.

- **Add material…** adiciona uma linha para um material para o qual a ferramenta não tem nenhuma linha.
- **Suggest feeds and speeds** preenche uma linha a partir das tabelas de dados de corte (avanços e velocidades).
- **Copy recipes from tool…** copia as linhas de outra ferramenta.

Escolha **Apply** para manter as linhas. Confira cada valor sugerido com as especificações da fresa e da máquina.

<a id="holders-and-profiles"></a>

## Porta-ferramentas e perfis

Uma ferramenta de fresagem sem corpo personalizado utiliza o cilindro do porta-ferramenta definido pelo respetivo diâmetro e comprimento. O separador **Profile** do editor disponibiliza **Draw holder** e **Draw cutter**. Um perfil personalizado de porta-ferramenta é uma tabela de posições axiais, raios e raios de arco opcionais. Escolha **Apply profile** para o guardar. **Draw cutter** edita o contorno da fresa, do pescoço e do encabadouro; escolha **Apply cutter** para guardar esse contorno.

A **Holder library**, abaixo do perfil do porta-ferramenta, disponibiliza porta-ferramentas integrados BT30, BT40, CAT40, Tormach TTS e de encabadouro cilíndrico. Selecione **Library holder**, defina o comprimento de referência e a projeção e escolha **Apply holder**. O comprimento de referência vai da linha de referência do fuso até ao nariz do porta-ferramenta. A projeção vai da ponta da ferramenta até ao nariz do porta-ferramenta. O seletor verifica se o encabadouro da ferramenta se ajusta à fixação selecionada. A ferramenta guarda o porta-ferramenta aplicado pelo nome que tem na biblioteca, e as Properties mostram o diâmetro e o comprimento do porta-ferramenta dessa entrada. A tabela do perfil mostra o respetivo contorno. Se editar um ponto e escolher **Apply profile**, o porta-ferramenta passa a ser um perfil personalizado.

O porta-ferramenta da biblioteca é uma referência: o nome da entrada, o comprimento de referência e a projeção acompanham a ferramenta. Assim, uma entrada corrigida na biblioteca chega às ferramentas que a referem pelo nome. Uma entrada desconhecida ou um ajuste inválido é recusado, com uma mensagem que indica o respetivo nome; o CamCraft não o substitui por outro porta-ferramenta. Aplicar um contorno inalterado mantém a referência. Editar um ponto torna-o personalizado.

**Alteração de ficheiro incompatível:** as referências a porta-ferramentas exigem a versão 70 ou posterior do formato de projeto e a versão 4 ou posterior de `.camtools`. As versões anteriores do programa que só suportam a versão 69 do projeto ou a versão 3 da biblioteca de ferramentas recusam estes ficheiros mais recentes. Uma cópia desenhada antiga é carregada como um perfil personalizado com o mesmo contorno. Um cilindro antigo de porta-ferramenta mantém as suas próprias dimensões; nenhum dos dois é convertido silenciosamente numa referência à biblioteca.

A biblioteca de porta-ferramentas tem agora mais cones e porta-ferramentas:

- Porta-ferramentas HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 e ISO30 para router, cada um com porta-pinças ER e porta-ferramentas Weldon de fixação lateral. Cada cone HSK é também uma interface de fuso que um ficheiro de máquina pode indicar pelo nome.
- Porta-ferramentas BT50 e CAT50 com narizes ER e Weldon.
- Porta-ferramentas SK50 (ER16 a ER50, Weldon) e porta-pinças ER50 nos cones BT40, CAT40, SK40, BT50, CAT50 e SK50.
- Mandris de aperto térmico DIN 69882-8 em todos os cones, exceto TTS, HSK-A125 e HSK-E25. O seletor agrupa-os numa única entrada "<taper> Shrink", por exemplo "HSK-A100 Shrink".
- Mandris hidráulicos de expansão no HSK-A63, para furos de 6 a 32 mm. O seletor mostra uma única linha, "HSK-A63 Hydraulic". O corpo é desenhado como um único cilindro reto mais largo do que o mandril real, pelo que a verificação erra para o lado seguro.
- Pinças ER integradas de ER11 a ER40. Um mandril ER integrado, uma pinça e uma ferramenta maciça integrada formam uma pilha de ferramenta.

O separador **Holders** da janela da biblioteca de ferramentas abre a página **Holders**. A respetiva caixa de pesquisa, **Search taper, clamp, size or name**, lê o cone, a fixação, um tamanho e o nome. Os porta-ferramentas da biblioteca estão numa secção recolhível para cada cone; os seus próprios porta-ferramentas estão numa lista separada. Clique num porta-ferramentas, ou prima Enter ou Space na linha em foco, para ver os dados dele e as ferramentas que o utilizam. Um porta-ferramentas integrado não pode ser editado. Escolha **Copy as user holder** para criar um porta-ferramentas que possa editar. Um porta-ferramentas de utilizador abre num formulário: cone, fixação, gama de fixação, comprimento de referência e diâmetros. Um desenho mostra o nariz do fuso e a gama de encabadouros. **Apply** atualiza, num único passo de anulação, cada ferramenta que utiliza o porta-ferramentas. O CamCraft recusa uma edição que quebre o ajuste de uma ferramenta e indica o nome da ferramenta.

No formulário, **Body diameter** é a parte de aço mais larga do corpo abaixo do rebordo. Só um porta-ferramentas de aperto térmico permite editá-lo: um corpo ER ou Weldon é tão largo como o nariz, por isso, nesse caso, edite **Nose diameter**. **Largest diameter** é só de leitura e mostra o valor do desenho: o rebordo ou o corpo, o que for mais largo. Um porta-ferramentas de aperto térmico cujo corpo é coberto pelo rebordo não pode ser relido com um corpo menor do que o seu aço: o formulário e a ferramenta MCP `edit_user_holder` recusam-no, indicando o nome dele, ou o porta-ferramentas abre no editor de componentes.

**Export…** escreve os porta-ferramentas de utilizador do documento num ficheiro de porta-ferramentas (`.camcomponents`). **Import…** lê um ficheiro desse tipo e adiciona os respetivos porta-ferramentas como porta-ferramentas de utilizador do documento, num único passo de anulação. As ferramentas MCP `export_holders` e `import_holders` fazem o mesmo.

O formulário de um porta-ferramentas de utilizador também permite editar o contorno ponto a ponto. **Edit outline…** abre a grelha **Outline points**: uma linha para cada ponto, com **Height** e **Radius** em mm, e um ícone de caixote do lixo para o remover. **Add point** adiciona uma linha, e **Cancel outline** rejeita a edição. Cada célula aceita um comprimento de 0 a 1000 mm; um valor que não seja um comprimento, ou que esteja fora dessa gama, é recusado com o nome da célula (por exemplo "Point 3 radius must be from 0 to 1000 mm") e não altera nada. Os dois pontos no eixo, e qualquer ponto cuja remoção deixaria menos de três, não têm caixote do lixo. **Apply outline** também aceita um valor que ainda esteja a escrever; é um único passo de anulação e atualiza cada ferramenta que utiliza o porta-ferramentas. **Import model (STEP)…** obtém o contorno de um ficheiro `.step` ou `.stp`. Para um porta-ferramentas que fixa (uma pinça ER, um furo Weldon ou um furo de aperto térmico), o contorno tem de cobrir o porta-ferramentas desde a face do nariz até à linha de referência, e nesse troço o raio dele tem de ser maior do que o raio do maior encabadouro que o porta-ferramentas fixa. Um contorno ou corpo STEP que fique dentro do furo que ele fixa é recusado, e a mensagem identifica-o pelo nome, com a altura e o raio, e nada é aplicado. Os dois botões ficam desativados enquanto os campos tiverem alterações não aplicadas.

Verifique as dimensões com o conjunto real. Uma entrada da biblioteca não mede o porta-ferramentas instalado na sua máquina.

<a id="imported-and-modular-tool-bodies"></a>

## Corpos de ferramenta importados e modulares

Adicione a ferramenta antes de importar um corpo. Em **Body**, escolha **Import body…** e selecione um modelo STEP, STL ou OBJ de porta-ferramentas ou de conjunto. Para uma ferramenta de fuso, defina **Tool axis (model direction, tip to spindle)** e **Tip offset (model origin above the tip)**. **Pick tip** e **Pick axis** podem posicioná-los a partir da pré-visualização. Escolha **Apply body** para guardar o posicionamento. Orbitar, fazer zoom e efetuar seleções alteram a pré-visualização até à aplicação.

Um porta-ferramentas de torneamento utiliza as direções radial e do fuso e um ponto de ponta no sistema de coordenadas de torneamento. Uma barra de mandrilar pode escolher o sistema de coordenadas do seu corpo. Verifique a pré-visualização e quaisquer definições da zona da pastilha antes de aplicar o corpo.

Um corpo importado pode conter várias peças modulares. A secção **Assembly** apresenta cada peça e os respetivos sistemas de coordenadas com nome. Escolha **Attach piece…** para adicionar um adaptador ou uma unidade de fixação em STEP, STL ou OBJ. Os campos **Target CSYS** e **Piece CSYS** em branco solicitam um acoplamento automático entre um par único `MCS` e `CSW` da ISO 13399. Para resolver um acoplamento ambíguo, escolha **Target piece** e introduza os nomes dos dois sistemas de coordenadas. A lista de peças utiliza índices que começam em zero. **Remove** remove uma peça como uma alteração que pode ser anulada; não pode remover a última peça.

STL e OBJ não contêm sistemas de coordenadas STEP com nome. Se a montagem automática não tiver sistemas de coordenadas adequados, utilize modelos STEP adequados com nomes ou as opções de posicionamento explícito disponíveis através de [MCP](@/guide/automate/mcp.md). O CamCraft recusa acoplamentos em falta ou ambíguos em vez de adivinhar. O corpo combinado é guardado com o projeto e a biblioteca de ferramentas.

**Clear body** remove um corpo aplicado. Uma ferramenta de fresagem volta então ao cilindro do seu porta-ferramentas. Uma ferramenta de torneamento sem corpo não tem um porta-ferramentas avaliado. Leia os avisos da operação e as [recusas](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Componentes e pilhas de ferramenta

Uma ferramenta pode ser construída a partir de componentes: por exemplo, um porta-ferramentas, uma pinça e um corpo de fresa, ou um porta-ferramentas de torno e uma pastilha. A lista de componentes que constrói uma ferramenta é a sua pilha de componentes. O documento contém uma tabela de componentes partilhados. A edição de um componente atualiza, num único passo de anulação, cada ferramenta que o utiliza, e as operações dessas ferramentas passam a Stale. O CamCraft recusa, indicando o nome, a eliminação de um componente utilizado por uma ferramenta, bem como uma pilha cujas peças não se ajustam.

O CamCraft lê códigos de pastilha ISO 1832 e códigos de porta-ferramentas ISO 5608. Verifica se uma pastilha se ajusta ao assento de um porta-ferramentas e se um encabadouro se ajusta a um acoplamento. Cada incompatibilidade tem um motivo identificado.

Na janela Tool library:

- O separador **Tool** mostra a **Component stack** da ferramenta. **Apply stack** aplica-a como um único passo de anulação. **Detach to standalone tool** mantém a ferramenta sem as ligações aos componentes.
- A pilha mostra o comprimento de referência, o diâmetro de corte e o raio de canto de toda a pilha. **Swap** coloca uma peça que se ajusta no lugar de outra peça, num único passo de anulação.
- A origem de dados **My library** mostra a sua biblioteca de componentes e a tabela de componentes do documento. **Show compatible parts** mostra apenas as peças que se ajustam à peça selecionada.
- O editor de componentes edita o nome, o código da pastilha e o comprimento de referência do porta-ferramentas. O respetivo botão **Apply** atualiza, num único passo de anulação, cada ferramenta construída a partir da peça.

As fresas de faceamento e as fresas de topo de pastilhas intercambiáveis com vários assentos obtêm todo o registo da ferramenta a partir dos componentes do documento: canelados, comprimento da ranhura, corte central, material da ferramenta e linhas de dados de corte. Uma única edição da pastilha partilhada atualiza cada ferramenta desse tipo.

Uma barra de mandrilar num casquilho VDI com furo redondo ou Weldon também constrói uma ferramenta de torneamento. A pilha assenta na estação axial, a orientação é derivada da mão do assento e da pastilha, e a barra apoia-se no batente do furo que o casquilho declara, ou fica no balanço declarado para ela. O balanço é o valor **Stick-out** da linha da barra: a distância da face do nariz do furo até ao ponto de corte. Também funciona num furo passante sem batente; nesse caso, um batente declarado apenas limita a profundidade a que a barra pode chegar. Um balanço declarado prevalece sobre o batente do furo, e um adaptador num furo também pode declarar um. Os valores da pilha mostram o balanço e a respetiva razão em relação ao diâmetro da barra. As faixas de distância de segurança são lidas nos corpos de toda a pilha, casquilho e barra em conjunto, com a barra no balanço declarado. Um balanço igual ou inferior a 0, que não deixe nenhum encabadouro dentro do furo ou que empurre o encabadouro para além do batente do furo é recusado com uma mensagem que indica o nome. Um furo que não segue o eixo do casquilho, um bloco VDI e uma pilha em que um componente tem corpo de torno e outro não tem nenhum são recusados com uma mensagem que indica o nome; consulte [Como ler uma recusa](@/guide/reference/refusals.md).

O CamCraft também avisa, sem bloquear nada, quando uma barra ou um adaptador num furo redondo ou Weldon fica saliente mais de 4 x o diâmetro do seu encabadouro (D), ou quando menos de 3 x D do seu encabadouro está apertado no furo. Estes são os limites recomendados que o CamCraft indica para uma barra de mandrilar de aço. A pilha mostra o aviso (por exemplo "overhang 4.6 x D exceeds 4 x D"), e a resposta MCP `get_tool_assembly` fornece uma lista `warnings` nesse assento. Um encabadouro sem diâmetro conhecido não recebe qualquer aviso. Verifique os limites reais do fabricante da barra para a sua barra.

Uma ferramenta de torneamento pode ser montada a partir de um porta-ferramenta de torno ou de uma barra de mandrilar e de uma pastilha. A **Component stack** disponibiliza os porta-ferramentas de torno e as pastilhas que se ajustam a eles. Mostra o raio de ponta, a orientação e o círculo inscrito. A pilha fornece a ponta referida ao centro do raio, a orientação (1 a 8), o raio de ponta e um único corpo de distância de segurança para toda a pilha. Uma edição da pastilha atualiza todas as ferramentas que a utilizam.

O projeto guarda a sua tabela de componentes e a pilha de componentes de cada ferramenta (versão 84 do ficheiro de projeto). Os seus próprios componentes estão na biblioteca de componentes do utilizador, `components.camcomponents`, junto aos porta-ferramentas integrados e às ferramentas iniciais. **Save to My library** adiciona-lhe um componente. Uma alteração na biblioteca só entra num projeto quando escolhe **Sync from library**, o que constitui um único passo de anulação. Abrir um projeto nunca aplica, por si só, uma alteração da biblioteca.

A biblioteca de componentes também guarda, como entradas opcionais, os dados de um componente enquanto fresa de fresagem e os dados de trabalho de uma pastilha. **Sync from library** copia para o documento os valores que a entrada da biblioteca indica, através da mesma edição de componente e num único passo de anulação em conjunto com as ferramentas que dependem dele. Uma entrada de biblioteca mais antiga que omita um campo mantém o valor do documento. A biblioteca continua a recusar um corpo de torno e um registo de grelha.

**My library** apresenta "My library is empty" e indica o caminho onde o primeiro guardar irá criar o ficheiro, até que esse ficheiro exista. **Change location…** nessa linha abre um seletor de pastas e move **My library** para uma pasta à sua escolha; **Default location** repõe a localização predefinida. A escolha mantém-se após reiniciar. O CamCraft verifica primeiro a nova pasta: um caminho relativo, uma pasta inexistente ou um ficheiro de biblioteca nela que não possa ser lido são recusados com "My library location not changed: ..." e a localização antiga mantém-se. Uma nova pasta sem ficheiro de biblioteca recebe uma cópia das suas próprias entradas; o ficheiro antigo não é alterado.

**Body from file…** no editor de componentes define o corpo de um componente a partir de um ficheiro STEP, STL ou OBJ, como um único passo de anulação no qual todas as ferramentas montadas a partir do componente são novamente derivadas. Escolha o avaliador do corpo, Spindle ou Lathe. Um ficheiro STEP traz os seus próprios sistemas de coordenadas ISO 13399; para um ficheiro STL ou OBJ, o grupo **Mesh body** recebe um nome, uma origem, um eixo Z e um eixo X para cada sistema de coordenadas (**Add frame**, **Remove frame**). O grupo mostra o nome do ficheiro armazenado e os sistemas de coordenadas como texto só de leitura. Uma recusa aparece na linha de erro do editor com o prefixo "mesh body not set:". Uma edição manual do corpo elimina o registo do ficheiro. Na versão para navegador, o botão está desativado, tal como **Attach piece…**.

Os agentes utilizam os mesmos comandos através de `list_tool_components` e das outras ferramentas do [MCP](@/guide/automate/mcp.md).

## Receitas de tocha de plasma

Uma tocha de plasma pode ter receitas de dados de corte para um material e uma espessura exata de chapa grossa. Uma receita armazena o avanço de corte, a largura do corte e, opcionalmente, dados de perfuração e de altura. Os projetos, as bibliotecas de ferramentas e as definições de ferramenta MCP preservam estas linhas. A página da ferramenta preserva-as, mas ainda não as mostra como linhas de material simples nem disponibiliza um editor de receitas.

A receita armazenada ainda não altera a operação nem o programa pós-processado. Consulte [Receitas de tocha armazenadas](@/guide/operations/operations-plasma.md#stored-torch-recipes) para ver os campos, a validação e os limites atuais.

## Importação e exportação

**Export library…** grava todas as ferramentas do documento num ficheiro `.camtools`, numa tabela de ferramentas `.csv` do Tormach PathPilot ou numa biblioteca `.TCM` do Hurco WinMax (selecionado pelo filtro ou pela extensão ao guardar). Se o nome de ficheiro escolhido não tiver extensão, o CamCraft adiciona `.camtools`. O formato nativo é JSON com `format: "camcraft-tools"`, um `version`, `units: "mm"` e uma matriz `tools` de registos `{name, definition}`. A gravação seleciona a versão exigida pelos dados de ferramenta armazenados; uma biblioteca com referências a porta-ferramentas exige, no mínimo, a versão 4. Uma biblioteca com uma ferramenta de corte à esquerda exige a versão 7. A versão 8 inclui componentes de ferramenta e pilhas de ferramenta. A importação adiciona os componentes de ferramenta no mesmo passo de anulação e reutiliza um componente com o mesmo conteúdo. Recusa um componente diferente com o mesmo id. Os comprimentos em `.camtools` permanecem em milímetros mesmo quando a visualização utiliza polegadas. Os números de ferramenta do comando pertencem ao documento e não são armazenados nas definições `.camtools`.

**Import library…** aceita ficheiros `.camtools` ou `.json` neste formato nativo, tabelas de ferramentas de fresadora `.csv` do Tormach PathPilot e bibliotecas de ferramentas `.TCM` do Hurco WinMax. Também aceita uma matriz JSON simples de registos `{name, definition}`, como as ferramentas listadas por `get_job` do MCP. Uma extensão `.json`, por si só, não torna compatível uma biblioteca de fornecedor. Os formatos de biblioteca do Fusion e do HSMWorks não são suportados.

Escolha o modo de importação antes de abrir o ficheiro:

| Modo | Efeito |
| --- | --- |
| **Add (rename duplicates)** | Mantém as ferramentas existentes. Ignora uma ferramenta idêntica. Muda o nome de uma ferramenta diferente com um nome já utilizado para `Name (2)` e, depois, para o sufixo livre seguinte. |
| **Update same-named** | Atualiza no próprio lugar as ferramentas com nomes correspondentes. Mantém os respetivos números no comando e as referências das operações. Adiciona os nomes novos. |
| **Replace library** | Atualiza os nomes correspondentes e adiciona os nomes novos. Remove as ferramentas do documento ausentes do ficheiro, a menos que uma operação utilize uma delas. |

**Import tool holders** (em **Settings > Tools and import**; o menu **Import…** tem uma ligação para esta opção) determina se os corpos importados acompanham as ferramentas. Está assinalada por predefinição e é memorizada como preferência do utilizador. No modo Add, desmarcá-la adiciona registos de ferramenta sem corpo. No modo Update ou Replace, desmarcá-la mantém o porta-ferramenta já existente no documento; um ficheiro sem corpo também mantém esse porta-ferramenta. O porta-ferramenta mantido tem de ter ajuste com a ferramenta que está a ser importada. Uma alteração num corpo importado pode tornar operações desatualizadas.

A mesma secção da aplicação para computador tem uma linha **cadmpeg program**: o caminho completo do conversor cadmpeg para ficheiros CAD nativos. Deixe-a vazia para procurar no PATH. Um caminho tem de ser absoluto; um caminho recusado é indicado na linha de estado e não altera nada. Ainda nenhum formato nativo é convertido através dele.

O ficheiro inteiro e a importação planeada são verificados antes de qualquer alteração. Uma importação é um único passo de anulação. O resultado indica que ferramentas foram adicionadas, tiveram o nome mudado, foram ignoradas, atualizadas, substituídas ou removidas, e que porta-ferramentas chegaram. Consulte [CLI](@/guide/automate/cli.md) e [MCP](@/guide/automate/mcp.md) para a troca de dados sem interface gráfica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabelas de ferramentas da máquina (Tormach PathPilot e Hurco WinMax)

O CamCraft importa e exporta tabelas de ferramentas do comando, para que os números e diâmetros das ferramentas no seu trabalho correspondam aos da sua máquina ou do seu simulador sem ter de voltar a escrever cada linha.

### Tormach PathPilot (.csv)

**Trazer ferramentas do PathPilot para o CamCraft:**

1. No comando PathPilot (ou no PathPilot Hub), abra o separador **Offsets** e escolha **Export**.
2. Escreva um nome de ficheiro e guarde o ficheiro `.csv`. Numa máquina, copie o ficheiro para uma pen USB a partir do separador **File**.
3. No CamCraft, faça corresponder as unidades do documento (**mm** ou **Inches**) às unidades da sua máquina PathPilot (ou passe `"units"` nas chamadas MCP/script).
4. Abra **Tool library**, escolha um modo de importação (utilize **Replace library** se for substituir um conjunto de ferramentas existente que partilhe os números `T`) e escolha **Import library…** para selecionar o ficheiro `.csv`.

O CamCraft lê, de cada linha preenchida, o número da ferramenta (1–1000), o diâmetro, a descrição e os marcadores opcionais (`R:` raio de canto, `loc:` comprimento da ranhura, `<n>FL` número de canelados, material e o número `[part]` da Tormach). Mantém o campo `Description` do PathPilot como nome da ferramenta e ignora as posições de ferramenta vazias. Os valores `Z offset` do PathPilot são valores provisórios da máquina e não são tratados como saliência da ferramenta; os valores negativos de `Max RPM` (como `-2.0` num apalpador) são marcadores, não velocidades de rotação. Complete no CamCraft os campos em falta, como os canelados, o comprimento da ranhura, as velocidades e os avanços e a geometria do porta-ferramenta, antes de gerar as trajetórias do utensílio.

**Enviar ferramentas do CamCraft para o PathPilot Hub ou para a máquina:**

1. Atribua a cada ferramenta o número de comando que pretende emitir no pós-processamento (`1`–`1000`). No pós-processamento, o CamCraft escreve esses números de ferramenta do comando como `T<n>` (e as compensações do comprimento da ferramenta como `H<n>`).
2. Em **Tool library**, escolha **Export library…** e guarde com a extensão `.csv` (utilizando as unidades do documento que correspondem à sua máquina PathPilot ou ao perfil do Hub). O CamCraft escreve a linha de cabeçalho obrigatória `Mill Tool Table` e as colunas `Tool number,Description,Z offset,Diameter,...` com as compensações do comprimento da ferramenta a zero.
3. No PathPilot ou no PathPilot Hub, abra o separador **Offsets**, escolha **Import** e selecione o ficheiro `.csv` exportado, para que o simulador ou a máquina tenha os mesmos números e diâmetros de ferramenta que o seu programa `.nc` pós-processado. Antes de cortar, faça o toque das ferramentas ou introduza no comando as compensações do comprimento da ferramenta em Z.

### Hurco WinMax (.TCM)

**Import library…** também lê bibliotecas de ferramentas XML `.TCM` do Hurco WinMax, preservando os números de ferramenta, os nomes, os diâmetros, o número de canelados, os comprimentos de canelado e de ferramenta, os ângulos, os raios de ponta, os passos de rosca, os nomes dos fabricantes e `AbsoluteGaugeLength` (como comprimento de referência do porta-ferramenta). Os códigos `ToolType` da Hurco são mapeados estritamente para os tipos de ferramenta do CamCraft; qualquer tipo de ferramenta do WinMax para o qual o CamCraft não tenha um tipo correspondente (como fresas para rasgos de chaveta, de rabo de andorinha, de arredondamento de cantos ou de rebaixamento posterior) é recusado, com indicação do nome, em vez de ser adivinhado.

**Export library…** com a extensão `.TCM` escreve XML UTF-8 com BOM e finais de linha CRLF que contém apenas os campos de geometria da ferramenta geridos pelo CamCraft. Os dados de estado do comando (`UsedTime`, `Flags`, `GeometryFlags` e os índices de compensação do apalpador) são omitidos, para que a importação no WinMax não reponha a zero a vida útil da ferramenta nem os dados do apalpador. A aceitação, por um comando WinMax 9.01, dos ficheiros `.TCM` parciais exportados ainda tem de ser verificada na máquina.

O que o ficheiro indica como `AbsoluteGaugeLength` depende do porta-ferramenta da ferramenta:

| Porta-ferramenta | `AbsoluteGaugeLength` |
| --- | --- |
| Sem corpo de porta-ferramenta | O comprimento do porta-ferramenta da ferramenta, conforme introduzido na ferramenta |
| Porta-ferramenta da biblioteca (escolhido, ou o predefinido da máquina) | O comprimento de referência da biblioteca |
| Corpo de porta-ferramenta de torno (uma barra de brocar) | O comprimento do porta-ferramenta da ferramenta, conforme introduzido na ferramenta |
| Perfil de porta-ferramenta desenhado, corpo de porta-ferramenta importado, pilha de componentes | Nenhum ficheiro: a exportação recusa a ferramenta |

Um porta-ferramenta desenhado ou importado, ou uma pilha de componentes, não declara um comprimento de referência, e não se sabe o que um comando WinMax faz com uma ferramenta a que falte o elemento. A exportação recusa uma ferramenta assim, indicando o nome dela, e não escreve nenhum ficheiro. Exporte-a para `.camtools`, que mantém o porta-ferramenta completo.

A exportação também recusa uma ferramenta cujo diâmetro de porta-ferramenta o ficheiro não consegue guardar: a importação dá a uma ferramenta com comprimento de referência um porta-ferramenta com o dobro do diâmetro do encabadouro, no mínimo 20 mm. Um porta-ferramenta mais largo, como um porta-ferramenta da biblioteca, é recusado, com indicação do nome; utilize `.camtools` para o manter.

## Numeração de ferramentas

**Tool number** define o número da ferramenta no comando da máquina. Zero significa a posição da ferramenta na lista de ferramentas do documento, a começar em um. Um número explícito tem de estar entre 1 e 99999. Uma máquina pode indicar um limite inferior do comando (`tooling.max_tool_number`, consulte [Máquinas](@/guide/check-and-post/machines.md)); todos os pós-processadores recusam um número de ferramenta acima desse limite. O número da ferramenta fornece a palavra `T` emitida no programa e o número da compensação do comprimento da ferramenta, quando o pós-processador o utiliza. As ferramentas importadas de uma tabela `.csv` do PathPilot ou `.TCM` da Hurco mantêm os números de comando do ficheiro (`T<n>`), e a importação é um único passo que pode ser anulado.

Duas ferramentas diferentes não podem utilizar o mesmo número explícito. Uma verificação posterior, no pós-processamento, também deteta um conflito entre um número explícito e um número automático dado pela posição na lista. A verificação aplica-se às ferramentas utilizadas em cada máquina, incluindo as ferramentas utilizadas por preparações diferentes nessa máquina. Antes do pós-processamento, atribua números distintos que correspondam à tabela de ferramentas da máquina real.

## Recusas comuns

| Mensagem ou condição | Ação |
| --- | --- |
| `the document has no tools to export` | Adicione uma ferramenta antes de exportar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versão não suportada ou unidades não suportadas | Utilize um ficheiro `.camtools`, `.csv` do PathPilot ou `.TCM` da Hurco válido. Mantenha intacta a linha 1 do PathPilot. |
| Uma ferramenta aparece duas vezes, não tem nome ou tem tamanhos inválidos | Corrija o registo indicado. Os tamanhos têm de ser finitos e válidos para o tipo de ferramenta. |
| O tipo de ferramenta da Hurco não tem um tipo de ferramenta no CamCraft | Remova ou converta o tipo de ferramenta da Hurco não suportado que é indicado (por exemplo, rasgo de chaveta, rabo de andorinha ou rebaixamento posterior). |
| `tool number T<n> is already '<other>'s` | Utilize o modo **Replace library** ou renumere primeiro a ferramenta do documento que está em conflito. |
| `nothing to import` | Todas as ferramentas importadas já correspondem ao documento. Não é necessária nenhuma alteração. |
| `replace would remove tool` | Mantenha essa ferramenta na biblioteca ou atribua outra ferramenta à operação indicada. |
| Um corpo mantido ou importado não encaixa | Corrija as dimensões ou o posicionamento da ferramenta e do corpo. A importação não aplica nada. |
| Uma restrição de montagem (mate) está em falta ou é ambígua | Forneça os referenciais necessários e selecione os sistemas de coordenadas indicados do alvo e da peça. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Utilize o pós-processador Haas, que escreve um macho de roscar esquerdo como G74. Em cada um dos outros pós-processadores, utilize um macho de roscar direito ou faça a rosca de outra forma. |
| `would both post as T` | Atribua números de comando distintos às duas ferramentas indicadas. |

Estas verificações não substituem a medição, uma tabela de ferramentas da máquina correta nem a [validação do programa na máquina](@/guide/fundamentals/proving-out.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
