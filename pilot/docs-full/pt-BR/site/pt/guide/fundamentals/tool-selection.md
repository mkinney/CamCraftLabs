+++
title = "Seleção de ferramentas e alcance"
description = "Como escolher a ferramenta mais curta que alcança e como o CamCraft verifica o alcance e os porta-ferramentas."
weight = 2
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

**A ferramenta mais curta que alcança.** A rigidez de uma ferramenta diminui com o cubo do seu comprimento sem apoio. Use a ferramenta mais curta e o menor balanço (o comprimento da face do porta-ferramenta até a ponta) que alcance o elemento mais profundo com folga para o porta-ferramenta. Consulte [Rigidez](@/guide/fundamentals/rigidity.md).

**Diâmetro em relação à peça.** Uma ferramenta não pode cortar um canto interno mais vivo que o seu próprio raio; por isso, o menor raio de canto interno limita a maior ferramenta para o acabamento desse canto. O desbaste pode usar uma ferramenta maior; uma menor depois remove o que sobrou (usinagem de sobras, consulte [Estratégia de trajetória da ferramenta](@/guide/fundamentals/toolpath-strategy.md)). Em um bolsão estreito, a ferramenta também precisa caber na largura mais estreita, com espaço para se mover.

**Canais e material.** Menos canais deixam mais espaço para os cavacos, o que é adequado para material macio e pastoso e para ranhuras profundas. Mais canais permitem um avanço maior com o mesmo avanço por dente e dão um acabamento mais fino em material mais duro. O metal duro trabalha mais rápido e é mais rígido que o HSS, mas lasca com mais facilidade sob impacto.

**Folga do porta-ferramenta.** O porta-ferramenta é mais largo que a ferramenta de corte. Ao descer junto a uma parede ou dentro de um bolsão, o porta-ferramenta ou a haste podem atingir a peça ou um grampo antes que a ponta o faça.

## O que o CamCraft faz

Uma ferramenta armazena o diâmetro, o comprimento dos canais, o diâmetro e o comprimento da haste, o diâmetro e o comprimento do porta-ferramenta, o número de canais, o material da aresta e se ela tem corte central. Um porta-ferramenta também pode ser um corpo modelado, uma malha ou um perfil desenhado, e então as verificações leem esse corpo em vez de um cilindro simples.

- **O alcance é verificado no momento da geração para a furação.** Uma broca não pode penetrar no material além do seu canal útil, e o porta-ferramenta dela deve ficar livre da matéria-prima ao longo de todos os movimentos. As duas verificações recusam indicando o nome, antes que a trajetória possa chegar ao pós-processador.
- **As observações de alcance na fresagem** identificam um bolsão, Adaptive, Offset ou contorno 2D que corta mais fundo que o comprimento dos canais da ferramenta. A observação por si só não impede o pós-processamento; quem decide isso são as verificações de colisão da haste e do porta-ferramenta.
- **As colisões são verificadas no programa simulado.** A simulação sinaliza os movimentos em que a haste ou o porta-ferramenta atravessa material, em que um movimento faz a ferramenta passar através de um dispositivo de fixação da peça e em que um avanço rápido atravessa a matéria-prima. Os movimentos sinalizados são marcados na janela de visualização, e um programa sinalizado não é pós-processado. Um movimento é lido na altura de cada um de seus pontos, inclusive em arcos e hélices: uma retirada helicoidal ou uma fresa de roscar que sobe a partir do fundo de um furo é apontada onde sua haste ou seu porta-ferramenta passa por uma parede abaixo do topo dessa parede, e um arco que desce além de uma parede somente depois de já tê-la ultrapassado não é apontado.
- **Os limites da máquina-ferramenta** (comprimento e diâmetro de ferramenta que o magazine aceita) são verificados em relação à máquina montada quando ela os informa.

O que o CamCraft não tem é um relatório separado do "menor raio interno nesta peça em comparação com a sua ferramenta". Uma ferramenta grande demais para um canto simplesmente deixa material ali; **Deviate** mostra o material que sobrou, e a usinagem de sobras com uma ferramenta menor pode removê-lo.

Consulte [Operações](@/guide/operations/_index.md) e o [glossário](@/guide/reference/glossary.md) para os termos sobre porta-ferramenta e balanço.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
