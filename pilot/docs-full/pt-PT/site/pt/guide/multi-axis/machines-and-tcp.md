+++
title = "Máquinas, cinemática e TCP"
description = "Máquinas dos tipos mesa-mesa da máquina, cabeça-cabeça e cabeça inclinável, que limites de eixo se aplicam e o que cada pós-processador faz com movimentos inclinados."
weight = 1
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## O que um ficheiro de máquina indica ao CamCraft

A árvore `parts` do ficheiro de máquina declara todos os eixos pela ordem em que se movem. Um componente rotativo tem uma direção `axis` (a linha em torno da qual roda), um `travel` em graus e os componentes abaixo dele. Daqui decorrem três coisas:

- **A máquina inclina a ferramenta?** O CamCraft responde a isto geometricamente. Uma máquina pode inclinar se algum eixo rotativo declarar uma direção que não seja a coluna Z. Uma mesa da máquina C (eixo ao longo de Z) não inclina nada. Um eixo rotativo sem direção declarada conta como não inclinando nada: a capacidade tem de ser declarada, nunca é presumida.
- **O eixo rotativo roda a peça ou a ferramenta?** Um eixo rotativo com a cabeça abaixo dele na árvore roda a ferramenta; um sem a cabeça abaixo roda a peça. A [verificação da rotação de indexação](@/guide/multi-axis/checks.md) aplica-se apenas a eixos rotativos que rodam a peça.
- **Que limites se aplicam?** O curso de cada eixo rotativo é avaliado em cada movimento, e os eixos lineares são avaliados em relação aos seus próprios cursos.

## Máquinas de mesa da máquina, de cabeça e de cabeça inclinável

- **Mesa-mesa da máquina ou apenas mesa da máquina (um berço basculante (trunnion) ou uma mesa de 4.º eixo).** O eixo rotativo roda a peça. Os ficheiros fornecidos `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` e `haas-vf2-hrt210.mch` têm, cada um, uma mesa da máquina A em torno de X. O berço basculante de exemplo `ac-trunnion-mach4.mch` tem A em torno de X a suportar um prato C; os seus números são inventados. A peça assenta no eixo rotativo, por isso a deslocação do zero peça tem de estar na linha de centro do eixo rotativo (consulte [Trabalho indexado](@/guide/multi-axis/indexed.md)).
- **Cabeça-cabeça ou cabeça inclinável.** Os eixos rotativos suportam o fuso, por isso a peça fica parada. `tilthead.mch` é assim: A em torno de X, depois B em torno de Y, depois a cabeça, cada um limitado a -120..120 graus.
- **Torneamento-fresagem (ferramentas motorizadas).** `millturn.mch` tem um eixo C em torno de Z. É um eixo rotativo do fuso para trabalhos com ferramenta motorizada e com eixo rotativo, não uma inclinação.

Porque é que isto é importante:

- **Alcance.** A verificação da máquina avalia os ângulos rotativos resolvidos em relação aos respetivos cursos e os movimentos lineares em relação aos respetivos cursos.
- **Que limites se aplicam.** Uma máquina cujo único eixo rotativo é em torno de X é avaliada através do eixo da ferramenta: uma pose declarada, por exemplo A0 B180, é lida como o A180 correspondente. Para uma cadeia suportada com A em torno de X e B em torno de Y, o CamCraft resolve os ângulos das articulações pela ordem declarada no ficheiro de máquina. O pós-processador, a verificação de curso e a reprodução utilizam essa mesma solução.
- **Singularidades e mudanças de ramo.** O solucionador A/B suportado mantém o estado anterior das articulações e recusa um movimento de corte que exija uma inversão de ramo. Isto não é um modelo da dinâmica rotativa de todos os comandos. Valide o programa na simulação do comando e verifique os limites reais da máquina.

## TCP, RTCP e sem TCP

TCP (também chamado RTCP ou TCPM) é o modo do comando em que o ponto programado é a ponta da ferramenta, e o comando move os eixos lineares para manter a ponta na trajetória enquanto os eixos rotativos rodam. Sem ele, o programa tem de conter os movimentos lineares de compensação. `tormach.cps` e `haas.cps` calculam esses movimentos para uma mesa da máquina A em torno de X. `mach4.cps` suporta trabalho indexado AC em berço basculante (trunnion); recusa movimento rotativo simultâneo.

O pós-processador lê `machine.rtcp` do ficheiro da máquina (verdadeiro quando um eixo rotativo declara uma direção fora de Z) e faz o seguinte:

| Pós-processamento | Movimentos inclinados |
|---|---|
| `fanuc.cps` | Com `machine.rtcp` verdadeiro, ativa `G43.4 H<tool>` uma vez por ferramenta e escreve as palavras dos eixos rotativos, de forma modal. Recusa (aviso contabilizado, pós-processamento bloqueado) uma inclinação numa máquina sem eixo rotativo que incline, uma letra para a qual a máquina não declara nenhum eixo rotativo, uma inclinação dentro de um grupo de ciclo fixo e um eixo rotativo único declarado ao longo de -X. |
| `doosan-dnm.cps` | O mesmo caminho `G43.4` quando `machine.rtcp` é verdadeiro. Quando é falso, um caminho sem TCP indexa apenas uma mesa da máquina rotativa de eixo A: precisa de códigos de bloqueio e desbloqueio do eixo rotativo declarados pela máquina ou pelas opções do pós-processador, e recusa palavras B ou C. |
| `tormach.cps` | Sem TCP. Uma mesa da máquina rotativa de eixo A em torno de X é indexada entre operações; um A que roda dentro de uma operação é escrito em `G93` com os movimentos X Y Z que o pós-processador calcula. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) e [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Sem TCP. Uma mesa da máquina rotativa de eixo A em torno de X é indexada entre operações; um A que roda dentro de uma operação é escrito em `G93` com os movimentos X Y Z que o pós-processador calcula; qualquer outra inclinação é recusada. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) e [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Sem TCP. Indexa um trunnion AC do tipo mesa-mesa (rotativos na mesa da máquina) com dados de pivô medidos. Recusa movimento rotativo simultâneo. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Recusam todos os movimentos inclinados: estes pós-processadores não têm saída RTCP. |
| `carvera.cps` | Recusa todos os movimentos inclinados: o pós-processador é de 3 eixos. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Pós-processadores de torno; `fanuc-lathe.cps` processa secções de eixo C com ferramenta acionada e recusa palavras A/B. |

Uma inclinação recusada é um aviso contabilizado que bloqueia o pós-processamento, pelo que não pode entrar num ficheiro sem que se dê por isso.

### Quando o seu comando não tem TCP

Utilize um pós-processador compatível com a configuração real da máquina. Sem TCP, `tormach.cps` e `haas.cps` suportam trabalho contínuo com A em torno de X, enquanto `mach4.cps` suporta apenas trabalho AC indexado. Não estenda esses modos a outra disposição de eixos rotativos.

No caminho sem TCP de `doosan-dnm.cps`, a primeira indexação é explícita mesmo quando é A0, inclusive após uma troca de ferramenta. O pós-processador precisa de códigos declarados de bloqueio e desbloqueio do eixo rotativo. Verifique os requisitos do pós-processador selecionado antes de utilizar a saída dele.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
