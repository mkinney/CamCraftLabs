+++
title = "Avanços e velocidades"
description = "Velocidade de corte, avanço por dente, envolvimento e adelgaçamento da apara, e onde o CamCraft os guarda e limita."
weight = 1
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Os avanços e as velocidades são os dois números que decidem se um corte é rápido, limpo e suportável: a que velocidade a ferramenta roda e a que velocidade se desloca.

## Os princípios

**Surface speed** é a velocidade a que a aresta de corte se desloca através do material no diâmetro exterior da ferramenta. Depende do material da peça e do material da ferramenta, não do tamanho da ferramenta. **Chip load** (avanço por dente, `fz`) é a quantidade de material que cada canelado retira por rotação. Se for demasiado pequeno, a aresta roça em vez de cortar e sofre desgaste; se for demasiado grande, fica sobrecarregada.

As duas fórmulas que os transformam em definições da máquina:

- velocidade de rotação: `n = Vc x 1000 / (pi x D)`, com `Vc` em m/min, `D` em mm e `n` em rpm (em unidades em polegadas, `n = Vc x 12 / (pi x D)` com `Vc` em pés por minuto e `D` em polegadas);
- velocidade de avanço: `vf = fz x z x n`, em que `z` é o número de canelados.

**Envolvimento.** O envolvimento radial (`ae`, o passo lateral) é a parte do diâmetro que está em corte lateralmente; o envolvimento axial (`ap`, a profundidade de corte) é a profundidade atingida. Uma grande profundidade axial com um envolvimento radial leve é a forma habitual de aproveitar todo o comprimento da ranhura da ferramenta.

**Adelgaçamento da apara.** Quando o envolvimento radial é inferior a metade do diâmetro, cada canelado sai do corte antes de ter retirado uma apara com a espessura total. A apara real é mais fina do que `fz`. Num corte em esquadria, a razão é `2 x sqrt(r - r^2)`, com `r = ae / D`. Para manter a espessura de apara pretendida com passos laterais leves, aumente o avanço programado pelo inverso dessa razão. A correção tem um limite: com passos laterais muito leves, o fator dispara, por isso é mantido limitado.

**Avanços de mergulho e de rampa.** O mergulho carrega a ferramenta axialmente, direção em que uma fresa de topo é mais fraca e as aparas não conseguem escapar, pelo que o avanço de mergulho é muito menor do que o avanço de corte. Uma entrada em rampa ou em hélice distribui a descida por uma trajetória mais longa.

**Como interpretar o corte.** O correto é um som constante e uniforme. Um guincho ou vibração significa que a velocidade ou o engajamento estão errados. As aparas devem sair como espirais limpas e de cor uniforme. Aparas azuladas ou escuras no aço, ou aparas fundidas e soldadas no alumínio, significam calor a mais para o avanço. Estes são indícios para os primeiros cortes, não números.

**Uma máquina menos rígida** precisa de menos engajamento e de um avanço menor antes de precisar de uma velocidade menor. Um engajamento radial mais leve costuma ser a primeira alteração.

## O que o CamCraft faz

No separador **Feeds** de uma operação:

- **Spindle speed** é apresentada e pode ser editada em rpm ou como velocidade de corte pelo diâmetro da ferramenta: m/min num documento em milímetros, pés de superfície por minuto (SFM) num documento em polegadas. A velocidade fica guardada na ferramenta.
- **Feed** e **Plunge feed** são números separados na operação.
- **Climb milling** é uma caixa de verificação (consulte [Estratégia da trajetória do utensílio](@/guide/fundamentals/toolpath-strategy.md)).
- O grupo **Cutting data** contém o material da peça do documento, o material da aresta da ferramenta (HSS ou metal duro) e o número de canelados. Com os três indicados, **Suggested** mostra uma rpm e um avanço iniciais calculados pelas fórmulas acima. Nada muda até clicar em **Apply suggestion**, e a aplicação é um único passo que pode ser anulado.
- `camcraft-tools speeds` recusa um diâmetro de ferramenta que seja zero, negativo, não finito ou superior a 1000 mm, e um diâmetro tão pequeno que a velocidade de rotação ou o avanço excedam o limite numérico (overflow). Nesse caso, não imprime nenhum valor. A recusa indica o material da ferramenta e o diâmetro. O comando aceita um diâmetro superior a 0 e até 1000 mm. A opção **Suggest feeds and speeds** da biblioteca de ferramentas também recusa um diâmetro que não seja superior a zero.
- Os números da sugestão provêm de uma pequena tabela interna de grupos de materiais da peça, incluindo metais, plásticos e materiais à base de madeira para fresadoras CNC (router), com valores iniciais conservadores. São um ponto de partida, não um limite. A sugestão respeita o limite do fuso da máquina da preparação. Sem nenhuma máquina montada, respeita o limite do ficheiro de máquina predefinido, que é aquele em relação ao qual o pós-processador verifica a preparação, pelo que a rpm sugerida passa no pós-processamento. As notas indicam então isso ("no machine is mounted on this setup: the post checks it against the default machine file", não há nenhuma máquina montada nesta preparação: o pós-processador verifica-a em relação ao ficheiro de máquina predefinido). A tabela não abrange todos os tipos de ferramenta: quando não consegue sugerir, indica-o referindo o nome do tipo.
- A correção do afinamento da apara só é aplicada quando a operação define uma carga de engajamento ótima. O desbaste adaptativo (Adaptive clearing) define-a.
- As ferramentas de torno podem definir uma velocidade de corte constante e um avanço por rotação; o pós-processador escreve então a velocidade de corte constante com uma limitação de rpm máxima.

**Limites que o CamCraft impõe.** A sugestão é limitada à gama de rotação do fuso e ao teto de avanço declarados pela máquina montada, e cada limitação é indicada na sugestão. Independentemente disso, a barreira de verificação do programa recusa pós-processar uma operação cuja ferramenta funcione acima ou abaixo da rpm declarada pela máquina, e uma cuja potência estimada no fuso exceda a potência declarada pela máquina (apenas quando a máquina, o material, os canelados e o engajamento estão todos indicados; o CamCraft não faz nenhuma afirmação com base num número não indicado).

Uma preparação que faz a peça rodar também pode indicar um **limite de rpm da fixação da peça** (a rotação nominal da bucha ou da pinça). Com velocidade de corte constante, o teto de rpm passa a ser o menor entre o da máquina, o da ferramenta e o da fixação da peça. Com rpm constante, uma operação acima desse limite é recusada, com a indicação do nome dela, e a rotação não é reduzida ao limite, porque o corte foi planeado para essa rotação. Isto inclui o torneamento com a peça no fuso numa fresadora, que exige a rotação nominal da pinça. A fresagem comum não faz a peça rodar. Consulte [Preparações](@/guide/set-up/setups.md) e [Fixação da peça](@/guide/set-up/workholding.md).

O CamCraft não mede o som nem a cor da apara e não modela a rigidez da máquina. É no primeiro corte que descobre se os números se ajustam.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
