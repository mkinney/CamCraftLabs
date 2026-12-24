+++
title = "Seleção de ferramentas e alcance"
description = "Como escolher a ferramenta mais curta que alcança e como o CamCraft verifica o alcance e os porta-ferramentas."
weight = 2
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**A ferramenta mais curta que alcança.** A rigidez de uma ferramenta diminui com o cubo do seu comprimento sem apoio. Utilize a ferramenta mais curta e a menor saliência (o comprimento desde a face do porta-ferramenta até à ponta) que alcance o elemento mais fundo com folga para o porta-ferramenta. Consulte [Rigidez](@/guide/fundamentals/rigidity.md).

**Diâmetro em relação à peça.** Uma ferramenta não pode cortar um canto interior mais vivo do que o seu próprio raio; por isso, o menor raio de canto interior limita a maior ferramenta para o acabamento desse canto. O desbaste pode utilizar uma ferramenta maior; uma menor remove depois o que sobrou (maquinagem de sobras, consulte [Estratégia da trajetória do utensílio](@/guide/fundamentals/toolpath-strategy.md)). Num bolsão estreito, a ferramenta também tem de caber na largura mais estreita, com espaço para se mover.

**Canelados e material.** Menos canelados deixam mais espaço para as aparas, o que é adequado para material macio e pastoso e para ranhuras fundas. Mais canelados permitem um avanço maior com o mesmo avanço por dente e dão um acabamento mais fino em material mais duro. O metal duro trabalha mais depressa e é mais rígido do que o HSS, mas lasca com mais facilidade sob impacto.

**Folga do porta-ferramenta.** O porta-ferramenta é mais largo do que a ferramenta de corte. Ao descer junto a uma parede ou para dentro de um bolsão, o porta-ferramenta ou o encabadouro podem atingir a peça ou um grampo antes de a ponta o fazer.

## O que o CamCraft faz

Uma ferramenta guarda o diâmetro, o comprimento da ranhura, o diâmetro e o comprimento do encabadouro, o diâmetro e o comprimento do porta-ferramenta, o número de canelados, o material da aresta e se tem corte ao centro. Um porta-ferramenta também pode ser um corpo modelado, uma malha ou um perfil desenhado, e as verificações leem então esse corpo em vez de um cilindro simples.

- **O alcance é verificado no momento da geração para a furação.** Uma broca não pode penetrar no material mais fundo do que o seu canelado útil, e o respetivo porta-ferramenta tem de ficar afastado da matéria-prima ao longo de todos os movimentos. Ambas as verificações recusam, indicando o nome, antes que a trajetória possa chegar ao pós-processador.
- **As observações de alcance na fresagem** identificam um bolsão, Adaptive, Offset ou contorno 2D que corta mais fundo do que o comprimento da ranhura da ferramenta. A observação, por si só, não impede o pós-processamento; são as verificações de colisão do encabadouro e do porta-ferramenta que o decidem.
- **As colisões são verificadas no programa simulado.** A simulação assinala os movimentos em que o encabadouro ou o porta-ferramenta atravessa material, em que um movimento faz a ferramenta passar através de um dispositivo de fixação da peça e em que um avanço rápido atravessa a matéria-prima. Os movimentos assinalados são marcados na janela de visualização, e um programa assinalado não é pós-processado. Um movimento é lido à altura de cada um dos seus pontos, incluindo arcos e hélices: uma retirada helicoidal ou uma fresa de roscar que sobe a partir do fundo de um furo é indicada quando o seu encabadouro ou porta-ferramenta passa por uma parede abaixo do topo dessa parede, e um arco que desce para além de uma parede só depois de já a ter ultrapassado não é indicado.
- **Os limites da máquina-ferramenta** (comprimento e diâmetro de ferramenta que o armazém aceita) são verificados em relação à máquina montada quando esta os indica.

O que o CamCraft não tem é um relatório separado do "menor raio interior nesta peça em comparação com a sua ferramenta". Uma ferramenta demasiado grande para um canto simplesmente deixa material ali; **Deviate** mostra o material que sobrou, e a maquinagem de sobras com uma ferramenta menor pode removê-lo.

Consulte [Operações](@/guide/operations/_index.md) e o [glossário](@/guide/reference/glossary.md) para os termos relativos ao porta-ferramenta e à saliência.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
