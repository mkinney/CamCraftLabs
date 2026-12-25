+++
title = "Fluxos de trabalho comuns"
description = "Receitas de tarefas, desde o faceamento de um bloco até ao novo pós-processamento para outra máquina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Receitas curtas de como fazer, uma por tarefa. Não são uma referência: cada uma tem uma ligação para a página que explica o ecrã em detalhe. Todas as receitas terminam da mesma forma: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** e depois {{ <icon name="act-post" /> }} **Post**, que recusa, indicando o nome do item, se algo não for seguro (consulte [Como ler uma recusa](@/guide/reference/refusals.md)). Um Post aprovado não é uma garantia; leia o programa e faça um ensaio em vazio (dry run) ([Pós-processamento](@/guide/check-and-post/posting.md)).

As receitas usam uma peça de exemplo: `testdata/models/Milling-test.step` no repositório, um pequeno modelo STEP. Qualquer peça STEP sua funciona da mesma forma.

Todas as receitas começam da mesma forma: {{ <icon name="folder-open" /> }} **Model** para importar a peça, {{ <icon name="tree-stock" /> }} **Stock** para descrever o bloco, {{ <icon name="tree-wcs" /> }} **Origin** para posicionar a deslocação do zero peça, {{ <icon name="tools" /> }} **Tools** > **New tool…** para criar as ferramentas de corte ([Primeira execução](@/guide/getting-started/first-run.md)).

## Faceamento do topo da matéria-prima

1. Na página **Stock**, escolha Box e use **Fit to Models** (ajuste aos modelos) para que o bloco cubra a peça. O Fit to Models aplica primeiro o eixo, a forma, a posição e a rotação da matéria-prima que deixou como rascunho na página, pelo que não precisa de clicar em Apply antes. Cada face da caixa tem o seu próprio sobre-metal: dê ao topo o material extra que quer remover no faceamento.
2. Crie uma fresa de topo reto ou uma fresa de faceamento em **Tools** > **New tool…**, maior do que a largura de passe pretendida.
3. Adicione **Face** no separador **2D**. O corte vai do topo da matéria-prima até ao topo da peça, em passos de 0.5 mm. Para alterar isto, use **Cut Z** e, em **Levels**, **Stepdown** em **Heights**. Em **Passes**, defina **Stepover (Y spacing)**.
4. Clique em **Generate** e depois em **Simulate**: a ferramenta deve limpar todo o topo da matéria-prima. **Deviate** mostra qualquer material que tenha sobrado.

Mais: [Operações](@/guide/operations/_index.md).

## Esquadrar um bloco em duas preparações

1. Prepare o primeiro lado como acima: **Face** e depois **Contour** à volta do exterior, deixando a matéria-prima que quer manter para o passe final.
2. Setup (preparação) > **Setups** > **New setup**, com **Carry stock and WCS over** assinalado. A nova preparação começa com uma cópia da matéria-prima e da deslocação do zero peça da primeira.
3. Reposicione a matéria-prima e a deslocação do zero peça para descrever o bloco virado (a página Settings da preparação tem o alinhamento, incluindo viragens como **Flip over X**).
4. Na página Settings da nova preparação, defina como origem da matéria-prima aquilo que a primeira preparação deixa, para que a verificação veja o bloco faceado e perfilado.
5. Adicione **Face** até à espessura final. **Generate**, **Simulate**.
6. **Post** grava o programa de cada preparação. O CamCraft recusa uma matéria-prima transferida que não consiga verificar, como entre preparações em máquinas diferentes.

Mais: [Preparações](@/guide/set-up/setups.md).

## Bolsão e contorno numa peça 2D

1. Importe o modelo STEP e defina a matéria-prima como acima.
2. Adicione **Pocket** no separador **2D**. Em **Geometry**, selecione na viewport a face do fundo do bolsão ou o respetivo loop (um clique seleciona a face inteira).
3. Em **Heights**, defina **Bottom Z** no fundo do bolsão e defina **Stepdown** em **Levels**. Em **Passes**, defina **Stepover** e **Stock to leave** para que o desbaste deixe material para um passe de acabamento.
4. Clique em **Generate**. Adicione um segundo **Pocket** ou um **Contour** na mesma geometria com **Stock to leave** a zero para o passe de acabamento, e **Contour** à volta do exterior da mesma forma. Para um acabamento de parede com uma única ferramenta, também pode ativar **Finish in this operation** em **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** e **Spring passes**) em vez de adicionar uma segunda operação; mantenha operações separadas de desbaste e de acabamento sempre que precisar de uma ferramenta diferente, de uma estratégia de entrada diferente ou de um passe de acabamento de **Pocket** separado.
5. **Simulate** e **Deviate**; os botões **Frame gouge** e **Frame rest** levam a vista até aos piores pontos.

## Furar com broca e roscar um padrão de furos

