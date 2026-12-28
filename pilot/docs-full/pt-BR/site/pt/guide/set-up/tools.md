+++
title = "Ferramentas e bibliotecas de ferramentas"
description = "Crie ferramentas, defina porta-ferramentas e números de ferramenta e importe, exporte e compartilhe bibliotecas de ferramentas do CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

<a id="create-and-edit-a-tool"></a>

## Criar e editar uma ferramenta

Abra {{ <icon name="tools" /> }} **Tools** à esquerda da faixa de opções. Escolha **New...**, depois **New tool…**, dê à ferramenta um nome exclusivo e selecione o tipo dela. Insira os valores de fresa, canelado, encabadouro, porta-ferramenta, velocidade de rotação e avanço. Escolha **Add tool** para salvá-la.

**Tools** abre a janela separada **Tool library**, e não um painel encaixado. Você pode mantê-la aberta ao lado da área de visualização enquanto Properties mostra outro assunto. A antiga aba encaixada Tool library não existe mais. **View > Tool library…** também abre a janela. Em **Cutting tools**, escolha **Document** para as ferramentas do trabalho ou **Catalog** para as ferramentas integradas. Os filtros de tipo e de nome de ferramenta se aplicam às duas origens. **My library** mostra seus próprios componentes de ferramenta (veja [Componentes e montagens de ferramenta](#tool-components-and-stacks)).

A janela tem um cabeçalho e um rodapé em cada página. O cabeçalho tem o caminho de volta, o nome da página e as abas **Cutting tools** e **Holders**. O rodapé mostra uma dica e os botões da página: **Close** em uma lista, ou **Duplicate**, **More**, **Revert** e **Apply** em uma ferramenta aberta. Uma ferramenta nova tem ali **Cancel** e **Add tool**.

**Duplicate** fica desabilitado enquanto o editor contém um rascunho que você não aplicou: os campos da ferramenta, a escolha de um porta-ferramenta ou um contorno de porta-ferramenta Custom, um corpo importado ou reposicionado, ou uma pilha de componentes diferente da armazenada. O texto exibido ao passar o mouse indica cada rascunho com alterações não aplicadas. **Apply** efetiva todos eles. Um clique no botão desabilitado não faz nada e mantém o rascunho. Depois que você aplica o rascunho, Duplicate volta a funcionar. **Export…** e **Save to My tools**, em **More**, aguardam pelo mesmo motivo: eles gravam a ferramenta armazenada, não os valores que você digitou.

A lista de ferramentas tem uma linha de cabeçalho com uma caixa de pesquisa, **Search tools**. A pesquisa lê o nome, o tipo, o diâmetro, o porta-ferramenta, o número da ferramenta, o número de peça e o fornecedor. O cabeçalho mostra "N of M tools". A barra à esquerda mostra cada categoria de ferramenta. A lista tem uma coluna **Recipes** e uma coluna **in document**.

Clique no cabeçalho de uma coluna para ordenar a lista: o primeiro clique ordena de A a Z, o seguinte de Z a A, e o terceiro volta à ordem em que estava listada. Os cabeçalhos de **T** a **Recipes** ordenam; as colunas do desenho e das marcas não. A ordenação muda apenas a vista: não altera nenhuma ferramenta e não acrescenta nada ao Undo.

Na lista Document, a coluna **Holder** informa qual porta-ferramenta uma ferramenta tem:

| Porta-ferramenta | A ferramenta tem | Comprimento de referência |
|---|---|---|
| Um nome, por exemplo "BT40 ER32 x 115" | um porta-ferramenta da biblioteca | o comprimento de referência mais o balanço |
| **Drawn** | um perfil de porta-ferramenta desenhado | **Unknown** |
| **Body** e um nome de arquivo | um corpo importado | **Unknown**, ou um traço para um corpo de torno |
| **Assembly** | uma pilha de componentes | um traço: abra a ferramenta para ver a pilha dela |
| **No holder** | nenhum porta-ferramenta | um traço |

Um perfil desenhado e um corpo importado não informam nenhum comprimento de referência, e o CamCraft não deduz um a partir do contorno. Aponte para a célula Holder para ver o que as verificações de colisão usam. Para uma ferramenta de fresagem com **No holder**, elas usam o cilindro de porta-ferramenta definido pelas dimensões da ferramenta, e o texto informa o tamanho dele.

Para alterar uma ferramenta do documento nesta janela, selecione-a na lista Document e escolha **Edit...**. A ferramenta ocupa a janela inteira, com o desenho dela ao lado dos campos; **‹ List** volta para a lista. Os campos ficam nas seções **Tool**, **Geometry**, **Holder**, **Cutting data** e **Details** (o grupo de material e os dados de catálogo). Altere os campos e escolha **Apply**: os números, o porta-ferramenta e o nome formam um único passo de desfazer. Se um deles for recusado, nada é armazenado e cada valor digitado permanece. Quando você sai da ferramenta por **‹ List**, por outra página ou por **Close**, suas alterações também são aplicadas. **Revert** as descarta. A janela mantém o próprio rascunho; digitar nela não sobrescreve um rascunho separado de Properties. Selecionar uma ferramenta na janela não muda o alvo de Properties.

Uma ferramenta aberta mostra o nome, o número da ferramenta, os canelados, o ângulo de hélice, o material da ferramenta e o corte central. Ela também mostra o balanço e o comprimento de referência que resulta dele. Uma verificação da faixa de fixação avisa quando o encabadouro está fora da faixa de fixação do porta-ferramenta. O balanço acompanha o comprimento da ferramenta fora do porta-ferramenta (canelados e encabadouro juntos) até você digitar a sua própria medida. Ele nunca pode ser maior que esse comprimento: a página avisa quando uma ferramenta mais curta o reduz. A vista padrão é um desenho lateral da ferramenta em escala.

Quando você adiciona uma ferramenta em uma máquina com posições reservadas no magazine, a janela mostra o mesmo próximo número de ferramenta que **Add tool** atribui. Uma máquina cujas posições de apalpador estão todas em uso recebe uma recusa que diz o que fazer. Se a rotação da ferramenta estiver fora da faixa do fuso da máquina montada, a janela e a ferramenta MCP `add_tool` avisam imediatamente. A verificação da máquina indica a correção: edite a rotação da ferramenta ou aplique dados de corte.

Você ainda pode selecionar uma ferramenta do documento no navegador para editar as configurações dela em Properties. **Edit tool shape** abre a janela de forma existente; se Properties mostrar outra ferramenta, primeiro passa para esta ferramenta para a edição da forma. As edições e importações entram no histórico de desfazer. Uma alteração de geometria pode tornar desatualizadas as operações que usam a ferramenta. Gere essas operações novamente antes de pós-processar.

A fonte **Catalog** na janela Tool library oferece ferramentas integradas. Escolha **Add** ao lado de um item disponível para copiá-lo para o documento. A cópia pode então ser editada. A seção **Details** do editor armazena o grupo de material, o número de peça, o fornecedor, o revestimento e as observações; o ângulo de hélice fica na seção **Geometry**. Eles acompanham a ferramenta em um projeto e em uma biblioteca. A importação faz a correspondência das ferramentas pelo nome, não pelo número de peça.

Um macho armazena o seu sentido (mão). O editor de macho tem uma caixa de seleção **Left-hand tap**. A dica da linha diz que um pós-processador que não declara `leftHandTapping` recusa este macho no pós-processamento. As ferramentas mais antigas são à direita. O pós-processador Haas grava um rosqueamento rígido à esquerda como G74 sob M04. Nenhum dos outros pós-processadores integrados grava um ciclo de rosqueamento à esquerda; por isso, o CamCraft recusa neles um macho à esquerda no pós-processamento, antes que qualquer arquivo NC seja gravado. A mensagem cita o nome da operação: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. A saída à direita não muda. O sentido acompanha a ferramenta em projetos, bibliotecas de ferramentas e no desfazer.

Uma ferramenta de corte também armazena o seu sentido (mão). Cada tipo de ferramenta que gira um fuso tem uma linha **Left-hand cutter (M4)**. Uma ferramenta de corte à esquerda gera `M4` no pós-processamento. Um pós-processador que não consegue inverter o fuso recusa uma ferramenta de corte à esquerda, citando o nome dela, na criação e no pós-processamento. Uma mudança do sentido torna desatualizadas as operações que usam a ferramenta. Um projeto com uma ferramenta de corte à esquerda exige a versão de arquivo de projeto 83 ou posterior.

Escolha **Edit tool shape** para abrir `Tool shape: <name>`. A biblioteca de porta-ferramentas vem primeiro, seguida das abas **Body** e **Profile**. As importações de corpo e os perfis desenhados são editados ali; Properties mantém as configurações da ferramenta. **Close** fecha a janela de forma e mantém a ferramenta.

A pré-visualização lateral desenha as faixas do porta-ferramenta usadas pela verificação de colisão. Para um porta-ferramenta padrão da máquina que você não alterou, ela inclui o cilindro paramétrico conservador que as verificações usam como limite mínimo. A vista 3D do corpo aparece enquanto um botão Pick está ativado para selecionar uma ponta ou um eixo.

A pré-visualização 3D da janela Tool library desenha canais helicoidais em cada ferramenta com uma parte de corte: as fresas de topo reto, de topo esférico e toroidais, a fresa cônica (de chanfro), as fresas para rasgo de chaveta, para rasgo em T, rabo de andorinha e tipo pirulito, a fresa de forma, as fresas de roscar, a broca helicoidal e o macho. O número de canais e o ângulo de hélice vêm da ferramenta. As ferramentas de torno, o apalpador, o eletrodo e as ferramentas de feixe e de fio mantêm um modelo de revolução simples. Os canais são apenas uma imagem: as verificações de colisão, de invasão (gouge) e do Verify, a simulação e as trajetórias da ferramenta mantêm o envelope de revolução completo da ferramenta. Um tema colore o porta-ferramenta, a haste e os canais com as chaves `tool_model_holder`, `tool_model_shank` e `tool_model_flute`.

Um **Waterjet nozzle** é um tipo de ferramenta para máquinas de jato de água (consulte [Tipos de máquina](@/guide/check-and-post/machines.md)).

**Fresas para rasgo em T, para rasgo de chaveta e rabo de andorinha** fazem o corte de um rebaixo, com uma operação [Slot Undercut (rebaixo em ranhura)](@/guide/operations/operations-2d.md#slot-undercut). O diâmetro é o da cabeça, o comprimento de corte é a altura da cabeça, e o diâmetro e o comprimento da haste são os do pescoço. Uma fresa rabo de andorinha também tem um **Flank angle**, o ângulo entre a face inferior e o flanco, e um **Corner radius**, o raio do canto da ponta. A cabeça tem a largura máxima no equador desse canto, um raio de canto acima da ponta; um raio de canto 0 é um canto vivo. A geometria do rebaixo, as verificações de invasão (gouge) e a simulação da matéria-prima leem o raio de canto, e o editor de ferramentas o mostra.

Uma **Lollipop cutter** tem uma cabeça esférica sobre um pescoço mais estreito. O diâmetro é o da esfera. O comprimento de corte indica onde o pescoço deixa a esfera, não a altura da esfera: a esfera continua até um diâmetro acima da ponta. Uma esfera de 10 mm com um pescoço de 4 mm aceita um comprimento de corte de 5 mm a cerca de 9.583 mm (nove vírgula quinhentos e oitenta e três milímetros); um comprimento de corte de 10 mm é recusado. O diâmetro e o comprimento da haste são os do pescoço, e a fresa informada deve conter a esfera inteira. As verificações de invasão (gouge) e a simulação da matéria-prima avaliam a esfera inteira.

**Centre cutting** informa se a fresa pode mergulhar no material. Defina essa opção conforme a especificação da ferramenta real. As ferramentas de torneamento também têm configurações de orientação ou de canto referenciado por toque. Elas descrevem o ponto referenciado por toque na máquina; consulte [Torneamento](@/guide/operations/operations-turning.md).

### Ferramentas de torno do catálogo

As cinco ferramentas de torno do catálogo integrado (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` e `TD-1732-60`) informam metal duro como material da ferramenta, por isso as sugestões de dados de corte funcionam para elas. `TN-1600-0R8` começa em 2500 rpm, o que está dentro do limite do fuso da Tormach 15L Slant-PRO, portanto uma primeira operação Facing (faceamento) nessa máquina é pós-processada.

## Dados de corte para madeira e plásticos

Na aba **Feeds** de uma operação, abra **Cutting data** e selecione **Workpiece material**. As opções incluem **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** e **HDPE**. A lista também tem o metal **Copper (C11000)**, com as próprias linhas de dados de corte. Informe também **Tool material** e **Flutes** da ferramenta. A sugestão mostra a velocidade de corte, o avanço por dente, a rotação do fuso em rpm e o avanço. **Apply suggestion** grava a rotação do fuso e o avanço como uma única alteração que pode ser desfeita; antes, aplique ou reverta quaisquer outras edições na página da operação.

Por exemplo, para um bolsão em compensado com uma fresa de topo de metal duro, selecione Plywood, Carbide e o número real de canais da fresa. Leia o rpm e o avanço sugeridos e as eventuais notas sobre limites da máquina antes de aplicar. As tabelas de materiais para router usam o diâmetro da fresa para escolher o avanço por dente. Um limite do fuso altera o rpm sugerido e recalcula o avanço nesse rpm para manter o avanço por dente; a leitura informa quando faz isso. Estas são sugestões iniciais: confira-as com as especificações da fresa e da máquina.

A falta do material, do material da ferramenta ou do número de canais produz **No suggestion** com o motivo. Forneça o dado indicado; o CamCraft não tenta adivinhá-lo. O grupo **Cutting data** do editor de ferramentas também tem **Add material row** para armazenar o seu próprio rpm e avanço para cada material. **Apply** salva essas linhas. Um material repetido, ou um rpm ou avanço não positivo, é recusado com uma mensagem que cita o nome da ferramenta. As linhas e a escolha do material acompanham o projeto.

## Receitas

Na janela Tool library, a seção **Cutting data** de uma ferramenta aberta contém uma receita para cada material da peça. Uma receita é a velocidade de rotação do fuso e o avanço da ferramenta para esse material. A seção explica isso na parte superior. A linha do material da matéria-prima tem uma estrela. Cada linha também mostra a velocidade de corte e o avanço por dente que resultam da sua velocidade de rotação e do seu avanço.

- **Add material…** adiciona uma linha para um material para o qual a ferramenta não tem linha.
- **Suggest feeds and speeds** preenche uma linha a partir das tabelas de dados de corte.
- **Copy recipes from tool…** copia as linhas de outra ferramenta.

Escolha **Apply** para manter as linhas. Confira cada valor sugerido com as especificações da fresa e da máquina.

<a id="holders-and-profiles"></a>

## Porta-ferramentas e perfis

Uma ferramenta de fresagem sem corpo personalizado usa o cilindro do porta-ferramenta definido pelo diâmetro e comprimento dele. A aba **Profile** do editor oferece **Draw holder** e **Draw cutter**. Um perfil personalizado de porta-ferramenta é uma tabela de posições axiais, raios e raios de arco opcionais. Escolha **Apply profile** para armazená-lo. **Draw cutter** edita o contorno da fresa, do pescoço e da haste; escolha **Apply cutter** para armazenar esse contorno.

A **Holder library**, abaixo do perfil do porta-ferramenta, oferece porta-ferramentas integrados BT30, BT40, CAT40, Tormach TTS e de haste cilíndrica. Selecione **Library holder**, defina o comprimento de referência e a projeção e escolha **Apply holder**. O comprimento de referência vai da linha de referência do fuso até o nariz do porta-ferramenta. A projeção vai da ponta da ferramenta até o nariz do porta-ferramenta. O seletor verifica se a haste da ferramenta se ajusta à fixação selecionada. A ferramenta armazena o porta-ferramenta aplicado pelo nome dele na biblioteca, e as Properties mostram o diâmetro e o comprimento do porta-ferramenta dessa entrada. A tabela do perfil mostra o contorno dele. Se você editar um ponto e escolher **Apply profile**, o porta-ferramenta passa a ser um perfil personalizado.

O porta-ferramenta da biblioteca é uma referência: o nome da entrada, o comprimento de referência e a projeção acompanham a ferramenta. Assim, uma entrada corrigida na biblioteca chega às ferramentas que a citam pelo nome. Uma entrada desconhecida ou um ajuste inválido é recusado, e a mensagem o identifica pelo nome; o CamCraft não o substitui por outro porta-ferramenta. Aplicar um contorno inalterado mantém a referência. Editar um ponto o torna personalizado.

**Alteração de arquivo incompatível:** as referências a porta-ferramentas exigem o formato de projeto versão 70 ou posterior e `.camtools` versão 4 ou posterior. Versões anteriores do programa que suportam apenas a versão 69 do projeto ou a versão 3 da biblioteca de ferramentas recusam esses arquivos mais novos. Uma cópia desenhada antiga é carregada como um perfil personalizado com o mesmo contorno. Um cilindro antigo de porta-ferramenta mantém as próprias dimensões; nenhum dos dois é convertido silenciosamente em uma referência à biblioteca.

A biblioteca de porta-ferramentas agora tem mais cones e porta-ferramentas:

- Porta-ferramentas HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 e ISO30 para router, cada um com porta-pinças ER e porta-ferramentas Weldon de fixação lateral. Cada cone HSK também é uma interface de fuso que um arquivo de máquina pode indicar pelo nome.
- Porta-ferramentas BT50 e CAT50 com narizes ER e Weldon.
- Porta-ferramentas SK50 (ER16 a ER50, Weldon) e porta-pinças ER50 nos cones BT40, CAT40, SK40, BT50, CAT50 e SK50.
- Mandris de fixação térmica DIN 69882-8 em cada cone, exceto TTS, HSK-A125 e HSK-E25. O seletor os agrupa em uma única entrada "<taper> Shrink", por exemplo "HSK-A100 Shrink".
- Mandris hidráulicos de expansão no HSK-A63, para furos de 6 a 32 mm. O seletor mostra uma única linha, "HSK-A63 Hydraulic". O corpo é desenhado como um único cilindro reto mais largo que o mandril real, de modo que a verificação erra para o lado seguro.
- Pinças ER integradas de ER11 a ER40. Um mandril ER integrado, uma pinça e uma ferramenta maciça integrada formam uma pilha de ferramenta.

A aba **Holders** da janela da biblioteca de ferramentas abre a página **Holders**. A caixa de pesquisa dela, **Search taper, clamp, size or name**, lê o cone, a fixação, um tamanho e o nome. Os porta-ferramentas da biblioteca ficam em uma seção recolhível para cada cone; os seus próprios porta-ferramentas ficam em uma lista separada. Clique em um porta-ferramenta, ou pressione Enter ou Space na linha em foco, para ver os dados dele e as ferramentas que o usam. Um porta-ferramenta integrado não pode ser editado. Escolha **Copy as user holder** para criar um porta-ferramenta que você pode editar. Um porta-ferramenta de usuário abre em um formulário: cone, fixação, faixa de fixação, comprimento de referência e diâmetros. Um desenho mostra o nariz do fuso e a faixa de hastes. **Apply** atualiza cada ferramenta que usa o porta-ferramenta em um único passo de desfazer. O CamCraft recusa uma edição que quebre o ajuste de uma ferramenta e informa o nome da ferramenta.

No formulário, **Body diameter** é a parte de aço mais larga do corpo abaixo da flange. Somente um porta-ferramenta de fixação térmica permite editá-lo: um corpo ER ou Weldon é tão largo quanto o nariz, então edite **Nose diameter** nesse caso. **Largest diameter** é somente leitura e mostra o valor do desenho: a flange ou o corpo, o que for mais largo. Um porta-ferramenta de fixação térmica cujo corpo é coberto pela flange não pode ser relido com um corpo menor que o seu aço: o formulário e a ferramenta MCP `edit_user_holder` o recusam, citando o nome dele, ou o porta-ferramenta abre no editor de componentes.

**Export…** grava os porta-ferramentas de usuário do documento em um arquivo de porta-ferramentas (`.camcomponents`). **Import…** lê um arquivo desse tipo e adiciona os porta-ferramentas dele como porta-ferramentas de usuário do documento, em um único passo de desfazer. As ferramentas MCP `export_holders` e `import_holders` fazem o mesmo.

O formulário de um porta-ferramenta de usuário também permite editar o contorno ponto a ponto. **Edit outline…** abre a grade **Outline points**: uma linha para cada ponto, com **Height** e **Radius** em mm, e uma lixeira para removê-lo. **Add point** adiciona uma linha, e **Cancel outline** descarta a edição. Cada célula aceita um comprimento de 0 a 1000 mm; um valor que não seja um comprimento, ou que esteja fora dessa faixa, é recusado com o nome da célula (por exemplo "Point 3 radius must be from 0 to 1000 mm") e não altera nada. Os dois pontos no eixo, e qualquer ponto cuja remoção deixaria menos de três, não têm lixeira. **Apply outline** também aceita um valor que você ainda está digitando; é um único passo de desfazer e atualiza cada ferramenta que usa o porta-ferramenta. **Import model (STEP)…** obtém o contorno de um arquivo `.step` ou `.stp`. Para um porta-ferramenta que fixa (uma pinça ER, um furo Weldon ou um furo de fixação térmica), o contorno deve cobrir o porta-ferramenta desde a face do nariz até a linha de referência, e nesse trecho o raio dele deve ser maior que o raio da maior haste que o porta-ferramenta fixa. Um contorno ou corpo STEP que fique dentro do furo que ele fixa é recusado, e a mensagem o identifica pelo nome, com a altura e o raio, e nada é aplicado. Os dois botões ficam desativados enquanto os campos tiverem alterações não aplicadas.

Confira as dimensões com o conjunto real. Uma entrada da biblioteca não mede o porta-ferramenta instalado na sua máquina.

<a id="imported-and-modular-tool-bodies"></a>

## Corpos de ferramenta importados e modulares

Adicione a ferramenta antes de importar um corpo. Em **Body**, escolha **Import body…** e selecione um modelo STEP, STL ou OBJ de porta-ferramenta ou de conjunto. Para uma ferramenta de fuso, defina **Tool axis (model direction, tip to spindle)** e **Tip offset (model origin above the tip)**. **Pick tip** e **Pick axis** podem posicioná-los a partir da pré-visualização. Escolha **Apply body** para salvar o posicionamento. Orbitar, aplicar zoom e fazer seleções alteram a pré-visualização até a aplicação.

Um porta-ferramenta de torneamento usa as direções radial e do fuso e um ponto de ponta no sistema de coordenadas de torneamento. Uma barra de mandrilar pode escolher o sistema de coordenadas do seu corpo. Confira a pré-visualização e as eventuais configurações da zona da pastilha antes de aplicar o corpo.

Um corpo importado pode conter várias peças modulares. A seção **Assembly** lista cada peça e os sistemas de coordenadas nomeados dela. Escolha **Attach piece…** para adicionar um adaptador ou uma unidade de fixação em STEP, STL ou OBJ. Os campos **Target CSYS** e **Piece CSYS** em branco solicitam um posicionamento automático entre um par único `MCS` e `CSW` da ISO 13399. Para resolver um posicionamento ambíguo, escolha **Target piece** e digite os nomes dos dois sistemas de coordenadas. A lista de peças usa índices que começam em zero. **Remove** remove uma peça como uma alteração que pode ser desfeita; não pode remover a última peça.

STL e OBJ não contêm sistemas de coordenadas STEP nomeados. Se a montagem automática não tiver sistemas de coordenadas adequados, use modelos STEP nomeados adequados ou as opções de posicionamento explícito disponíveis por meio de [MCP](@/guide/automate/mcp.md). O CamCraft recusa posicionamentos ausentes ou ambíguos em vez de adivinhar. O corpo combinado é salvo com o projeto e a biblioteca de ferramentas.

**Clear body** remove um corpo aplicado. Uma ferramenta de fresagem volta então ao cilindro do seu porta-ferramenta. Uma ferramenta de torneamento sem corpo não tem um porta-ferramenta avaliado. Leia os avisos da operação e as [recusas](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Componentes e pilhas de ferramenta

Uma ferramenta pode ser montada a partir de componentes: por exemplo, um porta-ferramenta, uma pinça e um corpo de fresa, ou um porta-ferramenta de torno e uma pastilha. A lista de componentes que monta uma ferramenta é a sua pilha de componentes. O documento mantém uma tabela de componentes compartilhados. A edição de um componente atualiza, em um único passo de desfazer, cada ferramenta que o usa, e as operações dessas ferramentas passam a Stale. O CamCraft recusa, citando o nome, a exclusão de um componente usado por uma ferramenta, bem como uma pilha cujas peças não se ajustam.

O CamCraft lê códigos de pastilha ISO 1832 e códigos de porta-ferramenta ISO 5608. Ele verifica se uma pastilha se ajusta ao assento de um porta-ferramenta e se um encabadouro se ajusta a um acoplamento. Cada incompatibilidade tem um motivo identificado.

Na janela Tool library:

- A aba **Tool** mostra a **Component stack** da ferramenta. **Apply stack** a aplica como um único passo de desfazer. **Detach to standalone tool** mantém a ferramenta sem os vínculos com os componentes.
- A pilha mostra o comprimento de referência, o diâmetro de corte e o raio de canto da pilha inteira. **Swap** coloca uma peça que se ajusta no lugar de outra peça, em um único passo de desfazer.
- A origem de dados **My library** mostra a sua biblioteca de componentes e a tabela de componentes do documento. **Show compatible parts** mostra somente as peças que se ajustam à peça selecionada.
- O editor de componentes edita o nome, o código da pastilha e o comprimento de referência do porta-ferramenta. O botão **Apply** do editor atualiza, em um único passo de desfazer, cada ferramenta montada a partir da peça.

Fresas de faceamento e fresas de topo intercambiáveis com vários assentos obtêm todo o registro da ferramenta a partir dos componentes do documento: canais, comprimento da ranhura, corte central, material da ferramenta e linhas de dados de corte. Uma única edição da pastilha compartilhada atualiza cada ferramenta desse tipo.

Uma barra de mandrilar em uma bucha VDI com furo redondo ou Weldon também forma uma ferramenta de torneamento. A pilha fica na estação axial, a orientação é derivada da mão do assento e da pastilha, e a barra se apoia no batente do furo que a bucha declara, ou fica no balanço declarado para ela. O balanço é o valor **Stick-out** da linha da barra: a distância da face frontal do furo até o ponto de corte. Isso também funciona em um furo passante sem batente; nesse caso, um batente declarado apenas limita a profundidade a que a barra pode chegar. Um balanço declarado prevalece sobre o batente do furo, e um adaptador em um furo também pode declarar um. Os valores da pilha mostram o balanço e a sua razão em relação ao diâmetro da barra. As faixas de distância de segurança são lidas nos corpos da pilha inteira, bucha e barra juntas, com a barra no balanço declarado. Um balanço igual ou menor que 0, que não deixe nenhum encabadouro dentro do furo ou que empurre o encabadouro além do batente do furo é recusado com uma mensagem que o cita pelo nome. Um furo que não segue o eixo da bucha, um bloco VDI e uma pilha em que um componente tem corpo de torno e outro não tem nenhum são recusados com uma mensagem que cita o nome; consulte [Como ler uma recusa](@/guide/reference/refusals.md).

O CamCraft também avisa, sem bloquear nada, quando uma barra ou um adaptador em um furo redondo ou Weldon fica em balanço mais de 4 x o diâmetro do seu encabadouro (D), ou quando menos de 3 x D do seu encabadouro está preso no furo. Esses são os limites recomendados que o CamCraft declara para uma barra de mandrilar de aço. A pilha mostra o aviso (por exemplo "overhang 4.6 x D exceeds 4 x D"), e a resposta MCP `get_tool_assembly` traz uma lista `warnings` nesse assento. Um encabadouro sem diâmetro conhecido não recebe aviso. Verifique os limites reais do fabricante da barra para a sua barra.

Uma ferramenta de torneamento pode ser montada a partir de um porta-ferramenta de torno ou de uma barra de mandrilar e uma pastilha. A **Component stack** oferece os porta-ferramentas de torno e as pastilhas que se ajustam a eles. Ela mostra o raio de ponta, a orientação e o círculo inscrito. A pilha fornece a ponta referida ao centro do raio, a orientação (1 a 8), o raio de ponta e um único corpo de distância de segurança para a pilha inteira. A edição da pastilha atualiza cada ferramenta que a usa.

O projeto salva a sua tabela de componentes e a pilha de componentes de cada ferramenta (versão 84 do arquivo de projeto). Os seus próprios componentes ficam na biblioteca de componentes do usuário, `components.camcomponents`, junto aos porta-ferramentas integrados e às ferramentas iniciais. **Save to My library** adiciona um componente a ela. Uma alteração na biblioteca só entra em um projeto quando você escolhe **Sync from library**, que é um único passo de desfazer. Abrir um projeto nunca aplica por si só uma alteração da biblioteca.

A biblioteca de componentes também guarda, como entradas opcionais, os dados de fresa de fresagem de um componente e os dados de trabalho de uma pastilha. **Sync from library** copia para o documento os valores que a entrada da biblioteca declara, por meio da mesma edição de componente e em um único passo de desfazer junto com as ferramentas que dependem dele. Uma entrada de biblioteca mais antiga que omite um campo mantém o valor do documento. A biblioteca continua recusando um corpo de torno e um registro de malha.

**My library** exibe "My library is empty" e informa o caminho onde o primeiro salvamento criará o arquivo, até que esse arquivo exista. **Change location…** nessa linha abre um seletor de pastas e move **My library** para uma pasta que você escolher; **Default location** volta ao local padrão. A escolha é mantida após reiniciar. O CamCraft verifica primeiro a nova pasta: um caminho relativo, uma pasta inexistente ou um arquivo de biblioteca nela que não possa ser lido são recusados com "My library location not changed: ..." e o local antigo permanece. Uma nova pasta sem arquivo de biblioteca recebe uma cópia das suas próprias entradas; o arquivo antigo não é alterado.

**Body from file…** no editor de componentes define o corpo de um componente a partir de um arquivo STEP, STL ou OBJ, como um único passo de desfazer no qual cada ferramenta montada a partir do componente é derivada novamente. Escolha o avaliador do corpo, Spindle ou Lathe. Um arquivo STEP traz os seus próprios sistemas de coordenadas ISO 13399; para um arquivo STL ou OBJ, o grupo **Mesh body** recebe um nome, uma origem, um eixo Z e um eixo X para cada sistema de coordenadas (**Add frame**, **Remove frame**). O grupo mostra o nome do arquivo armazenado e os sistemas de coordenadas como texto somente leitura. Uma recusa aparece na linha de erro do editor com o prefixo "mesh body not set:". Uma edição manual do corpo descarta o registro do arquivo. Na versão para navegador, o botão fica desativado, assim como **Attach piece…**.

Os agentes usam os mesmos comandos por meio de `list_tool_components` e das outras ferramentas do [MCP](@/guide/automate/mcp.md).

## Receitas de tocha de plasma

Uma tocha de plasma pode ter receitas de dados de corte para um material e uma espessura exata de chapa grossa. Uma receita armazena o avanço de corte, a largura do corte e, opcionalmente, dados de perfuração e de altura. Projetos, bibliotecas de ferramentas e definições de ferramenta MCP preservam essas linhas. A página da ferramenta as preserva, mas ainda não as mostra como linhas de material comuns nem oferece um editor de receitas.

A receita armazenada ainda não altera a operação nem o programa pós-processado. Consulte [Receitas de tocha armazenadas](@/guide/operations/operations-plasma.md#stored-torch-recipes) para ver os campos, a validação e os limites atuais.

## Importação e exportação

**Export library…** grava todas as ferramentas do documento em um arquivo `.camtools`, em uma tabela de ferramentas `.csv` do Tormach PathPilot ou em uma biblioteca `.TCM` do Hurco WinMax (selecionado pelo filtro ou pela extensão ao salvar). Se o nome de arquivo escolhido não tiver extensão, o CamCraft adiciona `.camtools`. O formato nativo é JSON com `format: "camcraft-tools"`, um `version`, `units: "mm"` e um array `tools` de registros `{name, definition}`. A gravação seleciona a versão exigida pelos dados de ferramenta armazenados; uma biblioteca com referências a porta-ferramentas exige no mínimo a versão 4. Uma biblioteca com uma fresa de corte à esquerda exige a versão 7. A versão 8 inclui componentes de ferramenta e pilhas de ferramenta. A importação adiciona os componentes de ferramenta no mesmo passo de desfazer e reutiliza um componente com o mesmo conteúdo. Ela recusa um componente diferente com o mesmo id. Os comprimentos em `.camtools` permanecem em milímetros mesmo quando a exibição usa polegadas. Os números de ferramenta do comando pertencem ao documento e não são armazenados nas definições `.camtools`.

**Import library…** aceita arquivos `.camtools` ou `.json` nesse formato nativo, tabelas de ferramentas de fresadora `.csv` do Tormach PathPilot e bibliotecas de ferramentas `.TCM` do Hurco WinMax. Também aceita um array JSON simples de registros `{name, definition}`, como as ferramentas listadas pelo `get_job` do MCP. Uma extensão `.json`, por si só, não torna compatível uma biblioteca de fornecedor. Os formatos de biblioteca do Fusion e do HSMWorks não são compatíveis.

Escolha o modo de importação antes de abrir o arquivo:

| Modo | Efeito |
| --- | --- |
| **Add (rename duplicates)** | Mantém as ferramentas existentes. Ignora uma ferramenta idêntica. Renomeia uma ferramenta diferente com um nome já usado para `Name (2)` e, depois, com o próximo sufixo livre. |
| **Update same-named** | Atualiza no próprio lugar as ferramentas com nomes correspondentes. Mantém os seus números no comando e as referências das operações. Adiciona os nomes novos. |
| **Replace library** | Atualiza os nomes correspondentes e adiciona os nomes novos. Remove as ferramentas do documento ausentes do arquivo, a menos que uma operação use uma delas. |

**Import tool holders** (em **Settings > Tools and import**; o menu **Import…** tem um link para essa opção) determina se os corpos importados acompanham as ferramentas. Ela vem marcada por padrão e é lembrada como preferência do usuário. No modo Add, desmarcá-la adiciona registros de ferramenta sem corpo. No modo Update ou Replace, desmarcá-la mantém o porta-ferramenta já existente no documento; um arquivo sem corpo também mantém esse porta-ferramenta. O porta-ferramenta mantido deve ter ajuste com a ferramenta que está sendo importada. Uma alteração em um corpo importado pode tornar operações desatualizadas.

A mesma seção do aplicativo para desktop tem uma linha **cadmpeg program**: o caminho completo do conversor cadmpeg para arquivos CAD nativos. Deixe-a vazia para procurar no PATH. Um caminho deve ser absoluto; um caminho recusado é citado na linha de status e não altera nada. Nenhum formato nativo é convertido por meio dele ainda.

O arquivo inteiro e a importação planejada são verificados antes de qualquer alteração. Uma importação é uma única etapa de desfazer. O resultado informa quais ferramentas foram adicionadas, renomeadas, ignoradas, atualizadas, substituídas ou removidas, e quais porta-ferramentas chegaram. Consulte [CLI](@/guide/automate/cli.md) e [MCP](@/guide/automate/mcp.md) para troca de dados sem interface gráfica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabelas de ferramentas da máquina (Tormach PathPilot e Hurco WinMax)

O CamCraft importa e exporta tabelas de ferramentas do comando, para que os números e diâmetros das ferramentas no seu trabalho correspondam aos da sua máquina ou do seu simulador sem redigitar cada linha.

### Tormach PathPilot (.csv)

**Trazer ferramentas do PathPilot para o CamCraft:**

1. No comando PathPilot (ou no PathPilot Hub), abra a aba **Offsets** e escolha **Export**.
2. Digite um nome de arquivo e salve o arquivo `.csv`. Em uma máquina, copie o arquivo para um pendrive USB pela aba **File**.
3. No CamCraft, faça as unidades do documento (**mm** ou **Inches**) corresponderem às unidades da sua máquina PathPilot (ou passe `"units"` nas chamadas de MCP/script).
4. Abra **Tool library**, escolha um modo de importação (use **Replace library** se for substituir um conjunto de ferramentas existente que usa os mesmos números `T`) e escolha **Import library…** para selecionar o arquivo `.csv`.

O CamCraft lê, de cada linha preenchida, o número da ferramenta (1–1000), o diâmetro, a descrição e os marcadores opcionais (`R:` raio de canto, `loc:` comprimento de corte, `<n>FL` número de canais, material e o número Tormach `[part]`). Ele mantém o campo `Description` do PathPilot como nome da ferramenta e ignora as posições de ferramenta vazias. Os valores `Z offset` do PathPilot são valores provisórios da máquina e não são tratados como balanço da ferramenta; valores negativos de `Max RPM` (como `-2.0` em um apalpador) são marcadores, não velocidades de rotação. Complete no CamCraft os campos ausentes, como canais, comprimento de corte, velocidades e avanços, e geometria do porta-ferramenta, antes de gerar as trajetórias da ferramenta.

**Enviar ferramentas do CamCraft para o PathPilot Hub ou para a máquina:**

1. Atribua a cada ferramenta o número de comando que você quer emitir no pós-processamento (`1`–`1000`). No pós-processamento, o CamCraft escreve esses números de ferramenta do comando como `T<n>` (e as compensações do comprimento da ferramenta como `H<n>`).
2. Em **Tool library**, escolha **Export library…** e salve com a extensão `.csv` (usando as unidades do documento que correspondem à sua máquina PathPilot ou ao perfil do Hub). O CamCraft escreve a linha de cabeçalho obrigatória `Mill Tool Table` e as colunas `Tool number,Description,Z offset,Diameter,...` com as compensações do comprimento da ferramenta zeradas.
3. No PathPilot ou no PathPilot Hub, abra a aba **Offsets**, escolha **Import** e selecione o arquivo `.csv` exportado, para que o simulador ou a máquina tenha os mesmos números e diâmetros de ferramenta que o seu programa `.nc` pós-processado. Antes de cortar, faça o toque das ferramentas ou insira no comando as compensações do comprimento da ferramenta em Z.

### Hurco WinMax (.TCM)

**Import library…** também lê bibliotecas de ferramentas XML `.TCM` do Hurco WinMax, preservando números de ferramenta, nomes, diâmetros, números de canais, comprimentos de corte e da ferramenta, ângulos, raios de ponta, passos de rosca, nomes de fabricantes e `AbsoluteGaugeLength` (como o comprimento de referência do porta-ferramenta). Os códigos `ToolType` da Hurco são mapeados estritamente para os tipos de ferramenta do CamCraft; qualquer tipo de ferramenta do WinMax para o qual o CamCraft não tenha um tipo correspondente (como fresas para rasgo de chaveta, rabo de andorinha, arredondamento de cantos ou rebaixamento traseiro) é recusado, com o nome citado, em vez de ser adivinhado.

**Export library…** com a extensão `.TCM` grava um XML UTF-8 com BOM e finais de linha CRLF que contém apenas os campos de geometria da ferramenta que o CamCraft gerencia. Os dados de estado do comando (`UsedTime`, `Flags`, `GeometryFlags` e os índices de compensação do apalpador) são omitidos, para que a importação no WinMax não zere a vida útil da ferramenta nem os dados de apalpação. Ainda é necessário verificar na máquina se um comando WinMax 9.01 aceita os arquivos `.TCM` parciais exportados pelo CamCraft.

O que o arquivo declara como `AbsoluteGaugeLength` depende do porta-ferramenta da ferramenta:

| Porta-ferramenta | `AbsoluteGaugeLength` |
| --- | --- |
| Sem corpo de porta-ferramenta | O comprimento do porta-ferramenta da ferramenta, conforme informado na ferramenta |
| Porta-ferramenta da biblioteca (escolhido, ou o padrão da máquina) | O comprimento de referência da biblioteca |
| Corpo de porta-ferramenta de torno (uma barra de mandrilar) | O comprimento do porta-ferramenta da ferramenta, conforme informado na ferramenta |
| Perfil de porta-ferramenta desenhado, corpo de porta-ferramenta importado, pilha de componentes | Nenhum arquivo: a exportação recusa a ferramenta |

Um porta-ferramenta desenhado ou importado, ou uma pilha de componentes, não informa um comprimento de referência (gauge length), e não se sabe o que um comando WinMax faz com uma ferramenta sem esse elemento. A exportação recusa essa ferramenta, citando-a pelo nome, e não grava nenhum arquivo. Exporte-a para `.camtools`, que mantém o porta-ferramenta completo.

A exportação também recusa uma ferramenta cujo diâmetro de porta-ferramenta o arquivo não consegue registrar: a importação dá a uma ferramenta com comprimento de referência um porta-ferramenta com o dobro do diâmetro da haste, no mínimo 20 mm. Um porta-ferramenta mais largo, como um porta-ferramenta da biblioteca, é recusado, com o nome citado; use `.camtools` para mantê-lo.

## Numeração de ferramentas

**Tool number** define o número da ferramenta no comando da máquina. Zero significa a posição da ferramenta na lista de ferramentas do documento, começando em um. Um número explícito deve estar entre 1 e 99999. Uma máquina pode declarar um limite menor do comando (`tooling.max_tool_number`, consulte [Máquinas](@/guide/check-and-post/machines.md)); todo pós-processador recusa um número de ferramenta acima dele. O número da ferramenta fornece a palavra `T` emitida no programa e o número da compensação do comprimento da ferramenta quando o pós-processador usa um. As ferramentas importadas de uma tabela `.csv` do PathPilot ou `.TCM` da Hurco mantêm os números de comando do arquivo (`T<n>`), e a importação é uma única etapa que pode ser desfeita.

Duas ferramentas diferentes não podem usar o mesmo número explícito. Uma verificação posterior, no pós-processamento, também detecta um conflito entre um número explícito e um número automático dado pela posição na lista. A verificação se aplica às ferramentas usadas em cada máquina, incluindo ferramentas usadas por preparações diferentes nessa máquina. Antes do pós-processamento, atribua números distintos que correspondam à tabela de ferramentas da máquina real.

## Recusas comuns

| Mensagem ou condição | Ação |
| --- | --- |
| `the document has no tools to export` | Adicione uma ferramenta antes de exportar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versão não compatível ou unidades não compatíveis | Use um arquivo `.camtools`, `.csv` do PathPilot ou `.TCM` da Hurco válido. Mantenha intacta a linha 1 do PathPilot. |
| Uma ferramenta aparece duas vezes, não tem nome ou tem tamanhos inválidos | Corrija o registro citado. Os tamanhos devem ser finitos e válidos para o tipo de ferramenta. |
| O tipo de ferramenta da Hurco não tem um tipo de ferramenta no CamCraft | Remova ou converta o tipo de ferramenta da Hurco não compatível que foi citado (por exemplo, rasgo de chaveta, rabo de andorinha ou rebaixamento traseiro). |
| `tool number T<n> is already '<other>'s` | Use o modo **Replace library** ou primeiro renumere a ferramenta do documento que está em conflito. |
| `nothing to import` | Todas as ferramentas importadas já correspondem ao documento. Nenhuma alteração é necessária. |
| `replace would remove tool` | Mantenha essa ferramenta na biblioteca ou atribua outra ferramenta à operação citada. |
| Um corpo mantido ou importado não se ajusta | Corrija as dimensões ou o posicionamento da ferramenta e do corpo. A importação não aplica nada. |
| Uma restrição de montagem (mate) está ausente ou é ambígua | Forneça os referenciais exigidos e selecione os sistemas de coordenadas citados do alvo e da peça. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Use o pós-processador Haas, que escreve um macho esquerdo como G74. Em cada um dos outros pós-processadores, use um macho direito ou faça a rosca de outra forma. |
| `would both post as T` | Dê números de comando distintos às duas ferramentas citadas. |

Essas verificações não substituem a medição, uma tabela de ferramentas da máquina correta nem a [validação do programa na máquina](@/guide/fundamentals/proving-out.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
