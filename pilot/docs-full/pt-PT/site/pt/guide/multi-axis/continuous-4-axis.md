+++
title = "4 eixos contínuos: operações rotativas"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided: trabalhos de acabamento e desbaste num eixo rotativo."
weight = 3
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

No trabalho contínuo de 4 eixos, o eixo rotativo roda enquanto a ferramenta faz o corte. No CamCraft, isto inclui cinco operações **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided. As três primeiras maquinam uma forma de revolução, como um veio ou uma peça em bruto de came. O Rotary Flow maquina a faixa entre as cadeias-guia selecionadas; o Rotary Guided executa passes ao longo do comprimento da peça, orientados por cadeias-guia selecionadas. As respetivas definições, predefinições e recusas estão na referência [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md); esta página trata do que a referência não abrange: como o eixo se relaciona com a máquina, o avanço, os pós-processadores e um exemplo resolvido.

## Como o eixo é determinado

No separador Passes, **Rotation axis** declara a direção do eixo da operação. Sem um eixo na operação, o CamCraft usa a linha do eixo rotativo da máquina montada que passa pelo deslocamento de ponto zero. Se nenhum dos dois for declarado, ajusta o eixo a partir da grelha. O modelo tem de concordar com o eixo resultante. Uma divergência é recusada, com uma mensagem que a identifica pelo nome.

Coloque o deslocamento de ponto zero sobre a linha de centro do eixo rotativo. Numa mesa rotativa de eixo A em torno de X, o eixo segue ao longo de X. A letra pós-processada vem da máquina montada: A na Doosan DNM, no microARC 4 ou no HRT210, e C em `millturn.mch`. A verificação da máquina no pós-processamento continua a avaliar o alcance e o curso.

## Avanço num movimento rotativo

O `tormach.cps` usa avanço em tempo inverso (`G93`) para movimentos simultâneos de A em torno de X. O tempo do movimento é o maior de dois: o tempo para a ferramenta percorrer a trajetória pós-processada ao avanço da operação e o tempo para o A rodar à velocidade que o ficheiro da máquina declara. Um movimento que apenas roda o A permanece em `G94`, com F em graus por minuto. O `G94` regressa antes de cada movimento que não seja um avanço `G93` e no fim da secção. O ficheiro da máquina tem de declarar a velocidade de A (`max_normal_speed`), ou o pós-processador recusa. [O seu primeiro programa de 4 eixos contínuos](@/guide/getting-started/first-continuous-4axis-part.md) lê um programa deste tipo linha a linha.

O `haas.cps` usa a mesma lei de tempo para um A em torno de X, com três diferenças que vêm dos manuais da Haas. Um movimento que apenas roda o A também é um movimento `G93`: em `G94`, o comando converte F numa velocidade de A através de Setting 34 (o diâmetro da peça), que o pós-processador não consegue ver. Um avanço rápido que roda o A é um `G93 G1` ao maior avanço linear declarado para a máquina, e não um `G0`: em avanço rápido, os eixos da Haas chegam em momentos diferentes. A palavra F é no máximo 45000, o maior F em `G93` que o manual do Haas NGC permite. Com a opção **Use rotary brake codes**, o M11 vem antes do primeiro movimento `G93` e o M10 depois do `G94`.

Os outros pós-processadores fornecidos escrevem uma palavra F simples, sem conversão para tempo inverso ou graus por minuto num movimento de rotação. Quando o ficheiro da máquina declara a velocidade de um eixo rotativo, a verificação da máquina avalia o movimento em relação a ela, e o `fanuc-lathe.cps` recusa um avanço rápido do eixo C quando a máquina não declara a velocidade de C. Com esses pós-processadores, um comando que exija avanço em tempo inverso para movimentos simultâneos não pode usar o programa pós-processado tal como está.

## Pós-processadores para movimentos rotativos contínuos

Os pós-processadores com saída TCP escrevem um eixo rotativo que muda durante o corte: `fanuc.cps` e `doosan-dnm.cps`. O `tormach.cps` escreve, sem TCP, um A em torno de X que muda dentro de uma operação: converte ele próprio cada ponto para o referencial da mesa rotativa, mantém a contagem de A para além de 360 (o PathPilot não reinicia a contagem de A) e escreve os movimentos que rodam o A em tempo inverso (`G93`), limitados pelo avanço e pela velocidade de A declarada para a máquina. O `haas.cps` também pós-processa movimentos contínuos de A em torno de X sem TCP, com as regras de avanço acima. Os pós-processadores que não suportam esse modo recusam-no. Consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

As operações rotativas executam uma verificação de campo radial: a faixa da fresa em relação à superfície ajustada, à matéria-prima e à peça, à procura de invasões. Uma grelha importada mais grosseira do que o prometido tem o seu excesso descontado da margem admissível e, para além desse limite, a operação é recusada. A matéria-prima é o sólido de matéria-prima da preparação.

## Faces das extremidades e a bucha

