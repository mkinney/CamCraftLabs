+++
title = "4 eixos contínuos: operações rotativas"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided: trabalhos de acabamento e desbaste em um eixo rotativo."
weight = 3
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

No trabalho contínuo de 4 eixos, o eixo rotativo gira enquanto a ferramenta faz o corte. No CamCraft, isso inclui cinco operações **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided. As três primeiras usinam uma forma de revolução, como um eixo ou uma peça em bruto de came. O Rotary Flow usina a faixa entre as cadeias-guia selecionadas; o Rotary Guided executa passes ao longo do comprimento da peça, orientados por cadeias-guia selecionadas. Suas configurações, valores padrão e recusas estão na referência [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md); esta página trata do que a referência não cobre: como o eixo se relaciona com a máquina, o avanço, os pós-processadores e um exemplo resolvido.

## Como o eixo é determinado

Na aba Passes, **Rotation axis** declara a direção do eixo da operação. Sem um eixo na operação, o CamCraft usa a linha do eixo rotativo da máquina montada passando pelo deslocamento de ponto zero. Se nenhum dos dois for declarado, ele ajusta o eixo a partir da malha. O modelo deve concordar com o eixo resultante. Uma divergência é recusada, com uma mensagem que a identifica pelo nome.

Coloque o deslocamento de ponto zero sobre a linha de centro do eixo rotativo. Em uma mesa rotativa de eixo A em torno de X, o eixo segue ao longo de X. A letra pós-processada vem da máquina montada: A na Doosan DNM, no microARC 4 ou no HRT210, e C em `millturn.mch`. A verificação da máquina no pós-processamento continua avaliando o alcance e o curso.

## Avanço em um movimento rotativo

O `tormach.cps` usa avanço em tempo inverso (`G93`) para movimentos simultâneos de A em torno de X. O tempo do movimento é o maior de dois: o tempo para a ferramenta percorrer a trajetória pós-processada no avanço da operação e o tempo para o A girar na velocidade que o arquivo da máquina declara. Um movimento que apenas gira o A permanece em `G94`, com F em graus por minuto. O `G94` volta antes de cada movimento que não seja um avanço `G93` e no fim da seção. O arquivo da máquina precisa declarar a velocidade de A (`max_normal_speed`), ou o pós-processador recusa. [Seu primeiro programa de 4 eixos contínuos](@/guide/getting-started/first-continuous-4axis-part.md) lê um programa desse tipo linha por linha.

O `haas.cps` usa a mesma lei de tempo para um A em torno de X, com três diferenças que vêm dos manuais da Haas. Um movimento que apenas gira o A também é um movimento `G93`: em `G94`, o comando converte F em uma velocidade de A por meio de Setting 34 (o diâmetro da peça), que o pós-processador não consegue ver. Um avanço rápido que gira o A é um `G93 G1` no maior avanço linear declarado para a máquina, e não um `G0`: em avanço rápido, os eixos da Haas chegam em momentos diferentes. A palavra F é no máximo 45000, o maior F em `G93` que o manual do Haas NGC permite. Com a opção **Use rotary brake codes**, o M11 vem antes do primeiro movimento `G93` e o M10 depois do `G94`.

Os outros pós-processadores fornecidos gravam uma palavra F simples, sem conversão para tempo inverso ou graus por minuto em um movimento de giro. Quando o arquivo da máquina declara a velocidade de um eixo rotativo, a verificação da máquina avalia o movimento em relação a ela, e o `fanuc-lathe.cps` recusa um avanço rápido do eixo C quando a máquina não declara a velocidade de C. Com esses pós-processadores, um comando que exige avanço em tempo inverso para movimentos simultâneos não pode usar o programa pós-processado do jeito que está.

## Pós-processadores para movimentos rotativos contínuos

Os pós-processadores com saída TCP gravam um eixo rotativo que muda durante o corte: `fanuc.cps` e `doosan-dnm.cps`. O `tormach.cps` grava, sem TCP, um A em torno de X que muda dentro de uma operação: ele próprio converte cada ponto para o sistema de coordenadas da mesa rotativa, mantém a contagem de A além de 360 (o PathPilot não reinicia a contagem de A) e grava os movimentos que giram o A em tempo inverso (`G93`), limitados pelo avanço e pela velocidade de A declarada para a máquina. O `haas.cps` também pós-processa movimentos contínuos de A em torno de X sem TCP, com as regras de avanço acima. Os pós-processadores que não suportam esse modo o recusam. Consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

As operações rotativas executam uma verificação de campo radial: a faixa da fresa em relação à superfície ajustada, à matéria-prima e à peça, em busca de invasões. Uma malha importada mais grosseira do que o prometido tem o seu excesso descontado da margem admissível da verificação e, além desse limite, a operação é recusada. A matéria-prima é o sólido de matéria-prima da preparação.

## Faces das extremidades e a placa

