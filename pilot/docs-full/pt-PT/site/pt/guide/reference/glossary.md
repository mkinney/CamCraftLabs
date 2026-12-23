+++
title = "Glossário"
description = "O que significam os termos do CamCraft, nas palavras que a aplicação usa, com a página do guia que trata de cada um."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Cada entrada indica como o CamCraft usa o termo e tem uma ligação para a página do guia que o trata em detalhe. Os termos estão por ordem alfabética.

**Adaptive.** Um tipo de operação de Milling 2D que desbasta uma área em passes adaptativos, e também uma das estratégias de 3D Pocket. Consulte [Operações](@/guide/operations/_index.md).

**Capabilities.** A máscara que um pós-processador `.cps` declara no seu manifesto: 1 para fresagem e 2 para torneamento. Um pós-processador que não declara máscara é lido como não fazendo torneamento, pelo que o CamCraft nunca adivinha o que um dialeto entende. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Matéria-prima transportada.** O material que uma preparação deixa. Uma preparação posterior pode usá-lo como origem da sua matéria-prima em vez da matéria-prima em bruto, de modo que a verificação e a maquinagem de sobras têm em conta o material já removido. As novas preparações também podem trazer da preparação ativa a matéria-prima e a deslocação do zero peça. Consulte [Preparações](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Colisão.** Um movimento que atinge um dispositivo de fixação da peça. O pós-processador verifica o programa inteiro em busca de colisões e recusa-se a gravá-lo quando um movimento atinge um deles. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dados CL.** Dados de localização da ferramenta de corte (cutter location): a lista neutra de posições da ferramenta que o CAM produz antes de qualquer pós-processador a transformar em código G. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#the-five-steps).

**Dialeto.** A variante de código G própria do comando, que um script de pós-processador escreve. A página Post disponibiliza os dialetos pelo nome. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Ensaio em seco.** Executar um programa sem cortar (um corte em vazio), para encontrar alarmes e movimentos errados em segurança. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Um conversor separado de ficheiros CAD nativos para projetos do SolidCraft (`.sc`). Não faz parte do CamCraft. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Calcula a trajetória do utensílio de uma operação e verifica-a. Uma geração que não consiga criar uma trajetória segura para com uma mensagem que indica a definição ou a geometria responsável, e nunca deixa uma trajetória parcial. Consulte [Operações](@/guide/operations/_index.md#generating).

**Invasão da peça (gouge).** Material removido da peça onde o programa corta para dentro do modelo. O pós-processador recusa um programa com invasão da peça, e o Deviate mostra onde ela está. Consulte [Como ler uma recusa](@/guide/reference/refusals.md#common-post-refusals).

**Porta-ferramenta.** O porta-ferramenta que aperta a ferramenta de corte. O perfil de um porta-ferramenta é desenhado no editor de ferramentas ou obtido da biblioteca de porta-ferramentas, e um porta-ferramenta que atinja a peça é assinalado como um aviso na operação. O guia dá detalhes em [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Corpo do porta-ferramenta.** O corpo do porta-ferramenta, o troço acima do seu nariz que o separador Body do editor de ferramentas desenha. É verificado contra a peça tal como o resto do porta-ferramenta. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Ferramenta acionada.** Uma ferramenta motorizada na torreta de um torno ou de uma máquina de torneamento e fresagem. Quando uma trajetória indica ângulos C do fuso, trata-se de trabalho com ferramenta acionada: a palavra S aciona a ferramenta acionada, e a peça roda apenas em C. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**MCP.** O Model Context Protocol. `camcraft-cli mcp` disponibiliza o CamCraft como um servidor MCP, para que um agente de IA o possa operar sem interface gráfica através dos mesmos comandos anuláveis que a janela usa. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** No CamCraft, um torno (um centro de torneamento multitarefa) que também faz fresagem com ferramentas acionadas, geralmente num eixo C, pelo que fresa e torneia numa única preparação. Mill-turning, no grupo Setup, mostra os grupos de operações de fresagem e de torneamento. A máquina integrada é `millturn.mch` (Multitasking 5-axis). O mesmo termo é por vezes usado para o torneamento numa fresadora, que é uma preparação diferente: veja essa entrada. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**Modelo.** Uma grelha 3D, um ficheiro STEP ou um projeto do SolidCraft importado (STL, OBJ, STEP, `.sc` ou `.solidcraft`) que descreve a peça. Importe-o com **Model** no grupo File. Consulte [Primeira utilização](@/guide/getting-started/first-run.md#a-first-toolpath).

**Ficheiro nativo.** O ficheiro próprio de um programa CAD (`.f3d`, `.sldprt`), com o seu histórico editável de operações de modelação (features). O CamCraft não o abre: exporte em STEP ou converta-o com o Dutchman. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operação.** Um passo de maquinagem: uma ferramenta, uma área a cortar e a forma de executar o corte, definidos nos separadores Geometry, Heights, Passes, Lead in / Lead out, Feeds e (em alguns tipos) Machine. Consulte [Operações](@/guide/operations/_index.md).

**Peça.** A peça física que está a ser maquinada. Os modelos descrevem-na, o corte é feito na matéria-prima para a formar, e o Deviate compara a matéria-prima maquinada com ela. Consulte [Primeira utilização](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Um pós-processador: um script `.cps` que transforma as operações no programa NC de um comando específico. Uma preparação escolhe o seu pós-processador na página Post ou carrega o seu próprio com **Load post (.cps)**. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Fidelidade reduzida.** Um modelo STEP importado com uma grelha mais grosseira do que o importador promete. A página do modelo assinala-o, e a barreira de libertação do programa recusa-se a pós-processar com base em vereditos que não pode garantir, até o modelo ser importado novamente com um limite de facetas STEP mais elevado. Consulte [Primeira utilização](@/guide/getting-started/first-run.md#a-first-toolpath).

**Recusa.** O CamCraft rejeita uma ação que não consegue tornar segura. Um pós-processamento, uma alteração ou uma geração recusada não grava nada e indica o motivo; não é uma falha do programa. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

**Material restante.** O material ainda por cortar após as operações anteriores, a partir do qual trabalham as operações posteriores e a maquinagem de sobras. **Frame rest** leva a vista ao pior ponto por cortar. Consulte [Operações](@/guide/operations/_index.md#checking).

**Preparação.** Uma forma de fixar a peça numa máquina: a sua matéria-prima, deslocação do zero peça, máquina, pós-processador, dispositivos de fixação da peça, ferramentas e operações. Consulte [Preparações](@/guide/set-up/setups.md).

**Folha de preparação.** Uma página de texto de uma preparação que lista as suas ferramentas pela ordem de troca, com os comprimentos de corte e de avanço rápido e o tempo estimado. **Export setup sheets…** grava estas folhas; o pós-processamento não. Consulte [Preparações](@/guide/set-up/setups.md#setup-sheets).

**Bloco a bloco.** Um modo do comando que executa uma linha e depois espera. É a forma segura de percorrer um programa novo passo a passo. Consulte [Validação na máquina](@/guide/fundamentals/proving-out.md).

**Desatualizada.** Uma operação cuja trajetória do utensílio já não corresponde aos seus dados de entrada: o modelo, a matéria-prima, a ferramenta, a deslocação do zero peça ou as suas próprias definições mudaram depois de ter sido gerada. Uma operação desatualizada impede o pós-processamento até ser gerada novamente. Consulte [Operações](@/guide/operations/_index.md#generating).

**Profundidade de corte.** A profundidade de corte por passe ao longo do eixo da ferramenta, uma definição do separador Passes. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Passo lateral.** A distância lateral entre passes adjacentes, uma definição do separador Passes. Auto aplica a lei da altura de crista quando o tipo de operação a disponibiliza. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Balanço.** O comprimento desde a ponta da ferramenta até à face do nariz do porta-ferramenta: o canelado mais o encabadouro, apresentado no perfil de porta-ferramenta da ferramenta. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Matéria-prima.** O bloco em bruto do qual a peça é cortada: uma caixa, um cilindro ou uma cópia de um modelo, definido com **Stock** no grupo Setup. O Verify e a simulação fazem o corte nesse bloco. Consulte [Preparações](@/guide/set-up/setups.md).

**Sobremetal.** Material deixado na peça para ser removido por uma operação posterior, definido como **Stock to leave** no separador Passes. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Número da ferramenta.** O número `T` que um programa chama (também designado número da posição no armazém). Tem de corresponder à ferramenta carregada nessa posição da máquina e à linha da ferramenta na tabela de ferramentas do comando. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

**Compensação da ferramenta.** O comprimento (`H`) e o raio (`D`) medidos de uma ferramenta, guardados no comando sob o número dessa ferramenta. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#at-the-machine).

**Fuso da ferramenta.** O fuso que faz rodar a ferramenta de corte, por oposição ao fuso da peça, que segura a bucha de aperto. O S de um pós-processador de fresagem comanda-o. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**Trajetória do utensílio.** Os movimentos da ferramenta de corte que uma operação gera e guarda em cache na própria operação. **Paths** mostra de uma só vez todas as trajetórias do utensílio em cache. Consulte [Operações](@/guide/operations/_index.md#generating).

**Torneamento numa fresadora.** Uma fresadora usada como torno: a peça roda no fuso da fresadora, as ferramentas de torneamento ficam sobre a mesa da máquina e cada ferramenta tem a sua própria deslocação do zero peça. Algumas oficinas também chamam a isto "mill-turn", mas não é o tipo Mill-turn do CamCraft (ferramentas motorizadas num torno). O CamCraft tem um modo de peça no fuso para isto numa preparação de fresadora, definido apenas através de MCP. O nariz da pinça e as ferramentas vizinhas na mesa da máquina ainda não são verificados quanto a colisões: verifique essas distâncias de segurança por si.

**Verify.** A verificação de todo o programa antes de ser escrito: a matéria-prima simulada não tem nenhum corte indevido, nenhum movimento atinge um dispositivo de fixação da peça e nenhum movimento excede um limite declarado pela máquina montada. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** O sistema de coordenadas da peça no qual o programa é escrito. Cada preparação tem o seu, e o pós-processador identifica-o como G54 a G59. Consulte [Preparações](@/guide/set-up/setups.md#work-offset).

**Deslocação do zero peça.** O posicionamento do sistema de coordenadas da peça na matéria-prima, definido com **Origin** no grupo Setup. As alturas medidas a partir da deslocação do zero peça leem a deslocação da preparação. Consulte [Preparações](@/guide/set-up/setups.md#work-offset).

**Fuso da peça.** O fuso que segura a bucha de aperto num torno ou numa máquina mill-turn. Uma secção de torneamento é aberta nele, e uma velocidade em rpm constante (G97) acima da rotação admissível da bucha de aperto da preparação é recusada, em vez de ser reduzida ao limite. Consulte [Preparações](@/guide/set-up/setups.md#machines).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
