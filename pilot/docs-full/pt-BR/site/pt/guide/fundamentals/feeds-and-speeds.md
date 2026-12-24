+++
title = "Avanços e velocidades"
description = "Velocidade de corte, carga de cavaco, engajamento e afinamento do cavaco, e onde o CamCraft os armazena e limita."
weight = 1
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Avanços e velocidades são os dois números que decidem se um corte será rápido, limpo e suportável: a que velocidade a ferramenta gira e a que velocidade ela se desloca.

## Os princípios

**Surface speed** é a velocidade com que a aresta de corte se desloca através do material no diâmetro externo da ferramenta. Ela depende do material da peça e do material da ferramenta, não do tamanho da ferramenta. **Carga de cavaco** (avanço por dente, `fz`) é a quantidade de material que cada canal retira por rotação. Pouco demais faz a aresta esfregar em vez de cortar e causa o seu desgaste; demais a sobrecarrega.

As duas fórmulas que os transformam em ajustes da máquina:

- velocidade de rotação: `n = Vc x 1000 / (pi x D)`, com `Vc` em m/min, `D` em mm e `n` em rpm (em unidades em polegadas, `n = Vc x 12 / (pi x D)` com `Vc` em pés por minuto e `D` em polegadas);
- velocidade de avanço: `vf = fz x z x n`, em que `z` é o número de canais.

**Engajamento.** O engajamento radial (`ae`, o passo lateral) é quanto do diâmetro está em corte lateralmente; o engajamento axial (`ap`, a profundidade de corte) é a profundidade atingida. Uma grande profundidade axial com um engajamento radial leve é a forma usual de aproveitar todo o comprimento dos canais.

**Afinamento do cavaco.** Quando o engajamento radial é menor que a metade do diâmetro, cada canal sai do corte antes de ter retirado um cavaco de espessura total. O cavaco real é mais fino que `fz`. Para um corte em ombro reto, a razão é `2 x sqrt(r - r^2)`, com `r = ae / D`. Para manter a espessura de cavaco pretendida com passos laterais leves, aumente o avanço programado pelo inverso dessa razão. A compensação tem um limite: com passos laterais muito leves, o fator dispara, por isso ele é mantido limitado.

**Avanços de mergulho e de rampa.** O mergulho carrega a ferramenta axialmente, direção em que uma fresa de topo é mais fraca e os cavacos não conseguem escapar; por isso, o avanço de mergulho é muito menor que o avanço de corte. Uma entrada em rampa ou em hélice distribui a descida por uma trajetória mais longa.

**Como interpretar o corte.** Um som constante e uniforme é o correto. Um guincho ou trepidação significa que a velocidade ou o engajamento estão errados. Os cavacos devem sair como espirais limpas e de cor uniforme. Cavacos azulados ou escuros no aço, ou cavacos fundidos e soldados no alumínio, significam calor demais para o avanço. Estes são indícios para os primeiros cortes, não números.

**Uma máquina menos rígida** precisa de menos engajamento e de um avanço menor antes de precisar de uma velocidade menor. Um engajamento radial mais leve costuma ser a primeira mudança.

## O que o CamCraft faz

Na aba **Feeds** de uma operação:

- **Spindle speed** é exibida e pode ser editada em rpm ou como velocidade de corte pelo diâmetro da ferramenta: m/min em um documento em milímetros, pés superficiais por minuto (SFM) em um documento em polegadas. A velocidade fica armazenada na ferramenta.
- **Feed** e **Plunge feed** são números separados na operação.
- **Climb milling** é uma caixa de seleção (consulte [Estratégia de trajetória da ferramenta](@/guide/fundamentals/toolpath-strategy.md)).
- O grupo **Cutting data** contém o material da peça do documento, o material da aresta da ferramenta (HSS ou metal duro) e o número de canais. Com os três informados, **Suggested** mostra uma rpm e um avanço iniciais calculados pelas fórmulas acima. Nada muda até você clicar em **Apply suggestion**, e a aplicação é uma única etapa que pode ser desfeita.
- `camcraft-tools speeds` recusa um diâmetro de ferramenta que seja zero, negativo, não finito ou maior que 1000 mm, e um diâmetro tão pequeno que a velocidade de rotação ou o avanço estourem o limite numérico (overflow). Nesse caso, ele não imprime nenhum valor. A recusa informa o material da ferramenta e o diâmetro. O comando aceita um diâmetro maior que 0 e de até 1000 mm. O **Suggest feeds and speeds** da biblioteca de ferramentas também recusa um diâmetro que não seja maior que zero.
- Os números da sugestão vêm de uma pequena tabela interna de grupos de materiais de peça, incluindo metais, plásticos e materiais à base de madeira para tupia CNC (router), com valores iniciais conservadores. Eles são um ponto de partida, não um limite. A sugestão respeita o limite do fuso da máquina da preparação. Sem nenhuma máquina montada, ela respeita o limite do arquivo de máquina padrão, que é aquele em relação ao qual o pós-processador verifica a preparação; assim, a rpm sugerida passa no pós-processamento. As notas então informam isso ("no machine is mounted on this setup: the post checks it against the default machine file", nenhuma máquina está montada nesta preparação: o pós-processador a verifica em relação ao arquivo de máquina padrão). A tabela não abrange todos os tipos de ferramenta: quando não consegue sugerir, ela informa isso citando o nome do tipo.
- A compensação do afinamento do cavaco é aplicada somente quando a operação define uma carga de engajamento ideal. O desbaste adaptativo (Adaptive clearing) faz isso.
- As ferramentas de torno podem definir uma velocidade de corte constante e um avanço por rotação; o pós-processador então grava a velocidade de corte constante com uma limitação de rpm máxima.

**Limites que o CamCraft impõe.** A sugestão é limitada à faixa de rotação do fuso e ao teto de avanço declarados pela máquina montada, e cada limitação é indicada na sugestão. Independentemente disso, a barreira de verificação do programa se recusa a pós-processar uma operação cuja ferramenta opere acima ou abaixo da rpm declarada pela máquina, e uma cuja potência estimada no fuso exceda a potência declarada pela máquina (somente quando a máquina, o material, os canais e o engajamento estão todos informados; o CamCraft não faz nenhuma afirmação com base em um número não informado).

Uma preparação que faz a peça girar também pode informar um **limite de rpm da fixação da peça** (a rotação nominal da placa ou da pinça). Com velocidade de corte constante, o teto de rpm passa a ser o menor entre o da máquina, o da ferramenta e o da fixação da peça. Com rpm constante, uma operação acima desse limite é recusada, com a indicação do nome dela, e a rotação não é reduzida ao limite, porque o corte foi planejado nessa rotação. Isso inclui o torneamento com a peça no fuso em uma fresadora, que exige a rotação nominal da pinça. A fresagem comum não faz a peça girar. Consulte [Preparações](@/guide/set-up/setups.md) e [Fixação da peça](@/guide/set-up/workholding.md).

O CamCraft não mede o som nem a cor do cavaco e não modela a rigidez da máquina. É no primeiro corte que você descobre se os valores são adequados.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