O Rotary Parallel faz o acabamento do modelo inteiro, incluindo as duas faces das extremidades, até ao eixo. Uma barra num eixo rotativo é presa por uma extremidade. Se o modelo termina onde a barra continua para dentro da bucha, um passe nessa face da extremidade é um corte através da barra. Por isso, o Rotary Parallel lê a matéria-prima. Quando a matéria-prima continua para além de uma extremidade do modelo em mais de um diâmetro da ferramenta, o centro da esfera não ultrapassa essa extremidade: a face da extremidade fica por maquinar, e uma nota na operação indica qual é a extremidade. Quando a matéria-prima termina juntamente com o modelo, ou continua em um diâmetro da ferramenta ou menos, a face da extremidade é cortada até ao eixo. Faça a matéria-prima tão comprida como a barra real, para que o CamCraft veja o material que lá está, e comprove o programa com um corte em vazio. Nenhuma definição altera esta regra.

O Rotary Offset faz duas voltas do eixo rotativo em cada nível em que há corte. O ficheiro do microARC 4 fornecido não declara limite de curso de A e permite contagens contínuas de A. A antiga recusa por curso de -360..360 já não se aplica. Um ficheiro de máquina personalizado pode declarar o curso de A; o pós-processador recusa uma contagem para além desse limite. Isto não verifica as definições do comando, os cabos nem os dispositivos de fixação da peça de uma máquina real.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Um eixo rotativo no lado direito da mesa da máquina

Os guias passo a passo ([indexado](@/guide/getting-started/first-4axis-part.md) e [contínuo](@/guide/getting-started/first-continuous-4axis-part.md)) colocam a bucha na extremidade -X: X0 fica na face da extremidade livre da barra, e a barra estende-se para -X. Um microARC 4 também pode estar no lado direito da mesa da máquina. Nesse caso, a bucha fica na extremidade +X, e a barra estende-se para +X a partir de X0. O que muda:

1. **Ficheiro da máquina.** O sinal do vetor `axis` do eixo rotativo é o sentido de A (`assets/machines/AGENTS.md`). No lado direito, a unidade é virada de ponta a ponta, pelo que um A positivo roda a peça no sentido contrário em torno do +X da máquina. Monte **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). É o ficheiro do lado esquerdo `tormach-770mx-microarc4.mch` com `"axis": [-1.0, 0.0, 0.0]` no componente `arc4`. O pós-processador Tormach inverte o sinal das palavras A para este ficheiro: uma inclinação de 90 graus é pós-processada como `G0 A-90` (fixado por `a_reversed_a_vector_posts_the_angle_negated` em `crates/app/tests/tormach_fourth_axis.rs`). Não decida apenas pelo lado da mesa da máquina: decida pela verificação em MDI abaixo.
2. **Orientação da peça.** Coloque a face da extremidade livre da barra em G54 X0 e a extremidade do lado da bucha em +X. Y0 e Z0 permanecem na linha de centro de A, como antes. Posicione o modelo e a matéria-prima de modo que a barra se estenda para +X a partir de X0, tal como está montada na máquina. Rotary Parallel deixa por maquinar a face da extremidade do modelo do lado da bucha, agora a extremidade +X, quando a matéria-prima continua para além dela em mais de um diâmetro da ferramenta; a nota na operação indica qual é a extremidade. Faça a matéria-prima tão comprida como a barra real.
3. **Verifique o sentido de A na máquina.** Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. Se o lado virado para a frente da máquina (-Y) vier para cima, use `tormach-770mx-microarc4.mch`. Se for o lado de trás (+Y) a subir, use o ficheiro do lado direito. Volte a pós-processar depois de uma alteração. Não execute o programa antes de esta verificação ser aprovada.

**O que o pós-processador gera.** A peça do [guia passo a passo indexado](@/guide/getting-started/first-4axis-part.md), invertida topo por topo para o lado direito com o ficheiro do lado direito, gera o programa do lado esquerdo com o sinal de cada palavra X, Y, I e J trocado. As palavras Z não mudam. As palavras A do lado esquerdo são `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. No lado direito são as mesmas, mas a face por baixo da barra é pós-processada como `G0 A-180`. É a mesma posição que A180, mas, a partir de A90, o eixo rotativo roda 270 graus no sentido contrário, e não 90 graus. Z está em `G53 G0 Z0` antes de cada indexação. O teste `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fixa isto.

Esta página ainda não tem nenhuma leitura de simulador para um programa do lado direito, nem para uma definição do PathPilot que também inverta A. Se ativar essa definição no comando, A é invertido duas vezes (uma no pós-processador, outra no comando); por isso, use apenas uma das duas e comprove-a com a verificação em MDI acima e um corte em vazio.

## Receita: acabamento de um veio numa mesa rotativa A

1. Monte a máquina Doosan DNM ou microARC 4 e o respetivo pós-processador.
2. Importe o veio com o seu eixo ao longo de X e coloque a deslocação do zero peça na linha de centro do eixo rotativo.
3. Adicione **Rotary Offset** para desbastar: defina a **Stepdown** radial e as estações superior e inferior.
4. Adicione **Rotary Parallel** com a ferramenta esférica, Cusp height 0.05 e as inclinações de avanço e lateral a zero.
5. Execute as duas e leia as recusas, se houver. Pós-processe com o pós-processador Doosan.

