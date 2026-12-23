+++
title = "Fluxos de trabalho comuns"
description = "Receitas de tarefas, desde o faceamento de um bloco até o novo pós-processamento para outra máquina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Receitas curtas de como fazer, uma por tarefa. Elas não são uma referência: cada uma traz um link para a página que explica a tela em detalhes. Toda receita termina da mesma forma: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** e depois {{ <icon name="act-post" /> }} **Post**, que recusa, citando o nome do item, se algo não for seguro (consulte [Como ler uma recusa](@/guide/reference/refusals.md)). Um Post aprovado não é uma garantia; leia o programa e faça uma execução em vazio (dry run) ([Pós-processamento](@/guide/check-and-post/posting.md)).

As receitas usam uma peça de exemplo: `testdata/models/Milling-test.step` no repositório, um pequeno modelo STEP. Qualquer peça STEP sua funciona da mesma forma.

Todas as receitas começam da mesma forma: {{ <icon name="folder-open" /> }} **Model** para importar a peça, {{ <icon name="tree-stock" /> }} **Stock** para descrever o bloco, {{ <icon name="tree-wcs" /> }} **Origin** para posicionar o deslocamento de ponto zero, {{ <icon name="tools" /> }} **Tools** > **New tool…** para criar as ferramentas de corte ([Primeira execução](@/guide/getting-started/first-run.md)).

## Faceamento do topo da matéria-prima

1. Na página **Stock**, escolha Box e use **Fit to Models** para que o bloco cubra a peça. O Fit to Models primeiro aplica o eixo, a forma, a posição e a rotação da matéria-prima que você deixou como rascunho na página, portanto você não precisa clicar em Apply antes dele. Cada face da caixa tem o seu próprio sobre-metal: dê ao topo o material extra que você quer remover no faceamento.
2. Crie uma fresa de topo reto ou uma fresa de faceamento em **Tools** > **New tool…**, maior que a largura de passe desejada.
3. Adicione **Face** na aba **2D**. O corte vai do topo da matéria-prima até o topo da peça, em passos de 0.5 mm. Para mudar isso, use **Cut Z** e, em **Levels**, **Stepdown** em **Heights**. Em **Passes**, defina **Stepover (Y spacing)**.
4. Clique em **Generate** e depois em **Simulate**: a ferramenta deve limpar todo o topo da matéria-prima. **Deviate** mostra qualquer material que tenha sobrado.

Mais: [Operações](@/guide/operations/_index.md).

## Esquadrejar um bloco em duas preparações

1. Prepare o primeiro lado como acima: **Face** e depois **Contour** ao redor do lado externo, deixando a matéria-prima que você quer manter para o passe final.
2. Setup > **Setups** > **New setup**, com **Carry stock and WCS over** marcado. A nova preparação começa com uma cópia da matéria-prima e do deslocamento de ponto zero da primeira.
3. Reposicione a matéria-prima e o deslocamento de ponto zero para descrever o bloco virado (a página Settings da preparação tem o alinhamento, incluindo viradas como **Flip over X**).
4. Na página Settings da nova preparação, defina como fonte da matéria-prima aquilo que a primeira preparação deixa, para que a verificação veja o bloco faceado e perfilado.
5. Adicione **Face** até a espessura final. **Generate**, **Simulate**.
6. **Post** grava o programa de cada preparação. O CamCraft recusa uma matéria-prima transferida que ele não consiga verificar, como entre preparações em máquinas diferentes.

Mais: [Preparações](@/guide/set-up/setups.md).

## Bolsão e contorno em uma peça 2D

1. Importe o modelo STEP e defina a matéria-prima como acima.
2. Adicione **Pocket** na aba **2D**. Em **Geometry**, selecione na viewport a face do fundo do bolsão ou o seu loop (um clique seleciona a face inteira).
3. Em **Heights**, defina **Bottom Z** no fundo do bolsão e defina **Stepdown** em **Levels**. Em **Passes**, defina **Stepover** e **Stock to leave** para que o desbaste deixe material para um passe de acabamento.
4. Clique em **Generate**. Adicione um segundo **Pocket** ou um **Contour** na mesma geometria com **Stock to leave** em zero para o passe de acabamento, e **Contour** ao redor do lado externo da mesma forma. Para um acabamento de parede com uma única ferramenta, você também pode ativar **Finish in this operation** em **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** e **Spring passes**) em vez de adicionar uma segunda operação; mantenha operações separadas de desbaste e acabamento sempre que precisar de uma ferramenta diferente, de uma estratégia de entrada diferente ou de um passe de acabamento de **Pocket** separado.
5. **Simulate** e **Deviate**; os botões **Frame gouge** e **Frame rest** levam a vista até os piores pontos.

## Furar e rosquear um padrão de furos