Rotary Parallel faz o acabamento do modelo inteiro, o que inclui as duas faces das extremidades, até o eixo. Uma barra em um eixo rotativo é presa por uma extremidade. Se o modelo termina onde a barra continua para dentro da placa, um passe nessa face da extremidade é um corte através da barra. Por isso, Rotary Parallel lê a matéria-prima. Quando a matéria-prima continua além de uma extremidade do modelo por mais de um diâmetro da ferramenta, o centro da esfera não passa dessa extremidade: a face da extremidade é deixada sem usinar, e uma nota na operação informa qual é a extremidade. Quando a matéria-prima termina junto com o modelo, ou continua por um diâmetro da ferramenta ou menos, a face da extremidade é cortada até o eixo. Faça a matéria-prima tão comprida quanto a barra real, para que o CamCraft veja o material que está ali, e comprove o programa com um corte em vazio. Nenhuma configuração muda essa regra.

Rotary Offset faz duas voltas do eixo rotativo em cada nível que corta. O arquivo do microARC 4 fornecido não declara limite de curso de A e permite contagens contínuas de A. A antiga recusa por curso de -360..360 não se aplica mais. Um arquivo de máquina personalizado pode declarar o curso de A; o pós-processador recusa uma contagem além desse limite. Isso não verifica as configurações do comando, os cabos nem os dispositivos de fixação da peça de uma máquina real.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Um eixo rotativo no lado direito da mesa da máquina

Os guias passo a passo ([indexado](@/guide/getting-started/first-4axis-part.md) e [contínuo](@/guide/getting-started/first-continuous-4axis-part.md)) colocam a placa na extremidade -X: X0 fica na face da extremidade livre da barra, e a barra se estende para -X. Um microARC 4 também pode ficar no lado direito da mesa da máquina. Nesse caso, a placa fica na extremidade +X, e a barra se estende para +X a partir de X0. O que muda:

1. **Arquivo da máquina.** O sinal do vetor `axis` do eixo rotativo é o sentido de A (`assets/machines/AGENTS.md`). No lado direito, a unidade é invertida de ponta a ponta, de modo que um A positivo gira a peça no sentido contrário em torno do +X da máquina. Monte **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). É o arquivo do lado esquerdo `tormach-770mx-microarc4.mch` com `"axis": [-1.0, 0.0, 0.0]` no componente `arc4` da máquina. O pós-processador Tormach inverte o sinal das palavras A para esse arquivo: uma inclinação de 90 graus é pós-processada como `G0 A-90` (fixado por `a_reversed_a_vector_posts_the_angle_negated` em `crates/app/tests/tormach_fourth_axis.rs`). Não decida apenas pelo lado da mesa da máquina: decida pela verificação em MDI abaixo.
2. **Orientação da peça.** Coloque a face da extremidade livre da barra em G54 X0 e a extremidade do lado da placa em +X. Y0 e Z0 permanecem na linha de centro de A, como antes. Posicione o modelo e a matéria-prima de modo que a barra se estenda para +X a partir de X0, como ela fica na máquina. Rotary Parallel deixa sem usinar a face da extremidade do modelo do lado da placa, agora a extremidade +X, quando a matéria-prima continua além dela por mais de um diâmetro da ferramenta; a nota na operação informa qual é a extremidade. Faça a matéria-prima tão comprida quanto a barra real.
3. **Verifique o sentido de A na máquina.** Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. Se o lado voltado para a frente da máquina (-Y) for para cima, use `tormach-770mx-microarc4.mch`. Se o lado de trás (+Y) subir, use o arquivo do lado direito. Pós-processe novamente depois de uma mudança. Não execute o programa antes que essa verificação seja aprovada.

**O que o pós-processador gera.** A peça do [guia passo a passo indexado](@/guide/getting-started/first-4axis-part.md), invertida de ponta a ponta para o lado direito com o arquivo do lado direito, gera o programa do lado esquerdo com o sinal de cada palavra X, Y, I e J trocado. As palavras Z não mudam. As palavras A do lado esquerdo são `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. No lado direito, elas são as mesmas, mas a face sob a barra é pós-processada como `G0 A-180`. É a mesma posição que A180, mas, a partir de A90, o eixo rotativo gira 270 graus no sentido contrário, e não 90 graus. Z está em `G53 G0 Z0` antes de cada indexação. O teste `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fixa isso.

Esta página ainda não tem nenhuma leitura de simulador para um programa do lado direito, nem para uma configuração do PathPilot que também inverta o A. Se você definir essa configuração no comando, o A será invertido duas vezes (uma no pós-processador, outra no comando); portanto, use apenas uma das duas e comprove-a com a verificação em MDI acima e um corte em vazio.

## Receita: acabamento de um eixo (a peça) em uma mesa rotativa A

1. Monte a máquina Doosan DNM ou microARC 4 e o respectivo pós-processador.
2. Importe o eixo (a peça) com o seu eixo geométrico ao longo de X e coloque o deslocamento de ponto zero na linha de centro do eixo rotativo.
3. Adicione **Rotary Offset** para desbastar: defina a **Stepdown** radial e as estações superior e inferior.
4. Adicione **Rotary Parallel** com a ferramenta esférica, Cusp height 0.05 e as inclinações de avanço e lateral em zero.
5. Execute as duas e leia as recusas, se houver. Pós-processe com o pós-processador Doosan.

