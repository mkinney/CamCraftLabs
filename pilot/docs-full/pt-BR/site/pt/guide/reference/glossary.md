+++
title = "Glossário"
description = "O que significam os termos do CamCraft, nas palavras que o aplicativo usa, com a página do guia que trata de cada um."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Cada verbete diz como o CamCraft usa o termo e tem um link para a página do guia que o trata em detalhes. Os termos estão em ordem alfabética.

**Adaptive.** Um tipo de operação de Milling 2D que desbasta uma área em passes adaptativos, e também uma das estratégias de 3D Pocket. Consulte [Operações](@/guide/operations/_index.md).

**Capabilities.** A máscara que um pós-processador `.cps` declara no seu manifesto: 1 para fresamento e 2 para torneamento. Um pós-processador que não declara máscara é lido como sem torneamento, de modo que o CamCraft nunca adivinha o que um dialeto entende. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Matéria-prima transportada.** O material que uma preparação deixa. Uma preparação posterior pode usá-lo como origem da sua matéria-prima em vez da matéria-prima bruta, de modo que a verificação e a usinagem de sobras consideram o material já removido. Novas preparações também podem trazer da preparação ativa a matéria-prima e o deslocamento de ponto zero. Consulte [Preparações](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Colisão.** Um movimento que atinge um dispositivo de fixação da peça. O pós-processador verifica o programa inteiro em busca de colisões e se recusa a gravá-lo quando um movimento atinge um deles. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dados CL.** Dados de posição da ferramenta de corte (cutter location): a lista neutra de posições da ferramenta que o CAM produz antes que qualquer pós-processador a transforme em código G. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#the-five-steps).

**Dialeto.** A variante de código G própria do comando, que um script de pós-processador escreve. A página Post oferece os dialetos pelo nome. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Execução a seco.** Executar um programa sem cortar (um corte em vazio), para encontrar alarmes e movimentos errados com segurança. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Um conversor separado de arquivos CAD nativos para projetos do SolidCraft (`.sc`). Não faz parte do CamCraft. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Calcula a trajetória da ferramenta de uma operação e a verifica. Uma geração que não consegue criar uma trajetória segura para com uma mensagem que cita a configuração ou a geometria responsável, e nunca deixa uma trajetória parcial. Consulte [Operações](@/guide/operations/_index.md#generating).

**Invasão da peça (gouge).** Material removido da peça onde o programa corta para dentro do modelo. O pós-processador recusa um programa com invasão da peça, e Deviate mostra onde ela está. Consulte [Como ler uma recusa](@/guide/reference/refusals.md#common-post-refusals).

**Porta-ferramenta.** O porta-ferramenta que fixa a ferramenta de corte. O perfil de um porta-ferramenta é desenhado no editor de ferramentas ou obtido da biblioteca de porta-ferramentas, e um porta-ferramenta que atinge a peça é sinalizado como um aviso na operação. O guia dá detalhes em [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Corpo do porta-ferramenta.** O corpo do porta-ferramenta, o trecho acima do seu nariz que a aba Body do editor de ferramentas desenha. Ele é verificado contra a peça como o restante do porta-ferramenta. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Ferramenta acionada.** Uma ferramenta motorizada na torreta de um torno ou de uma máquina torno-fresa. Quando uma trajetória informa ângulos C do fuso, trata-se de trabalho com ferramenta acionada: a palavra S aciona a ferramenta acionada, e a peça gira somente em C. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**MCP.** O Model Context Protocol. `camcraft-cli mcp` disponibiliza o CamCraft como um servidor MCP, para que um agente de IA possa operá-lo sem interface gráfica por meio dos mesmos comandos, que podem ser desfeitos, usados pela janela. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** No CamCraft, um torno (um centro de torneamento multitarefa) que também faz fresagem com ferramentas acionadas, geralmente em um eixo C, de modo que fresa e torneia em uma única preparação. Mill-turning, no grupo Setup, mostra os dois grupos de operações, o de fresagem e o de torneamento. A máquina integrada é `millturn.mch` (Multitasking 5-axis). O mesmo termo às vezes é usado para o torneamento em fresadora, que é uma preparação diferente: veja esse verbete. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**Modelo.** Uma malha 3D, um arquivo STEP ou um projeto do SolidCraft importado (STL, OBJ, STEP, `.sc` ou `.solidcraft`) que descreve a peça. Importe-o com **Model** no grupo File. Consulte [Primeiro uso](@/guide/getting-started/first-run.md#a-first-toolpath).

**Arquivo nativo.** O arquivo próprio de um programa CAD (`.f3d`, `.sldprt`), com o histórico de recursos editável. O CamCraft não o abre: exporte em STEP ou converta-o com o Dutchman. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operação.** Uma etapa de usinagem: uma ferramenta, uma área de corte e a forma de executar o corte, definidas nas abas Geometry, Heights, Passes, Lead in / Lead out, Feeds e (em alguns tipos) Machine. Consulte [Operações](@/guide/operations/_index.md).

**Peça.** A peça física que está sendo usinada. Os modelos a descrevem, o material bruto recebe o corte para formá-la, e o Deviate compara o material bruto usinado com ela. Consulte [Primeiro uso](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Um pós-processador: um script `.cps` que transforma as operações no programa NC de um comando específico. Uma preparação escolhe seu pós-processador na página Post ou carrega o próprio com **Load post (.cps)**. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

**Fidelidade reduzida.** Um modelo STEP importado com uma malha mais grosseira do que o importador promete. A página do modelo sinaliza isso, e a barreira de liberação do programa se recusa a pós-processar com base em veredictos que não pode garantir, até que o modelo seja importado novamente com um limite de passos maior. Consulte [Primeiro uso](@/guide/getting-started/first-run.md#a-first-toolpath).

**Recusa.** O CamCraft deixa de executar uma ação que não pode tornar segura. Um pós-processamento, uma alteração ou uma geração recusada não grava nada e informa o motivo; não se trata de uma falha do programa. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

**Material restante.** O material que continua sem corte após as operações anteriores, a partir do qual trabalham as operações posteriores e a usinagem de restos. **Frame rest** leva a vista ao pior ponto ainda não cortado. Consulte [Operações](@/guide/operations/_index.md#checking).

**Preparação.** Uma forma de fixar a peça em uma máquina: seu material bruto, deslocamento de ponto zero, máquina, pós-processador, dispositivos de fixação da peça, ferramentas e operações. Consulte [Preparações](@/guide/set-up/setups.md).

**Folha de preparação.** Uma página de texto de uma preparação que lista suas ferramentas na ordem de troca, com os comprimentos de corte e de avanço rápido e o tempo estimado. **Export setup sheets…** grava essas folhas; o pós-processamento não as grava. Consulte [Preparações](@/guide/set-up/setups.md#setup-sheets).

**Bloco a bloco.** Um modo do comando que executa uma linha e depois espera. É a maneira segura de percorrer um programa novo passo a passo. Consulte [Validação na máquina](@/guide/fundamentals/proving-out.md).

**Desatualizada.** Uma operação cuja trajetória da ferramenta não corresponde mais aos seus dados de entrada: o modelo, o material bruto, a ferramenta, o deslocamento de ponto zero ou as próprias configurações mudaram depois que ela foi gerada. Uma operação desatualizada impede o pós-processamento até ser gerada novamente. Consulte [Operações](@/guide/operations/_index.md#generating).

**Profundidade de corte.** A profundidade de corte por passe ao longo do eixo da ferramenta, uma configuração da aba Passes. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Passo lateral.** A distância lateral entre passes adjacentes, uma configuração da aba Passes. Auto aplica a lei da altura de crista quando o tipo de operação a oferece. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Balanço.** O comprimento da ponta da ferramenta até a face do nariz do porta-ferramenta: os canais mais a haste, mostrado no perfil de porta-ferramenta da ferramenta. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Material bruto.** O bloco bruto do qual a peça sai por corte: uma caixa, um cilindro ou uma cópia de um modelo, definido com **Stock** no grupo Setup. O Verify e a simulação fazem o corte nesse material. Consulte [Preparações](@/guide/set-up/setups.md).

**Sobremetal.** Material deixado na peça para ser removido por uma operação posterior, definido como **Stock to leave** na aba Passes. Consulte [Operações](@/guide/operations/_index.md#the-settings-tabs).

**Número da ferramenta.** O número `T` que um programa chama (também chamado de número da posição no magazine). Ele deve corresponder à ferramenta carregada nessa posição da máquina e à linha da ferramenta na tabela de ferramentas do comando. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

**Corretor de ferramenta.** O comprimento (`H`) e o raio (`D`) medidos de uma ferramenta, armazenados no comando sob o número dessa ferramenta. Consulte [Do modelo à máquina](@/guide/model-to-machine.md#at-the-machine).

**Fuso da ferramenta.** O fuso que gira a ferramenta de corte, em oposição ao fuso da peça, que sustenta a placa. O S de um pós-processador de fresagem o aciona. Consulte [Preparações](@/guide/set-up/setups.md#machines).

**Trajetória da ferramenta.** Os movimentos da ferramenta de corte que uma operação gera e armazena em cache na própria operação. **Paths** mostra de uma só vez todas as trajetórias em cache. Consulte [Operações](@/guide/operations/_index.md#generating).

**Torneamento em fresadora.** Uma fresadora usada como torno: a peça gira no fuso da fresadora, as ferramentas de torneamento ficam sobre a mesa da máquina e cada ferramenta tem seu próprio deslocamento de ponto zero. Algumas oficinas também chamam isso de "mill-turn", mas não é o tipo Mill-turn do CamCraft (ferramentas acionadas em um torno). O CamCraft tem um modo de peça no fuso para isso em uma preparação de fresadora, definido somente via MCP. O nariz da pinça e as ferramentas vizinhas na mesa da máquina ainda não são verificados quanto a colisões: verifique você mesmo essas distâncias de segurança.

**Verify.** A verificação do programa inteiro antes de ele ser gravado: o material bruto simulado não tem nenhum sobrecorte no modelo, nenhum movimento atinge um dispositivo de fixação da peça e nenhum movimento excede um limite declarado pela máquina montada. Consulte [Pós-processamento](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** O sistema de coordenadas da peça no qual o programa é escrito. Cada preparação tem o seu, e o pós-processador o identifica como G54 a G59. Consulte [Preparações](@/guide/set-up/setups.md#work-offset).

**Deslocamento de ponto zero.** O posicionamento do sistema de coordenadas da peça no material bruto, definido com **Origin** no grupo Setup. As alturas medidas a partir do deslocamento de ponto zero leem o deslocamento da preparação. Consulte [Preparações](@/guide/set-up/setups.md#work-offset).

**Fuso da peça.** O fuso que sustenta a placa em um torno ou em uma máquina mill-turn. Uma seção de torneamento é aberta nele, e uma velocidade em rpm constante (G97) acima da rotação admissível da placa da preparação é recusada, em vez de ser reduzida ao limite. Consulte [Preparações](@/guide/set-up/setups.md#machines).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