1. Adicione **Drill** na aba **Drill**. Clique em **Detect holes** para encontrar os furos no modelo, ou selecione os furos você mesmo: clique em **Pick holes** na aba Geometry, depois clique na parede ou na aresta circular de um furo na vista para adicioná-lo, e clique em um furo da lista para retirá-lo. Cada seleção é um passo de desfazer. Os cliques funcionam no modo de seleção padrão, Models, e o segundo clique de um clique duplo não retira o furo novamente. Clique em **Stop picking holes** quando terminar. Bore e Thread têm o mesmo botão; via MCP, `add_picked_hole` e `remove_picked_hole` fazem o mesmo.
2. Escolha o ciclo (**Cycle**): marcação, furação, furação intermitente (peck), furação profunda ou rosqueamento com macho. Para a furação intermitente (peck), defina **Peck depth**.
3. Adicione uma operação por ferramenta: primeiro uma broca de marcação, depois a broca e depois um macho de roscar (ou uma operação **Thread** na aba **2D** para fresar a rosca).
4. **Generate** em cada uma, **Simulate** e **Post**. O rosqueamento rígido com macho exige uma máquina que declare suporte a ele; uma máquina sem esse suporte é recusada, e a mensagem cita o nome dela.

## Chanfro e rebarbação de arestas

1. Adicione **Chamfer** na aba **2D** para as arestas que você selecionar, ou **Deburr** na aba **3D** para quebrar todas as arestas.
2. Use uma ferramenta de chanfro ou uma pequena fresa de ponta esférica; defina o tamanho dela em **Tools**.
3. **Generate** e depois **Deviate** para conferir a quebra de arestas em relação ao modelo.

## Desbaste e acabamento 3D de uma superfície

1. Adicione **Adaptive** na aba **2D** ou uma estratégia de desbaste 3D em **3D Pocket**, com **Stock to leave** em **Passes** para o acabamento.
2. Adicione **3D Finish** e escolha uma estratégia (paralela, scallop, waterline, pencil e outras). Use uma fresa de ponta esférica.
3. Para a usinagem do material remanescente, use a configuração **Rest roughing** na operação de desbaste para que ela trabalhe no que a operação anterior deixou.
4. **Generate** em cada uma, **Simulate**, **Deviate**: procure primeiro a invasão da peça (gouge) e, em segundo lugar, o material remanescente.

## Tornear uma peça simples em um torno

1. Clique no botão de modo de máquina ao lado das abas da faixa de opções e escolha **Turning**. A faixa de opções agora inclui a aba **Turn**.
2. Defina a matéria-prima como um cilindro e o deslocamento de ponto zero na placa do torno ou na face.
3. Adicione **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** e **Part**, nessa ordem, cada uma com a sua própria ferramenta.
4. **Generate** em cada uma, em ordem, **Simulate** e depois **Post** com o pós-processador Fanuc Lathe.

## Corte de uma peça de chapa

Em uma router: siga o passo a passo completo em [Sua primeira peça na router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, canto `G54`, `Drill`, `2D Pocket` e `2D Contour` com pontes de fixação — **Tab count**, **Tab width** e **Tab height** em **Passes** —, além de notas sobre a router de oficina com RichAuto DSP A11).

Em uma mesa de plasma: clique no botão de modo de máquina e escolha **Plasma cutting**, adicione um **Plasma Profile** e defina **Compensation** e **Direction** na página dele. Crie a ferramenta da tocha com **Kerf width**; **Pierce height** fica na página da operação.

**Simulate** e **Post** como de costume.

## Pós-processar novamente um trabalho para outra máquina

1. Abra a página **Machine** da preparação e use **Load machine (.mch)**, ou escolha outra máquina, e depois escolha o pós-processador dela na página **Post**.
2. Gere novamente as operações desatualizadas (**Regenerate all stale**, ou **Generate** em cada uma).
3. **Post**. Leia o que foi recusado: uma recusa por limite da máquina informa o nome do eixo ou da configuração e o limite. Corrija a preparação, não o limite.

## Usar a biblioteca de ferramentas

**Tools** pode exportar uma biblioteca (**Export library…**), e **Import library…** lê uma biblioteca de volta, para que as ferramentas sejam reutilizadas entre trabalhos.

## Salvar uma disposição de painéis

Abra **View > Panels > Panel setups...** depois de organizar os painéis. Digite um nome e escolha **Save current setup**. Escolha **Load** ao lado de uma disposição salva para restaurá-la, ou **Delete** para removê-la. **Reset layout** volta à disposição padrão.

A disposição salva mantém os painéis abertos, os tamanhos das divisões, a ordem das abas, as abas ativas, os painéis recolhidos e as posições das janelas flutuantes.

Você não precisa de uma configuração salva para manter os painéis onde os colocou. Quando o CamCraft é fechado, ele guarda a disposição daquele momento, e a próxima inicialização abre com ela: um painel Properties que você moveu para a esquerda, abaixo do Browser, continua lá. **Open with the panels as they were at the last close** vem ativado por padrão. Desative essa opção para iniciar com o layout padrão. Uma redefinição (**Reset layout**, ou **Reset to default** nesta janela) antes de fechar faz a próxima inicialização usar o layout padrão. Se a disposição do último fechamento não puder ser lida, é usada a última configuração que você salvou ou carregou ou, na falta dela, o layout padrão, e a linha de status informa o motivo.

As configurações de painéis são configurações do aplicativo em `panel-setups.json`, separadas do projeto. Carregar uma disposição altera o estado de exibição e não entra no histórico de desfazer.

## Ainda não

A importação de uma biblioteca de ferramentas de outro sistema e um modo de máquina para router (as pontes de fixação já funcionam hoje em um Contorno de fresadora) não são descritos aqui porque ainda não estão no `main`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
