+++
title = "Máquinas, cinemática e TCP"
description = "Máquinas mesa-mesa, cabeçote-cabeçote e de cabeçote inclinável, quais limites de eixo se aplicam e o que cada pós-processador faz com movimentos inclinados."
weight = 1
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## O que um arquivo de máquina informa ao CamCraft

A árvore `parts` do arquivo de máquina declara todos os eixos na ordem em que se movem. Um componente rotativo tem uma direção `axis` (a linha em torno da qual ele gira), um curso `travel` em graus e os componentes abaixo dele. Três coisas decorrem disso:

- **A máquina inclina a ferramenta?** O CamCraft responde a isso geometricamente. Uma máquina pode inclinar se algum eixo rotativo declarar uma direção que não seja a coluna Z. Uma mesa rotativa de eixo C (eixo ao longo de Z) não inclina nada. Um eixo rotativo sem direção declarada é considerado como não inclinando nada: a capacidade precisa ser declarada, nunca é presumida.
- **O eixo rotativo gira a peça ou a ferramenta?** Um eixo rotativo com o cabeçote abaixo dele na árvore gira a ferramenta; um sem o cabeçote abaixo gira a peça. A [verificação do giro de indexação](@/guide/multi-axis/checks.md) se aplica somente a eixos rotativos que giram a peça.
- **Quais limites se aplicam?** O curso de cada eixo rotativo é avaliado a cada movimento, e os eixos lineares são avaliados em relação aos seus próprios cursos.

## Máquinas de mesa, de cabeçote e de cabeçote inclinável

- **Mesa-mesa ou somente mesa (um trunnion ou uma mesa de 4º eixo).** O eixo rotativo gira a peça. Os arquivos fornecidos `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` e `haas-vf2-hrt210.mch` têm, cada um, uma mesa rotativa de eixo A em torno de X. O trunnion de exemplo `ac-trunnion-mach4.mch` tem A em torno de X carregando um prato C; seus números são inventados. A peça fica sobre o eixo rotativo, portanto o deslocamento de ponto zero deve estar na linha de centro do eixo rotativo (consulte [Trabalho indexado](@/guide/multi-axis/indexed.md)).
- **Cabeçote-cabeçote ou cabeçote inclinável.** Os eixos rotativos carregam o fuso, portanto a peça fica parada. `tilthead.mch` é assim: A em torno de X, depois B em torno de Y, depois o cabeçote, cada um limitado a -120..120 graus.
- **Torno-fresamento (ferramentas acionadas).** `millturn.mch` tem um eixo C em torno de Z. É um eixo rotativo do fuso para trabalhos com ferramenta acionada e com eixo rotativo, não uma inclinação.

Por que isso importa:

- **Alcance.** A verificação da máquina avalia os ângulos rotativos resolvidos em relação aos cursos deles e os movimentos lineares em relação aos cursos deles.
- **Quais limites se aplicam.** Uma máquina cujo único eixo rotativo é em torno de X é avaliada por meio do eixo da ferramenta: uma pose declarada, por exemplo A0 B180, é lida como o A180 correspondente. Para uma cadeia compatível com A em torno de X e B em torno de Y, o CamCraft resolve os ângulos das articulações na ordem declarada no arquivo de máquina. O pós-processador, a verificação de curso e a reprodução usam essa mesma solução.
- **Singularidades e mudanças de ramo.** O solucionador A/B compatível mantém o estado anterior das articulações e recusa um movimento de corte que exija uma inversão de ramo. Isso não é um modelo da dinâmica rotativa de todos os comandos. Teste o programa na simulação do comando e verifique os limites reais da máquina.

## TCP, RTCP e sem TCP

TCP (também chamado de RTCP ou TCPM) é o modo do comando em que o ponto programado é a ponta da ferramenta, e o comando move os eixos lineares para manter a ponta na trajetória enquanto os eixos rotativos giram. Sem ele, o programa precisa conter os movimentos lineares de compensação. `tormach.cps` e `haas.cps` calculam esses movimentos para uma mesa rotativa de eixo A em torno de X. `mach4.cps` é compatível com trabalho indexado em trunnion AC; ele recusa movimento rotativo simultâneo.

O pós-processador lê `machine.rtcp` do arquivo de máquina (verdadeiro quando um eixo rotativo declara uma direção fora de Z) e faz o seguinte:

| Pós-processamento | Movimentos inclinados |
|---|---|
| `fanuc.cps` | Com `machine.rtcp` verdadeiro, ativa `G43.4 H<tool>` uma vez por ferramenta e escreve as palavras dos eixos rotativos, de forma modal. Recusa (aviso contabilizado, pós-processamento bloqueado) uma inclinação em uma máquina sem eixo rotativo que incline, uma letra para a qual a máquina não declara eixo rotativo, uma inclinação dentro de um grupo de ciclo fixo e um eixo rotativo único declarado ao longo de -X. |
| `doosan-dnm.cps` | O mesmo caminho `G43.4` quando `machine.rtcp` é verdadeiro. Quando é falso, um caminho sem TCP indexa somente uma mesa rotativa de eixo A: ele precisa de códigos de travamento e destravamento do eixo rotativo declarados pela máquina ou pelas opções do pós-processador, e recusa palavras B ou C. |
| `tormach.cps` | Sem TCP. Uma mesa rotativa de eixo A em torno de X é indexada entre operações; um A que gira dentro de uma operação é escrito em `G93` com os movimentos X Y Z que o pós-processador calcula. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) e [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Sem TCP. Uma mesa rotativa de eixo A em torno de X é indexada entre operações; um A que gira dentro de uma operação é escrito em `G93` com os movimentos X Y Z que o pós-processador calcula; qualquer outra inclinação é recusada. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) e [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Sem TCP. Indexa um trunnion AC mesa-mesa com dados de pivô medidos. Recusa movimento rotativo simultâneo. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Recusam todos os movimentos inclinados: esses pós-processadores não têm saída RTCP. |
| `carvera.cps` | Recusa todos os movimentos inclinados: o pós-processador é de 3 eixos. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Pós-processadores de torno; `fanuc-lathe.cps` processa trechos com ferramenta acionada no eixo C e recusa palavras A/B. |

Uma inclinação recusada é um aviso contabilizado que bloqueia o pós-processamento, portanto ela não pode entrar em um arquivo sem que se perceba.

### Quando o seu comando não tem TCP

Use um pós-processador compatível com a configuração real da máquina. Sem TCP, `tormach.cps` e `haas.cps` são compatíveis com trabalho contínuo com A em torno de X, enquanto `mach4.cps` é compatível somente com trabalho AC indexado. Não estenda esses modos a outro arranjo de eixos rotativos.

No caminho sem TCP de `doosan-dnm.cps`, a primeira indexação é explícita mesmo quando é A0, inclusive após uma troca de ferramenta. O pós-processador precisa de códigos declarados de travamento e destravamento do eixo rotativo. Verifique os requisitos do pós-processador selecionado antes de usar a saída dele.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