1. Adicione **Drill** no separador **Drill**. Clique em **Detect holes** para encontrar os furos no modelo, ou selecione os furos manualmente: clique em **Pick holes** no separador Geometry, depois clique na parede ou na aresta circular de um furo na vista para o adicionar, e clique num furo da lista para o retirar. Cada seleção é um passo de anulação. Os cliques funcionam no modo de seleção predefinido, Models, e o segundo clique de um duplo clique não volta a retirar o furo. Clique em **Stop picking holes** quando terminar. Bore e Thread têm o mesmo botão; através de MCP, `add_picked_hole` e `remove_picked_hole` fazem o mesmo.
2. Escolha o ciclo (**Cycle**): marcação, furação com broca, furação intermitente (peck), furação profunda ou roscagem com macho. Para a furação intermitente (peck), defina **Peck depth**.
3. Adicione uma operação por ferramenta: primeiro uma broca de marcação, depois a broca e depois um macho de roscar (ou uma operação **Thread** no separador **2D** para fresar a rosca).
4. **Generate** em cada uma, **Simulate** e **Post**. A roscagem rígida com macho exige uma máquina que declare suportá-la; uma máquina sem esse suporte é recusada, e a mensagem indica o nome dela.

## Chanfro e rebarbação de arestas

1. Adicione **Chamfer** no separador **2D** para as arestas que selecionar, ou **Deburr** no separador **3D** para quebrar todas as arestas.
2. Use uma ferramenta de chanfro ou uma pequena fresa de ponta esférica; defina o tamanho dela em **Tools**.
3. **Generate** e depois **Deviate** para verificar a quebra de arestas em relação ao modelo.

## Desbaste e acabamento 3D de uma superfície

1. Adicione **Adaptive** no separador **2D** ou uma estratégia de desbaste 3D em **3D Pocket**, com **Stock to leave** em **Passes** para o acabamento.
2. Adicione **3D Finish** e escolha uma estratégia (paralela, scallop, waterline, pencil e outras). Use uma fresa de ponta esférica.
3. Para a maquinagem do material remanescente, use a definição **Rest roughing** na operação de desbaste, para que esta trabalhe no que a operação anterior deixou.
4. **Generate** em cada uma, **Simulate**, **Deviate**: procure primeiro a invasão da peça (gouge) e, em segundo lugar, o material remanescente.

## Tornear uma peça simples num torno

1. Clique no botão do modo de máquina junto aos separadores do friso e escolha **Turning**. O friso passa a incluir o separador **Turn**.
2. Defina a matéria-prima como um cilindro e a deslocação do zero peça na bucha do torno ou na face.
3. Adicione **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** e **Part**, por essa ordem, cada uma com a sua própria ferramenta.
4. **Generate** em cada uma, por ordem, **Simulate** e depois **Post** com o pós-processador Fanuc Lathe.

## Corte de uma peça de chapa

Numa router: siga o passo a passo completo em [A sua primeira peça na router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, canto `G54`, `Drill`, `2D Pocket` e `2D Contour` com pontes de fixação — **Tab count**, **Tab width** e **Tab height** em **Passes** —, além de notas sobre a router de oficina com RichAuto DSP A11).

Numa mesa da máquina de plasma: clique no botão do modo de máquina e escolha **Plasma cutting**, adicione um **Plasma Profile** e defina **Compensation** e **Direction** na respetiva página. Crie a ferramenta da tocha com **Kerf width**; **Pierce height** está na página da operação.

**Simulate** e **Post** como habitualmente.

## Voltar a pós-processar um trabalho para outra máquina

1. Abra a página **Machine** da preparação e use **Load machine (.mch)**, ou escolha outra máquina, e depois escolha o pós-processador dela na página **Post**.
2. Volte a gerar as operações desatualizadas (**Regenerate all stale**, ou **Generate** em cada uma).
3. **Post**. Leia o que é recusado: uma recusa por limite da máquina indica o nome do eixo ou da definição e o limite. Corrija a preparação, não o limite.

## Utilizar a biblioteca de ferramentas

**Tools** pode exportar uma biblioteca (**Export library…**), e **Import library…** volta a lê-la, para que as ferramentas sejam reutilizadas entre trabalhos.

## Guardar uma disposição de painéis

Abra **View > Panels > Panel setups...** depois de organizar os painéis. Introduza um nome e escolha **Save current setup**. Escolha **Load** junto a uma disposição guardada para a restaurar, ou **Delete** para a remover. **Reset layout** repõe a disposição predefinida.

A disposição guardada mantém os painéis abertos, os tamanhos das divisões, a ordem dos separadores, os separadores ativos, os painéis recolhidos e as posições das janelas flutuantes.

Não precisa de uma configuração guardada para manter os painéis onde os colocou. Quando o CamCraft é fechado, guarda a disposição desse momento, e o arranque seguinte abre com ela: um painel Properties que tenha movido para a esquerda, abaixo do Browser, continua lá. **Open with the panels as they were at the last close** está ativado por predefinição. Desative essa opção para iniciar com a disposição predefinida. Uma reposição (**Reset layout**, ou **Reset to default** nesta janela) antes de fechar faz com que o arranque seguinte use a disposição predefinida. Se a disposição do último fecho não puder ser lida, é usada a última configuração que guardou ou carregou ou, na falta desta, a disposição predefinida, e a linha de estado indica o motivo.

As configurações de painéis são definições da aplicação em `panel-setups.json`, separadas do projeto. Carregar uma disposição altera o estado da vista e não entra no histórico de anulação.

## Ainda não

A importação de uma biblioteca de ferramentas de outro sistema e um modo de máquina para router (as pontes de fixação já funcionam hoje num Contorno de fresadora) não são descritos aqui porque ainda não estão em `main`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