Para desbastar com os mesmos passes que fazem o acabamento da peça, defina uma **Stepdown (radial)** na aba Passes de um Rotary Parallel, no lugar do Rotary Offset, com um **Stock to leave** para o acabamento. Ele então corta os passes em níveis, do raio externo da matéria-prima até o sobremetal a deixar, e pula os movimentos que só fariam corte em vazio. Faça o acabamento com um segundo Rotary Parallel sem profundidade de corte. Consulte [Profundidade de corte no Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Escolha **Rotary Flow** no grupo **Multi-axis** do aplicativo de desktop ou crie uma operação `rotary_flow` por meio do MCP. Use como ferramenta uma fresa esférica e selecione cadeias-guia no modelo. Duas cadeias delimitam uma faixa; três ou mais usinam faixas sucessivas. Uma única cadeia helicoidal pode definir uma revolução completa. A operação verifica a esfera ao longo do seu percurso em relação à peça. Os controles de eixo, as configurações e as recusas dessa operação estão na [referência do Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Para desbastar, a partir de matéria-prima em barra, uma peça que não é redonda (um oval, uma peça com ressaltos, uma pá), defina uma **Stepdown (radial)** na aba Passes. A operação então corta o mesmo padrão em níveis, cada um mantido uma profundidade de corte para dentro do nível acima, do raio externo da matéria-prima até o sobremetal a deixar, e pula os movimentos que só fariam corte em vazio. Uma faixa que não cobre toda a matéria-prima deixa uma parede ao lado dela, na qual a haste pode bater em um nível profundo: a verificação então bloqueia o pós-processamento. Depois, termine com um segundo Rotary Flow sem profundidade de corte. Consulte [Profundidade de corte no Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Escolha **Rotary Guided** no grupo **Multi-axis** do aplicativo desktop, ao lado de Rotary Flow, ou crie uma operação `rotary_guided` por meio do MCP. Use uma ferramenta do tipo fresa esférica e selecione uma ou mais cadeias guia no modelo, como uma aresta de canelado de uma barra torcida. Cada passe percorre o comprimento da peça em um só sentido, curvado como as guias: as guias orientam os passes e não delimitam a área. Os passes cobrem a peça em toda a volta; uma **Axial window** na aba Passes os limita ao longo do eixo.

Um exemplo passo a passo para uma barra cuja torção muda de sentido:

1. Monte a barra no eixo A como para Rotary Parallel, com uma matéria-prima redonda sobre ela.
2. Adicione **Rotary Guided** com uma ferramenta de ponta esférica (por exemplo, uma esfera de 6 mm).
3. Na aba Geometry, selecione as cadeias de arestas de um canelado: arestas que correm ao longo da barra na direção dos passes, não os laços das extremidades (esses são usados pelo Rotary Flow). Ctrl+clique adiciona cada trecho da aresta do canelado, e as etiquetas mostram **Guide 1**. Selecione uma segunda cadeia para **Guide 2** onde a primeira não alcança ao longo do eixo; guias que se sobrepõem ao longo do eixo devem ter a mesma torção, caso contrário a operação as recusa e as identifica pelo nome.
4. Defina **Cusp height** (ou um **Stepover** declarado) e, para usinar apenas um trecho do comprimento, a **Axial window**.
5. Gere a trajetória. As notas indicam onde a torção muda de sentido; o eixo A inverte ali. Faça o pós-processamento com o pós-processador Tormach PathPilot: é o pós-processador fixado pelo programa de referência (golden) deste tipo e pelo caso do catálogo.

Para desbastar a barra com os mesmos passes antes do acabamento, defina uma **Stepdown (radial)** na aba Passes de um primeiro Rotary Guided, com um **Stock to leave** para o acabamento. Ele executa os passes em níveis, cada um mantido uma profundidade de corte para dentro do nível acima, a partir do raio externo da matéria-prima para baixo, e pula o corte em vazio. Ele precisa da matéria-prima da preparação e de uma fresa esférica com corte no centro. Depois, faça o acabamento com um segundo Rotary Guided sem profundidade de corte. Consulte [Profundidade de corte no Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Um laço de extremidade ou outra guia que volta ao longo do eixo, duas guias que divergem em uma mesma estação, uma ferramenta de topo plano e uma inclinação de antecipação (lead) ou lateral declarada são recusados, e a mensagem os identifica pelo nome. Os ajustes e a lista completa estão na [referência do Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Não implementado

- Envolver um desenho 2D (texto de gravação ou um padrão) em torno de um cilindro. Engrave e Trace fazem o corte em planos; nenhuma operação desenrola um desenho sobre um eixo rotativo.
- Avanço em tempo inverso para configurações rotativas arbitrárias. Os modos contínuos Tormach e Haas abrangem uma mesa rotativa A em torno de X.
- Um ajuste para um limite axial do Rotary Parallel. Somente a matéria-prima determina qual face da extremidade permanece.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