Para desbastar com os mesmos passes que fazem o acabamento da peça, defina uma **Stepdown (radial)** no separador Passes de um Rotary Parallel, em vez de Rotary Offset, com um **Stock to leave** para o acabamento. Este corta então os seus passes em níveis, desde o raio exterior da matéria-prima até ao sobremetal a deixar, e salta os movimentos que só fariam corte em vazio. Faça o acabamento com um segundo Rotary Parallel sem profundidade de corte. Consulte [Profundidade de corte no Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Escolha **Rotary Flow** no grupo **Multi-axis** da aplicação de ambiente de trabalho ou crie uma operação `rotary_flow` através de MCP. Use uma ferramenta do tipo fresa esférica e selecione cadeias guia no modelo. Duas cadeias delimitam uma faixa; três ou mais maquinam faixas sucessivas. Uma única cadeia helicoidal pode definir uma revolução completa. A operação verifica a esfera ao longo do seu percurso em relação à peça. Os controlos de eixo, as definições e as recusas desta operação estão na [referência do Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Para desbastar, a partir de matéria-prima em barra, uma peça que não é redonda (uma oval, uma peça com ressaltos, uma pá), defina uma **Stepdown (radial)** no separador Passes. A operação corta então o mesmo padrão em níveis, cada um mantido uma profundidade de corte para dentro do nível acima, desde o raio exterior da matéria-prima até ao sobremetal a deixar, e salta os movimentos que só fariam corte em vazio. Uma faixa que não cubra toda a matéria-prima deixa uma parede ao seu lado, na qual o encabadouro pode bater num nível profundo: a verificação bloqueia então o pós-processamento. Depois, termine com um segundo Rotary Flow sem profundidade de corte. Consulte [Profundidade de corte no Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Escolha **Rotary Guided** no grupo **Multi-axis** da aplicação de ambiente de trabalho, ao lado de Rotary Flow, ou crie uma operação `rotary_guided` através de MCP. Use uma ferramenta do tipo fresa esférica e selecione uma ou mais cadeias guia no modelo, como uma aresta de canelado de uma barra torcida. Cada passe percorre o comprimento da peça num só sentido, curvado como as guias: as guias orientam os passes e não delimitam a área. Os passes cobrem a peça em toda a volta; uma **Axial window** no separador Passes limita-os ao longo do eixo.

Uma receita passo a passo para uma barra cuja torção muda de sentido:

1. Monte a barra no eixo A como para Rotary Parallel, com uma matéria-prima redonda sobre ela.
2. Adicione **Rotary Guided** com uma ferramenta de ponta esférica (por exemplo, uma esfera de 6 mm).
3. No separador Geometry, selecione as cadeias de arestas de um canelado: arestas que correm ao longo da barra na direção dos passes, não os laços das extremidades (esses são usados pelo Rotary Flow). Ctrl+clique adiciona cada troço da aresta do canelado, e as etiquetas mostram **Guide 1**. Selecione uma segunda cadeia para **Guide 2** onde a primeira não alcança ao longo do eixo; as guias que se sobrepõem ao longo do eixo têm de ter a mesma torção, caso contrário a operação recusa-as e identifica-as pelo nome.
4. Defina **Cusp height** (ou um **Stepover** declarado) e, para maquinar apenas uma parte do comprimento, a **Axial window**.
5. Gere a trajetória. As notas indicam onde a torção muda de sentido; o eixo A inverte aí. Pós-processe com o pós-processador Tormach PathPilot: é o pós-processador que o programa de referência (golden) deste tipo e o caso do catálogo fixam.

Para desbastar a barra com os mesmos passes antes do acabamento, defina uma **Stepdown (radial)** no separador Passes de um primeiro Rotary Guided, com um **Stock to leave** para o acabamento. Este corta os passes em níveis, cada um mantido uma profundidade de corte para dentro do nível acima, do raio exterior da matéria-prima para baixo, e salta o corte em vazio. Precisa da matéria-prima da preparação e de uma fresa esférica com corte ao centro. Depois, termine com um segundo Rotary Guided sem profundidade de corte. Consulte [Profundidade de corte no Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Um laço de extremidade ou outra guia que volta para trás ao longo do eixo, duas guias que divergem numa mesma estação, uma ferramenta de topo plano e uma inclinação de avanço ou lateral declarada são recusados, e a mensagem identifica-os pelo nome. As definições e a lista completa estão na [referência do Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Não implementado

- Envolver um desenho 2D (texto de gravação ou um padrão) em torno de um cilindro. Engrave e Trace fazem o corte em planos; nenhuma operação desenrola um desenho sobre um eixo rotativo.
- Avanço em tempo inverso para configurações rotativas arbitrárias. Os modos contínuos Tormach e Haas abrangem uma mesa rotativa A em torno de X.
- Uma definição para um limite axial do Rotary Parallel. É apenas a matéria-prima que determina qual a face de extremidade que é deixada.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
